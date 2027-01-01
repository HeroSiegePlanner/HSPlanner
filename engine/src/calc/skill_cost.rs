//! Per-skill mana / life cost, cast rate, entity swing rate and mana sustain.
//! One source for the Stats cards, the left panel and the web share.
use std::collections::HashMap;

use serde::Serialize;

use super::affix_tags;
use super::build::DEFAULT_ENTITY_RATE;
use super::passive::{self, ManaCostFormula, PassiveSkill, SkillRank};
use super::skills::{r_max, rg, total_stat, Ranged, StatMap};
use super::types::{AffixEffect, AttackKindSpec, SkillSpec, UsePeriodSpec};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityRate {
    pub base: f64,
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillCost {
    /// A selected skill can retain its preview cost while being unusable with
    /// the current equipment. It generates no casts or resource expenditure.
    pub unavailable_reason: Option<String>,
    pub eff_rank_min: f64,
    pub eff_rank_max: f64,
    pub base_mana_min: Option<f64>,
    pub base_mana_max: Option<f64>,
    pub mcr_max: f64,
    pub base_rate: Option<f64>,
    pub speed_max: f64,
    pub mana_min: Option<f64>,
    pub mana_max: Option<f64>,
    pub life_min: Option<f64>,
    pub life_max: Option<f64>,
    pub cast_rate_min: Option<f64>,
    pub cast_rate_max: Option<f64>,
    pub entity_rate: Option<EntityRate>,
    pub mana_per_sec_min: Option<f64>,
    pub mana_per_sec_max: Option<f64>,
    pub mana_regen_min: f64,
    pub mana_regen_max: f64,
    pub sustainable: bool,
    pub unsustainable: bool,
    pub net_min: Option<f64>,
    pub net_max: Option<f64>,
    pub uptime_min: Option<f64>,
    pub uptime_max: Option<f64>,
}

pub struct SkillCostInput<'a> {
    pub skill: &'a SkillSpec,
    pub eff_rank: Ranged,
    /// Shared stats with the skill's own overrides and `_more` totals folded in.
    pub stats: &'a StatMap,
    pub tags: &'a [String],
    pub entity_rates: &'a HashMap<String, f64>,
}

pub fn mana_cost_at_rank(skill: &SkillSpec, rank: u32) -> Option<f64> {
    raw_mana_cost_at_effective_rank(skill, rank as f64).map(f64::round_ties_even)
}

fn raw_mana_cost_at_effective_rank(skill: &SkillSpec, rank: f64) -> Option<f64> {
    let passive = PassiveSkill {
        passive_stats: None,
        mana_cost_formula: skill.mana_cost_formula.as_ref().map(|f| ManaCostFormula {
            base: f.base,
            per_level: f.per_level,
            rank_indexing: f.rank_indexing,
        }),
        ranks: skill
            .ranks
            .iter()
            .map(|r| SkillRank {
                rank: r.rank,
                mana_cost: r.mana_cost,
            })
            .collect(),
    };
    passive::raw_mana_cost_at_effective_rank(&passive, rank)
}

/// Entities swing on their own cadence: the config knob scaled by their own
/// attack-speed stats, unless a subskill pins the rate outright.
pub fn entity_rate(
    kind: &str,
    tags: &[String],
    stats: &StatMap,
    entity_rates: &HashMap<String, f64>,
) -> EntityRate {
    let kind_key = kind.to_lowercase();
    let fixed = r_max(rg(stats, &format!("{kind_key}_attack_rate_fixed")));
    if fixed > 0.0 {
        return EntityRate {
            base: fixed,
            min: fixed,
            max: fixed,
        };
    }
    let bonus = affix_tags::sum_for(AffixEffect::AttackSpeed, tags, stats);
    let base = entity_rates
        .get(&kind_key)
        .copied()
        .unwrap_or(DEFAULT_ENTITY_RATE);
    EntityRate {
        base,
        min: base * (1.0 + bonus.0 / 100.0),
        max: base * (1.0 + bonus.1 / 100.0),
    }
}

/// A skill's declared cooldown plus a cooldown introduced by its own subtree.
/// At <= 0.5s the runtime replaces this with action-speed timing. Keep that
/// base in the sum before checking the threshold (e.g. Circle: 0.25 + 5); a
/// node that takes the cooldown away leaves none for the others to shorten.
pub fn effective_cooldown(skill: &SkillSpec, stats: &StatMap) -> Option<f64> {
    // GetTalentCooldown: cd = base − base·reduction% + added, then a raw result
    // under 0.5s from a base above 0.5s becomes 0.51s.
    let base = skill.base_cooldown.unwrap_or(0.0);
    let added = r_max(rg(stats, "cooldown_added"));
    if base + added <= 0.5 {
        return None;
    }
    let reduction = r_max(rg(stats, "cooldown_reduction_pct"));
    let mut cooldown = base - base * reduction / 100.0 + added;
    if cooldown < 0.5 && base > 0.5 {
        cooldown = 0.51;
    }
    (cooldown > 0.5).then_some(cooldown)
}

