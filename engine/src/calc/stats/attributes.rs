use super::*;

const ELEMS: [&str; 5] = [
    "fire_resistance",
    "cold_resistance",
    "lightning_resistance",
    "poison_resistance",
    "arcane_resistance",
];

// (item display key, target key, label, target is an attribute → attr_sources)
const MAP: [(&str, &str, &str, bool); 14] = [
    (
        "mana_based_on_level",
        "mana",
        "Mana (Based on Level)",
        false,
    ),
    (
        "life_based_on_level",
        "life",
        "Life (Based on Level)",
        false,
    ),
    (
        "damage_based_on_level",
        "additive_physical_damage",
        "Damage (Based on Level)",
        false,
    ),
    (
        "enhanced_damage_based_on_level",
        "enhanced_damage",
        "Enhanced Damage (Based on Level)",
        false,
    ),
    (
        "defense_based_on_level",
        "defense",
        "Defense (Based on Level)",
        false,
    ),
    // That of an item raises the item; this is left for jewels in the tree.
    (
        "enhanced_defense_based_on_level",
        "enhanced_defense",
        "Enhanced Defense (Based on Level)",
        false,
    ),
    (
        "magic_find_based_on_level",
        "magic_find",
        "Magic Find (Based on Level)",
        false,
    ),
    (
        "attack_rating_based_on_level",
        "attack_rating",
        "Attack Rating (Based on Level)",
        false,
    ),
    (
        "strength_based_on_level",
        "strength",
        "Strength (Based on Level)",
        true,
    ),
    (
        "dexterity_based_on_level",
        "dexterity",
        "Dexterity (Based on Level)",
        true,
    ),
    (
        "vitality_based_on_level",
        "vitality",
        "Vitality (Based on Level)",
        true,
    ),
    (
        "energy_based_on_level",
        "energy",
        "Energy (Based on Level)",
        true,
    ),
    (
        "intelligence_based_on_level",
        "intelligence",
        "Intelligence (Based on Level)",
        true,
    ),
    (
        "armor_based_on_level",
        "armor",
        "Armor (Based on Level)",
        true,
    ),
];

// ---------- base attributes + class baseline + per-level ----------

// Seeds attribute sources: default base + class base + allocated points.
// Runs FIRST so later stages can derive from totalled attributes.
pub fn apply_base_attributes(
    class_id: Option<&str>,
    allocated_attrs: &HashMap<String, u32>,
    attr_sources: &mut SourceMap,
) {
    let cfg = data::game_config();
    let cls = class_id.and_then(data::get_class);
    let class_name = cls
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "Class".to_string());

    for attr in cfg.attributes.iter() {
        let default_base = cfg
            .default_base_attributes
            .as_ref()
            .and_then(|m| m.get(&attr.key))
            .copied()
            .unwrap_or(0.0);
        if default_base != 0.0 {
            push_source(
                attr_sources,
                &attr.key,
                SourceContribution {
                    label: "Base character".to_string(),
                    source_type: SourceType::Class,
                    value: (default_base, default_base),
                    forge: None,
                },
            );
        }
        let class_base = cls
            .and_then(|c| c.base_attributes.get(&attr.key))
            .copied()
            .unwrap_or(0.0);
        if class_base != 0.0 {
            push_source(
                attr_sources,
                &attr.key,
                SourceContribution {
                    label: format!("{class_name} base"),
                    source_type: SourceType::Class,
                    value: (class_base, class_base),
                    forge: None,
                },
            );
        }
        let added = allocated_attrs.get(&attr.key).copied().unwrap_or(0);
        if added > 0 {
            push_source(
                attr_sources,
                &attr.key,
                SourceContribution {
                    label: "Allocated points".to_string(),
                    source_type: SourceType::Allocated,
                    value: (added as f64, added as f64),
                    forge: None,
                },
            );
        }
    }
}

// ---------- difficulty ----------

// Higher difficulties cut every resistance; the penalty rides `all_resistances`
// so it fans out per element and feeds the negative-resist conversions.
pub fn apply_difficulty_penalty(difficulty: Option<&str>, stat_sources: &mut SourceMap) {
    let Some(def) = data::get_difficulty(difficulty) else {
        return;
    };
    if def.resist_penalty == 0.0 {
        return;
    }
    push_source(
        stat_sources,
        "all_resistances",
        SourceContribution {
            label: format!("{} difficulty", def.name),
            source_type: SourceType::Custom,
            value: (def.resist_penalty, def.resist_penalty),
            forge: None,
        },
    );
}

