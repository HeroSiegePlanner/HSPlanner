use std::collections::HashMap;

use super::conditions::is_condition_active;

pub mod ailment;
pub mod attack;
pub mod calculation;
pub mod conversion;
pub mod damage;
pub mod requirements;

pub use attack::{compute_attack_skill_damage, AttackSkillInput};
pub use damage::{compute_skill_damage, SkillInput};

pub const ELEMENTS: [&str; 5] = ["fire", "cold", "lightning", "poison", "arcane"];

// S8: a deadly blow hits for 1.35x (was 1.5x), scaled by deadly blow effectiveness.
pub(crate) const DEADLY_BLOW_ON_PROC_MULT: f64 = 1.35;

// (stat key, label, counts as an ailment for the generic ailment bonuses). The
// gating condition is derived from the stat key by `conditions::condition_key_for`.
pub const EXTRA_DAMAGE_CONDITIONS: &[(&str, &str, bool)] = &[
    ("damage_to_cc_immune", "Crowd Control Immune", false),
    ("extra_damage_stunned", "Stunned", true),
    ("extra_damage_bleeding", "Bleeding", true),
    ("extra_damage_frozen", "Frozen", true),
    ("extra_damage_poisoned", "Poisoned", true),
    ("extra_damage_burning", "Burning", true),
    ("extra_damage_stasis", "Stasis", true),
    ("extra_damage_shadow_burning", "Shadow Burning", true),
    ("extra_damage_frost_bitten", "Frost Bitten", true),
    ("extra_dmg_to_deep_frozen", "Deep Frozen", true),
    ("extra_damage_serrated_chains", "Serrated Chains", false),
    ("extra_damage_bosses", "Bosses", false),
];

// Extra damage a skill keeps to its own hits: (gating stat key, scoped stat key, label).
const LOCAL_EXTRA_DAMAGE: [(&str, &str, &str); 2] = [
    (
        "extra_damage_bleeding",
        "skill_extra_damage_bleeding",
        "Bleeding (skill)",
    ),
    (
        "extra_damage_stunned",
        "skill_extra_damage_stunned",
        "Stunned (skill)",
    ),
];

// Same gating, but the bonus only lands when the hit's damage type matches.
const ELEMENT_EXTRA_DAMAGE: &[(&str, &str, &str)] = &[
    ("extra_fire_dmg_to_burning", "fire", "Fire vs Burning"),
    (
        "extra_poison_dmg_to_poisoned",
        "poison",
        "Poison vs Poisoned",
    ),
    (
        "extra_physical_dmg_to_bleeding",
        "physical",
        "Physical vs Bleeding",
    ),
    (
        "extra_lightning_dmg_stasis",
        "lightning",
        "Lightning vs Stasis",
    ),
    (
        "extra_lightning_dmg_to_stasis",
        "lightning",
        "Lightning vs Stasis",
    ),
    (
        "extra_lightning_dmg_slow",
        "lightning",
        "Lightning vs Slowed",
    ),
];

// Generic "target is afflicted" bonuses; the data uses both spellings.
const AILMENT_EXTRA_DAMAGE: &[&str] = &[
    "extra_damage_ailments",
    "extra_dmg_to_monsters_afflicted_with_ailments",
];

pub type Ranged = (f64, f64);
pub type StatMap = HashMap<String, Ranged>;
pub type AttrMap = HashMap<String, Ranged>;
pub type ConditionMap = HashMap<String, bool>;
pub type ResistMap = HashMap<String, f64>;
pub type ItemSkillBonuses = HashMap<String, (f64, f64)>;
pub type SkillRanks = HashMap<String, f64>;

/// Flat and percentage bonuses affect the named damage bound, retaining each
/// component's damage type. Equipment conditions are resolved by stat aggregation.
pub(crate) fn damage_bound_bonuses(stats: &StatMap) -> (Ranged, Ranged) {
    let flat = (
        rg(stats, "minimum_damage_flat").0,
        rg(stats, "maximum_damage_flat").1,
    );
    let multiplier = (
        (1.0 + rg(stats, "minimum_damage_pct").0 / 100.0).max(0.0),
        (1.0 + rg(stats, "maximum_damage_pct").1 / 100.0).max(0.0),
    );
    (flat, multiplier)
}