/// Maximum uses per second for a positive normal skill cooldown. The game's
/// stat 103 contributes 0.5% faster recovery per point (belt cooldowns differ).
pub fn cooldown_rate(skill: &SkillSpec, cooldown: f64, haste: Ranged) -> Ranged {
    // Controller.Step explicitly disables haste for talent 75, Cloud of Sand.
    let haste = if skill.id == "cloud_of_sand" {
        (0.0, 0.0)
    } else {
        haste
    };
    (
        (1.0 + haste.0 * 0.005).max(0.0) / cooldown,
        (1.0 + haste.1 * 0.005).max(0.0) / cooldown,
    )
}

/// METODA 37: the use animation gates every recast except Movement/Blink skills,
/// which CheckTalentUse lets through while their own sequence still plays.
/// Only skills whose speed path is known from the game data are locked.
pub fn animation_locked(skill: &SkillSpec) -> bool {
    skill.speed_path.is_some()
        && !skill
            .tags
            .as_ref()
            .is_some_and(|tags| tags.iter().any(|t| t == "Movement" || t == "Blink"))
}

/// Sequence speed S of the use animation (TalentUseSetSpeed image_speed): the
/// weapon rate on the attack path, abilityCastSpeed + FCR/100 on the cast path.
pub fn sequence_speed(skill: &SkillSpec, stats: &StatMap, scoped: &StatMap) -> Ranged {
    if skill.speed_path.as_deref() == Some("attack") {
        let mut merged = stats.clone();
        merged.insert(
            "skill_attack_speed_more".into(),
            rg(scoped, "skill_attack_speed_more"),
        );
        let more = crate::calc::skills::attack_speed_more(&merged);
        let base = rg(stats, "attacks_per_second");
        let ias = total_stat(stats, "increased_attack_speed");
        let s = |b: f64, i: f64, m: f64| {
            (crate::calc::skills::attack_rate(b.max(0.0), i) * (1.0 + m / 100.0)).max(0.0)
        };
        (s(base.0, ias.0, more.0), s(base.1, ias.1, more.1))
    } else {
        let base = skill.base_cast_rate.unwrap_or(1.75);
        let fcr = total_stat(stats, "faster_cast_rate");
        (
            (base + fcr.0 / 100.0).max(0.0),
            (base + fcr.1 / 100.0).max(0.0),
        )
    }
}

/// Uses per second allowed by the use animation, or None when the skill is
/// exempt (Movement/Blink).
pub fn animation_lock(skill: &SkillSpec, stats: &StatMap, scoped: &StatMap) -> Option<Ranged> {
    if !animation_locked(skill) {
        return None;
    }
    let speed = sequence_speed(skill, stats, scoped);
    Some((
        crate::calc::skills::animation_lock_rate(speed.0),
        crate::calc::skills::animation_lock_rate(speed.1),
    ))
}

/// Uses per second of a skill with a known speed path, as TalentUseSetSpeed,
/// Controller_obj_Step_0 and CheckTalentUse gate it (METODA 34, 35, 37, 28/30):
/// a cooldown of 0.5 s or less is replaced by the animation period 0.75 / S
/// (attack) or 1 / S (cast); a longer one ticks with skill haste; a non-
/// Movement/Blink skill also waits for its use animation; a leap/charge for its
/// flight. A toggle waits for none of them. None for skills without a speed path (legacy cadence).
pub fn game_use_rate(skill: &SkillSpec, stats: &StatMap, scoped: &StatMap) -> Option<Ranged> {
    let path = skill.speed_path.as_deref()?;
    if (skill.use_period.as_ref()).is_some_and(UsePeriodSpec::is_toggle) {
        return use_period_rate(skill, stats, scoped);
    }
    let speed = sequence_speed(skill, stats, scoped);
    let floor = |s: f64| if path == "attack" { s / 0.75 } else { s };
    let mut rate = (floor(speed.0), floor(speed.1));
    if let Some(cd) = effective_cooldown(skill, scoped).filter(|cd| *cd > 0.5) {
        rate = cooldown_rate(skill, cd, rg(stats, "skill_haste"));
    }
    if let Some(lock) = animation_lock(skill, stats, scoped) {
        rate = (rate.0.min(lock.0), rate.1.min(lock.1));
    }
    if let Some(period) = use_period_rate(skill, stats, scoped) {
        rate = (rate.0.min(period.0), rate.1.min(period.1));
    }
    Some(rate)
}

/// Pulses per second of a damaging aura; its timer ignores cast speed.
pub fn pulse_rate(skill: &SkillSpec, scoped: &StatMap) -> Option<Ranged> {
    let frames = skill.pulse_frames?;
    let speed = rg(scoped, "aura_pulse_speed");
    let rate = |pct: f64| 60.0 / ((frames * (1.0 - pct / 100.0)).ceil().max(0.0) + 1.0);
    Some((rate(speed.0), rate(speed.1)))
}