// ---------- class baseline + per-level ----------

pub fn apply_class_baseline(
    class_id: Option<&str>,
    level: u32,
    weapon_has_attack_speed: bool,
    stat_sources: &mut SourceMap,
) {
    let cfg = data::game_config();
    let cls = class_id.and_then(data::get_class);
    let class_name = cls
        .map(|c| c.name.clone())
        .unwrap_or_else(|| "Class".to_string());

    if let Some(defaults) = cfg.default_base_stats.as_ref() {
        for (stat_key, &value) in defaults.iter() {
            if value == 0.0 {
                continue;
            }
            if stat_key == "attacks_per_second" && weapon_has_attack_speed {
                continue;
            }
            push_source(
                stat_sources,
                stat_key,
                SourceContribution {
                    label: "Base character".to_string(),
                    source_type: SourceType::Class,
                    value: (value, value),
                    forge: None,
                },
            );
        }
    }

    if let Some(cls) = cls {
        for (stat_key, &value) in cls.base_stats.iter() {
            if value == 0.0 {
                continue;
            }
            push_source(
                stat_sources,
                stat_key,
                SourceContribution {
                    label: format!("{class_name} base"),
                    source_type: SourceType::Class,
                    value: (value, value),
                    forge: None,
                },
            );
        }
        for (stat_key, &per_level) in cls.stats_per_level.iter() {
            let total = per_level * level as f64;
            if total == 0.0 {
                continue;
            }
            push_source(
                stat_sources,
                stat_key,
                SourceContribution {
                    label: format!("Per level × {level}"),
                    source_type: SourceType::Level,
                    value: (total, total),
                    forge: None,
                },
            );
        }
    }
}

// ---------- attribute pipelines ----------

// "+X% of your Light Radius Added as Increased All Attributes". Runs before
// the attribute passes, so it mirrors the multiplier pass by hand instead of
// waiting for the finalized light radius total.
pub fn apply_light_radius_to_attributes(stat_sources: &mut SourceMap) {
    let rate = sum_ranged_from_map(stat_sources, "light_radius_to_attributes");
    if is_zero(rate) {
        return;
    }
    let flat = sum_ranged_from_map(stat_sources, "light_radius");
    let pct = sum_ranged_from_map(stat_sources, "light_radius_pct");
    let points = (
        (flat.0 * (1.0 + pct.0 / 100.0)).floor(),
        (flat.1 * (1.0 + pct.1 / 100.0)).floor(),
    );
    push_source(
        stat_sources,
        "increased_all_attributes",
        SourceContribution {
            label: "Increased All Attributes (per Light Radius)".to_string(),
            source_type: SourceType::Tree,
            value: (points.0 * rate.0 / 100.0, points.1 * rate.1 / 100.0),
            forge: None,
        },
    );
}

pub fn apply_increased_all_attributes(attr_sources: &mut SourceMap, stat_sources: &SourceMap) {
    let pct_sources = match stat_sources.get("increased_all_attributes") {
        Some(list) if !list.is_empty() => list.clone(),
        _ => return,
    };
    let cfg = data::game_config();
    for attr in cfg.attributes.iter() {
        let flat_sum = sum_contributions(
            attr_sources
                .get(&attr.key)
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
        );
        for pct_src in pct_sources.iter() {
            let bonus_min = (flat_sum.0 * pct_src.value.0 / 100.0).floor();
            let bonus_max = (flat_sum.1 * pct_src.value.1 / 100.0).floor();
            if bonus_min == 0.0 && bonus_max == 0.0 {
                continue;
            }
            push_source(
                attr_sources,
                &attr.key,
                SourceContribution {
                    label: pct_src.label.clone(),
                    source_type: pct_src.source_type,
                    value: (bonus_min, bonus_max),
                    forge: None,
                },
            );
        }
    }
}

