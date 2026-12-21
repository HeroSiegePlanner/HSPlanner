//! Gear affix-pool restrictions, shared by the picker and edit validation.
use hsplanner_engine::calc::{
    data,
    types::{Affix, ItemBase},
};
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

static POOLS: LazyLock<Pools> = LazyLock::new(|| Pools {
    groups: serde_json::from_str(include_str!("../../../data/affix-pools.json"))
        .expect("valid affix pools"),
    random: data::data()
        .items
        .values()
        .filter_map(|base| base.random_affix_group_id.clone())
        .collect(),
});

struct Pools {
    groups: HashMap<String, Vec<String>>,
    random: HashSet<String>,
}

fn pools() -> &'static Pools {
    &POOLS
}

pub fn jewel_affix_allowed(affix: &Affix) -> bool {
    affix.stat_key.is_some()
        && pools()
            .groups
            .get(&affix.group_id)
            .is_some_and(|types| types.iter().any(|kind| kind == "Socketable"))
}

pub fn is_unholy_group(group_id: &str) -> bool {
    group_id.starts_with("random_unholy")
}

pub fn affix_pool_type(base: &ItemBase) -> Option<&'static str> {
    if base.slot == "weapon" {
        return match base.base_type.as_str() {
            "Sword" | "Mace" | "Dagger" | "Claw" | "Axe" | "Polearm" | "Chainsaw" | "Novelty" => {
                Some("Weapon:Melee")
            }
            "Bow" | "Gun" | "Rifle Gun" | "Throwing" | "1-Handed Throwing Weapon" => {
                Some("Weapon:Ranged")
            }
            "Staff" | "Cane" | "Wand" | "Book" | "Spellblade" | "Flask" => Some("Weapon:Caster"),
            _ => None,
        };
    }
    match super::slot_group(&base.slot) {
        "helmet" => Some("Helmet"),
        "armor" => Some("Chest"),
        "boots" => Some("Boots"),
        "gloves" => Some("Gloves"),
        "belt" => Some("Belt"),
        "amulet" => Some("Amulet"),
        "ring" => Some("Ring"),
        "charm" => Some(match base.name.as_str() {
            "Small Charm" => "Charm:Small",
            "Large Charm" => "Charm:Large",
            "Grand Charm" => "Charm:Grand",
            _ => "Charm",
        }),
        "offhand" => Some("Shield"),
        "potion" => Some("Flask"),
        _ => None,
    }
}

pub fn affix_allowed(base: &ItemBase, affix: &Affix, allow_outside_pool: bool) -> bool {
    if base.random_affix_group_id.is_some() {
        return base.rolls_random_affix(affix);
    }
    let pools = pools();
    let group = pools.groups.get(&affix.group_id);
    if base.rarity != "common"
        || pools.random.contains(&affix.group_id)
        || group.is_some_and(|types| types.iter().any(|kind| kind == "Socketable"))
    {
        return false;
    }
    allow_outside_pool
        || affix_pool_type(base)
            .is_none_or(|kind| group.is_none_or(|types| types.iter().any(|value| value == kind)))
}

