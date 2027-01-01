use super::calculation::{number, range, scalar, stat_inputs, CalculationStep};
use std::collections::HashMap;

use super::{
    collect_extra_damage_with_scoped, r_max, r_min, rg, total_stat, AttrMap, BonusSource,
    ConditionMap, ExtraSource, ItemSkillBonuses, Ranged, ResistMap, Skill, SkillDamageBreakdown,
    SkillRanks, StatMap, ELEMENTS,
};
use crate::calc::affix_tags;
use crate::calc::rank::type_skills_sum;
use crate::calc::types::{AffixEffect, CritPool};

const ELEMENT_KEYS: &[(&str, ElementKeys)] = &[
    (
        "fire",
        ElementKeys {
            skills: "fire_skills",
            skill_damage: "fire_skill_damage",
            skill_damage_more: "fire_skill_damage_more",
            flat_skill_damage: "flat_fire_skill_damage",
            ignore_res: "ignore_fire_res",
            legacy_ignore_res: "enemy_fire_resist",
        },
    ),
    (
        "cold",
        ElementKeys {
            skills: "cold_skills",
            skill_damage: "cold_skill_damage",
            skill_damage_more: "cold_skill_damage_more",
            flat_skill_damage: "flat_cold_skill_damage",
            ignore_res: "ignore_cold_res",
            legacy_ignore_res: "enemy_cold_resist",
        },
    ),
    (
        "lightning",
        ElementKeys {
            skills: "lightning_skills",
            skill_damage: "lightning_skill_damage",
            skill_damage_more: "lightning_skill_damage_more",
            flat_skill_damage: "flat_lightning_skill_damage",
            ignore_res: "ignore_lightning_res",
            legacy_ignore_res: "enemy_lightning_resist",
        },
    ),
    (
        "poison",
        ElementKeys {
            skills: "poison_skills",
            skill_damage: "poison_skill_damage",
            skill_damage_more: "poison_skill_damage_more",
            flat_skill_damage: "flat_poison_skill_damage",
            ignore_res: "ignore_poison_res",
            legacy_ignore_res: "enemy_poison_resist",
        },
    ),
    (
        "arcane",
        ElementKeys {
            skills: "arcane_skills",
            skill_damage: "arcane_skill_damage",
            skill_damage_more: "arcane_skill_damage_more",
            flat_skill_damage: "flat_arcane_skill_damage",
            ignore_res: "ignore_arcane_res",
            legacy_ignore_res: "enemy_arcane_resist",
        },
    ),
    (
        "physical",
        ElementKeys {
            skills: "physical_skills",
            skill_damage: "physical_skill_damage",
            skill_damage_more: "physical_skill_damage_more",
            flat_skill_damage: "flat_physical_skill_damage",
            ignore_res: "ignore_physical_res",
            legacy_ignore_res: "enemy_physical_resist",
        },
    ),
    (
        "magic",
        ElementKeys {
            skills: "magic_skills",
            skill_damage: "magic_skill_damage",
            skill_damage_more: "magic_skill_damage_more",
            flat_skill_damage: "flat_magic_skill_damage",
            ignore_res: "ignore_magic_res",
            legacy_ignore_res: "enemy_magic_resist",
        },
    ),
    (
        "explosion",
        ElementKeys {
            skills: "explosion_skills",
            skill_damage: "explosion_skill_damage",
            skill_damage_more: "explosion_skill_damage_more",
            flat_skill_damage: "flat_explosion_skill_damage",
            ignore_res: "ignore_explosion_res",
            legacy_ignore_res: "enemy_explosion_resist",
        },
    ),
];

pub(super) struct ElementKeys {
    pub skills: &'static str,
    pub skill_damage: &'static str,
    pub skill_damage_more: &'static str,
    pub flat_skill_damage: &'static str,
    pub ignore_res: &'static str,
    pub legacy_ignore_res: &'static str,
}

pub(super) fn element_keys(damage_type: &str) -> Option<&'static ElementKeys> {
    ELEMENT_KEYS
        .iter()
        .find(|(k, _)| *k == damage_type)
        .map(|(_, v)| v)
}

fn tag_skills_bonus(stats: &StatMap, skill: &Skill) -> (f64, f64) {
    crate::calc::rank::tag_skills_sum(stats, &skill.tags)
}

/// Which of a skill's percents a synergy adds to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SynergyTarget {
    Spell,
    Weapon,
    Ailment,
}

impl SynergyTarget {
    /// Summons keep attack_damage synergies in their spell hit; for attack-kind skills
    /// the weapon percent takes them. attack_rating is no damage stat anywhere.
    fn of(source: &BonusSource, is_attack: bool) -> Option<Self> {
        match source.stat() {
            "attack_rating" => None,
            "attack_damage" if is_attack => Some(Self::Weapon),
            stat if super::ailment::AILMENTS
                .iter()
                .any(|a| a.damage_key == stat) =>
            {
                Some(Self::Ailment)
            }
            _ => Some(Self::Spell),
        }
    }
}

// Each bonus source contributes value% per effective source rank (or per attribute point).
#[allow(clippy::too_many_arguments)]
pub(crate) fn bonus_source_synergy_pct(
    s: &Skill,
    attributes: &AttrMap,
    stats: &StatMap,
    skill_ranks_by_name: &SkillRanks,
    skills_by_name: &HashMap<String, Skill>,
    item_skill_bonuses: &ItemSkillBonuses,
    target: SynergyTarget,
    repeated_rank: Option<f64>,
) -> (Ranged, Vec<CalculationStep>) {
    let mut trace = Vec::new();
    let mut synergy_min = 0.0;
    let mut synergy_max = 0.0;
    for bs in &s.bonus_sources {
        let is_attack = s.attack_kind == Some(super::AttackKind::Attack);
        if SynergyTarget::of(bs, is_attack) != Some(target) {
            continue;
        }
        match bs {
            BonusSource::AttributePoint { source, value, .. } => {
                let v = attributes.get(source).copied().unwrap_or((0.0, 0.0));
                trace.push(CalculationStep::new(
                    format!("Synergy · {source}"),
                    format!(
                        "{} attribute points × {}% per point",
                        range(v),
                        number(*value)
                    ),
                    (r_min(v) * value, r_max(v) * value),
                ));
                synergy_min += r_min(v) * value;
                synergy_max += r_max(v) * value;
            }
            BonusSource::SkillLevel { source, value, .. } => {
                // LoadTalentDamage's repeat branch uses the repeated cast's
                // level for each skill synergy, even an unlearned source.
                if let Some(rank) = repeated_rank {
                    trace.push(CalculationStep::new(
                        format!("Synergy · {source}"),
                        format!(
                            "{} repeated-cast rank × {}% per rank",
                            number(rank),
                            number(*value)
                        ),
                        scalar(rank * value),
                    ));
                    synergy_min += rank * value;
                    synergy_max += rank * value;
                    continue;
                }
                let br = *skill_ranks_by_name.get(source).unwrap_or(&0.0);
                let it = item_skill_bonuses
                    .get(source)
                    .copied()
                    .unwrap_or((0.0, 0.0));
                if br <= 0.0 && it.1 <= 0.0 {
                    continue;
                }
                if let Some(s2) = skills_by_name.get(source) {
                    // ReturnTalentLevel opens "+X to skills" only to a skill with its own points.
                    let opened = |ranks: Ranged| if br > 0.0 { ranks } else { (0.0, 0.0) };
                    let all = opened(rg(stats, "all_skills"));
                    let (el_min, el_max) = opened(type_skills_sum(s2.damage_types(), stats));
                    let (tg_min, tg_max) = opened(tag_skills_bonus(stats, s2));
                    let ranks = (
                        br + r_min(all) + el_min + tg_min + it.0,
                        br + r_max(all) + el_max + tg_max + it.1,
                    );
                    trace.push(CalculationStep::new(format!("Synergy · {source}"), format!("({} allocated + {} all skills + {} element + {} tags + {} item ranks) × {}% per rank", number(br), range(all), range((el_min, el_max)), range((tg_min, tg_max)), range(it), number(*value)), (ranks.0 * value, ranks.1 * value)));
                    synergy_min += (br + r_min(all) + el_min + tg_min + it.0) * value;
                    synergy_max += (br + r_max(all) + el_max + tg_max + it.1) * value;
                } else {
                    trace.push(CalculationStep::new(
                        format!("Synergy · {source}"),
                        format!("{} rank × {}% per rank", number(br), number(*value)),
                        scalar(br * value),
                    ));
                    synergy_min += br * value;
                    synergy_max += br * value;
                }
            }
        }
    }
    ((synergy_min, synergy_max), trace)
}