// avg = (1 - chance) + chance * 1.35 * (1 + effect); chance past 100% is meaningless.
pub(crate) fn deadly_blow_mult(chance_pct: f64, effect_pct: f64) -> f64 {
    let chance = chance_pct.clamp(0.0, 100.0) / 100.0;
    1.0 + chance * (DEADLY_BLOW_ON_PROC_MULT * (1.0 + effect_pct / 100.0) - 1.0)
}

/// LoadMonsterBreaks rolls independently of an ordinary critical hit. Only
/// the matching Break contribution gains critical damage. See
/// `../critical-break-evidence.md`; the caller supplies the condition-gated Break.
pub(crate) fn critical_break_average_multiplier(
    element: &str,
    break_pct: f64,
    elemental_break_pct: f64,
    stats: &StatMap,
    scoped: &StatMap,
) -> (Ranged, Option<calculation::CalculationStep>) {
    if !ELEMENTS.contains(&element) || break_pct <= 0.0 {
        return ((1.0, 1.0), None);
    }
    let chance_key = format!("{element}_break_crit_chance");
    let damage_key = format!("{element}_break_crit_damage");
    let shared_chance = rg(stats, &chance_key);
    let scoped_chance = rg(scoped, &chance_key);
    let shared_damage = rg(stats, &damage_key);
    let scoped_damage = rg(scoped, &damage_key);
    // irandom(99) < chance: an integer roll, including fractional thresholds.
    let chance = (
        (shared_chance.0 + scoped_chance.0).ceil().clamp(0.0, 100.0) / 100.0,
        (shared_chance.1 + scoped_chance.1).ceil().clamp(0.0, 100.0) / 100.0,
    );
    let damage = (
        shared_damage.0 + scoped_damage.0,
        shared_damage.1 + scoped_damage.1,
    );
    let ordinary = 1.0 + (elemental_break_pct + break_pct) / 100.0;
    let expected = (
        ordinary + break_pct / 100.0 * chance.0 * damage.0 / 100.0,
        ordinary + break_pct / 100.0 * chance.1 * damage.1 / 100.0,
    );
    let ratio = (expected.0 / ordinary, expected.1 / ordinary);
    let step = (ratio != (1.0, 1.0)).then(|| calculation::CalculationStep::new(
        format!("Critical {element} Break average adjustment"),
        format!(
            "[1 + {}% Elemental Break / 100 + {}% typed Break / 100 × (1 + {} chance × {}% Critical Break damage / 100)] / {}; independent of ordinary critical hits, average damage only",
            calculation::number(elemental_break_pct), calculation::number(break_pct), calculation::range(chance),
            calculation::range(damage), calculation::number(ordinary),
        ),
        ratio,
    ));
    (ratio, step)
}

#[derive(Debug, Clone)]
pub struct DamageFormula {
    pub base: f64,
    pub per_level: f64,
}

#[derive(Debug, Clone, Copy)]
pub struct DamageRow {
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone)]
pub enum BonusSource {
    AttributePoint {
        source: String,
        stat: String,
        value: f64,
    },
    SkillLevel {
        source: String,
        stat: String,
        value: f64,
    },
}

