use std::collections::HashMap;

use super::affix_tags;
use super::conditions::is_condition_active;
use super::stats::combine_additive_and_more;
use super::types::{AffixEffect, SummonHit};

pub mod ailment;
pub mod attack;
pub mod calculation;
pub mod conversion;
pub mod damage;
pub(crate) mod gear_flat;
pub mod requirements;

pub use attack::{compute_attack_skill_damage, AttackSkillInput};
pub use damage::{compute_skill_damage, SkillInput};

pub const ELEMENTS: [&str; 5] = ["fire", "cold", "lightning", "poison", "arcane"];

// S8: a deadly blow adds 35% (was 50%), scaled by deadly blow effectiveness.
const DEADLY_BLOW_BONUS: f64 = 0.35;
/// LoadCritEffects limits an attack's roll; a spell's has no limit.
const MAX_ATTACK_CRIT_CHANCE: f64 = 95.0;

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
        "extra_arcane_dmg_to_shadowburn",
        "arcane",
        "Arcane vs Shadow Burning",
    ),
    (
        "extra_cold_dmg_to_frostbitten",
        "cold",
        "Cold vs Frost Bitten",
    ),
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

/// Summon Damage with its melee or projectile bonus, which a summon's attack adds to its subtree
/// percents after the skill's own pool already took Summon Damage once.
pub(crate) fn summon_bonus(skill: &Skill, stats: &StatMap) -> Ranged {
    let Some(hit) = &skill.summon_hit else {
        return (0.0, 0.0);
    };
    let all = total_stat(stats, "summon_damage");
    let melee = total_stat(stats, "summon_melee_damage");
    let projectile = total_stat(stats, "summon_projectile_damage");
    let sum = |all: f64, melee: f64, projectile: f64| {
        all + melee * (1.0 - hit.ranged) + projectile * hit.ranged
    };
    (
        sum(all.0, melee.0, projectile.0),
        sum(all.1, melee.1, projectile.1),
    )
}

/// Deadly Blow and low life close a physical hit in one sum, after conversion took its share.
pub(crate) fn finishing_mult(
    stats: &StatMap,
    scoped: &StatMap,
    enemy_conditions: &ConditionMap,
    damage_type: Option<&str>,
) -> (f64, calculation::CalculationStep) {
    let physical = damage_type.is_none_or(|dt| dt == "physical");
    let total = |key: &str| r_max(rg(stats, key)) + r_max(rg(scoped, key));
    let chance = (total("deadly_blow_chance") + total("deadly_blow")).clamp(0.0, 100.0);
    let effectiveness = total("deadly_blow_effectiveness");
    let low_life = if is_condition_active("extra_damage_low_life", Some(enemy_conditions)) {
        let low = rg(stats, "extra_damage_low_life");
        (r_min(low) + r_max(low)) / 2.0
    } else {
        0.0
    };
    let deadly = chance / 100.0 * DEADLY_BLOW_BONUS * (1.0 + effectiveness / 100.0);
    let mult = if physical {
        (1.0 + deadly + low_life / 100.0).max(0.0)
    } else {
        1.0
    };
    let step = calculation::CalculationStep::new(
        "Deadly blow multiplier",
        format!(
            "1 + {}% chance × {DEADLY_BLOW_BONUS} × (1 + {}% effectiveness / 100) + {}% against low life; physical damage only, conversions copy the hit before it",
            calculation::number(chance),
            calculation::number(effectiveness),
            calculation::number(low_life)
        ),
        calculation::scalar(mult),
    );
    (mult, step)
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
    pub weapon_percent: super::types::WeaponPercent,
    pub crit_pool: super::types::CritPool,
    pub weapon_elements: bool,
    /// Normalized name of the skill whose percents this one reads.
    pub percents_of: Option<String>,
    pub bonus_stacks: Option<f64>,
    pub weapon_damage_pct: Option<DamageFormula>,
    pub attack_rating_pct: Option<DamageFormula>,
    pub critical_chance: Option<DamageFormula>,
    pub critical_damage: Option<DamageFormula>,
}