pub struct SkillInput<'a> {
    pub skill: &'a Skill,
    pub allocated_rank: f64,
    pub attributes: &'a AttrMap,
    pub stats: &'a StatMap,
    pub skill_ranks_by_name: &'a SkillRanks,
    pub item_skill_bonuses: &'a ItemSkillBonuses,
    pub enemy_conditions: &'a ConditionMap,
    pub enemy_resistances: &'a ResistMap,
    pub skills_by_name: &'a HashMap<String, Skill>,
    pub projectile_count: u32,
    /// Sum of the skill's own subtree `of_total_damage`, already weighted by
    /// proc chance. Only the owning skill ever sees it.
    pub of_total_damage: f64,
    /// The owning skill's `skillScoped` subtree values. These never enter the
    /// shared stat map, so every key read from here needs its own line.
    pub scoped: &'a StatMap,
    /// Flat damage converted from a build stat (`conversion_*`, mode `flat`),
    /// resolved in `build.rs`.
    pub conversion_flat: f64,
    /// Additive skill damage % converted from a build stat (`conversion_*`,
    /// mode `per500` or self-referential), resolved in `build.rs`.
    pub conversion_skill_damage_pct: f64,
}

pub fn compute_skill_damage(input: &SkillInput<'_>) -> Option<SkillDamageBreakdown> {
    compute_skill_damage_with_rank(input, None, false)
}

/// A triggered cast's explicit level replaces the effective rank in the game;
/// its all/element/tag/item skill bonuses must not be added a second time.
pub(crate) fn compute_skill_damage_at_rank(
    input: &SkillInput<'_>,
    effective_rank: f64,
) -> Option<SkillDamageBreakdown> {
    compute_skill_damage_with_rank(input, Some(effective_rank), false)
}

/// Temporal Echo passes an explicit effective level and the game's repeat flag.
/// See temporal-echo-evidence.md: repeats replace skill-synergy levels and do
/// not enter the on-cast branch that generates additional multicast casts.
pub(crate) fn compute_repeated_skill_damage_at_rank(
    input: &SkillInput<'_>,
    effective_rank: f64,
) -> Option<SkillDamageBreakdown> {
    compute_skill_damage_with_rank(input, Some(effective_rank), true)
}