impl BonusSource {
    pub fn stat(&self) -> &str {
        match self {
            BonusSource::AttributePoint { stat, .. } => stat,
            BonusSource::SkillLevel { stat, .. } => stat,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackKind {
    Attack,
    Spell,
}

#[derive(Debug, Clone, Default)]
pub struct AttackSkillScaling {
    pub weapon_bonus_scaling: bool,
    pub weapon_subtree_scales_full_hit: bool,
    pub bonus_stacks: Option<f64>,
    pub weapon_damage_pct: Option<DamageFormula>,
    pub flat_physical_min: Option<DamageFormula>,
    pub flat_physical_max: Option<DamageFormula>,
    pub attack_rating_pct: Option<DamageFormula>,
    pub critical_chance: Option<DamageFormula>,
    pub critical_damage: Option<DamageFormula>,
}

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub tags: Vec<String>,
    pub damage_type: Option<String>,
    pub damage_formula: Option<DamageFormula>,
    pub damage_scaling: super::types::DamageScaling,
    pub damage_per_rank: Option<Vec<DamageRow>>,
    pub bonus_sources: Vec<BonusSource>,
    pub attack_kind: Option<AttackKind>,
    pub attack_scaling: Option<AttackSkillScaling>,
}

#[derive(Debug, Clone, Default)]
pub struct Weapon {
    pub name: String,
    pub damage_min: f64,
    pub damage_max: f64,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ExtraSource {
    #[serde(skip)]
    pub(crate) stat_key: Option<&'static str>,
    pub label: &'static str,
    pub pct: f64,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillDamageBreakdown {
    #[serde(skip)]
    pub(crate) calculation: Vec<calculation::CalculationStep>,
    pub effective_rank_min: f64,
    pub effective_rank_max: f64,
    pub base_min: f64,
    pub base_max: f64,
    pub flat_min: f64,
    pub flat_max: f64,
    pub synergy_min_pct: f64,
    pub synergy_max_pct: f64,
    pub skill_damage_min_pct: f64,
    pub skill_damage_max_pct: f64,
    pub extra_damage_pct: f64,
    pub extra_damage_sources: Vec<ExtraSource>,
    pub crit_chance: f64,
    pub crit_damage_pct: f64,
    pub crit_multiplier_avg: f64,
    pub multicast_chance_pct: f64,
    pub multicast_multiplier: f64,
    pub projectile_count: u32,
    pub elemental_break_pct: f64,
    /// Standalone universal Break factor, retained for API compatibility.
    /// The hit combines its percentage additively with the matching typed Break.
    pub elemental_break_multiplier: f64,
    pub enemy_resistance_pct: f64,
    pub resistance_ignored_pct: f64,
    pub effective_resistance_pct: f64,
    pub resistance_multiplier: f64,
    pub hit_min: i64,
    pub hit_max: i64,
    pub crit_min: i64,
    pub crit_max: i64,
    pub final_min: i64,
    pub final_max: i64,
    pub avg_min: i64,
    pub avg_max: i64,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConvertedAttackDamage {
    pub element: String,
    pub conversion_pct: Ranged,
    pub hit_min: i64,
    pub hit_max: i64,
    pub avg_min: i64,
    pub avg_max: i64,
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttackSkillDamageBreakdown {
    #[serde(skip)]
    pub(crate) calculation: Vec<calculation::CalculationStep>,
    pub effective_rank_min: f64,
    pub effective_rank_max: f64,
    pub weapon_damage_pct_min: f64,
    pub weapon_damage_pct_max: f64,
    /// The skill's multiplier on the physical swing: the neutral 100 % plus its scaled bonus.
    pub weapon_multiplier_min: f64,
    pub weapon_multiplier_max: f64,
    pub skill_flat_phys_min: f64,
    pub skill_flat_phys_max: f64,
    pub attack_rating_pct_min: f64,
    pub attack_rating_pct_max: f64,
    pub synergy_min_pct: f64,
    pub synergy_max_pct: f64,
    pub projectile_count: u32,
    pub weapon_damage_min: f64,
    pub weapon_damage_max: f64,
    pub enhanced_damage_min_pct: f64,
    pub enhanced_damage_max_pct: f64,
    pub additive_physical_min: f64,
    pub additive_physical_max: f64,
    pub attack_damage_min_pct: f64,
    pub attack_damage_max_pct: f64,
    pub armor_break_pct: f64,
    pub deadly_blow_chance: f64,
    pub crit_chance: f64,
    pub crit_damage_pct: f64,
    pub crit_multiplier_avg: f64,
    pub extra_damage_sources: Vec<ExtraSource>,
    pub physical_hit_min: i64,
    pub physical_hit_max: i64,
    pub physical_avg_min: i64,
    pub physical_avg_max: i64,
    pub poison_hit_min: i64,
    pub poison_hit_max: i64,
    pub poison_avg_min: i64,
    pub poison_avg_max: i64,
    pub converted_elements: Vec<ConvertedAttackDamage>,
    pub combined_hit_min: i64,
    pub combined_hit_max: i64,
    pub combined_avg_min: i64,
    pub combined_avg_max: i64,
    pub attacks_per_second_min: f64,
    pub attacks_per_second_max: f64,
    pub dps_min: f64,
    pub dps_max: f64,
}

#[inline]
/// StatAttackSpeedMainHand: IAS adds to the weapon rate, scaled by at most 0.75 APS.
/// Uses per second allowed by the use animation. CheckTalentUse refuses a new
/// skill while playerEffect[204] is set, and playerSequences clears it only when
/// the 18-frame / 15 fps top sequence ends: ceil(72 / S) + 1 frames at sequence
/// speed S (castRate or weapon rate). Movement/Blink skills recast themselves
/// past the gate, so callers skip the lock for them.
pub fn animation_lock_rate(speed: f64) -> f64 {
    if speed <= 0.0 {
        return 0.0;
    }
    60.0 / ((72.0 / speed - 1e-9).ceil() + 1.0)
}

/// Frames from use to the effect: the top sequence (15 fps) passes headpos 6 at
/// speed S (Player_obj_Step_0 L611; reports/cast_timing.md), floor(24 / S) + 1.
pub fn trigger_frames(speed: f64) -> f64 {
    if speed <= 0.0 {
        return 0.0;
    }
    (24.0 / speed + 1e-9).floor() + 1.0
}

pub fn attack_rate(base_aps: f64, ias_pct: f64) -> f64 {
    base_aps + base_aps.min(0.75) * ias_pct / 100.0
}

/// Global "more" attack speed times the skill's own subtree multiplier; the game's
/// TalentUseSetSpeed multiplies the weapon rate by (1 + Σ subtree bonuses).
pub fn attack_speed_more(stats: &HashMap<String, Ranged>) -> Ranged {
    let global = rg(stats, "increased_attack_speed_more");
    let skill = rg(stats, "skill_attack_speed_more");
    let combine = |g: f64, s: f64| ((1.0 + g / 100.0) * (1.0 + s / 100.0) - 1.0) * 100.0;
    (combine(global.0, skill.0), combine(global.1, skill.1))
}

/// Weapon attacks per second (min, max) with the game's additive IAS.
pub fn attacks_per_second(stats: &HashMap<String, Ranged>) -> Ranged {
    let ias = rg(stats, "increased_attack_speed");
    let more = attack_speed_more(stats);
    let base = r_max(rg(stats, "attacks_per_second"));
    (
        attack_rate(base, r_min(ias)) * (1.0 + r_min(more) / 100.0),
        attack_rate(base, r_max(ias)) * (1.0 + r_max(more) / 100.0),
    )
}

pub fn rg(map: &HashMap<String, Ranged>, k: &str) -> Ranged {
    *map.get(k).unwrap_or(&(0.0, 0.0))
}

#[inline]
pub fn r_min(v: Ranged) -> f64 {
    v.0
}

#[inline]
pub fn r_max(v: Ranged) -> f64 {
    v.1
}

// multiplier = Π(1 + pct_i / 100) over active ailment-gated extra-damage sources;
// stacks multiplicatively to match the HeroSiCalc reference formula.
pub(crate) fn collect_extra_damage(
    stats: &StatMap,
    enemy_conditions: &ConditionMap,
    damage_type: Option<&str>,
) -> (f64, Vec<ExtraSource>) {
    let mut sources: Vec<ExtraSource> = Vec::new();
    let mut sum_pct = 0.0;
    let mut any_ailment = false;

    // Generic damage (e.g. Holy/Unholy Form) is unconditional and applies to
    // both weapon/attack damage and spells through this shared stage.
    push_source(stats, "damage", "Damage", &mut sum_pct, &mut sources);

    for (stat_key, label, is_ailment) in EXTRA_DAMAGE_CONDITIONS {
        if !is_condition_active(stat_key, Some(enemy_conditions)) {
            continue;
        }
        any_ailment |= *is_ailment;
        push_source(stats, stat_key, label, &mut sum_pct, &mut sources);
    }

    for (stat_key, stat_damage_type, label) in ELEMENT_EXTRA_DAMAGE {
        if damage_type != Some(*stat_damage_type)
            || !is_condition_active(stat_key, Some(enemy_conditions))
        {
            continue;
        }
        any_ailment = true;
        push_source(stats, stat_key, label, &mut sum_pct, &mut sources);
    }

    if any_ailment {
        for stat_key in AILMENT_EXTRA_DAMAGE {
            push_source(
                stats,
                stat_key,
                "Afflicted with Ailments",
                &mut sum_pct,
                &mut sources,
            );
        }
    }

    // S8: the extra-damage modifiers are additive with each other, one shared multiplier.
    let mut factor = 1.0 + sum_pct / 100.0;
    // CalculateEndDamage applies low life (HP ≤ 30%) as its own multiplier, physical only.
    if damage_type.is_none_or(|dt| dt == "physical")
        && is_condition_active("extra_damage_low_life", Some(enemy_conditions))
    {
        let mut low = 0.0;
        push_source(
            stats,
            "extra_damage_low_life",
            "Low Life (physical, separate)",
            &mut low,
            &mut sources,
        );
        if low > 0.0 {
            factor *= 1.0 + low / 100.0;
        }
    }
    (factor, sources)
}

pub(crate) fn collect_extra_damage_with_scoped(
    stats: &StatMap,
    scoped: &StatMap,
    enemy_conditions: &ConditionMap,
    damage_type: Option<&str>,
) -> (f64, Vec<ExtraSource>) {
    let (mut factor, mut sources) = collect_extra_damage(stats, enemy_conditions, damage_type);
    for (condition, key, label) in LOCAL_EXTRA_DAMAGE {
        if !is_condition_active(condition, Some(enemy_conditions)) {
            continue;
        }
        let mut local_pct = 0.0;
        push_source(scoped, key, label, &mut local_pct, &mut sources);
        factor += local_pct / 100.0;
    }
    (factor, sources)
}
fn push_source(
    stats: &StatMap,
    stat_key: &'static str,
    label: &'static str,
    sum_pct: &mut f64,
    sources: &mut Vec<ExtraSource>,
) {
    let v = rg(stats, stat_key);
    let avg = (r_min(v) + r_max(v)) * 0.5;
    if avg == 0.0 {
        return;
    }
    sources.push(ExtraSource {
        label,
        pct: avg,
        stat_key: Some(stat_key),
    });
    *sum_pct += avg;
}

/// A binary damage roll changes expected damage, not the number of contacts.
/// At chance p: (1-p)×1 + p×2 = 1+p. Keep it independent of extra damage.
pub(crate) fn double_damage_factor(stats: &StatMap, scoped: &StatMap) -> Ranged {
    let shared = rg(stats, "double_damage_chance");
    let local = rg(scoped, "double_damage_chance");
    (
        1.0 + (shared.0 + local.0).clamp(0.0, 100.0) / 100.0,
        1.0 + (shared.1 + local.1).clamp(0.0, 100.0) / 100.0,
    )
}

#[derive(Clone, Copy)]
pub(crate) struct CritFactors {
    pub chance: f64,
    pub damage_pct: f64,
    pub on_crit_mult: f64,
    pub avg_mult: f64,
    jagged: Option<JaggedGauntlet>,
}

// St. Ahto's Diamond Hands (#217): a non-critical proc worth the critical damage,
// at the cost of a quarter of the crit chance (Season 11; was half) and a
// critical damage cap. ponytail: the
// proc formula follows HS Helper's ability text; no game code was traced.
#[derive(Clone, Copy)]
struct JaggedGauntlet {
    chance: f64,
    damage_pct: f64,
    max_crit_damage: f64,
}

impl JaggedGauntlet {
    fn from_stats(stats: &StatMap) -> Option<Self> {
        let max_crit_damage = r_max(rg(stats, "jagged_gauntlet_max_crit_damage"));
        (max_crit_damage > 0.0).then(|| Self {
            chance: r_max(rg(stats, "jagged_gauntlet_chance")),
            damage_pct: r_max(rg(stats, "jagged_gauntlet_damage")),
            max_crit_damage,
        })
    }
}

impl CritFactors {
    fn capped(&self, damage_pct: f64) -> f64 {
        self.jagged
            .map_or(damage_pct, |j| damage_pct.min(j.max_crit_damage))
    }

    fn average(&self) -> f64 {
        let chance = self.chance.clamp(0.0, 95.0) / 100.0;
        let jagged = self.jagged.map_or(1.0, |j| {
            1.0 + j.chance.clamp(0.0, 100.0) / 100.0 * self.damage_pct.max(0.0) / 100.0
                * (1.0 + j.damage_pct / 100.0)
        });
        (1.0 - chance + chance * self.on_crit_mult) * jagged
    }

    pub(crate) fn with_skill_bonuses(mut self, chance_bonus: f64, damage_bonus: f64) -> Self {
        self.chance += chance_bonus;
        let damage_pct = self.capped(self.damage_pct + damage_bonus);
        self.on_crit_mult += (damage_pct - self.damage_pct) / 100.0;
        self.damage_pct = damage_pct;
        self.avg_mult = self.average();
        self
    }
}

pub(crate) fn crit_factors_with_tags(
    stats: &StatMap,
    is_spell: bool,
    tags: &[String],
) -> CritFactors {
    let jagged = JaggedGauntlet::from_stats(stats);
    let chance = r_max(rg(
        stats,
        if is_spell {
            "spell_crit_chance"
        } else {
            "crit_chance"
        },
    )) * if jagged.is_some() { 0.75 } else { 1.0 };
    let damage_pct = r_max(rg(
        stats,
        if is_spell {
            "spell_crit_damage"
        } else {
            "crit_damage"
        },
    )) + crate::calc::affix_tags::sum_for(
        crate::calc::types::AffixEffect::CriticalDamage,
        tags,
        stats,
    )
    .1;
    let damage_more = if is_spell {
        0.0
    } else {
        r_max(rg(stats, "crit_damage_more"))
    };
    let mut crit = CritFactors {
        chance,
        damage_pct,
        on_crit_mult: 1.0,
        avg_mult: 1.0,
        jagged,
    };
    crit.damage_pct = crit.capped(damage_pct);
    crit.on_crit_mult = (1.0 + crit.damage_pct / 100.0) * (1.0 + damage_more / 100.0);
    crit.avg_mult = crit.average();
    crit
}

impl SkillDamageBreakdown {
    pub fn calculation(&self) -> &[calculation::CalculationStep] {
        &self.calculation
    }
}
impl AttackSkillDamageBreakdown {
    pub fn calculation(&self) -> &[calculation::CalculationStep] {
        &self.calculation
    }
}

/// Mechanical Engineering preserves damage dealt by separate entities.
pub(crate) fn self_damage_disabled(stats: &StatMap, tags: &[String]) -> bool {
    rg(stats, "self_damage_disabled").1 > 0.0 && !crate::calc::affix_tags::is_entity(tags)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cond(active: &[&str]) -> ConditionMap {
        let mut m = ConditionMap::new();
        for c in active {
            m.insert((*c).to_string(), true);
        }
        m
    }

    fn stat(key: &str, pct: f64) -> StatMap {
        let mut m = StatMap::new();
        m.insert(key.to_string(), (pct, pct));
        m
    }

    fn merge(maps: &[StatMap]) -> StatMap {
        let mut out = StatMap::new();
        for m in maps {
            for (k, v) in m {
                out.insert(k.clone(), *v);
            }
        }
        out
    }

    #[test]
    fn jagged_gauntlet_cuts_a_quarter_of_the_crit_chance() {
        let plain = stat("crit_chance", 40.0);
        let jagged = merge(&[
            plain.clone(),
            stat("jagged_gauntlet_max_crit_damage", 100.0),
        ]);
        assert_eq!(crit_factors_with_tags(&plain, false, &[]).chance, 40.0);
        assert_eq!(crit_factors_with_tags(&jagged, false, &[]).chance, 30.0);
    }

    #[test]
    fn double_damage_expectation_preserves_and_clamps_each_endpoint() {
        let shared = StatMap::from([("double_damage_chance".into(), (-50.0, 150.0))]);
        let local = StatMap::from([("double_damage_chance".into(), (25.0, 25.0))]);
        assert_eq!(double_damage_factor(&shared, &local), (1.0, 2.0));
        let shared = StatMap::from([("double_damage_chance".into(), (0.0, 50.0))]);
        assert_eq!(double_damage_factor(&shared, &local), (1.25, 1.75));
        assert_eq!(
            double_damage_factor(&StatMap::new(), &stat("double_damage_chance", 30.0)),
            (1.3, 1.3)
        );
    }

    #[test]
    fn generic_damage_applies_without_target_conditions_to_every_damage_type() {
        for damage_type in [None, Some("physical"), Some("fire")] {
            for (bonus, expected) in [(18.5, 1.185), (-50.0, 0.5)] {
                let (mult, sources) =
                    collect_extra_damage(&stat("damage", bonus), &cond(&[]), damage_type);
                assert!((mult - expected).abs() < 1e-9);
                assert_eq!(sources[0].stat_key, Some("damage"));
            }
        }
    }

    #[test]
    fn scoped_bleeding_damage_adds_to_the_target_pool_without_floor_or_type_gate() {
        let stats = merge(&[stat("damage", 50.), stat("extra_damage_bleeding", 2.)]);
        let scoped = stat("skill_extra_damage_bleeding", 17.5);
        for damage_type in [None, Some("physical"), Some("fire"), Some("poison")] {
            let (off, sources) =
                collect_extra_damage_with_scoped(&stats, &scoped, &cond(&[]), damage_type);
            assert_eq!(off, 1.5);
            assert_eq!(sources.len(), 1);
            let (on, sources) = collect_extra_damage_with_scoped(
                &stats,
                &scoped,
                &cond(&["bleeding"]),
                damage_type,
            );
            assert!((on - 1.695).abs() < 1e-9);
            assert_eq!(sources.last().unwrap().pct, 17.5);
            assert_eq!(
                sources.last().unwrap().stat_key,
                Some("skill_extra_damage_bleeding")
            );
        }
    }
    #[test]
    fn returns_unit_multiplier_when_no_ailment_active() {
        let stats = stat("extra_damage_bleeding", 50.0);
        let conds = cond(&[]);
        let (mult, sources) = collect_extra_damage(&stats, &conds, None);
        assert_eq!(mult, 1.0);
        assert!(sources.is_empty());
    }

    #[test]
    fn stacks_two_ailments_additively() {
        // S8: Bleeding +20% and Burning +20% are additive with each other,
        // 1 + (0.20 + 0.20) = 1.40 — NOT 1.2 * 1.2 = 1.44.
        let stats = merge(&[
            stat("extra_damage_bleeding", 20.0),
            stat("extra_damage_burning", 20.0),
        ]);
        let conds = cond(&["bleeding", "burning"]);
        let (mult, sources) = collect_extra_damage(&stats, &conds, None);
        assert!((mult - 1.40).abs() < 1e-9, "expected 1.40, got {mult}");
        assert_eq!(sources.len(), 2);
    }

    #[test]
    fn afflicted_with_ailments_adds_to_the_shared_sum() {
        // Bleeding +50% and a generic +30% "Afflicted with Ailments" bonus:
        // 1 + 0.5 + 0.3 = 1.8
        let stats = merge(&[
            stat("extra_damage_bleeding", 50.0),
            stat("extra_damage_ailments", 30.0),
        ]);
        let conds = cond(&["bleeding"]);
        let (mult, _) = collect_extra_damage(&stats, &conds, None);
        assert!((mult - 1.8).abs() < 1e-9, "expected 1.8, got {mult}");
    }

    #[test]
    fn ailment_with_zero_bonus_does_not_contribute() {
        let stats = stat("extra_damage_bleeding", 0.0);
        let conds = cond(&["bleeding"]);
        let (mult, sources) = collect_extra_damage(&stats, &conds, None);
        assert_eq!(mult, 1.0);
        assert!(sources.is_empty());
    }

    #[test]
    fn ui_condition_keys_reach_their_stats() {
        // The UI stores `shadow_burn` / `frozenbite` / `shocked` / `deep_frozen`,
        // which used to miss the differently-named stat keys entirely.
        for (ui_key, stat_key) in [
            ("shadow_burn", "extra_damage_shadow_burning"),
            ("frozenbite", "extra_damage_frost_bitten"),
            ("shocked", "extra_damage_stasis"),
            ("deep_frozen", "extra_dmg_to_deep_frozen"),
        ] {
            let (mult, _) = collect_extra_damage(&stat(stat_key, 50.0), &cond(&[ui_key]), None);
            assert!(
                (mult - 1.5).abs() < 1e-9,
                "{ui_key} did not reach {stat_key}"
            );
        }
    }

    #[test]
    fn burning_does_not_trigger_shadow_burning_bonus() {
        let stats = stat("extra_damage_shadow_burning", 50.0);
        let (mult, _) = collect_extra_damage(&stats, &cond(&["burning"]), None);
        assert_eq!(mult, 1.0);
    }

    #[test]
    fn element_gated_bonus_needs_a_matching_damage_type() {
        let stats = stat("extra_fire_dmg_to_burning", 40.0);
        let conds = cond(&["burning"]);
        let (fire, _) = collect_extra_damage(&stats, &conds, Some("fire"));
        assert!((fire - 1.4).abs() < 1e-9, "expected 1.4, got {fire}");
        let (cold, _) = collect_extra_damage(&stats, &conds, Some("cold"));
        assert_eq!(cold, 1.0);
    }

    #[test]
    fn boss_and_serrated_chains_bonuses_reach_their_toggles() {
        for (ui_key, stat_key) in [
            ("is_boss", "extra_damage_bosses"),
            ("serrated_chains", "extra_damage_serrated_chains"),
        ] {
            let (mult, sources) =
                collect_extra_damage(&stat(stat_key, 40.0), &cond(&[ui_key]), None);
            assert!(
                (mult - 1.4).abs() < 1e-9,
                "{ui_key} did not reach {stat_key}"
            );
            assert_eq!(sources.len(), 1);
            let (off, _) = collect_extra_damage(&stat(stat_key, 40.0), &cond(&[]), None);
            assert_eq!(off, 1.0, "{stat_key} must stay gated by {ui_key}");
        }
    }

    #[test]
    fn boss_and_serrated_chains_are_not_ailments() {
        let stats = merge(&[
            stat("extra_damage_bosses", 50.0),
            stat("extra_damage_serrated_chains", 50.0),
            stat("extra_damage_ailments", 30.0),
        ]);
        let (mult, sources) =
            collect_extra_damage(&stats, &cond(&["is_boss", "serrated_chains"]), None);
        assert!(
            (mult - 2.0).abs() < 1e-9,
            "expected additive 1 + 0.5 + 0.5, got {mult}"
        );
        assert_eq!(sources.len(), 2);
    }

    #[test]
    fn deadly_blow_mult_matches_s8_formula() {
        // no chance -> neutral
        assert!((deadly_blow_mult(0.0, 0.0) - 1.0).abs() < 1e-9);
        // 100% chance, no effect -> flat 1.35x
        assert!((deadly_blow_mult(100.0, 0.0) - 1.35).abs() < 1e-9);
        // 35% chance: 1 + 0.35 * 0.35
        assert!((deadly_blow_mult(35.0, 0.0) - 1.1225).abs() < 1e-9);
        // effect scales the on-proc multiplier: 1.35 * 2 = 2.7 on proc
        assert!((deadly_blow_mult(100.0, 100.0) - 2.7).abs() < 1e-9);
        // chance clamps at 100%
        assert!((deadly_blow_mult(160.0, 0.0) - 1.35).abs() < 1e-9);
    }

    #[test]
    fn low_life_bonus_is_physical_only_and_separate() {
        let stats = merge(&[stat("extra_damage_low_life", 50.0), stat("damage", 20.0)]);
        let (fire, _) = collect_extra_damage(&stats, &cond(&["low_life"]), Some("fire"));
        assert!((fire - 1.2).abs() < 1e-9);
        let (phys, _) = collect_extra_damage(&stats, &cond(&["low_life"]), Some("physical"));
        assert!((phys - 1.2 * 1.5).abs() < 1e-9);
    }

    #[test]
    fn low_life_does_not_count_as_an_ailment() {
        let stats = merge(&[
            stat("extra_damage_low_life", 50.0),
            stat("extra_damage_ailments", 30.0),
        ]);
        let (mult, sources) = collect_extra_damage(&stats, &cond(&["low_life"]), None);
        assert!((mult - 1.5).abs() < 1e-9, "expected 1.5, got {mult}");
        assert_eq!(sources.len(), 1);
    }
}
