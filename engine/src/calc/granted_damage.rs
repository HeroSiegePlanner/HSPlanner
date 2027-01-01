//! Hits of relics and augments. A relic or an elemental augment runs through the damage formula of
//! class skills with every element and its own level as a synergy; a weapon augment is a hit of
//! the bare weapon.
use std::collections::HashMap;

use super::build::BuildPerformanceDeps;
use super::skills::attack::{compute_attack_skill_damage, AttackSkillInput};
use super::skills::calculation::{number, range, CalculationStep};
use super::skills::damage::{compute_repeated_skill_damage_at_rank, SkillInput};
use super::skills::gear_flat::Target;
use super::skills::{
    collect_extra_damage, crit_factors_with_tags, double_damage_factor, finishing_mult, AttackKind,
    AttackSkillScaling, BonusSource, DamageFormula, Ranged, Skill, Weapon, ELEMENTS,
};
use super::stats::ComputedStats;
use super::types::AngelicAugment;

/// Percent a relic or an elemental augment gains per point of Intelligence.
const DAMAGE_PER_INTELLIGENCE: f64 = 8.75;

#[derive(Default)]
pub(super) struct GrantedHit {
    pub average: Ranged,
    pub steps: Vec<CalculationStep>,
}

/// A relic or an elemental augment that hits as `damage_type` and gains `synergy` % per level.
pub(super) fn elemental_skill(
    damage_type: &str,
    tags: &[String],
    damage_formula: DamageFormula,
    synergy: f64,
) -> Skill {
    let stat = format!("{damage_type}_skill_damage");
    let others = ELEMENTS.iter().filter(|element| **element != damage_type);
    Skill {
        tags: tags.to_vec(),
        damage_type: Some(damage_type.into()),
        other_damage_types: others.map(|element| element.to_string()).collect(),
        damage_formula: Some(damage_formula),
        bonus_sources: vec![
            BonusSource::SkillLevel {
                source: "own level".into(),
                stat: stat.clone(),
                value: synergy,
            },
            BonusSource::AttributePoint {
                source: "intelligence".into(),
                stat,
                value: DAMAGE_PER_INTELLIGENCE,
            },
        ],
        ..Default::default()
    }
}

/// The average hit of `skill`, from its lowest to its highest rank in `ranks`.
pub(super) fn cast(
    skill: &Skill,
    ranks: Ranged,
    computed: &ComputedStats,
    deps: &BuildPerformanceDeps<'_>,
) -> GrantedHit {
    let at = |rank| {
        let input = SkillInput {
            skill,
            allocated_rank: rank,
            attributes: &computed.attributes,
            stats: &computed.stats,
            skill_ranks_by_name: &HashMap::new(),
            item_skill_bonuses: &computed.item_skill_bonuses,
            enemy_conditions: deps.enemy_conditions,
            enemy_resistances: deps.enemy_resistances,
            skills_by_name: &HashMap::new(),
            projectile_count: 1,
            of_total_damage: 0.0,
            scoped: &HashMap::new(),
            conversion_flat: 0.0,
            conversion_skill_damage_pct: 0.0,
        };
        compute_repeated_skill_damage_at_rank(&input, rank)
    };
    let low = at(ranks.0).map_or(0, |damage| damage.avg_min);
    at(ranks.1).map_or_else(GrantedHit::default, |high| GrantedHit {
        average: (low as f64, high.avg_max as f64),
        steps: high.calculation,
    })
}