// Per-attribute `increased_X` + `increased_X_more` compounded as a delta.
// Hardcoded SourceType::Tree: these typically come from the tree.
pub fn apply_increased_per_attribute(attr_sources: &mut SourceMap, stat_sources: &SourceMap) {
    let cfg = data::game_config();
    for attr in cfg.attributes.iter() {
        let add_key = format!("increased_{}", attr.key);
        let more_key = format!("increased_{}_more", attr.key);
        let empty: Vec<SourceContribution> = Vec::new();
        let add_list = stat_sources.get(&add_key).unwrap_or(&empty);
        let more_list = stat_sources.get(&more_key).unwrap_or(&empty);
        if add_list.is_empty() && more_list.is_empty() {
            continue;
        }
        let flat_sum = sum_contributions(
            attr_sources
                .get(&attr.key)
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
        );
        if is_zero(flat_sum) {
            continue;
        }
        let add_sum = sum_contributions(add_list);
        let more_sum = sum_contributions(more_list);
        let final_min =
            (flat_sum.0 * (1.0 + add_sum.0 / 100.0) * (1.0 + more_sum.0 / 100.0)).floor();
        let final_max =
            (flat_sum.1 * (1.0 + add_sum.1 / 100.0) * (1.0 + more_sum.1 / 100.0)).floor();
        let bonus_min = final_min - flat_sum.0;
        let bonus_max = final_max - flat_sum.1;
        if bonus_min == 0.0 && bonus_max == 0.0 {
            continue;
        }
        let mut label_parts: Vec<String> = Vec::new();
        if add_sum.0 != 0.0 || add_sum.1 != 0.0 {
            if add_sum.0 == add_sum.1 {
                label_parts.push(format!("+{}%", add_sum.0));
            } else {
                label_parts.push(format!("+{}-{}%", add_sum.0, add_sum.1));
            }
        }
        if more_sum.0 != 0.0 || more_sum.1 != 0.0 {
            if more_sum.0 == more_sum.1 {
                label_parts.push(format!("Total +{}%", more_sum.0));
            } else {
                label_parts.push(format!("Total +{}-{}%", more_sum.0, more_sum.1));
            }
        }
        push_source(
            attr_sources,
            &attr.key,
            SourceContribution {
                label: format!("Increased {} ({})", attr.name, label_parts.join(", ")),
                source_type: SourceType::Tree,
                value: (bonus_min, bonus_max),
                forge: None,
            },
        );
    }
}

// (attribute → stat → per_point) scaling from default + class config.
pub fn apply_stats_per_attribute(
    class_id: Option<&str>,
    attr_sources: &SourceMap,
    stat_sources: &mut SourceMap,
) {
    let cfg = data::game_config();
    let cls = class_id.and_then(data::get_class);

    let mut maps: Vec<&HashMap<String, HashMap<String, f64>>> = Vec::new();
    if let Some(m) = cfg.default_stats_per_attribute.as_ref() {
        maps.push(m);
    }
    if let Some(cls) = cls {
        maps.push(&cls.stats_per_attribute);
    }
    if maps.is_empty() {
        return;
    }

    let mut totals: HashMap<String, Ranged> = HashMap::new();
    for attr in cfg.attributes.iter() {
        let sum = sum_contributions(
            attr_sources
                .get(&attr.key)
                .map(|v| v.as_slice())
                .unwrap_or(&[]),
        );
        totals.insert(attr.key.clone(), sum);
    }

    for map in maps {
        for (attr_key, stats_map) in map.iter() {
            let attr_val = totals.get(attr_key).copied().unwrap_or((0.0, 0.0));
            let attr_name = cfg
                .attributes
                .iter()
                .find(|a| &a.key == attr_key)
                .map(|a| a.name.clone())
                .unwrap_or_else(|| attr_key.clone());
            for (stat_key, &per_point) in stats_map.iter() {
                let value = (attr_val.0 * per_point, attr_val.1 * per_point);
                if is_zero(value) {
                    continue;
                }
                push_source(
                    stat_sources,
                    stat_key,
                    SourceContribution {
                        label: format!("From {attr_name}"),
                        source_type: SourceType::Attribute,
                        value,
                        forge: None,
                    },
                );
            }
        }
    }
}