pub fn affix_element_fits(item: &super::EquippedItem, affix: &Affix) -> bool {
    let Some(element) = &affix.element else {
        return true;
    };
    item.affixes
        .iter()
        .filter_map(|eq| data::get_affix(&eq.affix_id)?.element.as_ref())
        .all(|other| other == element)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gear::{
        add_affix, add_affix_with_pool_override, apply_runeword, make_item, set_socket,
    };

    /// Superior's groups: any common base rolls them.
    const SUPERIOR_GROUPS: &str = "enhanced_defense_damage_and_";

    #[test]
    fn only_superior_groups_are_offered_on_every_base() {
        let pools = pools();
        let mut loose: Vec<_> = data::data()
            .affixes
            .values()
            .map(|affix| affix.group_id.as_str())
            .filter(|group| !pools.groups.contains_key(*group) && !pools.random.contains(*group))
            .filter(|group| !group.starts_with(SUPERIOR_GROUPS))
            .collect();
        loose.sort_unstable();
        loose.dedup();
        assert!(loose.is_empty(), "missing from the pools: {loose:?}");
    }

    #[test]
    fn random_items_cannot_accept_normal_or_jewel_affixes_even_with_override() {
        let base = data::data()
            .items
            .values()
            .find(|base| base.random_affix_group_id.as_deref() == Some("random_unholy"))
            .unwrap();
        let own = data::data()
            .affixes
            .values()
            .find(|a| base.rolls_random_affix(a))
            .unwrap();
        let normal = data::data()
            .affixes
            .values()
            .find(|a| a.group_id == "1_increased_experience_gain")
            .unwrap();
        let mut item = make_item(&base.id).unwrap();
        assert!(add_affix(&mut item, &normal.id).is_err());
        assert!(add_affix_with_pool_override(&mut item, &normal.id, true).is_err());
        assert!(item.affixes.is_empty());
        add_affix(&mut item, &own.id).unwrap();
        assert_eq!(item.affixes[0].affix_id, own.id);
    }

    #[test]
    fn movement_speed_to_total_damage_rolls_only_on_boots() {
        let id = "1_4_of_movement_speed_converted_to_total_damage_dealt_t5_dominating";
        let mut boots = make_item("boots_normal_boots").unwrap();
        add_affix(&mut boots, id).unwrap();
        let mut helmet = make_item("helmet_normal_cap").unwrap();
        assert!(add_affix(&mut helmet, id).is_err());
    }

    #[test]
    fn signet_of_shadows_rolls_the_common_unholy_list() {
        let mut item = make_item("ring_heroic_signet_of_shadows_arcane").unwrap();
        assert!(add_affix(&mut item, "1_increased_experience_gain_t5_warlegend").is_err());
        add_affix(&mut item, "random_unholy_movement_speed").unwrap();
        assert!(is_unholy_group(
            &data::get_affix(&item.affixes[0].affix_id).unwrap().group_id
        ));
    }

    #[test]
    fn unholy_rows_split_into_the_games_three_categories() {
        let mut counts = HashMap::new();
        for affix in data::data().affixes.values() {
            if affix.group_id == "random_unholy" {
                assert!(!affix.categories.is_empty(), "{}", affix.id);
            }
            for category in &affix.categories {
                *counts.entry(category.as_str()).or_insert(0) += 1;
            }
        }
        assert_eq!(
            counts,
            HashMap::from([("physical", 23), ("caster", 33), ("defensive", 25)])
        );
        for base in data::data().items.values() {
            if let Some(category) = &base.random_affix_category {
                assert!(counts.contains_key(category.as_str()), "{}", base.id);
            }
        }
    }

    #[test]
    fn fixed_category_items_refuse_rows_of_other_categories() {
        let fury = data::get_item("axe_angelic_aurelion_fury").unwrap();
        let allowed =
            |id: &str, outside| affix_allowed(fury, data::get_affix(id).unwrap(), outside);
        assert!(!allowed("random_unholy_faster_cast_rate", true));
        assert!(allowed("random_unholy_deadly_blow", false));
        assert!(allowed("random_unholy_movement_speed", false));
    }

    #[test]
    fn any_category_items_roll_rows_of_every_category() {
        let mut item = make_item("amulet_heroic_tarethiel_s_fall").unwrap();
        for id in [
            "random_unholy_deadly_blow",
            "random_unholy_faster_cast_rate",
            "random_unholy_damage_return",
        ] {
            add_affix(&mut item, id).unwrap();
        }
    }

    #[test]
    fn regular_pool_override_preserves_reference_behavior_but_excludes_socketables() {
        let base = ItemBase {
            id: String::new(),
            slot: "weapon".into(),
            base_type: "Sword".into(),
            rarity: "common".into(),
            ..Default::default()
        };
        let experience = data::data()
            .affixes
            .values()
            .find(|a| a.group_id == "1_increased_experience_gain")
            .unwrap();
        assert!(!affix_allowed(&base, experience, false));
        assert!(affix_allowed(&base, experience, true));
        let jewel = data::data()
            .affixes
            .values()
            .find(|a| {
                pools()
                    .groups
                    .get(&a.group_id)
                    .is_some_and(|types| types.iter().any(|kind| kind == "Socketable"))
            })
            .unwrap();
        assert!(!affix_allowed(&base, jewel, true));
        let unknown = ItemBase {
            base_type: "Trumpet".into(),
            ..base.clone()
        };
        assert!(affix_allowed(&unknown, experience, false));
        assert_eq!(affix_pool_type(&base), Some("Weapon:Melee"));
    }

    #[test]
    fn charm_sizes_roll_only_their_own_affix_families() {
        let small = data::get_item("charms_normal_small_charm").unwrap();
        let grand = data::get_item("charms_normal_grand_charm").unwrap();
        let affix = |id: &str| data::get_affix(id).unwrap();
        let shared_gear_life = data::data()
            .affixes
            .values()
            .find(|a| a.group_id == "15_30_to_life")
            .unwrap();
        let (small_life, grand_life) = (
            affix("small_charm_to_life_t1_bear"),
            affix("grand_charm_to_life_t1_bear"),
        );
        assert_eq!(affix_pool_type(small), Some("Charm:Small"));
        assert!(affix_allowed(small, small_life, false));
        assert!(!affix_allowed(small, grand_life, false));
        assert!(affix_allowed(grand, grand_life, false));
        for base in [small, grand] {
            let per_kill = affix("charm_life_after_each_kill_t1_gravedigger");
            assert!(affix_allowed(base, per_kill, false));
            assert!(!affix_allowed(base, shared_gear_life, false));
        }
    }

    #[test]
    fn charm_elemental_affixes_share_one_element() {
        let fire = "small_charm_to_fire_resistance_t1_fire_cloaking";
        let cold = "small_charm_to_cold_resistance_t1_cold_cloaking";
        let mut charm = make_item("charms_normal_small_charm").unwrap();
        add_affix(&mut charm, fire).unwrap();
        assert!(add_affix(&mut charm, cold).is_err());
        add_affix(&mut charm, "charm_to_additive_fire_damage_t1_fire").unwrap();
        add_affix_with_pool_override(&mut charm, cold, true).unwrap();
        assert!(add_affix(&mut charm, "small_charm_to_life_t1_bear").is_err());
    }

    /// The game gives these runewords one Unholy slot on top of the base's affixes.
    #[test]
    fn fog_flowing_agony_and_babylons_fall_take_one_unholy_roll() {
        for (base, runeword) in [
            ("armors_normal_steel_armor", "rw_fog"),
            ("boots_normal_boots", "rw_flowing_agony"),
            ("armors_normal_steel_armor", "rw_babylon_s_fall"),
        ] {
            let mut item = make_item(base).unwrap();
            assert!(add_affix(&mut item, "random_unholy_movement_speed").is_err());
            apply_runeword(&mut item, runeword).unwrap();
            add_affix(&mut item, "random_unholy_movement_speed").unwrap();
            add_affix(&mut item, "15_30_to_mana_t1_cobra").unwrap();
            assert!(add_affix(&mut item, "random_unholy_to_strength").is_err());
            assert!(
                add_affix_with_pool_override(&mut item, "random_unholy_to_strength", true).is_err()
            );
            set_socket(&mut item, 0, None).unwrap();
            let ids: Vec<_> = item.affixes.iter().map(|eq| eq.affix_id.as_str()).collect();
            assert_eq!(ids, ["15_30_to_mana_t1_cobra"], "{runeword}");
        }
    }
}