fn compute_skill_damage_with_rank(
    input: &SkillInput<'_>,
    fixed_rank: Option<f64>,
    repeated: bool,
) -> Option<SkillDamageBreakdown> {
    let s = input.skill;
    if input.allocated_rank == 0.0 {
        return None;
    }
    let has_formula = s.damage_formula.is_some();
    let has_table = s.damage_per_rank.as_ref().is_some_and(|t| !t.is_empty());
    if !has_formula && !has_table {
        return None;
    }

    let keys = s.damage_type.as_deref().and_then(element_keys);
    let is_spell = s.tags.iter().any(|t| t == "Spell");
    let takes_spell_nodes = affix_tags::has_tag(&s.tags, "Spell");

    let all_skills = rg(input.stats, "all_skills");
    let (elem_min, elem_max) = type_skills_sum(s.damage_types(), input.stats);

    let item = input
        .item_skill_bonuses
        .get(&s.name)
        .copied()
        .unwrap_or((0.0, 0.0));
    let (tag_min, tag_max) = tag_skills_bonus(input.stats, s);
    let eff_min = fixed_rank
        .unwrap_or(input.allocated_rank + r_min(all_skills) + elem_min + tag_min + item.0);
    let eff_max = fixed_rank
        .unwrap_or(input.allocated_rank + r_max(all_skills) + elem_max + tag_max + item.1);

    // Clamp to >= 0: a skill never deals negative damage, even when the
    // linear formula extrapolates below zero at low ranks.
    let (base_min, base_max) = if let Some(f) = &s.damage_formula {
        (
            (f.base + f.per_level * eff_min).max(0.0),
            (f.base + f.per_level * eff_max).max(0.0),
        )
    } else {
        let t = s.damage_per_rank.as_ref().unwrap();
        let n = t.len() as i64;
        // Beyond the table, extrapolate at its final per-rank slope so +skills keep scaling base damage.
        let val = |eff: f64, is_max: bool| -> f64 {
            if n == 0 {
                return 0.0;
            }
            let r = (eff as i64).max(1);
            let field = |i: usize| {
                let d = &t[i];
                if is_max {
                    d.max
                } else {
                    d.min
                }
            };
            if r <= n {
                field((r - 1) as usize).max(0.0)
            } else {
                let last = field((n - 1) as usize);
                let prev = if n >= 2 {
                    field((n - 2) as usize)
                } else {
                    last
                };
                (last + (last - prev) * (r - n) as f64).max(0.0)
            }
        };
        (val(eff_min, false), val(eff_max, true))
    };

    // Magic and Elemental Skill Damage cover the five elements; a physical hit never sees them.
    let is_elemental = s
        .damage_type
        .as_deref()
        .is_some_and(|dt| ELEMENTS.contains(&dt));
    // A Shaman totem lists all five elements and takes the bonuses of each.
    let pools: Vec<_> = if is_elemental {
        (s.damage_types().filter(|dt| ELEMENTS.contains(dt)))
            .filter_map(element_keys)
            .collect()
    } else {
        keys.into_iter().collect()
    };
    let mut flat_keys = vec!["flat_skill_damage"];
    if is_elemental {
        flat_keys.extend(["flat_elemental_skill_damage", "flat_magic_skill_damage"]);
    }
    flat_keys.extend(pools.iter().map(|k| k.flat_skill_damage));
    let mut flat_min = 0.0;
    let mut flat_max = 0.0;
    for k in flat_keys {
        let v = rg(input.stats, k);
        flat_min += r_min(v);
        flat_max += r_max(v);
    }
    let tag_flat = affix_tags::sum_for(AffixEffect::FlatDamage, &s.tags, input.stats);
    flat_min += tag_flat.0;
    flat_max += tag_flat.1;
    flat_min += input.conversion_flat;
    flat_max += input.conversion_flat;

    let ((synergy_min, synergy_max), synergy_steps) = bonus_source_synergy_pct(
        s,
        input.attributes,
        input.stats,
        input.skill_ranks_by_name,
        input.skills_by_name,
        input.item_skill_bonuses,
        SynergyTarget::Spell,
        fixed_rank.filter(|_| repeated),
    );

    let magic = if is_elemental {
        total_stat(input.stats, "magic_skill_damage")
    } else {
        (0.0, 0.0)
    };
    let elem = pools.iter().fold((0.0, 0.0), |sum, k| {
        let v = total_stat(input.stats, k.skill_damage);
        (sum.0 + v.0, sum.1 + v.1)
    });
    let arch_add = affix_tags::sum_for(AffixEffect::Damage, &s.tags, input.stats);
    let skill_dmg_min = r_min(magic) + r_min(elem) + arch_add.0 + input.conversion_skill_damage_pct;
    let skill_dmg_max = r_max(magic) + r_max(elem) + arch_add.1 + input.conversion_skill_damage_pct;

    let (mut extra_mult, mut extra_sources) = collect_extra_damage_with_scoped(
        input.stats,
        input.scoped,
        s,
        input.enemy_conditions,
        s.damage_type.as_deref(),
    );
    let (finish, finish_step) = super::finishing_mult(
        input.stats,
        input.scoped,
        input.enemy_conditions,
        s.damage_type.as_deref(),
    );
    let total_damage = affix_tags::sum_for(AffixEffect::TotalDamage, &s.tags, input.stats);
    let total_mult = super::total_damage_factor(total_damage);
    let spell_damage = rg(input.stats, "spell_damage");
    let mut whole_mult = (1.0 + input.of_total_damage / 100.0).max(0.0);
    if input.of_total_damage != 0.0 {
        extra_sources.push(ExtraSource {
            stat_key: None,
            label: "Subtree",
            pct: input.of_total_damage,
        });
    }
    if super::self_damage_disabled(input.stats, &s.tags) {
        whole_mult = 0.0;
        extra_sources.push(ExtraSource {
            stat_key: Some("self_damage_disabled"),
            label: "Mechanical Engineering: self damage disabled",
            pct: -100.0,
        });
    }
    extra_mult *= whole_mult;

    let extra_pct = (extra_mult * (total_mult.0 + total_mult.1) * 0.5 - 1.0) * 100.0;

    // Crit belongs to the weapon swing the attack path computes; an attack's
    // elemental member only crits on the share a subskill converts.
    let crit_pool = (s.attack_scaling.as_ref()).map_or(CritPool::Attack, |s| s.crit_pool);
    let is_plain_attack =
        s.attack_kind == Some(super::AttackKind::Attack) && crit_pool == CritPool::Attack;
    let crit_portion = if is_plain_attack {
        (r_max(rg(input.scoped, "crit_damage_portion"))
            + r_max(rg(input.stats, "crit_damage_portion")))
        .clamp(0.0, 100.0)
            / 100.0
    } else {
        1.0
    };
    // CalculateEndDamage crits each damage type on its own stats: physical uses
    // attack crit, every element uses spell crit, whatever the skill's tags. An
    // attack's elemental member crits before conversion, on attack crit.
    let spell_crit = match s.damage_type.as_deref() {
        _ if is_plain_attack => false,
        Some("physical") => false,
        Some(_) => true,
        None => is_spell,
    };
    // Beside a physical part the game loads no spell crit, so only a node's own is left.
    let crit = if is_plain_attack && crit_portion == 0.0 {
        super::CritFactors::NONE.with_skill_bonuses(
            r_max(rg(input.scoped, "spell_crit_chance")),
            r_max(rg(input.scoped, "spell_crit_damage")),
        )
    } else {
        let mut base = super::crit_factors_with_tags(input.stats, spell_crit, &s.tags);
        if spell_crit {
            base = base.with_skill_bonuses(
                r_max(rg(input.scoped, "skill_crit_chance")),
                r_max(rg(input.scoped, "skill_crit_damage")),
            );
        }
        super::CritFactors {
            on_crit_mult: 1.0 - crit_portion + crit_portion * base.on_crit_mult,
            avg_mult: 1.0 - crit_portion + crit_portion * base.avg_mult,
            ..base
        }
    };

    let enemy_res_pct = s
        .damage_type
        .as_deref()
        .and_then(|dt| input.enemy_resistances.get(dt).copied())
        .unwrap_or(0.0);
    // Compatibility for raw damage API callers using old stat keys. Build stats
    // already normalize these keys and fan ignore_all_res out to each element;
    // never add ignore_all_res here again.
    let raw_ignore = keys
        .map(|k| {
            let implicit = if is_elemental {
                r_max(rg(input.stats, k.legacy_ignore_res))
                    + r_max(rg(input.stats, "enemy_all_resist"))
            } else {
                0.0
            };
            r_max(rg(input.stats, k.ignore_res)) + implicit
        })
        .unwrap_or(0.0);
    // Res·(1 − Pen); ignore stops at 100% like attacks and the weapon panel (#205).
    let ignore_res_pct = raw_ignore.min(100.0);
    let eff_res_pct = enemy_res_pct * (1.0 - ignore_res_pct / 100.0);
    let resistance_mult = (1.0 - eff_res_pct / 100.0).max(0.0);

    // LoadAllModifiers selects stat235 when the owning skill's damage types
    // include physical, otherwise stat236. Spell tags do not decide this:
    // Blade Barrier is a Spell with physical + arcane damage.
    let is_strike = s.attack_scaling.is_some() || s.damage_type.as_deref() == Some("physical");
    let elemental_break_source = if is_strike && crit_pool != CritPool::Spell {
        "elemental_break_on_strike"
    } else {
        "elemental_break_on_spell"
    };
    let elemental_break_pct = if is_elemental {
        let base =
            r_max(rg(input.stats, "elemental_break")) + r_max(rg(input.scoped, "elemental_break"));
        let on = r_max(rg(input.stats, elemental_break_source))
            + r_max(rg(input.scoped, elemental_break_source));
        (base + on).max(0.0)
    } else {
        0.0
    };
    let elemental_break_mult = 1.0 + elemental_break_pct / 100.0;

    // Per-element resistance break applies only to the hit's own element and only
    // while the matching enemy toggle is on; scoped values add to the shared ones.
    let element_break_pct = match s.damage_type.as_deref() {
        Some(dt)
            if ELEMENTS.contains(&dt)
                && *input
                    .enemy_conditions
                    .get(&format!("{dt}_break"))
                    .unwrap_or(&false) =>
        {
            let key = format!("{dt}_break");
            (r_max(rg(input.stats, &key)) + r_max(rg(input.scoped, &key))).max(0.0)
        }
        _ => 0.0,
    };
    // CalculateEndDamage adds the universal and matching typed Break fractions
    // before multiplying damage. The two bonuses do not amplify each other.
    // Weakening Blast-style projEffect[986] lands as enemy buff 13, the same
    // generic elemental break K term; physical hits never read it.
    let damage_taken_pct = if is_elemental {
        r_max(rg(input.scoped, "enemy_damage_taken_increased")).max(0.0)
    } else {
        0.0
    };
    let damage_taken_mult = 1.0;
    // Physical break sum: Armor Break (incl. subtree Sundering Strikes) + Crushing Blow; no Rabies.
    let armor_break_pct =
        r_max(rg(input.stats, "armor_break")) + r_max(rg(input.scoped, "armor_break"));
    let crushing_blow_pct = r_max(rg(input.stats, "crushing_blow_armor_break"));
    let physical_break_pct = if s.damage_type.as_deref() == Some("physical") {
        (armor_break_pct + crushing_blow_pct).max(0.0)
    } else {
        0.0
    };
    let combined_break_mult = 1.0
        + (elemental_break_pct + element_break_pct + damage_taken_pct + physical_break_pct) / 100.0;
    let (critical_break_average, critical_break_step) = super::critical_break_average_multiplier(
        s.damage_type.as_deref().unwrap_or_default(),
        element_break_pct,
        elemental_break_pct,
        input.stats,
        input.scoped,
    );

    // The formula's constant joins after the ranked and flat part's synergy and increased bonuses.
    let unscaled_base = (s.damage_formula.as_ref()).map_or(0.0, |formula| formula.base);
    // LoadAura case 32: a damaging aura's pulse is floor(LTD × (1 + effectiveness)).
    let aura_effectiveness = if s.tags.iter().any(|tag| tag == "Aura") {
        let e = rg(input.stats, "damaging_aura_effectiveness");
        ((1.0 + e.0 / 100.0).max(0.0), (1.0 + e.1 / 100.0).max(0.0))
    } else {
        (1.0, 1.0)
    };
    let scaled_min = (unscaled_base
        + (base_min - unscaled_base + flat_min)
            * (1.0 + synergy_min / 100.0)
            * (1.0 + skill_dmg_min / 100.0).max(0.0))
        * aura_effectiveness.0;
    let scaled_max = (unscaled_base
        + (base_max - unscaled_base + flat_max)
            * (1.0 + synergy_max / 100.0)
            * (1.0 + skill_dmg_max / 100.0).max(0.0))
        * aura_effectiveness.1;
    let common_subtree = rg(input.scoped, "subtree_damage");
    let elemental_subtree = rg(input.scoped, "elemental_subtree_damage");
    let summon = super::summon_bonus(s, input.stats);
    let subtree = (
        common_subtree.0 + elemental_subtree.0 + summon.0,
        common_subtree.1 + elemental_subtree.1 + summon.1,
    );
    let subtree_mult = (
        (1.0 + subtree.0 / 100.0).max(0.0),
        (1.0 + subtree.1 / 100.0).max(0.0),
    );
    // LoadTalentDamage's ordinary elemental branch uses ceil; positive stat255
    // first multiplies and floors. The class then floors after its own S pool.
    let generic_damage = |scaled: f64, total: f64, spell: f64| {
        let value = scaled * total;
        if spell > 0.0 {
            (value * (1.0 + spell / 100.0)).floor()
        } else {
            value.ceil()
        }
    };
    let generic_rounded = (
        generic_damage(scaled_min, total_mult.0, spell_damage.0),
        generic_damage(scaled_max, total_mult.1, spell_damage.1),
    );

    // Movement transformations retain this fraction of the helper result;
    // their value is not a percentage subtracted from 100 (YYC Amazon166/177).
    let retained = input
        .scoped
        .get("retained_damage_percent")
        .copied()
        .unwrap_or((100.0, 100.0));
    let before_subtree = if input.scoped.contains_key("retained_damage_percent") {
        (
            generic_rounded.0 * retained.0.max(0.0) / 100.0,
            generic_rounded.1 * retained.1.max(0.0) / 100.0,
        )
    } else {
        generic_rounded
    };
    let target_mult =
        extra_mult * damage_taken_mult * combined_break_mult * resistance_mult * finish;
    let on_target = super::gear_flat::Target {
        skill: s,
        stats: input.stats,
        scoped: input.scoped,
        enemy_conditions: input.enemy_conditions,
        enemy_resistances: input.enemy_resistances,
        break_key: elemental_break_source,
    };
    let flat = on_target.flat_damage(s.summon_flat(), (whole_mult, whole_mult), crit.avg_mult);
    let hit_min = (before_subtree.0 * subtree_mult.0).floor() * target_mult + flat.hit.0;
    let hit_max = (before_subtree.1 * subtree_mult.1).floor() * target_mult + flat.hit.1;
    // These are positive bonuses in the same additive subtree pool, weighted
    // by their independent cast rolls during aggregation. They affect the
    // expectation, not every ordinary hit. Do not multiply them by S again.
    let proc_subtree = rg(input.scoped, "subtree_damage_on_proc");
    let third_attack = rg(input.scoped, "third_attack_subtree_damage");
    let expected_subtree_mult = (
        (1.0 + (subtree.0 + proc_subtree.0 + third_attack.0 / 3.0) / 100.0).max(0.0),
        (1.0 + (subtree.1 + proc_subtree.1 + third_attack.1 / 3.0) / 100.0).max(0.0),
    );
    let raw_hit = (
        (before_subtree.0 * expected_subtree_mult.0).floor() * whole_mult + flat.raw.0,
        (before_subtree.1 * expected_subtree_mult.1).floor() * whole_mult + flat.raw.1,
    );
    let expected_hit = (
        before_subtree.0 * expected_subtree_mult.0 * target_mult * critical_break_average.0,
        before_subtree.1 * expected_subtree_mult.1 * target_mult * critical_break_average.1,
    );

    let crit_min_f = hit_min * crit.on_crit_mult;
    let crit_max_f = hit_max * crit.on_crit_mult;
    // The shared multicast stat stays Spell-gated; a subtree that grants
    // multicast to its own skill applies whatever that skill is tagged.
    let shared_multicast = if takes_spell_nodes {
        r_max(rg(input.stats, "multicast_chance"))
    } else {
        0.0
    };
    // Multicast re-casts the spell itself. A sentry/summon/guardian skill only
    // spawns its entity, and the game never multicasts that.
    let multicast_chance = if repeated || affix_tags::is_entity(&s.tags) {
        0.0
    } else {
        (shared_multicast + r_max(rg(input.scoped, "multicast_chance"))).max(0.0)
    };
    let multicast_mult = 1.0 + multicast_chance / 100.0;
    let projectiles = input.projectile_count.max(1);
    // Fractional chance-weighted extra projectiles must not be truncated into
    // the ordinary integer projectile count (e.g. Tiny Storms at rank one).
    let extra_projectiles = rg(input.scoped, "expected_additional_projectiles");
    let expected_projectiles = (
        projectiles as f64 + extra_projectiles.0.max(0.0),
        projectiles as f64 + extra_projectiles.1.max(0.0),
    );
    let double_damage = super::double_damage_factor(input.stats, input.scoped);
    let elemental_double = rg(input.scoped, "elemental_double_damage_chance");
    let double_damage = (
        double_damage.0 * (1.0 + elemental_double.0.clamp(0.0, 100.0) / 100.0),
        double_damage.1 * (1.0 + elemental_double.1.clamp(0.0, 100.0) / 100.0),
    );
    let avg_min_f = (expected_hit.0 * crit.avg_mult + flat.average.0)
        * double_damage.0
        * multicast_mult
        * expected_projectiles.0;
    let avg_max_f = (expected_hit.1 * crit.avg_mult + flat.average.1)
        * double_damage.1
        * multicast_mult
        * expected_projectiles.1;

    let mut calculation = Vec::new();
    stat_inputs(&mut calculation, input.stats, ["all_skills"]);
    let typed_ranks = s.damage_types().filter_map(element_keys).map(|k| k.skills);
    stat_inputs(&mut calculation, input.stats, typed_ranks);
    stat_inputs(
        &mut calculation,
        input.stats,
        affix_tags::keys_for(AffixEffect::Rank, &s.tags),
    );
    calculation.push(CalculationStep::new(
        "Effective rank",
        if let Some(rank) = fixed_rank {
            format!(
                "Explicit triggered cast rank {}; skill-rank bonuses are not added",
                number(rank)
            )
        } else {
            format!(
                "{} allocated + {} all skills + {} element + {} tags + {} item ranks",
                number(input.allocated_rank),
                range(all_skills),
                range((elem_min, elem_max)),
                range((tag_min, tag_max)),
                range(item)
            )
        },
        (eff_min, eff_max),
    ));
    let base_formula = s.damage_formula.as_ref().map(|f| format!("max(0, {} + {} × {} rank)", number(f.base), number(f.per_level), range((eff_min, eff_max)))).unwrap_or_else(|| "Damage table at effective rank; above the table, extend its final per-rank slope; minimum 0".into());
    calculation.push(CalculationStep::new(
        "Base damage",
        base_formula,
        (base_min, base_max),
    ));
    stat_inputs(&mut calculation, input.stats, ["flat_skill_damage"]);
    if is_elemental {
        stat_inputs(
            &mut calculation,
            input.stats,
            [
                "flat_elemental_skill_damage",
                "flat_magic_skill_damage",
                "magic_skill_damage",
                "magic_skill_damage_more",
            ],
        );
    }
    for pool in &pools {
        let keys = [
            pool.flat_skill_damage,
            pool.skill_damage,
            pool.skill_damage_more,
        ];
        stat_inputs(&mut calculation, input.stats, keys);
    }
    if let Some(keys) = keys {
        stat_inputs(&mut calculation, input.stats, [keys.ignore_res]);
        if is_elemental {
            stat_inputs(
                &mut calculation,
                input.stats,
                [keys.legacy_ignore_res, "enemy_all_resist"],
            );
        }
    }
    for effect in [AffixEffect::FlatDamage, AffixEffect::Damage] {
        stat_inputs(
            &mut calculation,
            input.stats,
            affix_tags::keys_for(effect, &s.tags),
        );
    }
    calculation.push(CalculationStep::new(
        "Converted flat damage",
        "Skill subtree conversion from build stats",
        scalar(input.conversion_flat),
    ));
    calculation.push(CalculationStep::new(
        "Flat added",
        "Sum of matching flat damage stats + converted flat damage",
        (flat_min, flat_max),
    ));
    calculation.extend(synergy_steps);
    calculation.push(CalculationStep::new(
        "Synergy multiplier",
        format!("1 + {}% / 100", range((synergy_min, synergy_max))),
        (1.0 + synergy_min / 100.0, 1.0 + synergy_max / 100.0),
    ));
    calculation.push(CalculationStep::new(
        "Converted skill damage %",
        "Skill subtree conversion from build stats",
        scalar(input.conversion_skill_damage_pct),
    ));
    calculation.push(CalculationStep::new(
        "Increased skill damage multiplier",
        format!(
            "1 + ({} magic + {} element + {} tags + {} conversion)% / 100",
            range(magic),
            range(elem),
            range(arch_add),
            number(input.conversion_skill_damage_pct)
        ),
        (1.0 + skill_dmg_min / 100.0, 1.0 + skill_dmg_max / 100.0),
    ));
    calculation.push(CalculationStep::new(
        "Damage after synergy and generic bonuses",
        format!(
            "{} unscaled base + ({} base − {} unscaled base + {} flat) × {} synergy × {} increased",
            number(unscaled_base),
            range((base_min, base_max)),
            number(unscaled_base),
            range((flat_min, flat_max)),
            range((1.0 + synergy_min / 100.0, 1.0 + synergy_max / 100.0)),
            range((1.0 + skill_dmg_min / 100.0, 1.0 + skill_dmg_max / 100.0))
        ),
        (scaled_min, scaled_max),
    ));
    if s.summon_hit.is_some() {
        let keys = [
            "summon_damage",
            "summon_melee_damage",
            "summon_projectile_damage",
        ];
        stat_inputs(&mut calculation, input.stats, keys);
        calculation.push(CalculationStep::new(
            "Summon damage beside the subtree",
            "Summon Damage, a second time after the skill damage pool, with the melee or projectile bonus of the summon's attack",
            summon,
        ));
    }
    calculation.push(CalculationStep::new(
        "Own subtree damage multiplier",
        format!(
            "max(0, 1 + {}% / 100); applies to the complete skill damage including its base",
            range(subtree)
        ),
        subtree_mult,
    ));
    stat_inputs(
        &mut calculation,
        input.stats,
        affix_tags::keys_for(AffixEffect::TotalDamage, &s.tags),
    );
    stat_inputs(&mut calculation, input.stats, ["spell_damage"]);
    calculation.push(CalculationStep::new(
        "Total damage multiplier",
        format!(
            "max(0, 1 + {}% / 100); Total Damage with the total bonuses this skill's tags take",
            range(total_damage)
        ),
        total_mult,
    ));
    calculation.push(CalculationStep::new(
        "Damage after generic helper rounding",
        format!("ceil(damage after generic bonuses × total); if spell damage {}% is positive, multiply by it and floor first", range(spell_damage)),
        generic_rounded,
    ));
    if input.scoped.contains_key("retained_damage_percent") {
        calculation.push(CalculationStep::new(
            "Damage retained by transformation",
            format!("{} generic damage × {}% retained / 100, before the own-subtree multiplier and cast rounding", range(generic_rounded), range(retained)),
            before_subtree,
        ));
    }
    calculation.push(CalculationStep::new(
        "Expected own subtree damage multiplier",
        format!("max(0, 1 + ({}% guaranteed + {}% chance-weighted bonuses + {}% every-third-attack bonus / 3) / 100)", range(subtree), range(proc_subtree), range(third_attack)),
        expected_subtree_mult,
    ));
    for source in &extra_sources {
        stat_inputs(&mut calculation, input.stats, source.stat_key);
        calculation.push(CalculationStep::new(
            format!("Extra damage · {}", source.label),
            "Applied bonus %; ranged build bonuses use the mean of their endpoints",
            scalar(source.pct),
        ));
    }
    calculation.push(CalculationStep::new(
        "Extra damage multiplier",
        format!("Target-condition damage pool × max(0, 1 + {}% subtree / 100); total damage has its own earlier stage", number(input.of_total_damage)),
        scalar(extra_mult),
    ));
    if finish != 1.0 {
        calculation.push(finish_step);
    }
    calculation.push(CalculationStep::new(
        "Enemy damage taken (break total)",
        format!(
            "{}% from this skill's subtree joins the elemental break sum (enemy buff 13); physical hits ignore it",
            number(damage_taken_pct)
        ),
        scalar(1.0 + damage_taken_pct / 100.0),
    ));
    stat_inputs(
        &mut calculation,
        input.stats,
        ["elemental_break", elemental_break_source],
    );
    calculation.push(CalculationStep::new(
        "Elemental Break %",
        format!(
            "{}% contribution to the combined Break multiplier (elemental hits only)",
            number(elemental_break_pct)
        ),
        scalar(elemental_break_pct),
    ));
    calculation.push(CalculationStep::new(
        "Element resistance Break %",
        format!(
            "{}% contribution to the combined Break multiplier; requires matching enemy condition",
            number(element_break_pct)
        ),
        scalar(element_break_pct),
    ));
    if physical_break_pct > 0.0 {
        stat_inputs(
            &mut calculation,
            input.stats,
            ["armor_break", "crushing_blow_armor_break"],
        );
        calculation.push(CalculationStep::new(
            "Physical Break %",
            format!(
                "{}% Armor Break (shared + subtree) + {}% Crushing Blow stacks; physical hits only",
                number(armor_break_pct),
                number(crushing_blow_pct)
            ),
            scalar(physical_break_pct),
        ));
    }
    calculation.push(CalculationStep::new(
        "Combined Break multiplier",
        format!("1 + ({}% Elemental Break + {}% matching typed Break + {}% Physical Break) / 100; the Break bonuses add", number(elemental_break_pct), number(element_break_pct), number(physical_break_pct)),
        scalar(combined_break_mult),
    ));
    calculation.extend(critical_break_step);
    calculation.push(CalculationStep::new(
        "Effective enemy resistance %",
        format!(
            "{}% configured resistance × (1 − {}% ignored / 100); ignore stops at 100%",
            number(enemy_res_pct),
            number(ignore_res_pct)
        ),
        scalar(eff_res_pct),
    ));
    calculation.push(CalculationStep::new(
        "Resistance multiplier",
        format!("1 − {}% / 100", number(eff_res_pct)),
        scalar(resistance_mult),
    ));
    calculation.push(CalculationStep::new(
        "Hit before rounding",
        format!(
            "floor({} generic damage × {} own subtree); then × {} target modifiers",
            range(before_subtree),
            range(subtree_mult),
            number(target_mult)
        ),
        (hit_min, hit_max),
    ));
    calculation.push(CalculationStep::new(
        "Hit damage",
        "Floor hit before rounding; one projectile",
        (hit_min.floor(), hit_max.floor()),
    ));
    stat_inputs(
        &mut calculation,
        input.stats,
        if is_spell {
            ["spell_crit_chance", "spell_crit_damage"]
        } else {
            ["crit_chance", "crit_damage"]
        },
    );
    if !is_spell {
        stat_inputs(
            &mut calculation,
            input.stats,
            ["crit_damage_more", "crit_damage_portion"],
        );
    }
    calculation.push(CalculationStep::new(
        "Critical damage multiplier",
        format!(
            "1 − {} share + {} share × (1 + {}% critical damage / 100)",
            number(crit_portion),
            number(crit_portion),
            number(crit.damage_pct)
        ),
        scalar(crit.on_crit_mult),
    ));
    calculation.push(CalculationStep::new(
        "Critical hit",
        format!(
            "floor({} unrounded hit × {})",
            range((hit_min, hit_max)),
            number(crit.on_crit_mult)
        ),
        (crit_min_f.floor(), crit_max_f.floor()),
    ));
    calculation.push(CalculationStep::new(
        "Average critical multiplier",
        format!(
            "1 + clamp({}%, 0, 95) / 100 × ({} critical multiplier − 1)",
            number(crit.chance),
            number(crit.on_crit_mult)
        ),
        scalar(crit.avg_mult),
    ));
    if takes_spell_nodes {
        stat_inputs(&mut calculation, input.stats, ["multicast_chance"]);
    }
    calculation.push(CalculationStep::new(
        "Multicast multiplier",
        format!(
            "1 + {}% / 100; repeats and entity-spawning skills cannot multicast",
            number(multicast_chance)
        ),
        scalar(multicast_mult),
    ));
    calculation.push(CalculationStep::new(
        "Projectiles",
        "Configured/base projectile count plus subtree modifiers; minimum 1",
        scalar(projectiles as f64),
    ));
    calculation.push(CalculationStep::new(
        "Expected projectiles per cast",
        format!(
            "{} ordinary + {} chance-weighted additional projectiles",
            projectiles,
            range(extra_projectiles)
        ),
        expected_projectiles,
    ));
    calculation.push(CalculationStep::new("Double damage expectation", "(1 + clamp(double damage chance, 0, 100) / 100) × (1 + clamp(element-only double damage chance, 0, 100) / 100); independent of critical hits", double_damage));
    calculation.push(CalculationStep::new(
        "Expected damage before critical hits",
        format!("{} generic damage × {} expected subtree × {} target modifiers × {} Critical Break adjustment; proc expectations are averaged before the final floor", range(before_subtree), range(expected_subtree_mult), number(target_mult), range(critical_break_average)),
        expected_hit,
    ));
    calculation.extend(flat.steps);
    calculation.push(CalculationStep::new(
        "Average damage per cast",
        format!(
            "floor(({} expected hit × {} average crit + {} average flat damage) × {} double damage expectation × {} multicast × {} projectiles)",
            range(expected_hit),
            number(crit.avg_mult),
            range(flat.average),
            range(double_damage),
            number(multicast_mult),
            range(expected_projectiles)
        ),
        (avg_min_f.floor(), avg_max_f.floor()),
    ));

    Some(SkillDamageBreakdown {
        raw_hit,
        calculation,
        effective_rank_min: eff_min,
        effective_rank_max: eff_max,
        base_min,
        base_max,
        flat_min,
        flat_max,
        synergy_min_pct: synergy_min,
        synergy_max_pct: synergy_max,
        skill_damage_min_pct: skill_dmg_min,
        skill_damage_max_pct: skill_dmg_max,
        extra_damage_pct: extra_pct,
        extra_damage_sources: extra_sources,
        crit_chance: crit.chance,
        crit_damage_pct: crit.damage_pct,
        crit_multiplier_avg: crit.avg_mult,
        multicast_chance_pct: multicast_chance,
        multicast_multiplier: multicast_mult,
        projectile_count: projectiles,
        elemental_break_pct,
        elemental_break_multiplier: elemental_break_mult,
        enemy_resistance_pct: enemy_res_pct,
        resistance_ignored_pct: ignore_res_pct,
        effective_resistance_pct: eff_res_pct,
        resistance_multiplier: resistance_mult,
        hit_min: hit_min.floor() as i64,
        hit_max: hit_max.floor() as i64,
        crit_min: crit_min_f.floor() as i64,
        crit_max: crit_max_f.floor() as i64,
        final_min: hit_min.floor() as i64,
        final_max: hit_max.floor() as i64,
        avg_min: avg_min_f.floor() as i64,
        avg_max: avg_max_f.floor() as i64,
    })
}