// SkillSpec → SubskillOwner adapter (keeps subskill module decoupled from data).
pub(crate) fn skill_spec_to_subskill_owner(
    skill: &crate::calc::types::SkillSpec,
) -> crate::calc::subskill::SubskillOwner {
    use crate::calc::subskill::{
        AppliedStateSpec, SubskillEffect, SubskillNode, SubskillOwner, SubskillProc,
    };
    use crate::calc::types::{AppliedStateValue, StatMap, SubskillEffectSpec, SubskillNodeSpec};

    let element_damage = format!(
        "{}_skill_damage",
        skill.damage_type.as_deref().unwrap_or_default()
    );
    // A triggered buff carries its node's shared stats; the skill-scoped ones are the skill's own.
    let effect = |sub: &SubskillNodeSpec, e: &SubskillEffectSpec| {
        let kept = |map: &Option<StatMap>| -> StatMap {
            (map.iter().flatten())
                .filter(|(key, _)| !sub.owns_damage() || **key != element_damage)
                .filter(|(key, _)| sub.triggered_buff.is_none() || is_skill_scoped(key))
                .map(|(key, value)| (key.clone(), *value))
                .collect()
        };
        SubskillEffect {
            base: kept(&e.base),
            per_rank: kept(&e.per_rank),
        }
    };
    let subskills = skill
        .subskills
        .as_ref()
        .map(|list| {
            list.iter()
                .map(|sub| SubskillNode {
                    id: sub.id.clone(),
                    effects: sub.effects.as_ref().map(|e| effect(sub, e)),
                    local: sub.local,
                    proc: sub.proc.as_ref().map(|p| SubskillProc {
                        trigger: p.trigger.clone(),
                        chance_base: p.chance.base.unwrap_or(0.0),
                        chance_per_rank: p.chance.per_rank.unwrap_or(0.0),
                        duration: p.duration,
                        raises: p.raises.clone(),
                        effects: p.effects.as_ref().map(|e| effect(sub, e)),
                        applies_states: p
                            .applies_states
                            .as_ref()
                            .map(|states| {
                                states
                                    .iter()
                                    .map(|s| match s {
                                        AppliedStateValue::Name(n) => {
                                            AppliedStateSpec::Name(n.clone())
                                        }
                                        AppliedStateValue::Full {
                                            state,
                                            amount,
                                            multiplies,
                                            ..
                                        } => AppliedStateSpec::Full {
                                            state: state.clone(),
                                            amount: amount.clone(),
                                            multiplies: *multiplies,
                                        },
                                    })
                                    .collect()
                            })
                            .unwrap_or_default(),
                    }),
                })
                .collect()
        })
        .unwrap_or_default();
    SubskillOwner {
        id: skill.id.clone(),
        subskills,
    }
}

// A subskill only buffs its owning skill, so only the main skill's shared keys
// reach the stat map; the rest are returned for per-skill views.
pub fn apply_subskill_aggregation(
    class_id: Option<&str>,
    main_skill_id: Option<&str>,
    subskill_ranks: &HashMap<String, u32>,
    enemy_conditions: Option<&HashMap<String, bool>>,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
    weapon_kind: &str,
) -> HashMap<String, SubtreeAgg> {
    let mut out: HashMap<String, SubtreeAgg> = HashMap::new();
    let Some(class_id) = class_id else {
        return out;
    };
    for skill in data::get_skills_by_class(class_id).iter() {
        if skill.subskills.as_ref().is_none_or(|s| s.is_empty()) {
            continue;
        }
        let mut owner = skill_spec_to_subskill_owner(skill);
        // These Amazon nodes explicitly require the equipped weapon class.
        // Dropping the whole node also gates its range/count alongside damage.
        if class_id == "amazon" {
            owner
                .subskills
                .retain(|node| node_weapon_ok(&skill.id, &node.id, weapon_kind));
        }
        let uses = main_skill_use_rate()
            .filter(|_| Some(skill.id.as_str()) == main_skill_id)
            .map(|rate| rate.1);
        let owner = at_use_uptimes(owner, subskill_ranks, uses);
        let (local, shared): (Vec<_>, Vec<_>) =
            owner.subskills.into_iter().partition(|node| node.local);
        let mut entry = SubtreeAgg::default();
        for (subskills, local) in [(shared, false), (local, true)] {
            let agg = crate::calc::subskill::aggregate_subskill_stats(
                &crate::calc::subskill::SubskillOwner {
                    id: owner.id.clone(),
                    subskills,
                },
                subskill_ranks,
                enemy_conditions,
            );
            for (key, &value) in agg.stats.iter() {
                // Blender's microblades have their own damage calculation and
                // Blood Thirst grants temporary stacks, not permanent base stats.
                let value = if skill.id == "blender" {
                    value - agg.proc_stats.get(key).copied().unwrap_or(0.0)
                } else {
                    value
                };
                // A form's own values already hold what these nodes add.
                let raises_form = (skill.form_raises().into_iter().flatten()).any(|r| r.1 == key);
                if value == 0.0 || raises_form {
                    continue;
                }
                let target = if local || is_skill_scoped(key) {
                    &mut entry.scoped
                } else {
                    &mut entry.shared
                };
                let total = target.entry(key.clone()).or_insert((0.0, 0.0));
                *total = (total.0 + value, total.1 + value);
            }
        }
        if Some(skill.id.as_str()) == main_skill_id {
            let label = format!("{} subtree", skill.name);
            for (key, &value) in entry.shared.iter() {
                apply_contribution(
                    attr_sources,
                    stat_sources,
                    key,
                    value,
                    label.clone(),
                    SourceType::Subskill,
                    None,
                );
            }
        }
        out.insert(skill.id.clone(), entry);
    }
    out
}

