//! Reads the gear of saves and share codes, with the affixes that have moved to other rows since.
use crate::gear::{affix_allowed, affix_pool_type, runeword_id, settle_affixes};
use hsplanner_engine::calc::{
    data,
    types::{EquippedItem, Inventory, ItemBase},
};
use serde::{Deserialize, Deserializer};

/// Superior, Exceptional, Astral and Quantum once had the same rows on every base.
const OLD_QUALITIES: &str = "enhanced_defense_damage_and_";
/// Rings and charms once shared the Enhanced Defense of the other gear.
const OLD_DEFENSE: &str = "25_50_enhanced_defense_";
/// Stats that have moved: the item or runeword, the old key and the new one.
const MOVED_STATS: [(&str, &str, &str); 10] = [
    (
        "belt_heroic_gladiator_king_s_belt",
        "extra_damage_bleeding",
        "extra_physical_dmg_to_bleeding",
    ),
    (
        "boots_heroic_astral_roamers",
        "extra_damage_shadow_burning",
        "extra_arcane_dmg_to_shadowburn",
    ),
    (
        "boots_heroic_brutal_roamers",
        "extra_damage_bleeding",
        "extra_physical_dmg_to_bleeding",
    ),
    (
        "boots_heroic_chilling_roamers",
        "extra_damage_frost_bitten",
        "extra_cold_dmg_to_frostbitten",
    ),
    (
        "gloves_heroic_death_knights_gauntlets",
        "extra_damage_bleeding",
        "extra_physical_dmg_to_bleeding",
    ),
    (
        "gloves_heroic_rimskin_assassins",
        "extra_damage_bleeding",
        "extra_physical_dmg_to_bleeding",
    ),
    ("rw_disaster_2h", "all_skills", "all_skills_redneck"),
    ("rw_hydrangea_2h", "all_skills", "all_skills_amazon"),
    ("rw_justice", "block_chance", "increased_block_chance"),
    ("rw_shelter", "block_chance", "increased_block_chance"),
];

pub(crate) fn item<'de, D: Deserializer<'de>>(source: D) -> Result<EquippedItem, D::Error> {
    EquippedItem::deserialize(source).map(moved)
}

pub(crate) fn inventory<'de, D: Deserializer<'de>>(source: D) -> Result<Inventory, D::Error> {
    let gear = Inventory::deserialize(source)?.into_iter();
    Ok(gear.map(|(slot, item)| (slot, moved(item))).collect())
}

/// The item with its affixes as the base rolls them now; a base without qualities loses its own.
fn moved(mut item: EquippedItem) -> EquippedItem {
    let Some(base) = data::get_item(&item.base_id) else {
        return item;
    };
    let defense = match affix_pool_type(base) {
        Some("Ring" | "Charm:Large" | "Charm:Grand") => "large_grand_charm_enhanced_defense_",
        Some("Charm:Small") => "small_charm_enhanced_defense_",
        _ => "gear_enhanced_defense_",
    };
    item.affixes.retain_mut(|worn| {
        if let Some(tier) = worn.affix_id.strip_prefix(OLD_DEFENSE) {
            worn.affix_id = format!("{defense}{tier}");
        }
        let old_quality = worn.affix_id.strip_prefix(OLD_QUALITIES);
        let Some(name) = old_quality.and_then(|id| id.rsplit('_').next()) else {
            return true;
        };
        let rows = data::data()
            .affixes
            .values()
            .filter(|row| row.name.eq_ignore_ascii_case(name) && affix_allowed(base, row, false));
        let Some(own) = rows.max_by_key(|row| row.tier) else {
            return false;
        };
        worn.affix_id.clone_from(&own.id);
        worn.tier = own.tier;
        // The old row counted affixes, so only a larger number can be a roll.
        worn.custom_value = worn
            .custom_value
            .filter(|value| Some(*value) >= own.value_min);
        true
    });
    settle_affixes(&mut item);
    move_typed_stats(&mut item, base);
    item
}