/// Uses per second of a leap/charge skill: trigger frames + flight frames.
pub fn use_period_rate(skill: &SkillSpec, stats: &StatMap, scoped: &StatMap) -> Option<Ranged> {
    let period = skill.use_period.as_ref()?;
    let speed = sequence_speed(skill, stats, scoped);
    let rate = |s: f64| {
        let trigger = if period.trigger == Some(false) {
            0.0
        } else {
            crate::calc::skills::trigger_frames(s)
        };
        let frames = trigger + period.extra_frames.max(0.0);
        if frames > 0.0 {
            60.0 / frames
        } else {
            0.0
        }
    };
    Some((rate(speed.0), rate(speed.1)))
}

fn uses_weapon_rate(skill: &SkillSpec) -> bool {
    skill.uses_attack_speed || matches!(skill.attack_kind, Some(AttackKindSpec::Attack))
}

/// Base casts per second and the speed stat scaling them. Attack-speed skills
/// swing with the weapon; cooldown-gated ones fire once per cooldown.
pub fn cast_rate(skill: &SkillSpec, stats: &StatMap) -> (Option<f64>, Ranged) {
    if uses_weapon_rate(skill) {
        let aps = r_max(rg(stats, "attacks_per_second"));
        let base = if aps > 0.0 {
            Some(aps)
        } else {
            skill.base_cast_rate
        };
        return (base, total_stat(stats, "increased_attack_speed"));
    }
    if skill.uses_skill_haste {
        let base = effective_cooldown(skill, stats)
            .map(|cd| 1.0 / cd)
            .or(skill.base_cast_rate);
        let haste = if skill.id == "cloud_of_sand" {
            (0.0, 0.0)
        } else {
            rg(stats, "skill_haste")
        };
        return (base, (haste.0 * 0.5, haste.1 * 0.5));
    }
    (skill.base_cast_rate, total_stat(stats, "faster_cast_rate"))
}

/// Applies the speed stat returned by `cast_rate`: weapon attacks add IAS on at most
/// 0.75 APS, casts add FCR/100 to abilityCastSpeed, haste scales the cooldown rate.
pub fn scaled_rate(skill: &SkillSpec, base: f64, speed: f64, more: f64) -> f64 {
    let rate = if uses_weapon_rate(skill) {
        crate::calc::skills::attack_rate(base, speed)
    } else if skill.uses_skill_haste {
        base * (1.0 + speed / 100.0)
    } else {
        base + speed / 100.0
    };
    (rate * (1.0 + more / 100.0)).max(0.0)
}

/// The "more" multiplier that applies on top of `scaled_rate` for this skill.
pub fn rate_more(skill: &SkillSpec, stats: &StatMap) -> Ranged {
    if uses_weapon_rate(skill) {
        crate::calc::skills::attack_speed_more(stats)
    } else {
        (0.0, 0.0)
    }
}