pub(crate) fn is_skill_scoped(key: &str) -> bool {
    stat_def(key).is_some_and(|d| d.skill_scoped.unwrap_or(false))
}

/// `owner` with the effects of each node whose use rolls a timed state held at that state's uptime
/// over `uses_per_sec` main-skill uses a second: none before the rate is known.
fn at_use_uptimes(
    owner: crate::calc::subskill::SubskillOwner,
    ranks: &HashMap<String, u32>,
    uses_per_sec: Option<f64>,
) -> crate::calc::subskill::SubskillOwner {
    use crate::calc::subskill::{subskill_key, use_roll_uptime, SubskillEffect, SubskillNode};
    let scaled = |map: HashMap<String, f64>, factor: f64| -> HashMap<String, f64> {
        map.into_iter().map(|(k, v)| (k, v * factor)).collect()
    };
    let id = owner.id;
    let subskills = owner
        .subskills
        .into_iter()
        .map(|node| {
            let rank = f64::from(
                ranks
                    .get(&subskill_key(&id, &node.id))
                    .copied()
                    .unwrap_or(0),
            );
            let roll = (node.proc.as_ref())
                .filter(|proc| proc.rolls_once_a_use())
                .and_then(|proc| {
                    Some((
                        proc.chance_base + proc.chance_per_rank * rank,
                        proc.duration?,
                    ))
                });
            let Some((chance, duration)) = roll else {
                return node;
            };
            let uptime = uses_per_sec.map_or(0.0, |uses| use_roll_uptime(chance, duration, uses));
            SubskillNode {
                effects: node.effects.map(|e| SubskillEffect {
                    base: scaled(e.base, uptime),
                    per_rank: scaled(e.per_rank, uptime),
                }),
                ..node
            }
        })
        .collect();
    crate::calc::subskill::SubskillOwner { id, subskills }
}

// For every non-main skill, hand the UI only the keys where its view differs:
// strip the main skill's contribution, add its own. Exact for additive keys only.
pub(crate) fn per_skill_stat_overrides(
    class_id: Option<&str>,
    main_skill_id: Option<&str>,
    subtree: &HashMap<String, SubtreeAgg>,
    stats: &HashMap<String, Ranged>,
) -> HashMap<String, HashMap<String, Ranged>> {
    let mut out: HashMap<String, HashMap<String, Ranged>> = HashMap::new();
    let Some(class_id) = class_id else {
        return out;
    };
    let keys: HashSet<&String> = subtree.values().flat_map(|a| a.shared.keys()).collect();
    if keys.is_empty() {
        return out;
    }
    let main_shared = main_skill_id
        .and_then(|id| subtree.get(id))
        .map(|a| &a.shared);
    for skill in data::get_skills_by_class(class_id).iter() {
        if Some(skill.id.as_str()) == main_skill_id {
            continue;
        }
        let own = subtree.get(&skill.id).map(|a| &a.shared);
        let pick = |map: Option<&HashMap<String, Ranged>>, key: &String| -> Ranged {
            map.and_then(|m| m.get(key)).copied().unwrap_or((0.0, 0.0))
        };
        let overrides: HashMap<String, Ranged> = keys
            .iter()
            .map(|key| {
                let base = stats.get(*key).copied().unwrap_or((0.0, 0.0));
                let main = pick(main_shared, key);
                let mine = pick(own, key);
                (
                    (*key).clone(),
                    (base.0 - main.0 + mine.0, base.1 - main.1 + mine.1),
                )
            })
            .collect();
        out.insert(skill.id.clone(), overrides);
    }
    out
}