/// Numbers typed on a stat follow it to its new key.
fn move_typed_stats(item: &mut EquippedItem, base: &ItemBase) {
    let word = runeword_id(item);
    for (owner, old, new) in MOVED_STATS {
        let typed = if owner == base.id {
            &mut item.implicit_overrides
        } else if Some(owner) == word {
            &mut item.runeword_overrides
        } else {
            continue;
        };
        if let Some(value) = typed.remove(old) {
            typed.insert(new.into(), value);
        }
    }
    // Shields with a percent of their own once had both in one number.
    let stat = |key: &str| Some(base.implicit.as_ref()?.get(key)?.as_ranged());
    let Some(((block, _), (low, high))) = stat("block_chance").zip(stat("increased_block_chance"))
    else {
        return;
    };
    let typed = &mut item.implicit_overrides;
    let sum = typed.get("block_chance").copied();
    if let Some(sum) = sum.filter(|sum| (block + low..=block + high).contains(sum)) {
        typed.remove("block_chance");
        typed.insert("increased_block_chance".into(), sum - block);
    }
}

#[cfg(test)]
mod tests {
    use super::moved;
    use crate::{
        BuildSnapshot, codec,
        gear::{add_affix, apply_runeword, make_item, set_affix_chance, set_affix_skill},
        library::StashEntry,
        loadout::Loadouts,
        notes::Notes,
    };
    use hsplanner_engine::calc::{
        affix::rolled_affix_value,
        data,
        types::{EquippedAffix, EquippedItem},
    };
    use serde::{Serialize, de::DeserializeOwned};
    use std::collections::HashMap;

    #[test]
    fn a_typed_number_of_affixes_is_no_roll() {
        // 4 is what Quantum adds, 388 the roll of a real item.
        for (typed, kept) in [(4., None), (388., Some(388.))] {
            let item = moved(EquippedItem {
                base_id: "armors_boneweave".into(),
                affixes: vec![EquippedAffix {
                    affix_id: "enhanced_defense_damage_and_4_affixes_t10_quantum".into(),
                    tier: 10,
                    roll: 0.5,
                    custom_value: Some(typed),
                    ..Default::default()
                }],
                ..Default::default()
            });
            assert_eq!(item.affixes[0].custom_value, kept);
        }
    }

    #[test]
    fn the_skill_and_chance_an_affix_rolled_are_saved_and_shared() {
        let mut chest = make_item("armors_normal_steel_armor").unwrap();
        let struck = "chance_when_struck_to_cast_x_level_x_t1_juggernaut_s";
        add_affix(&mut chest, struck).unwrap();
        set_affix_skill(&mut chest, 0, Some("comet")).unwrap();
        assert!(set_affix_chance(&mut chest, 0, 4.));
        let mut build = BuildSnapshot::default();
        build.inventory.insert("armor".into(), chest.clone());

        let saved = serde_json::to_string(&build).unwrap();
        let read: BuildSnapshot = serde_json::from_str(&saved).unwrap();
        let code = codec::encode(&build, &Notes::default()).unwrap();
        let (shared, _) = codec::decode(&code).unwrap();
        for build in [read, shared] {
            let worn = &build.inventory["armor"].affixes[0];
            assert_eq!(worn.skill_id.as_deref(), Some("comet"));
            assert_eq!(worn.chance, Some(4.));
        }
    }

