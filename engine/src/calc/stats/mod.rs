// Stat aggregation with per-source tracking.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use std::sync::LazyLock;

use super::affix::{
    apply_stars_to_ranged_value, rolled_affix_range, rolled_affix_value,
    rolled_affix_value_with_stars,
};
use super::custom_stat::parse_custom_stat_value;
use super::data::{self, ForgeKind};
use super::defense::{self, DefenseInsight, EhpResult};
use super::rank::{aggregate_item_skill_bonuses, normalize_skill_name, rank_bonus_for};
use super::skill_cost::{self, SkillCost, SkillCostInput};
use super::skills::{requirements::unmet_weapon, Ranged};
use super::tree::parse::{
    parse_tree_node_meta, parse_tree_node_mod, DisableTarget, ParsedConversion, ParsedMeta,
};
use super::types::{
    CustomStat, EquippedItem, Inventory, ItemBase, PassiveConvert, SkillKind, SkillSpec,
    SocketType, StatDef, TreeSocketContent,
};

pub const RAINBOW_MULTIPLIER: f64 = 1.5;

pub const CUSTOM_SOURCE_LABEL: &str = "Custom Config";

// Stats whose total fans out to per-element variants
// (e.g. `all_resistances` → each elemental resistance bucket).
pub const STAT_FAN_OUTS: &[(&str, &[&str])] = &[
    (
        "all_resistances",
        &[
            "fire_resistance",
            "cold_resistance",
            "lightning_resistance",
            "poison_resistance",
            "arcane_resistance",
        ],
    ),
    (
        "max_all_resistances",
        &[
            "max_fire_resistance",
            "max_cold_resistance",
            "max_lightning_resistance",
            "max_poison_resistance",
            "max_arcane_resistance",
        ],
    ),
    (
        "ignore_all_res",
        &[
            "ignore_fire_res",
            "ignore_cold_res",
            "ignore_lightning_res",
            "ignore_poison_res",
            "ignore_arcane_res",
        ],
    ),
];

/// Built into the item, or switched on by the user.
pub fn is_rainbow_socket(item: &EquippedItem, base: &ItemBase, index: usize) -> bool {
    base.rainbow_sockets
        .as_ref()
        .is_some_and(|slots| slots.contains(&(index as u32 + 1)))
        || item.socket_types.get(index) == Some(&SocketType::Rainbow)
}

/// Stats the gem or rune `id` gives in the item's socket `index`, each with whether the item adds it.
/// A rainbow socket raises only the gem's own stats, floored one by one.
pub fn socket_stats<'a>(
    item: &EquippedItem,
    base: &'a ItemBase,
    index: usize,
    id: &str,
) -> impl Iterator<Item = (&'a String, Ranged, bool)> {
    let is_rainbow = is_rainbow_socket(item, base, index);
    let own = data::get_socketable_by_id(id).map(|socketable| socketable.stats());
    let own = own.into_iter().flatten().map(move |(key, &value)| {
        let value = if is_rainbow {
            (value * RAINBOW_MULTIPLIER).floor()
        } else {
            value
        };
        (key, (value, value), false)
    });
    let added = data::socket_effect(base, item, index, id).into_iter();
    let added = added.flat_map(|effect| &effect.stats);
    own.chain(added.map(|(key, value)| (key, value.as_ranged(), true)))
}