// e.g. vitality/8 → life_replenish. Must run AFTER attribute totals.
pub fn apply_attribute_divided_stats(
    attributes: &HashMap<String, Ranged>,
    stat_sources: &mut SourceMap,
) {
    let cfg = data::game_config();
    let Some(div_map) = cfg.attribute_divided_stats.as_ref() else {
        return;
    };
    for (attr_key, stats_map) in div_map.iter() {
        let attr_val = attributes.get(attr_key).copied().unwrap_or((0.0, 0.0));
        let attr_name = cfg
            .attributes
            .iter()
            .find(|a| &a.key == attr_key)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| attr_key.clone());
        for (stat_key, &divisor) in stats_map.iter() {
            if divisor <= 0.0 {
                continue;
            }
            let contrib_min = (attr_val.0 / divisor).floor();
            let contrib_max = (attr_val.1 / divisor).floor();
            if contrib_min == 0.0 && contrib_max == 0.0 {
                continue;
            }
            push_source(
                stat_sources,
                stat_key,
                SourceContribution {
                    label: format!("From {attr_name} (÷{divisor})"),
                    source_type: SourceType::Attribute,
                    value: (contrib_min, contrib_max),
                    forge: None,
                },
            );
        }
    }
}

// The historical rate key says "replenish", but the incarnation line grants
// Maximum Life. Each allocated node pays one life per complete 5 Strength.
pub fn apply_strength_to_life(attributes: &HashMap<String, Ranged>, stat_sources: &mut SourceMap) {
    let Some(&strength) = attributes.get("strength") else {
        return;
    };
    let steps = (
        (strength.0.max(0.0) / 5.0).floor(),
        (strength.1.max(0.0) / 5.0).floor(),
    );
    let rates = stat_sources
        .get("life_replenish_flat_strength")
        .cloned()
        .unwrap_or_default();
    for rate in rates {
        let value = (steps.0 * rate.value.0, steps.1 * rate.value.1);
        if is_zero(value) {
            continue;
        }
        push_source(
            stat_sources,
            "life",
            SourceContribution {
                label: format!("{} (per 5 Strength)", rate.label),
                source_type: rate.source_type,
                value,
                forge: None,
            },
        );
    }
}

// Pushes passive stats, returns the ranks map. `extra_ranks` carries externally
// granted skills; same-skill ranks do not stack — the higher level wins.
// Relic procs cast buffs at the item's level. These ranks stay out of the
// returned skill bonuses so they never raise a class skill of the same name.
fn proc_buff_ranks(inventory: &Inventory) -> HashMap<String, Ranged> {
    let mut out: HashMap<String, Ranged> = HashMap::new();
    for (_, item, _) in data::inventory_entries(inventory) {
        let Some(base) = data::get_item(&item.base_id) else {
            continue;
        };
        for grant in data::proc_skill_grants(base) {
            let rank = crate::calc::rank::item_skill_rank_range(
                &grant.name,
                grant.rank.as_ranged(),
                None,
                crate::calc::rank::item_skill_bonus_override(item, &grant.name),
            );
            let entry = out
                .entry(normalize_skill_name(&grant.name))
                .or_insert((0.0, 0.0));
            entry.0 = entry.0.max(rank.0);
            entry.1 = entry.1.max(rank.1);
        }
    }
    out
}

// Roll the Dice: the granting item's rolled implicit values (stars and pinned rolls
// included), summed per bound.
fn granting_item_stat_sum(inventory: &Inventory, skill_name: &str) -> Ranged {
    let key = normalize_skill_name(skill_name);
    let mut best: Ranged = (0.0, 0.0);
    for (slot, item, _) in data::inventory_entries(inventory) {
        let Some(base) = data::get_item(&item.base_id) else {
            continue;
        };
        let grants = base
            .skill_bonuses
            .as_ref()
            .is_some_and(|b| b.keys().any(|name| normalize_skill_name(name) == key));
        if !grants {
            continue;
        }
        let stars = data::effective_stars(slot, base, item);
        let sum = base
            .implicit
            .iter()
            .flatten()
            .fold((0.0, 0.0), |sum, (k, v)| {
                let rolled = item.implicit_overrides.get(k).map_or_else(
                    || apply_stars_to_ranged_value(v.as_ranged(), k, stars),
                    |&pinned| (pinned, pinned),
                );
                (sum.0 + rolled.0, sum.1 + rolled.1)
            });
        best = (best.0.max(sum.0), best.1.max(sum.1));
    }
    best
}