/// Random pools contain unrelated effects; only ordinary groups form tier ladders.
pub fn affix_tiers(id: &str) -> Vec<&'static Affix> {
    let Some(affix) = data::get_affix(id) else {
        return vec![];
    };
    if pools().random.contains(&affix.group_id) || affix.group_id.is_empty() {
        return vec![affix];
    }
    let mut tiers: Vec<_> = data::data()
        .affixes
        .values()
        .filter(|a| a.group_id == affix.group_id)
        .collect();
    tiers.sort_by(|a, b| a.tier.cmp(&b.tier).then(a.id.cmp(&b.id)));
    tiers
}

pub fn affix_roll_bounds(id: &str, stars: Option<u32>) -> Option<(f64, f64)> {
    affix_tiers(id)
        .into_iter()
        .filter_map(|a| tier_bounds(a, stars))
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

fn tier_bounds(affix: &Affix, stars: Option<u32>) -> Option<(f64, f64)> {
    affix.value_min?;
    affix.value_max?;
    let a = hsplanner_engine::calc::affix::rolled_affix_value_with_stars(affix, 0., stars).abs();
    let b = hsplanner_engine::calc::affix::rolled_affix_value_with_stars(affix, 1., stars).abs();
    Some((a.min(b), a.max(b)))
}

/// Resolve overlaps to the lowest tier and gaps to the nearest reachable value.
pub fn set_affix_value(item: &mut super::EquippedItem, index: usize, value: f64) -> bool {
    let Some(eq) = item.affixes.get(index) else {
        return false;
    };
    let stars = data::get_item(&item.base_id)
        .filter(|base| data::can_star_forge(&base.slot, &base.rarity))
        .and(item.stars);
    let tiers = affix_tiers(&eq.affix_id);
    apply_affix_value(&mut item.affixes[index], &tiers, stars, value)
}

fn nearest_affix_roll(affix: &Affix, stars: Option<u32>, target: f64) -> Option<(f64, f64)> {
    use hsplanner_engine::calc::{
        affix::{affix_star_multiplier, rolled_affix_value_with_stars},
        star_scaling::stat_star_flat_bonus,
    };
    let (min, max) = (affix.value_min?, affix.value_max?);
    let key = affix.stat_key.as_deref();
    let raw = (target - stat_star_flat_bonus(key, stars)) / affix_star_multiplier(key, stars);
    let mut best = None;
    // Flat rolls round before stars and whole scaled values floor afterward.
    // Check the adjacent whole bases as well as the fractional Percent inverse.
    for base in [min, max, raw, raw.floor(), raw.ceil()] {
        let roll = if min == max {
            1.
        } else {
            ((base - min) / (max - min)).clamp(0., 1.)
        };
        let shown = rolled_affix_value_with_stars(affix, roll, stars).abs();
        let distance = (shown - target).abs();
        // Equivalent fractional rolls must still tie across overlapping tiers.
        let distance = if distance <= 8. * f64::EPSILON * target.max(1.) {
            0.
        } else {
            distance
        };
        if best.is_none_or(|(_, previous, delta)| {
            distance < delta || (distance == delta && shown < previous)
        }) {
            best = Some((roll, shown, distance));
        }
    }
    best.map(|(roll, _, distance)| (roll, distance))
}

fn apply_affix_value(
    eq: &mut hsplanner_engine::calc::types::EquippedAffix,
    tiers: &[&Affix],
    stars: Option<u32>,
    value: f64,
) -> bool {
    if !value.is_finite() {
        return false;
    }
    let mut best = None;
    let mut distance = f64::INFINITY;
    for &tier in tiers {
        let Some((roll, delta)) = nearest_affix_roll(tier, stars, value.abs()) else {
            continue;
        };
        if delta < distance {
            best = Some((tier, roll));
            distance = delta;
        }
    }
    let Some((tier, roll)) = best else {
        return false;
    };
    eq.affix_id = tier.id.clone();
    eq.tier = tier.tier;
    eq.roll = roll;
    eq.custom_value = None;
    true
}

#[cfg(test)]
mod tier_roll_tests {
    use super::*;
    use hsplanner_engine::calc::{affix::rolled_affix_value_with_stars, types::EquippedAffix};

    #[test]
    fn starred_strength_editor_preserves_reachable_value_and_lowest_tier() {
        let mut item = super::super::make_item("base_flask_achemists_flask").unwrap();
        item.stars = Some(5);
        item.affixes.push(EquippedAffix {
            affix_id: "1_5_to_strength_t3_force".into(),
            tier: 3,
            roll: 1.,
            custom_value: Some(999.),
        });
        assert!(set_affix_value(&mut item, 0, 15.));
        let eq = &item.affixes[0];
        assert_eq!(eq.tier, 3);
        assert_eq!(eq.custom_value, None);
        assert_eq!(
            rolled_affix_value_with_stars(
                data::get_affix(&eq.affix_id).unwrap(),
                eq.roll,
                item.stars
            ),
            15.
        );
    }

    #[test]
    fn starred_flat_values_choose_nearest_reachable_and_lower_magnitude_on_ties() {
        use hsplanner_engine::calc::types::{AffixFormat, AffixSign};
        for (sign, cases) in [
            (AffixSign::Plus, [(13.8, 13.), (14., 13.), (14.2, 15.)]),
            (
                AffixSign::Minus,
                [(-15.8, -15.), (-16., -15.), (-16.2, -17.)],
            ),
        ] {
            let affix = Affix {
                id: "strength".into(),
                value_min: Some(5.),
                value_max: Some(15.),
                stat_key: Some("to_strength".into()),
                format: AffixFormat::Flat,
                sign,
                ..Default::default()
            };
            let mut eq = EquippedAffix::default();
            for (requested, expected) in cases {
                assert!(apply_affix_value(&mut eq, &[&affix], Some(5), requested));
                assert_eq!(
                    rolled_affix_value_with_stars(&affix, eq.roll, Some(5)),
                    expected
                );
            }
        }
    }

    #[test]
    fn starred_percent_values_preserve_fractional_rolls_and_sign() {
        use hsplanner_engine::calc::types::{AffixFormat, AffixSign};
        for sign in [AffixSign::Plus, AffixSign::Minus] {
            let affix = Affix {
                id: "cast-rate".into(),
                value_min: Some(5.),
                value_max: Some(15.),
                stat_key: Some("faster_cast_rate".into()),
                format: AffixFormat::Percent,
                sign,
                ..Default::default()
            };
            let mut eq = EquippedAffix::default();
            assert!(apply_affix_value(&mut eq, &[&affix], Some(5), 12.5));
            let expected = if sign == AffixSign::Minus {
                -12.5
            } else {
                12.5
            };
            assert!(
                (rolled_affix_value_with_stars(&affix, eq.roll, Some(5)) - expected).abs() < 1e-10
            );
        }
    }

    #[test]
    fn fractional_roundoff_does_not_select_a_higher_overlapping_tier() {
        let low = Affix {
            id: "low".into(),
            tier: 1,
            value_min: Some(0.),
            value_max: Some(11.),
            stat_key: Some("faster_cast_rate".into()),
            format: hsplanner_engine::calc::types::AffixFormat::Percent,
            ..Default::default()
        };
        let high = Affix {
            id: "high".into(),
            tier: 2,
            value_max: Some(1.),
            ..low.clone()
        };
        let mut eq = EquippedAffix::default();
        assert!(apply_affix_value(&mut eq, &[&low, &high], Some(5), 1.));
        assert_eq!(eq.tier, 1);
        assert!((rolled_affix_value_with_stars(&low, eq.roll, Some(5)) - 1.).abs() < 1e-10);
    }

    #[test]
    fn defense_family_changes_tier_and_roll_and_clears_override() {
        let id = "25_50_enhanced_defense_t1_armorer_s";
        let tiers = affix_tiers(id);
        assert_eq!(tiers.len(), 5);
        assert_eq!(affix_roll_bounds(id, None), Some((20., 225.)));
        let mut item = super::super::EquippedItem::default();
        item.affixes.push(EquippedAffix {
            affix_id: id.into(),
            tier: 1,
            roll: 1.,
            custom_value: Some(999.),
        });
        for (value, tier) in [(40., 1), (20., 2), (70., 3), (100., 4), (225., 5)] {
            assert!(set_affix_value(&mut item, 0, value));
            let eq = &item.affixes[0];
            assert_eq!(eq.tier, tier);
            assert_eq!(eq.custom_value, None);
            assert!(
                (rolled_affix_value_with_stars(
                    data::get_affix(&eq.affix_id).unwrap(),
                    eq.roll,
                    None
                ) - value)
                    .abs()
                    < 0.001
            );
        }
    }

    #[test]
    fn random_pool_effects_do_not_become_tiers_of_other_stats() {
        let affix = data::data()
            .affixes
            .values()
            .find(|a| a.group_id == "random_unholy")
            .unwrap();
        assert_eq!(affix_tiers(&affix.id).len(), 1);
    }

    #[test]
    fn negative_values_and_gaps_resolve_to_reachable_rolls() {
        use hsplanner_engine::calc::types::{AffixFormat, AffixSign};
        let low = Affix {
            id: "low".into(),
            tier: 1,
            value_min: Some(10.),
            value_max: Some(20.),
            sign: AffixSign::Minus,
            format: AffixFormat::Percent,
            ..Default::default()
        };
        let high = Affix {
            id: "high".into(),
            tier: 2,
            value_min: Some(30.),
            value_max: Some(40.),
            ..low.clone()
        };
        let mut eq = EquippedAffix::default();
        for (requested, expected, tier) in [
            (0., -10., 1),
            (25., -20., 1),
            (28., -30., 2),
            (100., -40., 2),
        ] {
            assert!(apply_affix_value(&mut eq, &[&low, &high], None, requested));
            assert_eq!(eq.tier, tier);
            let affix = if tier == 1 { &low } else { &high };
            assert_eq!(
                rolled_affix_value_with_stars(affix, eq.roll, None),
                expected
            );
        }
        assert!(!apply_affix_value(&mut eq, &[&low], None, f64::NAN));
    }
}

/// Pin a crystal's value as it rolls on this item; the engine uses custom_value to replace its range.
pub fn set_forge_value(item: &mut super::EquippedItem, index: usize, value: f64) -> bool {
    let Some(base) = data::get_item(&item.base_id) else {
        return false;
    };
    let Some(eq) = item.forged_mods.get_mut(index) else {
        return false;
    };
    let Some(affix) = data::get_crystal_mod_on(base, &eq.affix_id) else {
        return false;
    };
    if !apply_affix_value(eq, &[&affix], None, value) {
        return false;
    }
    eq.custom_value =
        Some(hsplanner_engine::calc::affix::rolled_affix_value_with_stars(&affix, eq.roll, None));
    true
}