// ---------- top-level types ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    Class,
    Allocated,
    Level,
    Attribute,
    Item,
    Socket,
    Skill,
    Subskill,
    Custom,
    Tree,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Forge {
    pub item_name: String,
    pub mod_name: String,
    pub kind: ForgeKind,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceContribution {
    pub label: String,
    pub source_type: SourceType,
    pub value: Ranged,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forge: Option<Forge>,
}

pub type SourceMap = HashMap<String, Vec<SourceContribution>>;

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ComputedStats {
    #[serde(skip)]
    pub ailments_only: bool,
    pub attributes: HashMap<String, Ranged>,
    pub stats: HashMap<String, Ranged>,
    pub attribute_sources: SourceMap,
    pub stat_sources: SourceMap,
    pub stats_combined: HashMap<String, Ranged>,
    /// Pre-diminishing-returns totals, only for keys the curve actually reduced.
    pub diminished_raw: HashMap<String, Ranged>,
    pub item_skill_bonuses: HashMap<String, Ranged>,
    /// Ranks of item-granted skills (player inventory + external extras like
    /// merc auras) — the same map the passive/conversion passes consume.
    pub item_granted_ranks: HashMap<String, Ranged>,
    pub rank_bonuses: HashMap<String, Ranged>,
    /// Per skill id: that skill's own subtree values which must never enter
    /// the shared stat map (`projectile_count`, `of_total_damage`, …).
    pub skill_scoped: HashMap<String, HashMap<String, Ranged>>,
    /// Per skill id: keys where that skill's view differs from `stats`; spread over
    /// `stats` to get the map a side skill should be calculated with.
    pub skill_stat_overrides: HashMap<String, HashMap<String, Ranged>>,
    pub ehp: EhpResult,
    pub defense_insights: Vec<DefenseInsight>,
    /// Mana / cast rate / sustain per class skill id, on that skill's own stats.
    pub skill_costs: HashMap<String, SkillCost>,
}

/// One skill's subtree aggregate, split by where each key is allowed to go.
#[derive(Debug, Clone, Default)]
pub struct SubtreeAgg {
    pub shared: HashMap<String, Ranged>,
    pub scoped: HashMap<String, Ranged>,
}

pub(crate) mod attributes;
mod breakdown;
mod finalize;
mod helpers;
mod inventory;
mod sets;
mod skills;
mod stacks;
mod tree;

pub use attributes::*;
pub use breakdown::*;
pub use finalize::*;
pub use helpers::*;
pub use inventory::*;
pub use sets::*;
pub use skills::*;
pub use stacks::*;
pub use tree::*;

// ---------- orchestrator ----------

#[derive(Debug, Clone, Copy)]
pub struct BuildStatsInput<'a> {
    pub class_id: Option<&'a str>,
    pub level: u32,
    pub allocated_attrs: &'a HashMap<String, u32>,
    pub inventory: &'a Inventory,
    pub skill_ranks: &'a HashMap<String, u32>,
    pub active_aura_id: Option<&'a str>,
    pub active_buffs: &'a HashMap<String, bool>,
    pub custom_stats: &'a [CustomStat],
    pub allocated_tree_nodes: &'a HashSet<u32>,
    pub tree_socketed: &'a HashMap<u32, TreeSocketContent>,
    pub player_conditions: &'a HashMap<String, bool>,
    pub subskill_ranks: &'a HashMap<String, u32>,
    pub enemy_conditions: &'a HashMap<String, bool>,
    /// Active in-combat stacks per stack type; absent means "at cap".
    pub stack_counts: &'a HashMap<String, u32>,
    pub granted_skill_ranks: Option<&'a HashMap<String, Ranged>>,
    /// Scopes subskill aggregation: only this skill's subtree feeds the
    /// shared stat map.
    pub main_skill_id: Option<&'a str>,
    pub difficulty: Option<&'a str>,
    /// Config base swing rate per entity kind (sentry / summon / guardian).
    pub entity_rates: &'a HashMap<String, f64>,
}

/// Weapon kind of the equipped weapon ("" when unarmed).
pub(crate) fn equipped_weapon_kind(inventory: &crate::calc::types::Inventory) -> String {
    inventory
        .get("weapon")
        .and_then(|item| data::get_item(&item.base_id))
        .map(weapon_kind_of)
        .unwrap_or_default()
}

// A few bases carry their own long type names; tree gates say "Throwing"/"Gun".
pub fn weapon_kind_of(base: &crate::calc::types::ItemBase) -> String {
    match base.base_type.as_str() {
        "1-Handed Throwing Weapon" => "Throwing".to_string(),
        "Rifle Gun" => "Gun".to_string(),
        _ => base.base_type.clone(),
    }
}