    #[test]
    fn an_affix_of_other_items_keeps_its_number_in_the_version_of_its_base() {
        let (ring, chest) = ("rings_normal_bronze_ring", "armors_boneweave");
        let grand = "charms_normal_grand_charm";
        for (base, saved, roll, own, value) in [
            (
                ring,
                "15_30_to_life_t3_whale",
                1.,
                "large_charm_to_life_t4_mammoth",
                120.,
            ),
            // No ring rolls 400.
            (
                ring,
                "15_30_to_life_t5_mastodon",
                1.,
                "large_charm_to_life_t5_mastodon",
                160.,
            ),
            // The game writes some names apart and with another apostrophe on rings and charms.
            (
                ring,
                "7_15_to_fire_resistance_t2_fireproof",
                0.,
                "large_charm_to_fire_resistance_t1_fire_cloaking",
                6.,
            ),
            (
                ring,
                "life_increased_by_1_4_t1_foxheart_s",
                1.,
                "large_charm_life_increased_by_t2_wolfheart_s",
                4.,
            ),
            (
                ring,
                "gear_enhanced_defense_t2_defender_s",
                0.,
                "large_grand_charm_enhanced_defense_t2_defender_s",
                50.,
            ),
            (
                ring,
                "1_3_to_all_attributes_t1_wholeness",
                1.,
                "ring_to_all_attributes_t2_totality",
                3.,
            ),
            (
                grand,
                "2_15_increased_movement_speed_t1_walking",
                7. / 13.,
                "large_grand_charm_increased_movement_speed_t2_traveling",
                9.,
            ),
            (
                chest,
                "large_charm_to_life_t4_mammoth",
                1.,
                "15_30_to_life_t3_whale",
                120.,
            ),
        ] {
            for typed in [None, Some(777.)] {
                let item = moved(EquippedItem {
                    base_id: base.into(),
                    affixes: vec![EquippedAffix {
                        affix_id: saved.into(),
                        tier: data::get_affix(saved).unwrap().tier,
                        roll,
                        custom_value: typed,
                        ..Default::default()
                    }],
                    ..Default::default()
                });
                let worn = &item.affixes[0];
                let row = data::get_affix(&worn.affix_id).unwrap();
                assert_eq!(worn.tier, row.tier, "{saved}");
                assert_eq!(worn.custom_value, typed, "{saved}");
                let family = &data::get_affix(own).unwrap().group_id;
                assert_eq!(&row.group_id, family, "{saved}");
                if typed.is_none() {
                    let shown = rolled_affix_value(row, worn.roll);
                    assert_eq!((worn.affix_id.as_str(), shown), (own, value), "{saved}");
                }
            }
        }
    }

    #[test]
    fn a_number_typed_on_a_stat_follows_it_to_its_new_key() {
        for (base, old, typed, new, kept) in [
            (
                "boots_heroic_brutal_roamers",
                "extra_damage_bleeding",
                20.,
                "extra_physical_dmg_to_bleeding",
                20.,
            ),
            (
                "boots_heroic_astral_roamers",
                "extra_damage_shadow_burning",
                20.,
                "extra_arcane_dmg_to_shadowburn",
                20.,
            ),
            (
                "boots_heroic_chilling_roamers",
                "extra_damage_frost_bitten",
                20.,
                "extra_cold_dmg_to_frostbitten",
                20.,
            ),
            // 55% and 20-30% more of it once made 75-85%.
            (
                "shield_satanic_blessed_defender",
                "block_chance",
                78.,
                "increased_block_chance",
                23.,
            ),
            // This one has always had the stat, and that shield its block alone.
            (
                "gloves_satanic_pit_fighter_s_bone_crushers",
                "extra_damage_bleeding",
                20.,
                "extra_damage_bleeding",
                20.,
            ),
            (
                "shield_satanic_the_templar",
                "block_chance",
                78.,
                "block_chance",
                78.,
            ),
        ] {
            let item = moved(EquippedItem {
                base_id: base.into(),
                implicit_overrides: HashMap::from([(old.into(), typed)]),
                ..Default::default()
            });
            let expected = HashMap::from([(new.to_owned(), kept)]);
            assert_eq!(item.implicit_overrides, expected, "{base}");
            assert_eq!(moved(item).implicit_overrides, expected, "{base} again");
        }
    }

    #[test]
    fn a_number_typed_on_a_runeword_follows_its_stat_too() {
        for (base, word, old, new) in [
            (
                "base_polearm_yari",
                "rw_disaster_2h",
                "all_skills",
                "all_skills_redneck",
            ),
            (
                "base_bow_long_bow",
                "rw_hydrangea_2h",
                "all_skills",
                "all_skills_amazon",
            ),
            (
                "shields_normal_aegis",
                "rw_shelter",
                "block_chance",
                "increased_block_chance",
            ),
            (
                "shields_normal_aegis",
                "rw_justice",
                "all_skills",
                "all_skills",
            ),
        ] {
            let mut item = make_item(base).unwrap();
            apply_runeword(&mut item, word).unwrap();
            item.runeword_overrides = HashMap::from([(old.into(), 6.)]);
            let expected = HashMap::from([(new.to_owned(), 6.)]);
            assert_eq!(moved(item).runeword_overrides, expected, "{word}");
        }
    }