#[cfg(test)]
#[path = "damage_stage_tests.rs"]
mod stage_tests;

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(t: &[&str]) -> Vec<String> {
        t.iter().map(|s| s.to_string()).collect()
    }

    fn stats(pairs: &[(&str, f64)]) -> StatMap {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), (*v, *v)))
            .collect()
    }

    fn plain_skill() -> Skill {
        Skill {
            name: "Test Bolt".into(),
            tags: tags(&["Spell"]),
            damage_type: Some("lightning".into()),
            damage_formula: Some(crate::calc::skills::DamageFormula {
                base: 0.0,
                per_level: 100.0,
            }),
            ..Default::default()
        }
    }

    fn hit_max_with(of_total_damage: f64) -> i64 {
        let skill = plain_skill();
        let empty_stats = StatMap::new();
        let empty_attrs = AttrMap::new();
        let ranks = SkillRanks::new();
        let bonuses = ItemSkillBonuses::new();
        let conds = ConditionMap::new();
        let resists = ResistMap::new();
        let by_name = HashMap::new();
        let input = SkillInput {
            skill: &skill,
            allocated_rank: 1.0,
            attributes: &empty_attrs,
            stats: &empty_stats,
            skill_ranks_by_name: &ranks,
            item_skill_bonuses: &bonuses,
            enemy_conditions: &conds,
            enemy_resistances: &resists,
            skills_by_name: &by_name,
            projectile_count: 1,
            of_total_damage,
            scoped: &empty_stats,
            conversion_flat: 0.0,
            conversion_skill_damage_pct: 0.0,
        };
        compute_skill_damage(&input).expect("breakdown").hit_max
    }

    #[test]
    fn repeated_cast_uses_explicit_rank_for_unlearned_synergy_without_multicast() {
        let mut skill = plain_skill();
        skill.tags = vec!["Spell".into()];
        skill.damage_formula = Some(super::super::DamageFormula {
            base: 4.0,
            per_level: 18.0,
        });
        skill.bonus_sources = vec![
            BonusSource::SkillLevel {
                source: "unlearned".into(),
                stat: "fire_skill_damage".into(),
                value: 15.0,
            },
            BonusSource::AttributePoint {
                source: "Intelligence".into(),
                stat: "fire_skill_damage".into(),
                value: 10.0,
            },
        ];
        let attrs = AttrMap::from([("Intelligence".into(), (2.0, 2.0))]);
        let stats = StatMap::from([
            ("all_skills".into(), (100.0, 100.0)),
            ("multicast_chance".into(), (100.0, 100.0)),
        ]);
        let scoped = StatMap::from([("multicast_chance".into(), (100.0, 100.0))]);
        let input = SkillInput {
            skill: &skill,
            allocated_rank: 2.0,
            attributes: &attrs,
            stats: &stats,
            skill_ranks_by_name: &SkillRanks::new(),
            item_skill_bonuses: &ItemSkillBonuses::new(),
            enemy_conditions: &ConditionMap::new(),
            enemy_resistances: &ResistMap::new(),
            skills_by_name: &HashMap::new(),
            projectile_count: 1,
            of_total_damage: 0.0,
            scoped: &scoped,
            conversion_flat: 0.0,
            conversion_skill_damage_pct: 0.0,
        };
        let echo = compute_repeated_skill_damage_at_rank(&input, 3.0).unwrap();
        assert_eq!(
            (echo.effective_rank_min, echo.effective_rank_max),
            (3.0, 3.0)
        );
        assert_eq!(echo.base_max, 58.0);
        assert_eq!(echo.synergy_max_pct, 65.0); // 3 × 15 + 2 × 10
        assert_eq!(echo.multicast_multiplier, 1.0);
        assert_eq!(echo.avg_max, 94); // ceil(4 + 54 × 1.65)

        let ordinary = compute_skill_damage_at_rank(&input, 3.0).unwrap();
        assert_eq!(
            ordinary.synergy_max_pct, 20.0,
            "ordinary explicit-rank procs retain their own synergy semantics"
        );
        assert_eq!(ordinary.multicast_multiplier, 3.0);
    }

    struct Case {
        damage_type: &'static str,
        tags: Vec<String>,
        attack_kind: Option<super::super::AttackKind>,
        stats: StatMap,
        scoped: StatMap,
        conditions: ConditionMap,
        conversion_flat: f64,
        conversion_skill_damage_pct: f64,
    }

    impl Default for Case {
        fn default() -> Self {
            Case {
                damage_type: "lightning",
                tags: tags(&["Spell"]),
                attack_kind: None,
                stats: StatMap::new(),
                scoped: StatMap::new(),
                conditions: ConditionMap::new(),
                conversion_flat: 0.0,
                conversion_skill_damage_pct: 0.0,
            }
        }
    }

    fn breakdown(case: &Case) -> SkillDamageBreakdown {
        let mut skill = plain_skill();
        skill.damage_type = Some(case.damage_type.to_string());
        skill.tags = case.tags.clone();
        skill.attack_kind = case.attack_kind;
        let empty_attrs = AttrMap::new();
        let ranks = SkillRanks::new();
        let bonuses = ItemSkillBonuses::new();
        let resists = ResistMap::new();
        let by_name = HashMap::new();
        let input = SkillInput {
            skill: &skill,
            allocated_rank: 1.0,
            attributes: &empty_attrs,
            stats: &case.stats,
            skill_ranks_by_name: &ranks,
            item_skill_bonuses: &bonuses,
            enemy_conditions: &case.conditions,
            enemy_resistances: &resists,
            skills_by_name: &by_name,
            projectile_count: 1,
            of_total_damage: 0.0,
            scoped: &case.scoped,
            conversion_flat: case.conversion_flat,
            conversion_skill_damage_pct: case.conversion_skill_damage_pct,
        };
        compute_skill_damage(&input).expect("breakdown")
    }

    fn cond(active: &[&str]) -> ConditionMap {
        active.iter().map(|c| (c.to_string(), true)).collect()
    }

    fn hit_against(
        damage_type: &str,
        stats: &StatMap,
        scoped: &StatMap,
        resists: &ResistMap,
    ) -> i64 {
        let mut skill = plain_skill();
        skill.damage_type = Some(damage_type.to_string());
        let empty_attrs = AttrMap::new();
        let ranks = SkillRanks::new();
        let bonuses = ItemSkillBonuses::new();
        let conds = ConditionMap::new();
        let by_name = HashMap::new();
        let input = SkillInput {
            skill: &skill,
            allocated_rank: 1.0,
            attributes: &empty_attrs,
            stats,
            skill_ranks_by_name: &ranks,
            item_skill_bonuses: &bonuses,
            enemy_conditions: &conds,
            enemy_resistances: resists,
            skills_by_name: &by_name,
            projectile_count: 1,
            of_total_damage: 0.0,
            scoped,
            conversion_flat: 0.0,
            conversion_skill_damage_pct: 0.0,
        };
        compute_skill_damage(&input).expect("breakdown").hit_max
    }

    #[test]
    fn crushing_blow_breaks_physical_hits_after_resistance_only() {
        let none = StatMap::new();
        let crushed = StatMap::from([("crushing_blow_armor_break".to_string(), (90.0, 90.0))]);
        let open = ResistMap::new();
        assert_eq!(hit_against("physical", &crushed, &none, &open), 190);
        // Multiplies with resistance: 100 × (1 − 50%) × (1 + 90%).
        let resists = ResistMap::from([("physical".to_string(), 50.0)]);
        assert_eq!(hit_against("physical", &crushed, &none, &resists), 95);
        assert_eq!(hit_against("fire", &crushed, &none, &open), 100);
        // One sum with Armor Break and subtree Sundering Strikes.
        let summed = StatMap::from([
            ("armor_break".to_string(), (20.0, 20.0)),
            ("crushing_blow_armor_break".to_string(), (50.0, 50.0)),
        ]);
        let sundering = StatMap::from([("armor_break".to_string(), (20.0, 20.0))]);
        assert_eq!(hit_against("physical", &summed, &sundering, &open), 190);
    }

    #[test]
    fn element_break_needs_the_matching_enemy_toggle() {
        let off = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("fire_break", 100.0)]),
            ..Default::default()
        });
        assert_eq!(off.hit_max, 100);
        let on = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("fire_break", 100.0)]),
            conditions: cond(&["fire_break"]),
            ..Default::default()
        });
        assert_eq!(on.hit_max, 200);
    }

    #[test]
    fn critical_break_changes_only_the_matching_break_average() {
        for element in ELEMENTS {
            let key = format!("{element}_break");
            let mut case = Case {
                damage_type: element,
                stats: stats(&[
                    (&key, 100.0),
                    (&format!("{element}_break_crit_chance"), 15.0),
                    (&format!("{element}_break_crit_damage"), 25.0),
                ]),
                ..Default::default()
            };
            let off = breakdown(&case);
            assert_eq!((off.hit_max, off.avg_max), (100, 100));
            case.conditions.insert(key, true);
            let on = breakdown(&case);
            // 100 base + 100 Break + 100 Break × 15% chance × 25% damage.
            assert_eq!((on.hit_max, on.avg_max), (200, 203));
            case.stats.insert("elemental_break".into(), (50.0, 50.0));
            let both = breakdown(&case);
            // Universal Break does not gain typed Critical Break's bonus.
            assert_eq!((both.hit_max, both.avg_max), (250, 253));
            case.stats.remove("elemental_break");
            case.stats
                .insert("spell_crit_chance".into(), (100.0, 100.0));
            case.stats
                .insert("spell_crit_damage".into(), (100.0, 100.0));
            let ordinary_crit = breakdown(&case);
            assert_eq!(ordinary_crit.hit_max, 200);
            assert!(ordinary_crit.avg_max > on.avg_max);
            case.stats.remove(&format!("{element}_break_crit_chance"));
            case.scoped
                .insert(format!("{element}_break_crit_chance"), (100.0, 150.0));
            let always = breakdown(&case);
            // Independent ordinary crit and Critical Break multiply once.
            assert_eq!(always.avg_max, (225.0 * always.crit_multiplier_avg) as i64);
            case.damage_type = "physical";
            let physical = breakdown(&case);
            assert_eq!(physical.hit_max, 100);
        }
    }

    #[test]
    fn element_break_only_applies_to_its_own_element() {
        let cold = breakdown(&Case {
            damage_type: "cold",
            stats: stats(&[("fire_break", 100.0)]),
            conditions: cond(&["fire_break"]),
            ..Default::default()
        });
        assert_eq!(cold.hit_max, 100);
    }

    #[test]
    fn lightning_break_from_the_subtree_reaches_the_hit() {
        // Regression: lightning_break is skillScoped, so before E3 the subtree
        // value was dropped on the floor.
        let scoped_only = breakdown(&Case {
            scoped: stats(&[("lightning_break", 150.0)]),
            conditions: cond(&["lightning_break"]),
            ..Default::default()
        });
        assert_eq!(scoped_only.hit_max, 250);
    }

    #[test]
    fn enemy_damage_taken_increased_multiplies_the_hit() {
        let out = breakdown(&Case {
            scoped: stats(&[("enemy_damage_taken_increased", 25.0)]),
            ..Default::default()
        });
        assert_eq!(out.hit_max, 125);
    }

    #[test]
    fn subtree_multicast_applies_to_a_non_spell_skill() {
        let shared = breakdown(&Case {
            tags: tags(&["Active"]),
            stats: stats(&[("multicast_chance", 50.0)]),
            ..Default::default()
        });
        assert_eq!(shared.multicast_chance_pct, 0.0, "shared stays Spell-gated");
        let scoped = breakdown(&Case {
            tags: tags(&["Active"]),
            scoped: stats(&[("multicast_chance", 50.0)]),
            ..Default::default()
        });
        assert_eq!(scoped.multicast_chance_pct, 50.0);
        assert_eq!(scoped.avg_max, 150);
    }

    #[test]
    fn conversions_land_in_the_flat_and_skill_damage_slots() {
        let flat = breakdown(&Case {
            conversion_flat: 100.0,
            ..Default::default()
        });
        assert_eq!(flat.flat_max, 100.0);
        assert_eq!(flat.hit_max, 200);
        let pct = breakdown(&Case {
            conversion_skill_damage_pct: 50.0,
            ..Default::default()
        });
        assert_eq!(pct.skill_damage_max_pct, 50.0);
        assert_eq!(pct.hit_max, 150);
    }

    #[test]
    fn of_total_damage_multiplies_the_hit() {
        let base = hit_max_with(0.0);
        assert_eq!(base, 100);
        // 150% of total damage → 2.5× the hit.
        assert_eq!(hit_max_with(150.0), 250);
    }

    #[test]
    fn ranged_double_damage_preserves_spell_hit_and_average_bounds() {
        let result = breakdown(&Case {
            stats: StatMap::from([("double_damage_chance".into(), (0.0, 50.0))]),
            scoped: StatMap::from([("double_damage_chance".into(), (0.0, 50.0))]),
            ..Default::default()
        });
        assert_eq!((result.hit_min, result.hit_max), (100, 100));
        assert_eq!((result.avg_min, result.avg_max), (100, 200));
        assert_eq!(result.projectile_count, 1);
        assert_eq!(
            result
                .calculation()
                .iter()
                .find(|s| s.label() == "Double damage expectation")
                .unwrap()
                .value(),
            (1.0, 2.0)
        );
    }

    #[test]
    fn negative_of_total_damage_reduces_the_hit_and_stops_at_zero() {
        assert_eq!(hit_max_with(-50.0), 50);
        assert_eq!(hit_max_with(-100.0), 0);
        assert_eq!(hit_max_with(-150.0), 0);
    }

    // Weakening Precision converts 75% of Frost Sunder's cold hit into damage
    // that can crit; without it an attack's elemental member never crits.
    #[test]
    fn crit_damage_portion_lets_an_attacks_elemental_member_crit() {
        let crit = stats(&[("crit_chance", 100.0), ("crit_damage", 100.0)]);
        let case = |scoped: StatMap| Case {
            damage_type: "cold",
            tags: tags(&["Attack", "Melee"]),
            attack_kind: Some(super::super::AttackKind::Attack),
            stats: crit.clone(),
            scoped,
            ..Default::default()
        };
        let none = breakdown(&case(StatMap::new()));
        assert_eq!(none.crit_multiplier_avg, 1.0, "no portion, no crit");
        assert_eq!(none.crit_chance, 0.0);

        let converted = breakdown(&case(stats(&[("crit_damage_portion", 75.0)])));
        // crit chance caps at 95%, so the doubling averages 1.95 on 75% of the hit.
        assert!(
            (converted.crit_multiplier_avg - 1.7125).abs() < 1e-9,
            "got {}",
            converted.crit_multiplier_avg
        );
        assert_eq!(converted.crit_chance, 100.0);
    }

    #[test]
    fn crit_pool_follows_damage_type_not_spell_tag() {
        let pools = stats(&[
            ("crit_chance", 50.0),
            ("crit_damage", 100.0),
            ("spell_crit_chance", 10.0),
            ("spell_crit_damage", 200.0),
        ]);
        let case = |damage_type: &'static str, tags_: &[&str]| Case {
            damage_type,
            tags: tags(tags_),
            stats: pools.clone(),
            ..Default::default()
        };
        let fire_nonspell = breakdown(&case("fire", &["Cast", "Projectile"]));
        assert_eq!(fire_nonspell.crit_chance, 10.0);
        let physical_spell = breakdown(&case("physical", &["Spell", "Projectile"]));
        assert_eq!(physical_spell.crit_chance, 50.0);
    }

    #[test]
    fn guardian_damage_is_a_percent_of_guardian_skills_alone() {
        let b = breakdown(&Case {
            tags: tags(&["Spell", "Guardian"]),
            stats: stats(&[("guardian_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!((b.flat_max, b.hit_max), (0.0, 150));
        let plain = breakdown(&Case {
            stats: stats(&[("guardian_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!(plain.hit_max, 100);
    }

    // LoadMonsterBreaks returns separate fractions; CalculateEndDamage adds
    // them before multiplying damage. 100 base × (1 + .5 + .5) = 200.
    #[test]
    fn element_break_and_elemental_break_add_before_multiplying_damage() {
        let both = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("elemental_break", 50.0), ("fire_break", 50.0)]),
            conditions: cond(&["fire_break"]),
            ..Default::default()
        });
        assert_eq!(both.elemental_break_pct, 50.0);
        assert_eq!(both.hit_max, 200);
        let elemental_only = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("elemental_break", 50.0)]),
            conditions: cond(&["fire_break"]),
            ..Default::default()
        });
        assert_eq!(elemental_only.hit_max, 150);
    }

    #[test]
    fn tag_skills_bonus_requires_the_matching_tag() {
        let s = stats(&[("projectile_skills", 4.0), ("sentry_skills", 3.0)]);
        let mut skill = Skill {
            name: "Test Throw".to_string(),
            tags: tags(&["Active", "Projectile"]),
            damage_type: Some("physical".to_string()),
            ..Default::default()
        };
        assert_eq!(tag_skills_bonus(&s, &skill), (4.0, 4.0));
        skill.tags = tags(&["Active", "Projectile", "Sentry"]);
        assert_eq!(tag_skills_bonus(&s, &skill), (7.0, 7.0), "tag keys stack");
        skill.tags = tags(&["Active", "Spell"]);
        assert_eq!(tag_skills_bonus(&s, &skill), (0.0, 0.0));
    }

    // Magic Skill Damage keys off the damage type, not the tags: an attack
    // skill's elemental member counts like any other elemental hit.
    #[test]
    fn magic_skill_damage_follows_the_damage_type_not_the_tags() {
        for key in ["magic_skill_damage", "flat_magic_skill_damage"] {
            let attack_tags = tags(&["Attack", "Melee"]);
            let cold_baseline = breakdown(&Case {
                damage_type: "cold",
                tags: attack_tags.clone(),
                ..Default::default()
            });
            let cold = breakdown(&Case {
                damage_type: "cold",
                tags: attack_tags.clone(),
                stats: stats(&[(key, 100.0)]),
                ..Default::default()
            });
            assert!(
                cold.hit_max > cold_baseline.hit_max,
                "{key} must reach an attack skill's elemental member"
            );

            let phys_baseline = breakdown(&Case {
                damage_type: "physical",
                tags: attack_tags.clone(),
                ..Default::default()
            });
            let phys = breakdown(&Case {
                damage_type: "physical",
                tags: attack_tags,
                stats: stats(&[(key, 100.0)]),
                ..Default::default()
            });
            assert_eq!(
                phys.hit_max, phys_baseline.hit_max,
                "{key} must stay off a physical hit"
            );
        }
    }

    // Crit belongs to the weapon swing; the elemental member an attack skill
    // adds on top of it never crits.
    #[test]
    fn attack_skills_do_not_crit_on_their_elemental_member() {
        let spell = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("spell_crit_chance", 50.0), ("spell_crit_damage", 100.0)]),
            ..Default::default()
        });
        assert!(
            spell.crit_multiplier_avg > 1.0,
            "a plain spell must still crit, got {}",
            spell.crit_multiplier_avg
        );

        let attack = breakdown(&Case {
            damage_type: "fire",
            tags: tags(&["Attack", "Melee"]),
            attack_kind: Some(super::super::AttackKind::Attack),
            stats: stats(&[("crit_chance", 50.0), ("crit_damage", 100.0)]),
            ..Default::default()
        });
        assert_eq!(
            attack.crit_multiplier_avg, 1.0,
            "elemental member must not crit"
        );
        assert_eq!(attack.crit_chance, 0.0);
        assert_eq!(attack.avg_max, attack.hit_max);
    }

    #[test]
    fn flat_magic_skill_damage_is_a_flat_for_every_element_but_physical() {
        let fire = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("flat_magic_skill_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!(fire.flat_max, 50.0);
        assert_eq!(fire.hit_max, 150);
        let physical = breakdown(&Case {
            damage_type: "physical",
            stats: stats(&[("flat_magic_skill_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!(physical.flat_max, 0.0);
        assert_eq!(physical.hit_max, 100);
    }

    #[test]
    fn flat_elemental_skill_damage_skips_physical() {
        let fire = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("flat_elemental_skill_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!(fire.flat_max, 50.0);
        let physical = breakdown(&Case {
            damage_type: "physical",
            stats: stats(&[("flat_elemental_skill_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!(physical.flat_max, 0.0);
        assert_eq!(physical.hit_max, 100);
    }

    #[test]
    fn magic_skill_damage_shares_one_bracket_with_the_element_and_skips_physical() {
        let fire = breakdown(&Case {
            damage_type: "fire",
            stats: stats(&[("magic_skill_damage", 50.0), ("fire_skill_damage", 50.0)]),
            ..Default::default()
        });
        assert_eq!(fire.skill_damage_max_pct, 100.0, "one additive bracket");
        assert_eq!(fire.hit_max, 200);
        let physical = breakdown(&Case {
            damage_type: "physical",
            stats: stats(&[
                ("magic_skill_damage", 50.0),
                ("magic_skill_damage_more", 50.0),
            ]),
            ..Default::default()
        });
        assert_eq!(physical.skill_damage_max_pct, 0.0);
        assert_eq!(physical.hit_max, 100);
    }

    #[test]
    fn aggregated_ignore_all_counts_once_in_elemental_damage_up_to_100() {
        use crate::calc::stats::{
            apply_stat_fan_outs, compute_final_stats, push_source, SourceContribution, SourceMap,
            SourceType,
        };
        for all in [10., 110.] {
            let mut sources = SourceMap::new();
            for (key, amount) in [("ignore_all_res", all), ("ignore_cold_res", 20.)] {
                push_source(
                    &mut sources,
                    key,
                    SourceContribution {
                        label: "test item".into(),
                        source_type: SourceType::Item,
                        value: (amount, amount),
                        forge: None,
                    },
                );
            }
            apply_stat_fan_outs(&mut sources);
            let stats = compute_final_stats(&sources);
            for damage_type in ["fire", "cold", "lightning", "poison", "arcane", "physical"] {
                let result = breakdown(&Case {
                    damage_type,
                    stats: stats.clone(),
                    ..Default::default()
                });
                let expected = match damage_type {
                    "physical" => 0.,
                    "cold" => (all + 20.).min(100.),
                    _ => all.min(100.),
                };
                assert_eq!(result.resistance_ignored_pct, expected, "{damage_type}");
            }
        }
    }

    #[test]
    fn item_implicit_enemy_resist_keys_count_as_pierce() {
        let cold = breakdown(&Case {
            damage_type: "cold",
            stats: stats(&[
                ("ignore_cold_res", 20.0),
                ("enemy_cold_resist", 30.0),
                ("enemy_all_resist", 10.0),
            ]),
            ..Default::default()
        });
        assert_eq!(cold.resistance_ignored_pct, 60.0);
        let physical = breakdown(&Case {
            damage_type: "physical",
            stats: stats(&[("enemy_all_resist", 10.0)]),
            ..Default::default()
        });
        assert_eq!(physical.resistance_ignored_pct, 0.0);
    }
    #[test]
    fn explanation_keeps_total_extra_crit_and_conversion_stages_reconcilable() {
        let d = breakdown(&Case {
            stats: stats(&[
                ("lightning_skill_damage", 50.0),
                ("lightning_skill_damage_more", 100.0),
                ("extra_damage_burning", 20.0),
                ("extra_damage_poisoned", 30.0),
                ("spell_crit_chance", 100.0),
                ("spell_crit_damage", 100.0),
                ("multicast_chance", 50.0),
            ]),
            conditions: cond(&["burning", "poisoned"]),
            conversion_flat: 20.0,
            ..Default::default()
        });
        let step = |label| {
            d.calculation()
                .iter()
                .find(|step| step.label() == label)
                .unwrap()
        };
        assert_eq!(
            step("Increased skill damage multiplier").value(),
            (2.0, 2.0)
        );
        assert_eq!(step("Extra damage multiplier").value(), (1.5, 1.5));
        assert_eq!(step("Average critical multiplier").value(), (2.0, 2.0));
        assert_eq!(step("Hit before rounding").value(), (360.0, 360.0));
        assert_eq!(
            step("Average damage per cast").value(),
            (d.avg_min as f64, d.avg_max as f64)
        );
        assert!(d
            .calculation()
            .iter()
            .any(|step| step.stat_key() == Some("lightning_skill_damage_more")));
        assert!(serde_json::to_value(&d)
            .unwrap()
            .get("calculation")
            .is_none());
    }
}