// Single pass of the full stat-aggregation pipeline; compute_build_stats
// wraps it with an automatic crit-below-40 re-run when needed.
pub fn compute_build_stats_core(input: &BuildStatsInput) -> ComputedStats {
    let mut triggered_buff_sources = SourceMap::new();
    apply_triggered_subskill_buffs(
        input.class_id,
        input.skill_ranks,
        input.subskill_ranks,
        input.active_buffs,
        &mut triggered_buff_sources,
    );
    let player_conditions = if sum_ranged_from_map(&triggered_buff_sources, "phasing").0 > 0.0 {
        let mut conditions = input.player_conditions.clone();
        conditions.insert("phasing".into(), true);
        std::borrow::Cow::Owned(conditions)
    } else {
        std::borrow::Cow::Borrowed(input.player_conditions)
    };
    let input = &BuildStatsInput {
        player_conditions: &player_conditions,
        ..*input
    };
    let mut attr_sources: SourceMap = HashMap::new();
    let mut stat_sources: SourceMap = HashMap::new();

    // 1. Base attributes (defaults + class base + allocated)
    apply_base_attributes(input.class_id, input.allocated_attrs, &mut attr_sources);

    // 2. Inventory loop (implicits + affixes + sockets + runeword + augment)
    let weapon_has_aps = apply_inventory(
        input.inventory,
        input.level,
        &mut attr_sources,
        &mut stat_sources,
    );
    apply_toggled_augments(
        input.inventory,
        input.player_conditions,
        &mut attr_sources,
        &mut stat_sources,
    );
    apply_per_active_buff_stats(
        input.active_buffs,
        input.player_conditions,
        &mut attr_sources,
        &mut stat_sources,
    );

    // 3. Tree contributions (returns deferred conversions + disables).
    let tree_agg = apply_tree_contributions(
        input.allocated_tree_nodes,
        input.player_conditions,
        &mut attr_sources,
        &mut stat_sources,
    );

    // 4. Tree jewelry sockets
    apply_tree_jewelry_sockets(
        input.allocated_tree_nodes,
        input.tree_socketed,
        &mut attr_sources,
        &mut stat_sources,
    );

    // 5. Set bonuses
    apply_set_bonuses(input.inventory, &mut attr_sources, &mut stat_sources);

    // 6. Default/class base stats + per-level
    apply_class_baseline(
        input.class_id,
        input.level,
        weapon_has_aps,
        &mut stat_sources,
    );

    // 6b. Item mana/life "Based on Level" scaled by character level.
    apply_stats_based_on_level(input.level, &mut attr_sources, &mut stat_sources);

    // 6c. Difficulty resistance penalty
    apply_difficulty_penalty(input.difficulty, &mut stat_sources);

    // 7. Custom user-defined stats
    apply_custom_stats(input.custom_stats, &mut attr_sources, &mut stat_sources);

    // 7b. Weapon-type conditional stats: tree lines gated on a weapon kind
    // fold into their real stats only while a matching base is equipped.
    let weapon_base = input
        .inventory
        .get("weapon")
        .and_then(|item| data::get_item(&item.base_id));
    let kind = weapon_base.map(weapon_kind_of).unwrap_or_default();
    // StatEnhancedDamage selects ranged IDs for types 13..16 (bow, gun,
    // flask, throwing); every other type follows its melee/default branch.
    let ranged_weapon = matches!(kind.as_str(), "Bow" | "Gun" | "Throwing" | "Flask");
    let melee_weapon = !ranged_weapon;
    let two_handed = weapon_base.is_some_and(|base| base.two_handed == Some(true));
    let two_handed_melee = two_handed
        && matches!(
            kind.as_str(),
            "Axe" | "Sword" | "Mace" | "Polearm" | "Chainsaw" | "Claw" | "Dagger" | "Spellblade"
        );
    let has_shield = input
        .inventory
        .get("offhand")
        .and_then(|item| data::get_item(&item.base_id))
        .is_some_and(|base| base.base_type == "Shield");
    let dual_axes = kind == "Axe"
        && input
            .inventory
            .get("offhand")
            .and_then(|item| data::get_item(&item.base_id))
            .is_some_and(|base| base.slot == "weapon" && weapon_kind_of(base) == "Axe");
    let weapon_folds = [
        (
            melee_weapon,
            "enhanced_damage_melee_pct",
            "enhanced_damage",
            "While using a Melee Weapon",
        ),
        (
            melee_weapon,
            "enhanced_damage_melee_more",
            "enhanced_damage_more",
            "While using a Melee Weapon",
        ),
        (
            ranged_weapon,
            "enhanced_damage_ranged_pct",
            "enhanced_damage",
            "While using a Ranged Weapon",
        ),
        (
            ranged_weapon,
            "enhanced_damage_ranged_more",
            "enhanced_damage_more",
            "While using a Ranged Weapon",
        ),
        (
            dual_axes,
            "damage_to_terrain_flat_with_axes",
            "additive_physical_damage",
            "While dual wielding Axes",
        ),
        (
            dual_axes,
            "attack_radius_dual_axes",
            "attack_radius",
            "While dual wielding Axes",
        ),
        (
            kind == "Dagger",
            "physical_damage_with_dagger",
            "additive_physical_damage",
            "While wielding a Dagger",
        ),
        (
            kind == "Dagger",
            "enhanced_damage_with_dagger",
            "enhanced_damage",
            "While wielding a Dagger",
        ),
        (
            kind == "Wand",
            "faster_cast_rate_with_wand",
            "faster_cast_rate",
            "While wielding a Wand",
        ),
        (
            kind == "Wand",
            "faster_cast_rate_more_with_wand",
            "faster_cast_rate_more",
            "While wielding a Wand",
        ),
        (
            kind == "Wand",
            "magic_skill_damage_with_wand",
            "magic_skill_damage",
            "While wielding a Wand",
        ),
        (
            kind == "Axe",
            "damage_with_axe",
            "attack_damage",
            "While wielding an Axe",
        ),
        (
            kind == "Axe",
            "enhanced_damage_with_axe",
            "enhanced_damage",
            "While wielding an Axe",
        ),
        (
            kind == "Axe",
            "attack_rating_with_axe_pct",
            "attack_rating_pct",
            "While wielding an Axe",
        ),
        (
            kind == "Staff" || kind == "Cane",
            "two_handed_spell_projectile_damage",
            "spell_projectile_damage",
            "While wielding a Staff or Cane",
        ),
        (
            has_shield,
            "min_damage_flat_with_shield",
            "minimum_damage_flat",
            "While using a Shield",
        ),
        (
            has_shield,
            "min_damage_with_shield",
            "minimum_damage_pct",
            "While using a Shield",
        ),
        (
            has_shield,
            "max_damage_flat_with_shield",
            "maximum_damage_flat",
            "While using a Shield",
        ),
        (
            has_shield,
            "max_damage_with_shield",
            "maximum_damage_pct",
            "While using a Shield",
        ),
        (
            has_shield,
            "damage_with_shield",
            "attack_damage",
            "While using a Shield",
        ),
        (
            kind == "Staff" || kind == "Cane",
            "two_handed_damage_reduction",
            "physical_damage_reduction",
            "While wielding a Staff or Cane",
        ),
        (
            kind == "Staff" || kind == "Cane",
            "block_chance_physical_two_handed",
            "block_chance",
            "While wielding a Staff or Cane",
        ),
        (
            has_shield,
            "vitality_with_shield_flat",
            "to_vitality",
            "While using a Shield",
        ),
        (
            has_shield,
            "vitality_with_shield",
            "increased_vitality",
            "While using a Shield",
        ),
        (
            has_shield,
            "melee_range_with_shield",
            "melee_range",
            "While using a Shield",
        ),
        (
            has_shield,
            "damage_mitigation_with_shield",
            "damage_mitigation",
            "While using a Shield",
        ),
        (
            has_shield,
            "crit_damage_more_with_shield",
            "crit_damage_more",
            "While using a Shield",
        ),
        (
            has_shield,
            "damage_return_with_shield",
            "damage_return",
            "While using a Shield",
        ),
        (
            two_handed,
            "damage_with_two_handed",
            "attack_damage",
            "While using a Two Handed Weapon",
        ),
        (
            two_handed,
            "ailment_damage_all_with_two_handed",
            "ailment_damage_all",
            "While using a Two Handed Weapon",
        ),
        (
            two_handed,
            "ailment_damage_all_more_with_two_handed",
            "ailment_damage_all",
            "While using a Two Handed Weapon",
        ),
        (
            two_handed,
            "increased_ailment_frequency_with_two_handed",
            "increased_ailment_frequency",
            "While using a Two Handed Weapon",
        ),
        (
            two_handed_melee,
            "damage_with_two_handed_melee",
            "attack_damage",
            "While using a Two Handed Melee Weapon",
        ),
        (
            kind == "Bow",
            "damage_with_bow",
            "projectile_damage_increase",
            "While using a Bow",
        ),
        (
            kind == "Bow",
            "enhanced_damage_with_bow",
            "enhanced_damage",
            "While using a Bow",
        ),
        (
            kind == "Gun",
            "damage_with_gun",
            "projectile_damage_increase",
            "While using a Gun",
        ),
        (
            kind == "Gun",
            "enhanced_damage_with_gun",
            "enhanced_damage",
            "While using a Gun",
        ),
        (
            kind == "Throwing",
            "damage_with_throwing",
            "projectile_damage_increase",
            "While using a Throwing Weapon",
        ),
        (
            kind == "Throwing",
            "enhanced_damage_with_throwing",
            "enhanced_damage",
            "While using a Throwing Weapon",
        ),
    ];
    for (enabled, cond_key, target_key, label) in weapon_folds {
        if !enabled {
            continue;
        }
        let sum = sum_ranged_from_map(&stat_sources, cond_key);
        if sum != (0.0, 0.0) {
            apply_contribution(
                &mut attr_sources,
                &mut stat_sources,
                target_key,
                sum,
                label.to_string(),
                SourceType::Tree,
                None,
            );
        }
    }

    // 7c. Dual wielding: unlocked by incarnation notes (Master of Wands,
    // Hercules Grip), so a weapon in the offhand slot is the only signal here.
    let is_dual_wielding = input
        .inventory
        .get("offhand")
        .and_then(|item| data::get_item(&item.base_id))
        .is_some_and(|base| base.slot == "weapon");
    if is_dual_wielding {
        for (cond_key, target_key) in [
            ("damage_dual_wield", "attack_damage"),
            ("damage_dual_wield_more", "attack_damage"),
        ] {
            let sum = sum_ranged_from_map(&stat_sources, cond_key);
            if sum != (0.0, 0.0) {
                apply_contribution(
                    &mut attr_sources,
                    &mut stat_sources,
                    target_key,
                    sum,
                    "While Dual Wielding".to_string(),
                    SourceType::Tree,
                    None,
                );
            }
        }
    }

    // 7d. In-combat stacks (Rage): count × per-stack effects.
    apply_stack_effects(input.stack_counts, &mut attr_sources, &mut stat_sources);

    // 7e. Class-scoped "+X to All Skills (Class)" folds into all_skills, which passives read.
    apply_class_scoped_all_skills(input.class_id, &mut stat_sources);

    // 8. Skill ranks → passive stats
    let mut reach = apply_skill_ranks(
        input.class_id,
        input.skill_ranks,
        input.active_aura_id,
        input.active_buffs,
        input.stack_counts,
        input.inventory,
        &mut attr_sources,
        &mut stat_sources,
    );
    apply_forms(input, &mut stat_sources);

    for (key, sources) in triggered_buff_sources {
        stat_sources.entry(key).or_default().extend(sources);
    }

    // 8a. Item-granted skill passives, before the attribute passes; ranks reused in step 19.
    let item_granted_ranks = apply_item_granted_passive_stats(
        input.inventory,
        input.granted_skill_ranks,
        input.player_conditions,
        &mut attr_sources,
        &mut stat_sources,
        &mut reach,
    );

    // 8b. Light radius folded into increased all attributes %, before the
    // attribute passes read that key.
    apply_light_radius_to_attributes(&mut stat_sources);

    // 9. Increased all attributes % (applies to each attribute's flat sum)
    apply_increased_all_attributes(&mut attr_sources, &stat_sources);

    // 10. Increased per-attribute additive + more (compound delta)
    apply_increased_per_attribute(&mut attr_sources, &stat_sources);

    // 11. Stats per attribute (e.g. strength → enhanced_damage)
    apply_stats_per_attribute(input.class_id, &attr_sources, &mut stat_sources);
    if weapon_base.is_none()
        && tree_agg
            .conversions
            .iter()
            .any(|(conv, _)| conv.to_key == "str_to_unarmed_damage")
    {
        for key in ["enhanced_damage", "attack_damage"] {
            if let Some(sources) = stat_sources.get_mut(key) {
                sources.retain(|source| {
                    !(source.source_type == SourceType::Attribute
                        && source.label == "From Strength")
                });
            }
        }
    }

    // 12. Subskill aggregation (gates skill-scoped stats out)
    let mut subtree = apply_subskill_aggregation(
        input.class_id,
        input.main_skill_id,
        input.subskill_ranks,
        Some(input.enemy_conditions),
        &mut attr_sources,
        &mut stat_sources,
        &kind,
    );
    for (skill_id, key, contribution) in reach.of_skills {
        let agg = subtree.entry(skill_id.to_string()).or_default();
        let is_scoped = is_skill_scoped(key);
        let target = if is_scoped {
            &mut agg.scoped
        } else {
            &mut agg.shared
        };
        let total = target.entry(key.to_string()).or_default();
        *total = (
            total.0 + contribution.value.0,
            total.1 + contribution.value.1,
        );
        if !is_scoped && input.main_skill_id == Some(skill_id) {
            push_source(&mut stat_sources, key, contribution);
        }
    }

    // 13. Compute attribute totals
    let mut attributes = compute_final_attributes(&attr_sources);

    // 14. Attribute-divided stats (e.g. vitality/8 → life_replenish)
    apply_attribute_divided_stats(&attributes, &mut stat_sources);
    apply_strength_to_life(&attributes, &mut stat_sources);
    apply_charge_attribute_damage(&attributes, &mut stat_sources);

    // 16. Stat fan-outs (all_resistances → per-element variants)
    apply_stat_fan_outs(&mut stat_sources);

    // 16b. Damage from Resistances → enhanced_damage (needs fanned-out resists).
    apply_damage_per_resist(&mut stat_sources);

    // 16c. Crushing Blow stacks on the target, once every chance source is in.
    apply_crushing_blow(input.stack_counts, &mut attr_sources, &mut stat_sources);

    // 16d. Jewelry, charms, jewels and buffs raise the whole flat Defense.
    apply_character_enhanced_defense(&mut stat_sources);

    // 17. Compute stat totals from sources
    let mut stats = compute_final_stats(&stat_sources);

    // 18. Multiplier pass (life/mana/replenishes)
    apply_multipliers_pass(&mut stats);
    finalize_melee_attack_size_offset(&mut stats);
    finalize_extra_damage_bleeding(&stat_sources, &mut stats);
    finalize_extra_damage_stunned(&stat_sources, &mut stats);

    // 19. Item-granted and learned skill conversions
    let mut touched_item = apply_item_granted_conversions(
        &item_granted_ranks,
        &stats,
        input.player_conditions,
        &mut stat_sources,
    );
    for (skill, rank) in &reach.converts {
        for conv in skill.passive_converts.iter().flat_map(|c| &c.per_rank) {
            apply_conversion(
                conv,
                *rank,
                (&skill.name, SourceType::Skill),
                |key| {
                    let total = attributes.get(key).or(stats.get(key));
                    total.copied().unwrap_or_default()
                },
                &mut stat_sources,
                &mut touched_item,
            );
        }
    }

    // 20. Tree conversions (can target attributes or stats)
    let touched_tree = apply_tree_conversions(
        &tree_agg.conversions,
        input.inventory,
        &mut attributes,
        &stats,
        &mut attr_sources,
        &mut stat_sources,
    );

    // 20a. Item "X% of A converted to B" stats read the converted attributes.
    let touched_stats = apply_item_stat_conversions(&attributes, &stats, &mut stat_sources);

    // Converted life/mana percentages and flats must reach the final totals
    // before "per Mana" notes read them.
    for k in touched_item
        .iter()
        .chain(touched_tree.iter())
        .chain(touched_stats.iter())
    {
        if let Some(list) = stat_sources.get(k) {
            stats.insert(k.clone(), sum_contributions(list));
        }
    }
    let converted_resources: HashSet<String> = touched_item.union(&touched_tree).cloned().collect();
    refresh_converted_resources(&mut stats, &stat_sources, &converted_resources);

    // 20b. "per N Mana" lines read the finalized mana total.
    let touched_mana = apply_per_mana_stats(&stats, &mut stat_sources);

    // 20c. "per point in Light Radius" lines read the finalized light radius.
    let touched_light = apply_per_light_radius_stats(&stats, &mut stat_sources);

    // 20d. "per attack per second" lines read the finalized attack rate.
    let touched_aps = apply_per_attack_rate_stats(&stats, &mut stat_sources);

    // 21. Re-sum the remaining late contributions.
    for k in touched_mana
        .iter()
        .chain(touched_light.iter())
        .chain(touched_aps.iter())
    {
        if let Some(list) = stat_sources.get(k) {
            stats.insert(k.clone(), sum_contributions(list));
        }
    }

    // 22. Tree disables (zero out life_replenish if flagged)
    apply_tree_disables(&tree_agg.disables, &mut stats);

    // 22b. Diminishing returns on final totals (config-driven).
    let diminished_raw = match data::game_config().diminishing_returns.as_ref() {
        Some(defs) => apply_diminishing_returns(&mut stats, defs),
        None => HashMap::new(),
    };

    // 23. UI-facing derivations so views read engine output: combined `_more`
    // totals, item skill bonuses, per-skill rank bonuses.
    let stats_combined = stats_combined_map(&stats);
    let item_skill_bonuses = aggregate_item_skill_bonuses(input.inventory, &data::data().items);
    let rank_bonuses: HashMap<String, Ranged> = match input.class_id {
        Some(cid) => data::get_skills_by_class(cid)
            .iter()
            .map(|s| {
                let tags = crate::calc::subskill::effective_skill_tags(
                    &s.id,
                    s.tags.as_deref().unwrap_or(&[]),
                    input.subskill_ranks,
                );
                (
                    normalize_skill_name(&s.name),
                    rank_bonus_for(
                        &s.name,
                        s.damage_types(),
                        &tags,
                        &stats,
                        &item_skill_bonuses,
                    ),
                )
            })
            .collect(),
        None => HashMap::new(),
    };

    let skill_stat_overrides =
        per_skill_stat_overrides(input.class_id, input.main_skill_id, &subtree, &stats);
    let skill_scoped: HashMap<String, HashMap<String, Ranged>> = subtree
        .into_iter()
        .filter(|(_, agg)| !agg.scoped.is_empty())
        .map(|(id, agg)| (id, agg.scoped))
        .collect();

    // 24. Defensive summary and per-skill costs, so views only format.
    let mut merged: HashMap<String, Ranged> = stats.clone();
    merged.extend(stats_combined.iter().map(|(k, v)| (k.clone(), *v)));
    let ehp = defense::compute_ehp(&merged, attributes.get("armor").map_or(0.0, |v| v.1));
    let defense_insights = defense::derive_defense_insights(&merged);
    let skill_costs = skill_costs_for(
        input,
        &merged,
        &skill_stat_overrides,
        &skill_scoped,
        &rank_bonuses,
    );

    ComputedStats {
        ailments_only: tree_agg.ailments_only,
        attributes,
        stats,
        attribute_sources: attr_sources,
        stat_sources,
        stats_combined,
        diminished_raw,
        item_skill_bonuses,
        item_granted_ranks,
        rank_bonuses,
        skill_scoped,
        skill_stat_overrides,
        ehp,
        defense_insights,
        skill_costs,
    }
}