/// The average hit of the bare weapon with `percent` on top, dealt as `element` if there is one.
pub(super) fn weapon_hit(
    percent: f64,
    element: Option<&str>,
    weapon: Option<&Weapon>,
    computed: &ComputedStats,
    deps: &BuildPerformanceDeps<'_>,
) -> GrantedHit {
    let nothing = HashMap::new();
    let skill = Skill {
        damage_type: Some("physical".into()),
        attack_kind: Some(AttackKind::Attack),
        attack_scaling: Some(AttackSkillScaling {
            weapon_bonus_scaling: true,
            weapon_damage_pct: Some(DamageFormula {
                base: 100.0 + percent,
                per_level: 0.0,
            }),
            ..Default::default()
        }),
        ..Default::default()
    };
    let input = AttackSkillInput {
        action_rate_override: Some((1.0, 1.0)),
        skill: &skill,
        allocated_rank: 1.0,
        attributes: &computed.attributes,
        stats: &computed.stats,
        skill_ranks_by_name: &HashMap::new(),
        skills_by_name: &HashMap::new(),
        item_skill_bonuses: &computed.item_skill_bonuses,
        enemy_conditions: deps.enemy_conditions,
        enemy_resistances: deps.enemy_resistances,
        weapon,
        poison_breakdown: None,
        scoped: &nothing,
        projectile_count: 1,
        of_total_damage: 0.0,
        conversion_flat: 0.0,
    };
    let Some(attack) = compute_attack_skill_damage(&input) else {
        return GrantedHit::default();
    };
    let mut steps = attack.calculation;
    let Some(element) = element else {
        return GrantedHit {
            average: (
                attack.combined_avg_min as f64,
                attack.combined_avg_max as f64,
            ),
            steps,
        };
    };
    // The whole hit is written to the element: it keeps the weapon's bonuses and meets the target
    // as a spell does.
    let stats = &computed.stats;
    let (extra, _) = collect_extra_damage(stats, deps.enemy_conditions, Some(element));
    let (finish, _) = finishing_mult(stats, &nothing, deps.enemy_conditions, Some(element));
    let target = Target {
        skill: &skill,
        stats,
        scoped: &nothing,
        enemy_conditions: deps.enemy_conditions,
        enemy_resistances: deps.enemy_resistances,
        break_key: "elemental_break_on_spell",
    };
    let on_target = extra * finish * target.element(element).mult();
    let crit = crit_factors_with_tags(stats, true, &[]).avg_mult;
    let double = double_damage_factor(stats, &nothing);
    let mult = on_target * crit;
    let average = (
        attack.raw_hit.0 * mult * double.0,
        attack.raw_hit.1 * mult * double.1,
    );
    steps.push(CalculationStep::new(
        format!("Average {element} damage"),
        format!(
            "{} weapon hit × {} target modifiers × {} average spell crit × {} double damage",
            range(attack.raw_hit),
            number(on_target),
            number(crit),
            range(double)
        ),
        average,
    ));
    GrantedHit { average, steps }
}

/// One proc of a damage augment: its element through the skill formula, or a hit of the weapon.
pub(super) fn augment_hit(
    augment: &AngelicAugment,
    level: u32,
    weapon: Option<&Weapon>,
    computed: &ComputedStats,
    deps: &BuildPerformanceDeps<'_>,
) -> GrantedHit {
    let Some(tier) = augment.tier(level) else {
        return GrantedHit::default();
    };
    let mut hit = match tier.stats.get("enhanced_damage") {
        Some(&percent) => weapon_hit(percent, augment.element.as_deref(), weapon, computed, deps),
        None => {
            let own = ELEMENTS.iter().find_map(|element| {
                let formula = augment.formula(&format!("flat_{element}_skill_damage"))?;
                Some((*element, formula))
            });
            let Some((named, (base, per_level))) = own else {
                return GrantedHit::default();
            };
            let element = augment.element.as_deref().unwrap_or(named);
            let formula = DamageFormula { base, per_level };
            let synergy = augment.synergy_per_level.unwrap_or(0.0);
            let rank = f64::from(level.clamp(1, augment.levels.len() as u32));
            let skill = elemental_skill(element, &[], formula, synergy);
            cast(&skill, (rank, rank), computed, deps)
        }
    };
    let hits = tier.hits.unwrap_or(1.0);
    hit.average = (hit.average.0 * hits, hit.average.1 * hits);
    hit
}