pub fn compute_skill_cost(input: &SkillCostInput<'_>) -> SkillCost {
    let stats = input.stats;
    let (rank_min, rank_max) = input.eff_rank;
    let cost_at = |rank: f64| raw_mana_cost_at_effective_rank(input.skill, rank);
    let (base_mana_min, base_mana_max) = match (cost_at(rank_min), cost_at(rank_max)) {
        (Some(a), Some(b)) => (Some(a.min(b)), Some(a.max(b))),
        (a, b) => (a.or(b), a.or(b)),
    };
    // LoadManaCost scales abilityManaCost and its per-level part before any
    // reduction (Shuriken Throw ×1.5 while Twin Shurikens has a rank).
    let cost_more = rg(stats, "skill_mana_cost_more");
    let base_mana_min = base_mana_min.map(|c| c * (1.0 + cost_more.0 / 100.0));
    let base_mana_max = base_mana_max.map(|c| c * (1.0 + cost_more.1 / 100.0));
    let mcr = rg(stats, "mana_cost_reduction");
    let increased = rg(stats, "increased_manacost");
    let cost_min = base_mana_min.map(|c| modified_mana_cost(c, mcr.1, increased.0));
    let cost_max = base_mana_max.map(|c| modified_mana_cost(c, mcr.0, increased.1));
    // "+X% of Your Mana Costs are taken from life instead" splits every cast.
    let paid = rg(stats, "mana_cost_paid_in_life");
    let pct_min = paid.0.clamp(0.0, 100.0);
    let pct_max = paid.1.clamp(0.0, 100.0);
    let mana_min = cost_min.map(|c| c * (1.0 - pct_max / 100.0));
    let mana_max = cost_max.map(|c| c * (1.0 - pct_min / 100.0));
    let life_min = cost_min.map(|c| c * (pct_min / 100.0));
    let life_max = cost_max.map(|c| c * (pct_max / 100.0));

    let (base_rate, speed) = cast_rate(input.skill, stats);
    let weapon_rate = rg(stats, "attacks_per_second");
    let base_rate_min = if uses_weapon_rate(input.skill) && r_max(weapon_rate) > 0.0 {
        Some(weapon_rate.0)
    } else {
        base_rate
    };
    let more = rate_more(input.skill, stats);
    let mut cast_rate_min = base_rate_min.map(|r| scaled_rate(input.skill, r, speed.0, more.0));
    let mut cast_rate_max = base_rate.map(|r| scaled_rate(input.skill, r, speed.1, more.1));
    if let Some(cooldown) = effective_cooldown(input.skill, stats) {
        let (cap_min, cap_max) = cooldown_rate(input.skill, cooldown, rg(stats, "skill_haste"));
        cast_rate_min = Some(cast_rate_min.map_or(cap_min, |rate| rate.min(cap_min)));
        cast_rate_max = Some(cast_rate_max.map_or(cap_max, |rate| rate.min(cap_max)));
    }
    // Skills with a speed path from the game data use the game's own gating.
    if let Some(rate) = game_use_rate(input.skill, stats, stats) {
        cast_rate_min = Some(rate.0);
        cast_rate_max = Some(rate.1);
    }
    if let Some(rate) = pulse_rate(input.skill, stats) {
        cast_rate_min = Some(rate.0);
        cast_rate_max = Some(rate.1);
    }
    let entity_rate = affix_tags::entity_tag_for(input.tags)
        .map(|kind| entity_rate(kind, input.tags, stats, input.entity_rates));

    let mana_per_sec_min = mana_min.zip(cast_rate_min).map(|(m, r)| m * r);
    let mana_per_sec_max = mana_max.zip(cast_rate_max).map(|(m, r)| m * r);
    let flat_regen = rg(stats, "mana_replenish");
    let mana = rg(stats, "mana");
    let pct_regen = rg(stats, "mana_replenish_pct");
    let regen = (
        flat_regen.0 + mana.0 * pct_regen.0 / 100.0,
        flat_regen.1 + mana.1 * pct_regen.1 / 100.0,
    );
    let uptime = |per_sec: f64, regen: f64| {
        if per_sec <= 0.0 {
            100.0
        } else {
            (regen / per_sec * 100.0).min(100.0)
        }
    };
    SkillCost {
        unavailable_reason: None,
        eff_rank_min: rank_min,
        eff_rank_max: rank_max,
        base_mana_min,
        base_mana_max,
        mcr_max: mcr.1,
        base_rate,
        speed_max: speed.1,
        mana_min,
        mana_max,
        life_min,
        life_max,
        cast_rate_min,
        cast_rate_max,
        entity_rate,
        mana_per_sec_min,
        mana_per_sec_max,
        mana_regen_min: regen.0,
        mana_regen_max: regen.1,
        sustainable: mana_per_sec_max.is_some_and(|m| m <= regen.0),
        unsustainable: mana_per_sec_min.is_some_and(|m| m > regen.1),
        net_min: mana_per_sec_max.map(|m| regen.0 - m),
        net_max: mana_per_sec_min.map(|m| regen.1 - m),
        uptime_min: mana_per_sec_max.map(|m| uptime(m, regen.0)),
        uptime_max: mana_per_sec_min.map(|m| uptime(m, regen.1)),
    }
}