fn skill_costs_for(
    input: &BuildStatsInput,
    merged: &HashMap<String, Ranged>,
    overrides: &HashMap<String, HashMap<String, Ranged>>,
    scoped: &HashMap<String, HashMap<String, Ranged>>,
    rank_bonuses: &HashMap<String, Ranged>,
) -> HashMap<String, SkillCost> {
    let Some(class_id) = input.class_id else {
        return HashMap::new();
    };
    data::get_skills_by_class(class_id)
        .iter()
        .map(|s| {
            let allocated = input.skill_ranks.get(&s.id).copied().unwrap_or(0) as f64;

            let bonus = rank_bonuses
                .get(&normalize_skill_name(&s.name))
                .copied()
                .unwrap_or((0.0, 0.0));
            let tags = crate::calc::subskill::effective_skill_tags(
                &s.id,
                s.tags.as_deref().unwrap_or(&[]),
                input.subskill_ranks,
            );
            let own = overrides.get(&s.id).filter(|o| !o.is_empty());
            let own_scoped = scoped.get(&s.id).filter(|o| !o.is_empty());
            let per_skill: std::borrow::Cow<HashMap<String, Ranged>> =
                if own.is_some() || own_scoped.is_some() {
                    let mut m = merged.clone();
                    for source in [own, own_scoped].into_iter().flatten() {
                        m.extend(source.iter().map(|(k, v)| (k.clone(), *v)));
                    }
                    std::borrow::Cow::Owned(m)
                } else {
                    std::borrow::Cow::Borrowed(merged)
                };
            let learned = crate::calc::subskill::learned_use_period(s, input.subskill_ranks);
            let mut cost = skill_cost::compute_skill_cost(&SkillCostInput {
                skill: &learned,
                eff_rank: (allocated + bonus.0, allocated + bonus.1),
                stats: &per_skill,
                tags: &tags,
                entity_rates: input.entity_rates,
            });
            if let Some(reason) = super::skills::requirements::unmet_requirement(
                s,
                input.inventory,
                input.subskill_ranks,
                merged
                    .get("skill_restrictions_removed")
                    .is_some_and(|v| v.1 > 0.0),
            ) {
                cost.unavailable_reason = Some(reason.to_string());
                cost.cast_rate_min = Some(0.0);
                cost.cast_rate_max = Some(0.0);
                cost.mana_per_sec_min = Some(0.0);
                cost.mana_per_sec_max = Some(0.0);
                cost.net_min = Some(cost.mana_regen_min);
                cost.net_max = Some(cost.mana_regen_max);
                cost.uptime_min = Some(0.0);
                cost.uptime_max = Some(0.0);
                cost.sustainable = false;
                cost.unsustainable = false;
            }
            (s.id.clone(), cost)
        })
        .collect()
}

// Re-runs the pipeline with `crit_chance_below_40` flipped on when the
// baseline crit < 40% and tree nodes are allocated.
pub fn compute_build_stats(input: &BuildStatsInput) -> ComputedStats {
    let baseline = compute_build_stats_core(input);
    let already_set = input
        .player_conditions
        .get("crit_chance_below_40")
        .copied()
        .unwrap_or(false);
    if !already_set && !input.allocated_tree_nodes.is_empty() {
        let crit = baseline
            .stats
            .get("crit_chance")
            .copied()
            .unwrap_or((0.0, 0.0));
        if crit.0 < 40.0 {
            let mut conds = input.player_conditions.clone();
            conds.insert("crit_chance_below_40".to_string(), true);
            let new_input = BuildStatsInput {
                player_conditions: &conds,
                ..*input
            };
            return compute_build_stats_core(&new_input);
        }
    }
    baseline
}

#[cfg(test)]
mod tests;