pub fn apply_item_granted_passive_stats(
    inventory: &Inventory,
    extra_ranks: Option<&HashMap<String, Ranged>>,
    player_conditions: &HashMap<String, bool>,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
    reach: &mut PassiveReach,
) -> HashMap<String, Ranged> {
    let mut ranks = aggregate_item_skill_bonuses(inventory, &data::data().items);
    if let Some(extra) = extra_ranks {
        for (name, &(min, max)) in extra.iter() {
            let key = normalize_skill_name(name);
            let entry = ranks.entry(key).or_insert((0.0, 0.0));
            entry.0 = entry.0.max(min);
            entry.1 = entry.1.max(max);
        }
    }
    ranks.retain(|name, _| !reach.learned.contains(name));
    let proc_ranks = proc_buff_ranks(inventory);
    for granted in data::item_granted_skills().iter() {
        let key = normalize_skill_name(&granted.name);
        let own = ranks.get(&key).copied().unwrap_or((0.0, 0.0));
        let (rank_min, rank_max) = match proc_ranks.get(&key) {
            Some(proc) if granted.condition.is_some() => (own.0.max(proc.0), own.1.max(proc.1)),
            _ => own,
        };
        if rank_max <= 0.0 || unmet_weapon(granted.weapon_requirement, inventory).is_some() {
            continue;
        }
        let Some(passive) = granted.passive_stats.as_ref() else {
            continue;
        };
        let unlocked = granted
            .stat_sum_threshold
            .map_or((true, true), |threshold| {
                let sum = granting_item_stat_sum(inventory, &granted.name);
                (sum.0 > threshold, sum.1 > threshold)
            });
        if !unlocked.1 {
            continue;
        }
        // Conditional blessings only apply when their config toggle is on.
        if let Some(cond) = granted.condition.as_ref() {
            if !player_conditions
                .get(cond.as_str())
                .copied()
                .unwrap_or(false)
            {
                continue;
            }
        }
        let mut out: HashMap<String, Ranged> = HashMap::new();
        if let Some(base) = passive.base.as_ref() {
            for (k, &v) in base.iter() {
                out.insert(k.clone(), (v, v));
            }
        }
        if let Some(per_rank) = passive.per_rank.as_ref() {
            for (k, &v) in per_rank.iter() {
                let existing = out.get(k).copied().unwrap_or((0.0, 0.0));
                let min = existing.0 + v * rank_min;
                let max = existing.1 + v * rank_max;
                out.insert(k.clone(), (min, max));
            }
        }
        if !unlocked.0 {
            out.values_mut().for_each(|v| v.0 = 0.0);
        }
        if granted.aura {
            super::skills::apply_aura_effectiveness(&mut out, stat_sources);
        }
        let rank_label = if rank_min == rank_max {
            format!("{rank_min}")
        } else {
            format!("{rank_min}-{rank_max}")
        };
        let label = format!("{} (rank {rank_label})", granted.name);
        for (k, v) in out.iter() {
            if is_zero(*v) {
                continue;
            }
            if let Some(only) = passive.only.as_ref() {
                for (skill_id, keys) in only {
                    if let Some(read) = keys.get(k) {
                        let source = SourceContribution {
                            label: label.clone(),
                            source_type: SourceType::Item,
                            value: *v,
                            forge: None,
                        };
                        reach.of_skills.push((skill_id, read, source));
                    }
                }
                continue;
            }
            apply_contribution(
                attr_sources,
                stat_sources,
                k,
                *v,
                label.clone(),
                SourceType::Item,
                None,
            );
        }
    }
    ranks
}

// Fans all-resistance and ignore-all bonuses (including `_more` variants)
// into the five elemental buckets, preserving the contribution sources.
pub fn apply_stat_fan_outs(stat_sources: &mut SourceMap) {
    let variants: [&str; 2] = ["", "_more"];
    for (from, targets) in STAT_FAN_OUTS.iter() {
        for variant in variants.iter() {
            let from_key = format!("{from}{variant}");
            let sources_clone = match stat_sources.get(&from_key) {
                Some(list) if !list.is_empty() => list.clone(),
                _ => continue,
            };
            for target in targets.iter() {
                let target_key = format!("{target}{variant}");
                for src in sources_clone.iter() {
                    push_source(stat_sources, &target_key, src.clone());
                }
            }
        }
    }
}