#[derive(Debug, Clone, Default)]
pub struct Skill {
    pub name: String,
    pub tags: Vec<String>,
    pub damage_type: Option<String>,
    pub other_damage_types: Vec<String>,
    pub summon_hit: Option<SummonHit>,
    pub damage_formula: Option<DamageFormula>,
    pub damage_per_rank: Option<Vec<DamageRow>>,
    pub bonus_sources: Vec<BonusSource>,
    pub attack_kind: Option<AttackKind>,
    pub attack_scaling: Option<AttackSkillScaling>,
    pub base_cooldown: f64,
}

impl Skill {
    /// Elements of the gear's flat damage a summon's attack adds to its own.
    pub(crate) fn summon_flat(&self) -> Vec<&str> {
        let hit = self.summon_hit.as_ref();
        hit.map_or_else(Vec::new, |hit| match &hit.flat {
            Some(elements) => elements.iter().map(String::as_str).collect(),
            None => ELEMENTS.to_vec(),
        })
    }

    pub(crate) fn damage_types(&self) -> impl Iterator<Item = &str> {
        let others = self.other_damage_types.iter().map(String::as_str);
        self.damage_type.as_deref().into_iter().chain(others)
    }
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
    /// One contact before crit, target conditions and resistance: what ailments tick for.
    #[serde(skip)]
    pub(crate) raw_hit: Ranged,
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
    #[serde(skip)]
    pub(crate) raw_hit: Ranged,
    pub effective_rank_min: f64,
    pub effective_rank_max: f64,
    pub weapon_damage_pct_min: f64,
    pub weapon_damage_pct_max: f64,
    /// The skill's multiplier on the physical swing: the neutral 100 % plus its scaled bonus.
    pub weapon_multiplier_min: f64,
    pub weapon_multiplier_max: f64,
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

/// The skill's own subtree multiplier: TalentUseSetSpeed multiplies the weapon rate by
/// (1 + Σ subtree bonuses).
pub fn attack_speed_more(stats: &HashMap<String, Ranged>) -> Ranged {
    rg(stats, "skill_attack_speed_more")
}

/// Weapon attacks per second (min, max) with the game's additive IAS.
pub fn attacks_per_second(stats: &HashMap<String, Ranged>) -> Ranged {
    let ias = total_stat(stats, "increased_attack_speed");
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

/// A stat after its "Total" bonus, which multiplies that stat alone and never its pool.
pub(crate) fn total_stat(stats: &StatMap, key: &str) -> Ranged {
    combine_additive_and_more(rg(stats, key), rg(stats, &format!("{key}_more")))
}

/// Total Damage: one factor of a whole spell or weapon hit, floored at zero.
pub(crate) fn total_damage_factor(pct: Ranged) -> Ranged {
    (
        (1.0 + pct.0 / 100.0).max(0.0),
        (1.0 + pct.1 / 100.0).max(0.0),
    )
}

// Every bonus against the target's state adds up into one factor.
pub(crate) fn collect_extra_damage(
    stats: &StatMap,
    enemy_conditions: &ConditionMap,
    damage_type: Option<&str>,
) -> (f64, Vec<ExtraSource>) {
    let mut sources: Vec<ExtraSource> = Vec::new();
    let mut sum_pct = 0.0;
    let mut any_ailment = false;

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
    (1.0 + sum_pct / 100.0, sources)
}

pub(crate) fn collect_extra_damage_with_scoped(
    stats: &StatMap,
    scoped: &StatMap,
    skill: &Skill,
    enemy_conditions: &ConditionMap,
    damage_type: Option<&str>,
) -> (f64, Vec<ExtraSource>) {
    let (mut factor, mut sources) = collect_extra_damage(stats, enemy_conditions, damage_type);
    for key in affix_tags::keys_for(AffixEffect::ExtraDamage, &skill.tags) {
        let mut tagged_pct = 0.0;
        push_source(stats, key, "Skill tag", &mut tagged_pct, &mut sources);
        factor += tagged_pct / 100.0;
    }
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
    max_chance: f64,
    magnum_opus: f64,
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
    /// A hit that never crits.
    pub(crate) const NONE: Self = Self {
        chance: 0.0,
        damage_pct: 0.0,
        on_crit_mult: 1.0,
        avg_mult: 1.0,
        max_chance: 100.0,
        magnum_opus: 0.0,
        jagged: None,
    };

    fn capped(&self, damage_pct: f64) -> f64 {
        self.jagged
            .map_or(damage_pct, |j| damage_pct.min(j.max_crit_damage))
    }

    /// The chance a hit rolls against, as a fraction.
    pub(crate) fn rolled(&self) -> f64 {
        self.chance.clamp(0.0, self.max_chance) / 100.0
    }

    // LoadMagnumOpus: up to five more rolls until one fails, each on half the last share.
    fn extra_rolls(&self) -> f64 {
        let shares = std::iter::successors(Some(self.magnum_opus), |share| Some(share * 0.5));
        let hits = shares
            .take(5)
            .take_while(|&share| share > 1.0)
            .map(|share| (self.chance * (share * 0.01)).floor().clamp(0.0, 100.0) / 100.0);
        let reached = hits.scan(1.0, |reached, hit| {
            *reached *= hit;
            Some(*reached)
        });
        reached.sum()
    }

    fn average(&self) -> f64 {
        let chance = self.rolled() * (1.0 + self.extra_rolls());
        let jagged = self.jagged.map_or(1.0, |j| {
            1.0 + j.chance.clamp(0.0, 100.0) / 100.0 * self.damage_pct.max(0.0) / 100.0
                * (1.0 + j.damage_pct / 100.0)
        });
        (1.0 - chance + chance * self.on_crit_mult) * jagged
    }

    pub(crate) fn with_skill_bonuses(mut self, chance_bonus: f64, damage_bonus: f64) -> Self {
        // Reaper's Culling leaves an attack no critical hit for a bonus to raise.
        if self.max_chance > 0.0 {
            self.chance += chance_bonus;
        }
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
    let damage_pct = r_max(total_stat(
        stats,
        if is_spell {
            "spell_crit_damage"
        } else {
            "crit_damage"
        },
    )) + affix_tags::sum_for(AffixEffect::CriticalDamage, tags, stats).1;
    let max_chance = match is_spell {
        true => 100.0,
        false if r_max(rg(stats, "reapers_culling")) > 0.0 => 0.0,
        false => MAX_ATTACK_CRIT_CHANCE,
    };
    let mut crit = CritFactors {
        chance: if max_chance > 0.0 { chance } else { 0.0 },
        damage_pct,
        on_crit_mult: 1.0,
        avg_mult: 1.0,
        max_chance,
        magnum_opus: r_max(rg(stats, "magnum_opus_chance")),
        jagged,
    };
    crit.damage_pct = crit.capped(damage_pct);
    crit.on_crit_mult = 1.0 + crit.damage_pct / 100.0;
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
    rg(stats, "self_damage_disabled").1 > 0.0 && !affix_tags::is_entity(tags)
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
    fn only_an_attacks_critical_chance_stops_at_95() {
        let sure = merge(&[
            stat("crit_chance", 100.0),
            stat("crit_damage", 150.0),
            stat("spell_crit_chance", 100.0),
            stat("spell_crit_damage", 150.0),
        ]);
        assert_eq!(crit_factors_with_tags(&sure, false, &[]).avg_mult, 2.425);
        assert_eq!(crit_factors_with_tags(&sure, true, &[]).avg_mult, 2.5);
    }

    // Each extra roll keeps a share of the chance, rounded down, and halves the share.
    #[test]
    fn magnum_opus_rolls_the_critical_hit_again() {
        let stats = merge(&[
            stat("spell_crit_chance", 100.0),
            stat("spell_crit_damage", 100.0),
            stat("magnum_opus_chance", 20.0),
        ]);
        let extra = 0.2 * (1.0 + 0.1 * (1.0 + 0.05 * (1.0 + 0.02 * (1.0 + 0.01))));
        let average = crit_factors_with_tags(&stats, true, &[]).avg_mult;
        assert!((average - (2.0 + extra)).abs() < 1e-9, "{average}");
    }

    #[test]
    fn reapers_culling_takes_the_critical_hit_from_attacks_only() {
        let stats = merge(&[
            stat("crit_chance", 40.0),
            stat("crit_damage", 100.0),
            stat("spell_crit_chance", 40.0),
            stat("spell_crit_damage", 100.0),
            stat("reapers_culling", 100.0),
        ]);
        let attack = crit_factors_with_tags(&stats, false, &[]).with_skill_bonuses(20.0, 50.0);
        assert_eq!(attack.avg_mult, 1.0);
        assert_eq!(crit_factors_with_tags(&stats, true, &[]).avg_mult, 1.4);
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
    fn total_damage_never_turns_a_hit_negative() {
        assert_eq!(total_damage_factor((-150.0, 25.0)), (0.0, 1.25));
    }

    #[test]
    fn scoped_bleeding_damage_adds_to_the_target_pool_without_floor_or_type_gate() {
        let stats = stat("extra_damage_bleeding", 2.);
        let scoped = stat("skill_extra_damage_bleeding", 17.5);
        let skill = Skill::default();
        for damage_type in [None, Some("physical"), Some("fire"), Some("poison")] {
            let (off, sources) =
                collect_extra_damage_with_scoped(&stats, &scoped, &skill, &cond(&[]), damage_type);
            assert_eq!(off, 1.0);
            assert!(sources.is_empty());
            let (on, sources) = collect_extra_damage_with_scoped(
                &stats,
                &scoped,
                &skill,
                &cond(&["bleeding"]),
                damage_type,
            );
            assert!((on - 1.195).abs() < 1e-9);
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
    fn deadly_blow_adds_its_scaled_bonus_up_to_a_certain_blow() {
        for (chance, effectiveness, expected) in [
            (0.0, 0.0, 1.0),
            (35.0, 0.0, 1.1225),
            (100.0, 0.0, 1.35),
            (100.0, 100.0, 1.7),
            (160.0, 0.0, 1.35),
        ] {
            let stats = merge(&[
                stat("deadly_blow_chance", chance),
                stat("deadly_blow_effectiveness", effectiveness),
            ]);
            let (mult, _) = finishing_mult(&stats, &StatMap::new(), &cond(&[]), Some("physical"));
            assert!((mult - expected).abs() < 1e-9, "{chance}%: {mult}");
        }
    }

    #[test]
    fn low_life_adds_to_deadly_blow_on_physical_hits_only() {
        let stats = merge(&[
            stat("extra_damage_low_life", 50.0),
            stat("deadly_blow_chance", 100.0),
        ]);
        let mult = |state: &[&str], damage_type| {
            finishing_mult(&stats, &StatMap::new(), &cond(state), Some(damage_type)).0
        };
        assert_eq!(mult(&["low_life"], "fire"), 1.0);
        assert_eq!(mult(&["low_life"], "physical"), 1.85);
        assert_eq!(mult(&[], "physical"), 1.35);
    }

    #[test]
    fn low_life_does_not_count_as_an_ailment() {
        let stats = merge(&[
            stat("extra_damage_low_life", 50.0),
            stat("extra_damage_ailments", 30.0),
        ]);
        let (mult, sources) = collect_extra_damage(&stats, &cond(&["low_life"]), None);
        assert_eq!((mult, sources.len()), (1.0, 0));
    }
}