    #[test]
    fn an_unholy_roll_never_becomes_an_affix_of_the_same_name() {
        let unholy = "random_unholy_to_strength";
        let mut chest = make_item("armors_normal_steel_armor").unwrap();
        apply_runeword(&mut chest, "rw_fog").unwrap();
        add_affix(&mut chest, unholy).unwrap();
        assert_eq!(moved(chest).affixes[0].affix_id, unholy);
    }

    #[test]
    fn saved_affixes_are_read_as_their_base_rolls_them() {
        fn read<T: Serialize + DeserializeOwned>(value: &T) -> T {
            serde_json::from_value(serde_json::to_value(value).unwrap()).unwrap()
        }
        let superior = "enhanced_defense_damage_and_1_affix_t9_superior";
        let quantum = "enhanced_defense_damage_and_4_affixes_t10_quantum";
        let guardian = "25_50_enhanced_defense_t5_guardian_s";
        let magic_find = "3_10_increased_magic_find_t1_luck";
        for (base, saved, expected) in [
            (
                "armors_boneweave",
                &[superior, guardian][..],
                &[
                    "quality_enhanced_defense_t5_superior",
                    "gear_enhanced_defense_t5_guardian_s",
                ][..],
            ),
            (
                "armors_normal_steel_armor",
                &[quantum],
                &["quality_enhanced_defense_t2_quantum"],
            ),
            (
                "base_throwing_javelin",
                &[superior],
                &["quality_enhanced_damage_t1_superior"],
            ),
            // Without a grade the base may have any tier.
            (
                "base_polearm_tribal_spear",
                &[superior],
                &["quality_enhanced_damage_t5_superior"],
            ),
            (
                "rings_normal_bronze_ring",
                &[magic_find, superior, guardian],
                &[
                    magic_find,
                    "large_grand_charm_enhanced_defense_t5_guardian_s",
                ],
            ),
            (
                "charms_normal_large_charm",
                &[guardian],
                &["large_grand_charm_enhanced_defense_t5_guardian_s"],
            ),
            (
                "charms_normal_small_charm",
                &[guardian],
                &["small_charm_enhanced_defense_t5_guardian_s"],
            ),
            ("gloves_normal_demonbraces", &[superior], &[]),
            // What the base does not roll in any version stays where "Show all" has put it.
            (
                "rings_normal_bronze_ring",
                &["quality_enhanced_defense_t5_quantum"],
                &["quality_enhanced_defense_t5_quantum"],
            ),
        ] {
            let tier = |id: &str| -> u32 {
                let (_, rest) = id.rsplit_once("_t").unwrap();
                rest.split('_').next().unwrap().parse().unwrap()
            };
            let affix = |id: &&str| EquippedAffix {
                affix_id: id.to_string(),
                tier: tier(id),
                roll: 0.5,
                ..Default::default()
            };
            let item = EquippedItem {
                base_id: base.into(),
                affixes: saved.iter().map(affix).collect(),
                ..Default::default()
            };
            let gear = HashMap::from([("armor".to_owned(), item.clone())]);
            let snapshot = BuildSnapshot {
                inventory: gear.clone(),
                merc_inventory: gear,
                ..Default::default()
            };
            let loadouts = Loadouts::from_snapshot(&snapshot);
            let stashed = StashEntry {
                item: item.clone(),
                ..Default::default()
            };
            let code = codec::encode_loadouts_with_stash(
                None,
                &snapshot,
                &Notes::default(),
                &loadouts,
                std::slice::from_ref(&stashed),
            )
            .unwrap();
            let shared = codec::decode_shared(&code).unwrap();
            let mut active = BuildSnapshot::default();
            read(&loadouts).apply_active(&mut active);
            let build = read(&snapshot);
            let mut items = vec![read(&stashed).item, shared.stash[0].clone()];
            for build in [build, active, shared.snapshot] {
                items.push(build.inventory["armor"].clone());
                items.push(build.merc_inventory["armor"].clone());
            }
            for item in items {
                let ids: Vec<_> = item.affixes.iter().map(|eq| eq.affix_id.as_str()).collect();
                assert_eq!(ids, expected, "{base}");
                for eq in &item.affixes {
                    assert_eq!((eq.tier, eq.roll), (tier(&eq.affix_id), 0.5), "{base}");
                }
            }
        }
    }
}