// "+X to All Skills (Class)" pays out only for that class; the stat key carries
// the class id, so item data needs no extra field and other classes see nothing.
pub fn apply_class_scoped_all_skills(class_id: Option<&str>, stat_sources: &mut SourceMap) {
    let Some(class_id) = class_id else {
        return;
    };
    let key = format!("all_skills_{class_id}");
    let Some(list) = stat_sources.remove(&key) else {
        return;
    };
    for src in list {
        push_source(stat_sources, "all_skills", src);
    }
}

// Every point of summed elemental resistance adds `damage_per_resist_point`% Total Damage; a sum
// below zero takes nothing away.
// Runs after fan-out so buckets already include the all_resistances spread.
pub fn apply_damage_per_resist(stat_sources: &mut SourceMap) {
    // Raw (unfloored) sums: the per-point rate is fractional (e.g. 0.4).
    let rate = match stat_sources.get("damage_per_resist_point") {
        Some(list) => sum_contributions(list),
        None => return,
    };
    if rate.0 == 0.0 && rate.1 == 0.0 {
        return;
    }
    let mut resist = (0.0, 0.0);
    for e in ELEMS.iter() {
        if let Some(list) = stat_sources.get(*e) {
            let r = sum_contributions(list);
            resist.0 += r.0;
            resist.1 += r.1;
        }
    }
    let bonus = (resist.0.max(0.0) * rate.0, resist.1.max(0.0) * rate.1);
    if bonus.0 == 0.0 && bonus.1 == 0.0 {
        return;
    }
    push_source(
        stat_sources,
        "damage",
        SourceContribution {
            label: "Damage from Resistances".to_string(),
            source_type: SourceType::Item,
            value: bonus,
            forge: None,
        },
    );
}

// Item "X (Based on Level)": the stored value is the level-100 amount; the granted
// stat scales linearly with character level (e.g. 525 → 483 at level 92).
pub fn apply_stats_based_on_level(
    level: u32,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
) {
    let f = level as f64 / 100.0;
    for (source, target, label, is_attr) in MAP.iter() {
        let per100 = match stat_sources.get(*source) {
            Some(list) => sum_contributions(list),
            None => continue,
        };
        if per100.0 == 0.0 && per100.1 == 0.0 {
            continue;
        }
        let bonus = (per100.0 * f, per100.1 * f);
        let dest = if *is_attr {
            &mut *attr_sources
        } else {
            &mut *stat_sources
        };
        push_source(
            dest,
            target,
            SourceContribution {
                label: label.to_string(),
                source_type: SourceType::Item,
                value: bonus,
                forge: None,
            },
        );
    }
}

pub fn apply_charge_attribute_damage(
    attributes: &HashMap<String, Ranged>,
    stat_sources: &mut SourceMap,
) {
    for attribute in ["strength", "vitality"] {
        let rate_key = format!("charging_damage_per_{attribute}");
        let rate = stat_sources
            .get(&rate_key)
            .map(|sources| sum_contributions(sources))
            .unwrap_or_default();
        let value = attributes.get(attribute).copied().unwrap_or_default();
        let bonus = (rate.0 * value.0, rate.1 * value.1);
        if is_zero(bonus) {
            continue;
        }
        push_source(
            stat_sources,
            "charging_damage",
            SourceContribution {
                label: format!("Charge Damage (per {})", stat_name(attribute)),
                source_type: SourceType::Tree,
                value: bonus,
                forge: None,
            },
        );
    }
}

/// Amazon nodes that explicitly require the equipped weapon class.
pub(crate) fn node_weapon_ok(skill_id: &str, node_id: &str, weapon_kind: &str) -> bool {
    match (skill_id, node_id) {
        ("noxious_strike", "corrosive_reach") => weapon_kind == "Polearm",
        ("rebound", "marksmanship") => weapon_kind == "Bow",
        ("astropes_gift", "master_of_javelin") => weapon_kind == "Throwing",
        _ => true,
    }
}