fn modified_mana_cost(base: f64, reduction: f64, increased: f64) -> f64 {
    let reduction = reduction - increased.floor().max(0.0);
    (base - base * (reduction * 0.01))
        .max(0.0)
        .round_ties_even()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::types::{ManaCostFormulaSpec, SkillRankSpec};

    fn stats(pairs: &[(&str, f64)]) -> StatMap {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), (*v, *v)))
            .collect()
    }

    fn formula(base: f64, per_level: f64) -> Option<ManaCostFormulaSpec> {
        Some(ManaCostFormulaSpec {
            base,
            per_level,
            ..Default::default()
        })
    }

    fn rank_row(rank: u32, mana_cost: f64) -> SkillRankSpec {
        SkillRankSpec {
            rank,
            mana_cost: Some(mana_cost),
            ..Default::default()
        }
    }

    fn thunder_fury() -> SkillSpec {
        SkillSpec {
            id: "thunder_fury".into(),
            name: "Thunder Fury".into(),
            base_cast_rate: Some(2.0),
            mana_cost_formula: formula(11.0, 1.0),
            ..Default::default()
        }
    }

    fn cost(skill: &SkillSpec, rank: f64, stats: &StatMap) -> SkillCost {
        let no_rates = HashMap::new();
        compute_skill_cost(&SkillCostInput {
            skill,
            eff_rank: (rank, rank),
            stats,
            tags: &[],
            entity_rates: &no_rates,
        })
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn manahunger_cost_and_percentage_mana_recovery_reach_sustain() {
        let s = thunder_fury();
        let result = cost(
            &s,
            1.0,
            &stats(&[
                ("increased_manacost", 350.0),
                ("mana", 2000.0),
                ("mana_replenish", 3.0),
                ("mana_replenish_pct", 1.0),
            ]),
        );
        assert_eq!(result.mana_max, Some(50.0));
        assert_eq!(result.mana_regen_min, 23.0);
        assert!(result.unsustainable);
    }

    #[test]
    fn increased_cost_and_reduction_share_the_same_signed_pool() {
        let skill = SkillSpec {
            mana_cost_formula: formula(100.0, 0.0),
            ..thunder_fury()
        };
        let result = cost(
            &skill,
            1.0,
            &stats(&[("increased_manacost", 350.0), ("mana_cost_reduction", 40.0)]),
        );
        assert_eq!(result.mana_min, Some(410.0));
        assert_eq!(result.mana_max, Some(410.0));
        assert_eq!(result.mana_per_sec_max, Some(820.0));
        assert_eq!(result.mcr_max, 40.0);

        let uncapped = cost(
            &skill,
            1.0,
            &stats(&[("increased_manacost", 50.0), ("mana_cost_reduction", 120.0)]),
        );
        assert_eq!(uncapped.mana_max, Some(30.0));
        assert_eq!(uncapped.mcr_max, 120.0);
    }

    #[test]
    fn increased_cost_floors_but_reduction_keeps_fractions() {
        let skill = SkillSpec {
            mana_cost_formula: formula(1000.0, 0.0),
            ..thunder_fury()
        };
        let result = cost(
            &skill,
            1.0,
            &stats(&[("increased_manacost", 2.9), ("mana_cost_reduction", 2.5)]),
        );
        assert_eq!(result.mana_max, Some(995.0));
        let negative_increase = cost(
            &skill,
            1.0,
            &stats(&[
                ("increased_manacost", -100.8),
                ("mana_cost_reduction", -0.5),
            ]),
        );
        assert_eq!(negative_increase.mana_max, Some(1005.0));
    }

    #[test]
    fn signed_mana_pool_preserves_rank_and_modifier_ranges() {
        let skill = SkillSpec {
            mana_cost_formula: formula(10.25, 0.5),
            ..thunder_fury()
        };
        let bonuses = StatMap::from([
            ("mana_cost_reduction".into(), (10.0, 40.0)),
            ("increased_manacost".into(), (10.9, 50.9)),
        ]);
        let result = compute_skill_cost(&SkillCostInput {
            skill: &skill,
            eff_rank: (1.5, 3.5),
            stats: &bonuses,
            tags: &[],
            entity_rates: &HashMap::new(),
        });
        assert_eq!(
            (result.base_mana_min, result.base_mana_max),
            (Some(10.5), Some(11.5))
        );
        assert_eq!((result.mana_min, result.mana_max), (Some(7.0), Some(16.0)));
    }

    #[test]
    fn reduction_keeps_runtime_subtraction_order_at_half_ties() {
        let skill = SkillSpec {
            mana_cost_formula: formula(5.0, 0.0),
            ..thunder_fury()
        };
        let result = cost(&skill, 1.0, &stats(&[("mana_cost_reduction", 70.0)]));
        assert_eq!(result.mana_max, Some(1.0));
    }

    #[test]
    fn formula_cost_preserves_precision_and_rank_clamp() {
        let s = SkillSpec {
            mana_cost_formula: formula(12.0, 2.0),
            ranks: vec![rank_row(1, 12.0)],
            ..Default::default()
        };
        assert_eq!(mana_cost_at_rank(&s, 1), Some(12.0));
        assert_eq!(mana_cost_at_rank(&s, 20), Some(50.0));
        assert_eq!(mana_cost_at_rank(&s, 0), Some(12.0));
        let frac = SkillSpec {
            mana_cost_formula: formula(5.0, 0.5),
            ..Default::default()
        };
        assert_eq!(raw_mana_cost_at_effective_rank(&frac, 2.0), Some(5.5));
        assert_eq!(mana_cost_at_rank(&frac, 2), Some(6.0));
        assert_eq!(mana_cost_at_rank(&frac, 3), Some(6.0));
    }

    #[test]
    fn runtime_cost_rounds_only_after_modifiers_with_even_ties() {
        use crate::calc::types::ManaCostRankIndexing;
        let blade = SkillSpec {
            mana_cost_formula: Some(ManaCostFormulaSpec {
                base: 3.5,
                per_level: 0.75,
                rank_indexing: ManaCostRankIndexing::FullRank,
            }),
            ..thunder_fury()
        };
        assert_eq!(raw_mana_cost_at_effective_rank(&blade, 1.0), Some(4.25));
        assert_eq!(mana_cost_at_rank(&blade, 1), Some(4.0));
        assert_eq!(cost(&blade, 1.0, &stats(&[])).mana_max, Some(4.0));
        let reduced = cost(&blade, 1.0, &stats(&[("mana_cost_reduction", 40.0)]));
        assert_eq!(reduced.base_mana_max, Some(4.25));
        assert_eq!(reduced.mana_max, Some(3.0));
        assert_eq!(reduced.mana_per_sec_max, Some(6.0));
        let increased = cost(&blade, 1.0, &stats(&[("increased_manacost", 100.0)]));
        assert_eq!(increased.mana_max, Some(8.0));
        assert_eq!(cost(&blade, 4.0, &stats(&[])).mana_max, Some(6.0));
        assert_eq!(cost(&blade, 8.0, &stats(&[])).mana_max, Some(10.0));
    }

    #[test]
    fn blade_strike_data_preserves_its_raw_constructor_cost() {
        use crate::calc::types::ManaCostRankIndexing;
        let blade = crate::calc::data::get_skills_by_class("nomad")
            .iter()
            .find(|skill| skill.id == "blade_strike")
            .expect("Blade Strike metadata");
        let raw = blade.mana_cost_formula.expect("constructor mana pair");
        assert_eq!((raw.base, raw.per_level), (3.5, 0.75));
        assert_eq!(raw.rank_indexing, ManaCostRankIndexing::FullRank);
        let result = cost(blade, 1.0, &stats(&[("mana_cost_reduction", 40.0)]));
        assert_eq!(result.base_mana_max, Some(4.25));
        assert_eq!(result.mana_max, Some(3.0));
    }

    #[test]
    fn amazon_raw_costs_round_only_after_modifiers() {
        let skills = crate::calc::data::get_skills_by_class("amazon");
        for id in ["caustic_spearhead", "rebound", "thunder_fury"] {
            let skill = skills.iter().find(|skill| skill.id == id).unwrap();
            let neutral = cost(skill, 1.0, &stats(&[]));
            assert_eq!(neutral.base_mana_min, Some(4.25));
            assert_eq!(neutral.base_mana_max, Some(4.25));
            assert_eq!(neutral.mana_max, Some(4.0));
            assert_eq!(cost(skill, 2.0, &stats(&[])).base_mana_max, Some(5.0));
            let reduced = cost(skill, 1.0, &stats(&[("mana_cost_reduction", 40.0)]));
            assert_eq!(reduced.mana_max, Some(3.0));
        }
    }

    #[test]
    fn cost_preserves_rank_and_modifier_ranges_until_final_round() {
        let skill = SkillSpec {
            mana_cost_formula: formula(10.25, 0.5),
            ..thunder_fury()
        };
        let bonuses = StatMap::from([("mana_cost_reduction".into(), (10.0, 40.0))]);
        let result = compute_skill_cost(&SkillCostInput {
            skill: &skill,
            eff_rank: (1.5, 3.5),
            stats: &bonuses,
            tags: &[],
            entity_rates: &HashMap::new(),
        });
        assert_eq!(
            (result.base_mana_min, result.base_mana_max),
            (Some(10.5), Some(11.5))
        );
        assert_eq!((result.mana_min, result.mana_max), (Some(6.0), Some(10.0)));
    }

    #[test]
    fn raw_rank_indexing_keeps_constructor_arithmetic_order() {
        use crate::calc::types::ManaCostRankIndexing;
        let raw = SkillSpec {
            mana_cost_formula: Some(ManaCostFormulaSpec {
                base: 3.95,
                per_level: 1.05,
                rank_indexing: ManaCostRankIndexing::FullRank,
            }),
            ..thunder_fury()
        };
        let normalized = SkillSpec {
            mana_cost_formula: formula(5.0, 1.05),
            ..thunder_fury()
        };
        assert_eq!(cost(&raw, 31.0, &stats(&[])).mana_max, Some(37.0));
        assert_eq!(cost(&normalized, 31.0, &stats(&[])).mana_max, Some(36.0));
        let legacy: ManaCostFormulaSpec =
            serde_json::from_str(r#"{"base":5,"perLevel":1.05}"#).unwrap();
        assert_eq!(legacy.rank_indexing, ManaCostRankIndexing::FirstRankBase);
    }

    #[test]
    fn rank_rows_then_first_row_then_nothing() {
        let s = SkillSpec {
            ranks: vec![rank_row(1, 10.0), rank_row(2, 14.0)],
            ..Default::default()
        };
        assert_eq!(mana_cost_at_rank(&s, 2), Some(14.0));
        assert_eq!(mana_cost_at_rank(&s, 7), Some(10.0));
        assert_eq!(mana_cost_at_rank(&SkillSpec::default(), 5), None);
    }

    #[test]
    fn plain_cast_skill_without_bonuses() {
        let c = cost(&thunder_fury(), 5.0, &stats(&[]));
        assert_eq!(c.eff_rank_min, 5.0);
        assert_eq!(c.mana_min, Some(15.0));
        assert_eq!(c.cast_rate_min, Some(2.0));
        assert_eq!(c.mana_per_sec_min, Some(30.0));
        assert_eq!(c.mana_regen_min, 0.0);
        assert!(!c.sustainable);
        assert!(c.unsustainable);
        assert_eq!(c.uptime_min, Some(0.0));
    }

    #[test]
    fn cooldown_reduction_and_point_five_one_floor_follow_get_talent_cooldown() {
        let skill = SkillSpec {
            base_cooldown: Some(4.0),
            ..Default::default()
        };
        let cd = |pairs: &[(&str, f64)]| effective_cooldown(&skill, &stats(pairs));
        assert_eq!(cd(&[("cooldown_reduction_pct", 25.0)]), Some(3.0));
        // Reductions stop at 0.51; seconds that take the cooldown away leave none.
        assert_eq!(cd(&[("cooldown_reduction_pct", 95.0)]), Some(0.51));
        assert_eq!(cd(&[("cooldown_added", -3.8)]), None);
        let short = SkillSpec {
            base_cooldown: Some(0.5),
            ..Default::default()
        };
        assert_eq!(effective_cooldown(&short, &stats(&[])), None);
    }

    #[test]
    fn skill_mana_cost_more_scales_raw_cost_before_reductions() {
        let skill = thunder_fury();
        let plain = cost(&skill, 5.0, &stats(&[]));
        let twin = cost(&skill, 5.0, &stats(&[("skill_mana_cost_more", 50.0)]));
        assert!(close(
            twin.base_mana_max.unwrap(),
            plain.base_mana_max.unwrap() * 1.5
        ));
    }

    #[test]
    fn attack_speed_skill_rates_off_weapon_swings() {
        let kunai = SkillSpec {
            uses_attack_speed: true,
            base_cast_rate: None,
            ..thunder_fury()
        };
        let c = cost(
            &kunai,
            5.0,
            &stats(&[
                ("attacks_per_second", 1.25),
                ("increased_attack_speed", 60.0),
                ("faster_cast_rate", 999.0),
            ]),
        );
        // 1.25 APS + min(1.25, 0.75) × 60% IAS; FCR is ignored.
        assert!(close(c.cast_rate_min.unwrap(), 1.7));
        assert!(close(c.cast_rate_max.unwrap(), 1.7));
        assert!(cost(&kunai, 5.0, &stats(&[])).cast_rate_min.is_none());
    }

    #[test]
    fn cooldown_skill_rates_off_skill_haste_only() {
        let orb = SkillSpec {
            uses_skill_haste: true,
            base_cooldown: Some(1.75),
            ..Default::default()
        };
        let (base, speed) = cast_rate(
            &orb,
            &stats(&[("skill_haste", 75.0), ("faster_cast_rate", 500.0)]),
        );
        assert!(close(base.unwrap(), 1.0 / 1.75));
        assert!(close(base.unwrap() * (1.0 + speed.1 / 100.0), 1.375 / 1.75));
        let bolt = SkillSpec {
            base_cast_rate: Some(2.0),
            ..Default::default()
        };
        let (base, speed) = cast_rate(
            &bolt,
            &stats(&[("faster_cast_rate", 50.0), ("skill_haste", 999.0)]),
        );
        assert_eq!(base, Some(2.0));
        assert!(close(base.unwrap() * (1.0 + speed.1 / 100.0), 3.0));
    }

    #[test]
    fn circle_of_slugs_cost_rate_respects_added_cooldown_and_weapon_range() {
        let buckshot = crate::calc::data::get_skills_by_class("pirate")
            .iter()
            .find(|skill| skill.id == "buckshot")
            .unwrap();
        let mut bonuses = stats(&[("cooldown_added", 5.0)]);
        bonuses.insert("attacks_per_second".into(), (1.0, 2.0));
        let capped = cost(buckshot, 1.0, &bonuses);
        assert_eq!(
            (capped.cast_rate_min, capped.cast_rate_max),
            (Some(1.0 / 5.25), Some(1.0 / 5.25))
        );
        assert_eq!(capped.mana_per_sec_max, Some(4.0 / 5.25));

        bonuses.insert("skill_haste".into(), (0.0, 100.0));
        let haste = cost(buckshot, 1.0, &bonuses);
        assert_eq!(
            (haste.cast_rate_min, haste.cast_rate_max),
            (Some(1.0 / 5.25), Some(1.5 / 5.25))
        );

        bonuses.insert("attacks_per_second".into(), (0.05, 0.08));
        // Global speed-more is folded into the base stat before this point;
        // the weapon's two endpoints are preserved. IAS adds on min(APS, 0.75).
        bonuses.insert("increased_attack_speed".into(), (100.0, 200.0));
        let slow_weapon = cost(buckshot, 1.0, &bonuses);
        // Swing speeds 0.1 / 0.24; the use animation (METODA 37) then allows
        // 60 / (ceil(72 / S) + 1) uses per second.
        assert!(close(
            slow_weapon.cast_rate_min.unwrap(),
            crate::calc::skills::animation_lock_rate(0.1)
        ));
        assert!(close(
            slow_weapon.cast_rate_max.unwrap(),
            crate::calc::skills::animation_lock_rate(0.24)
        ));
    }

    #[test]
    fn declared_cooldown_caps_cast_cost_even_without_haste_flag() {
        let skill = SkillSpec {
            base_cooldown: Some(5.0),
            ..thunder_fury()
        };
        let capped = cost(&skill, 1.0, &stats(&[("faster_cast_rate", 100.0)]));
        assert_eq!(capped.cast_rate_max, Some(0.2));
        let slower_cast = SkillSpec {
            base_cast_rate: Some(0.1),
            ..skill
        };
        let capped = cost(&slower_cast, 1.0, &stats(&[("skill_haste", 100.0)]));
        assert_eq!(capped.cast_rate_max, Some(0.1));
    }

    #[test]
    fn added_cooldown_supplies_haste_base_without_inventing_negative_cooldown() {
        let skill = SkillSpec {
            uses_skill_haste: true,
            ..Default::default()
        };
        let bonuses = stats(&[("cooldown_added", 5.0), ("skill_haste", 100.0)]);
        let (base, speed) = cast_rate(&skill, &bonuses);
        assert_eq!(base, Some(0.2));
        assert_eq!(speed, (50.0, 50.0));
        assert!(close(
            cost(&skill, 1.0, &bonuses).cast_rate_max.unwrap(),
            0.3
        ));
        assert_eq!(
            effective_cooldown(&skill, &stats(&[("cooldown_added", -5.0)])),
            None
        );
        let skill = SkillSpec {
            base_cooldown: Some(2.0),
            ..skill
        };
        assert_eq!(effective_cooldown(&skill, &bonuses), Some(7.0));
    }

    #[test]
    fn cooldown_cost_uses_half_percent_per_haste_point_and_never_negative_rate() {
        let skill = SkillSpec {
            uses_skill_haste: true,
            base_cooldown: Some(8.0),
            ..thunder_fury()
        };
        for (haste, expected) in [(0.0, 0.125), (100.0, 0.1875), (200.0, 0.25), (-300.0, 0.0)] {
            let result = cost(&skill, 1.0, &stats(&[("skill_haste", haste)]));
            assert!(
                close(result.cast_rate_min.unwrap(), expected),
                "haste {haste}"
            );
            assert!(
                close(result.cast_rate_max.unwrap(), expected),
                "haste {haste}"
            );
        }
        assert_eq!(
            cooldown_rate(&SkillSpec::default(), 8.0, (-300.0, 100.0)),
            (0.0, 0.1875)
        );
    }

    #[test]
    fn cloud_of_sand_retains_the_runtime_no_haste_exception() {
        let skill = SkillSpec {
            id: "cloud_of_sand".into(),
            ..Default::default()
        };
        assert_eq!(cooldown_rate(&skill, 8.0, (100.0, 200.0)), (0.125, 0.125));
    }

    #[test]
    fn mana_paid_in_life_splits_the_cast() {
        let c = cost(
            &thunder_fury(),
            5.0,
            &stats(&[("mana_cost_paid_in_life", 25.0)]),
        );
        assert_eq!(c.mana_min, Some(11.25));
        assert_eq!(c.life_min, Some(3.75));
        assert_eq!(c.mana_per_sec_min, Some(22.5));
        let clamped = cost(
            &thunder_fury(),
            5.0,
            &stats(&[("mana_cost_paid_in_life", 150.0)]),
        );
        assert_eq!(clamped.mana_min, Some(0.0));
    }

    #[test]
    fn mana_cost_reduction_never_goes_negative() {
        let c = cost(
            &thunder_fury(),
            5.0,
            &stats(&[("mana_cost_reduction", 120.0)]),
        );
        assert_eq!(c.mana_min, Some(0.0));
        assert_eq!(c.base_mana_min, Some(15.0));
        assert_eq!(c.mcr_max, 120.0);
    }

    #[test]
    fn regen_covering_the_worst_case_is_sustainable() {
        let c = cost(&thunder_fury(), 5.0, &stats(&[("mana_replenish", 999.0)]));
        assert!(c.sustainable);
        assert!(!c.unsustainable);
        assert_eq!(c.uptime_min, Some(100.0));
        assert_eq!(c.net_min, Some(969.0));
    }

    #[test]
    fn entity_rate_knob_and_pin() {
        let tags = vec!["Sentry".to_string()];
        let rates: HashMap<String, f64> = [("sentry".to_string(), 2.5)].into_iter().collect();
        let knob = entity_rate("Sentry", &tags, &stats(&[]), &rates);
        assert_eq!(knob.base, 2.5);
        assert_eq!(knob.min, 2.5);
        let pinned = entity_rate(
            "Sentry",
            &tags,
            &stats(&[("sentry_attack_rate_fixed", 4.0)]),
            &rates,
        );
        assert_eq!((pinned.base, pinned.min, pinned.max), (4.0, 4.0, 4.0));
        assert_eq!(
            entity_rate("Sentry", &tags, &stats(&[]), &HashMap::new()).base,
            DEFAULT_ENTITY_RATE
        );
    }

    #[test]
    fn charge_without_trigger_frames_waits_only_for_the_charge() {
        let skill = |trigger| SkillSpec {
            base_cast_rate: Some(2.0),
            use_period: Some(crate::calc::types::UsePeriodSpec {
                kind: "charge".into(),
                extra_frames: 9.0,
                trigger,
                note: None,
            }),
            ..Default::default()
        };
        let none = stats(&[]);
        let leap = use_period_rate(&skill(None), &none, &none).unwrap();
        let charge = use_period_rate(&skill(Some(false)), &none, &none).unwrap();
        assert!(close(leap.0, 60.0 / 22.0));
        assert!(close(charge.0, 60.0 / 9.0));
    }
}
