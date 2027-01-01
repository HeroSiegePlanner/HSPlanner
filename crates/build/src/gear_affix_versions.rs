//! The game gives one affix a row per kind of item, so the same Life rolls lower on a ring than on a chest.
use super::affix_pools::{affix_allowed, affix_tiers, apply_affix_value};
use hsplanner_engine::calc::{
    affix::rolled_affix_value,
    data,
    types::{Affix, AffixKind, EquippedItem, ItemBase},
};
use std::{collections::HashMap, sync::LazyLock};

static VERSIONS: LazyLock<HashMap<Identity, Vec<&'static Affix>>> = LazyLock::new(|| {
    let mut versions: HashMap<_, Vec<_>> = HashMap::new();
    for affix in data::data().affixes.values() {
        versions.entry(identity(affix)).or_default().push(affix);
    }
    versions
});

type Identity = (String, u32, Option<AffixKind>);

/// What all versions share. Their names differ only in spaces and apostrophes.
fn identity(affix: &Affix) -> Identity {
    let letters = affix.name.chars().filter(char::is_ascii_alphanumeric);
    let name = letters.map(|letter| letter.to_ascii_lowercase()).collect();
    (name, affix.tier, affix.kind)
}

/// The version this base rolls of an affix made for other items.
pub(super) fn own_version(base: &ItemBase, affix: &Affix) -> Option<&'static Affix> {
    if affix_allowed(base, affix, false) {
        return None;
    }
    let versions = VERSIONS.get(&identity(affix))?;
    let mut own = versions.iter().copied();
    own.find(|version| affix_allowed(base, version, false))
}

/// Turns affixes made for other items into the versions of this base, with the same number or the nearest one.
pub(crate) fn settle_affixes(item: &mut EquippedItem) {
    let Some(base) = data::get_item(&item.base_id) else {
        return;
    };
    for worn in &mut item.affixes {
        let Some(affix) = data::get_affix(&worn.affix_id) else {
            continue;
        };
        let Some(own) = own_version(base, affix) else {
            continue;
        };
        worn.affix_id.clone_from(&own.id);
        if worn.custom_value.is_none() {
            let value = rolled_affix_value(affix, worn.roll);
            apply_affix_value(worn, &affix_tiers(&own.id), None, value);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{BuildSnapshot, gear::*};
    use hsplanner_engine::calc::{
        data,
        types::{EquippedAffix, ItemBase},
    };
    use std::collections::BTreeSet;

    const RING: &str = "rings_normal_bronze_ring";
    const HELMET: &str = "helmet_normal_cap";
    const BOOTS: &str = "boots_normal_boots";
    const CHEST: &str = "armors_normal_steel_armor";
    const BELT: &str = "belts_normal_sash";
    const GLOVES: &str = "gloves_normal_leather_gloves";
    const MACE: &str = "base_mace_flail";
    const WAND: &str = "base_spell_yew_wand";
    const SHIELD: &str = "shields_normal_wooden_shield";
    const POTION: &str = "potion_normal_life_potion";

    #[test]
    fn all_versions_of_an_affix_feed_one_stat() {
        let mut mixed: Vec<_> = super::VERSIONS
            .iter()
            .filter(|((.., kind), versions)| {
                let stat = &versions[0].stat_key;
                kind.is_some() && versions.iter().any(|affix| affix.stat_key != *stat)
            })
            .map(|((name, tier, _), _)| format!("{name} {tier}"))
            .collect();
        mixed.sort();
        assert!(mixed.is_empty(), "{mixed:?}");
    }

    /// What the affix with this text rolls on the base, from tier 1 up.
    fn ranges(base: Option<&ItemBase>, text: &str) -> String {
        let affixes = data::data().affixes.values();
        let mut tiers: Vec<_> = affixes
            .filter(|affix| base.is_none_or(|base| affix_allowed(base, affix, false)))
            .filter_map(|affix| {
                let (low, high) = (affix.value_min?, affix.value_max?);
                let (range, shown) = if low == high {
                    (low.to_string(), low.to_string())
                } else {
                    (format!("{low}-{high}"), format!("[{low}-{high}]"))
                };
                // The value comes last where the chance to cast has the same range.
                let (before, after) = affix.description.rsplit_once(&shown)?;
                let same = format!("{before}#{after}") == text;
                same.then_some((affix.tier, range))
            })
            .collect();
        tiers.sort();
        let ranges: Vec<_> = tiers.into_iter().map(|(_, range)| range).collect();
        ranges.join(" ")
    }

    #[test]
    fn common_items_roll_the_affix_ranges_of_the_game() {
        for (id, expected, texts) in [
            (
                RING,
                "5-15 10-30 20-60 30-90 40-120",
                &["+# to Attack Rating"][..],
            ),
            (
                RING,
                "5-20 10-40 20-80 35-120 50-160",
                &["+# to Life", "+# to Mana"],
            ),
            (
                RING,
                "3-8 5-12 7-18 9-24 11-30",
                &[
                    "+#% to Fire Resistance",
                    "+#% to Cold Resistance",
                    "+#% to Poison Resistance",
                    "+#% to Lightning Resistance",
                    "+#% to Arcane Resistance",
                ],
            ),
            (
                RING,
                "1-3 2-6 3-9 4-12 5-15",
                &[
                    "+# to Strength",
                    "+# to Dexterity",
                    "+# to Intelligence",
                    "+# to Armor",
                    "+# to Vitality",
                    "+# to Energy",
                    "+#% Increased Movement Speed",
                    "Life Increased by #%",
                    "Mana Increased by #%",
                ],
            ),
            (
                RING,
                "1-2 1-4 2-6 2-8 3-10",
                &["+#% to All Resistances", "+# to All Attributes"],
            ),
            (
                RING,
                "5-25 10-40 15-65 20-80 25-100",
                &["+#% Enhanced Damage"],
            ),
            (
                RING,
                "4-10 7-16 10-22 13-28 16-34",
                &["+#% of Damage Returned to the Attacker"],
            ),
            (
                RING,
                "2-5 3-8 4-11 5-13 6-15",
                &["Skill Haste Increased by #%"],
            ),
            (RING, "10 15 20 25 30", &["+#% Magic Find (Based on Level)"]),
            (
                RING,
                "5-10 7-15 9-20 11-25 13-30",
                &["Ailment Damage increased by #%"],
            ),
            (
                HELMET,
                "1-2 2-4 2-6 3-8 3-10",
                &["+#% Increased Experience Gain"],
            ),
            (
                HELMET,
                "10-30 30-60 60-120 120-260 260-400",
                &["+# to Life", "+# to Mana"],
            ),
            (
                HELMET,
                "3-10 6-25 10-35 15-50 20-60",
                &[
                    "+#% to Fire Resistance",
                    "+#% to Cold Resistance",
                    "+#% to Poison Resistance",
                    "+#% to Lightning Resistance",
                    "+#% to Arcane Resistance",
                ],
            ),
            (
                HELMET,
                "1-4 2-8 3-12 4-16 5-20",
                &[
                    "Life Increased by #%",
                    "Mana Increased by #%",
                    "+#% Increased Defense",
                ],
            ),
            (
                HELMET,
                "1-3 2-6 3-9 4-12 5-15",
                &[
                    "+#% to All Resistances",
                    "+#% Ignore Fire Resistance",
                    "+#% Ignore Cold Resistance",
                    "+#% Ignore Poison Resistance",
                    "+#% Ignore Lightning Resistance",
                    "+#% Ignore Arcane Resistance",
                    "+# to All Attributes",
                ],
            ),
            (
                HELMET,
                "1-5 3-10 5-15 7-25 8-30",
                &[
                    "+# to Strength",
                    "+# to Dexterity",
                    "+# to Intelligence",
                    "+# to Energy",
                ],
            ),
            (
                HELMET,
                "1 1-2 1-3 2-4 2-5",
                &["+# to Summon Skills", "+# to Light Radius"],
            ),
            (HELMET, "1 1-2 1-4 2-6 3-8", &["+# to Random Skill"]),
            (CHEST, "1-2 1-3 2-4 2-6 3-8", &["+# to Random Skill"]),
            (
                WAND,
                "3-6 5-10 10 15-30 20-50",
                &["[5-20]% Chance when Casting to cast Random Skill Level #"],
            ),
            (
                MACE,
                "3-6 5-10 10 15-30 20-50",
                &[
                    "[5-20]% Chance when Attacking to cast Random Skill Level #",
                    "[3-8]% Chance when Striking to cast Random Skill Level #",
                ],
            ),
            (
                HELMET,
                "10-25 20-50 30-75 40-100 50-150",
                &["+#% Defense vs Missiles"],
            ),
            (
                HELMET,
                "5-13 8-21 11-29 14-37 17-45",
                &["+#% of Damage Returned to the Attacker"],
            ),
            (
                HELMET,
                "3-10 4-15 5-20 10-35 15-50",
                &[
                    "Magic Skill Damage increased by #%",
                    "Fire Skill Damage increased by #%",
                    "Cold Skill Damage increased by #%",
                    "Poison Skill Damage increased by #%",
                    "Lightning Skill Damage increased by #%",
                    "Arcane Skill Damage increased by #%",
                ],
            ),
            (HELMET, "1 1-2 1-3 1-4 2-5", &["+# to Physical Skills"]),
            (
                HELMET,
                "1-2 2-3 2-4 3-5 3-6",
                &["Explosion area of effect increased by #%"],
            ),
            (
                HELMET,
                "5-20 10-30 15-40 20-55 25-75",
                &["Attack Damage increased by #%"],
            ),
            (
                BOOTS,
                "1-10 2-14 3-18 4-22 5-26",
                &["+#% Extra Gold Dropped From Kills"],
            ),
            (
                BOOTS,
                "5-10 10-20 15-30 20-40 25-50",
                &["+#% Increased Attack Speed"],
            ),
            (
                BOOTS,
                "1-4 3-7 5-10 7-13 9-16",
                &["+#% of Movement Speed Converted to Total Damage Dealt"],
            ),
            (
                CHEST,
                "3-6 5-10 10 15-30 20-50",
                &["[3-6]% Chance when Struck to cast Random Skill Level #"],
            ),
            (
                CHEST,
                "1-4 2-8 3-12 4-16 5-20",
                &[
                    "+#% to Summon Resistances",
                    "+#% Fire Damage Absorbed",
                    "+#% Cold Damage Absorbed",
                    "+#% Poison Damage Absorbed",
                    "+#% Lightning Damage Absorbed",
                    "+#% Magic Damage Absorbed",
                ],
            ),
            (
                CHEST,
                "1-2 1-3 1-4 2-6 2-8",
                &["All Damage Taken Reduced by #%"],
            ),
            (
                CHEST,
                "3-5 4-8 5-12 6-15 7-20",
                &["Ailment Damage increased by #%"],
            ),
            (
                CHEST,
                "1-5 2-10 3-15 4-20 5-25",
                &[
                    "+#% of Physical Damage taken as Cold",
                    "+#% of Physical Damage taken as Arcane",
                ],
            ),
            (
                SHIELD,
                "5-10 10-20 15-30 20-40 25-50",
                &["Sentry Duration increased by #%"],
            ),
            (
                GLOVES,
                "2-5 4-10 6-15 8-20 10-30",
                &["Extra Damage to Stunned Monsters #%"],
            ),
            (
                MACE,
                "3-8 5-12 7-16 12-20 18-24",
                &["+# to Flat Physical Damage"],
            ),
            (BELT, "2-10 4-15 6-20 8-25 10-30", &["Slows target by #%"]),
            (
                MACE,
                "3-5 4-8 5-11 6-13 7-16",
                &["Extra Damage to Monsters inflicted with Ailments #%"],
            ),
            (
                POTION,
                "15-25 20-35 25-50 30-65 35-100",
                &[
                    "Life Regeneration increased by #%",
                    "Mana Regeneration increased by #%",
                    "+#% of Life Regeneration happens instantly",
                    "+#% of Mana Regeneration happens instantly",
                ],
            ),
            (
                POTION,
                "5-20 10-30 15-40 20-50 25-60",
                &["+#% Faster Regeneration"],
            ),
            (
                POTION,
                "2-5 3-8 4-10 5-12 6-15",
                &["+#% chance to gain a Potion Stack on Kill"],
            ),
            (
                POTION,
                "0.05-0.1 0.075-0.125 0.1-0.15 0.125-0.2 0.175-0.25",
                &["+# Potion Stacks per second"],
            ),
            (
                POTION,
                "25-50 50-100 75-150 150-300 250-500",
                &[
                    "+# Life Regenerated Over Time",
                    "+# Mana Regenerated Over Time",
                ],
            ),
            (
                POTION,
                "1 1-2 1-3 1-4 2-5",
                &["+# s Potion Effect Duration"],
            ),
        ] {
            for text in texts {
                assert_eq!(ranges(data::get_item(id), text), expected, "{id} {text}");
            }
        }
    }

    #[test]
    fn potions_roll_ten_families_that_nothing_else_rolls() {
        let affixes = data::data().affixes.values();
        let potion = data::get_item(POTION).unwrap();
        let own = affixes.filter(|affix| affix_allowed(potion, affix, false));
        let families: BTreeSet<_> = own.map(|affix| affix.group_id.as_str()).collect();
        assert_eq!(families.len(), 10, "{families:?}");
        for affix in data::data().affixes.values() {
            let taken = [RING, HELMET, BOOTS, CHEST, BELT, GLOVES, MACE, SHIELD]
                .into_iter()
                .find(|id| affix_allowed(data::get_item(id).unwrap(), affix, false));
            if families.contains(affix.group_id.as_str()) {
                assert_eq!(taken, None, "{}", affix.id);
            }
        }
    }

    #[test]
    fn bases_roll_the_affixes_without_a_number() {
        let kinds = [
            "Amulet", "Belt", "Boots", "Chest", "Gloves", "Helmet", "Ring", "Shield",
        ];
        for (id, rolled_by) in [
            ("cannot_be_frozen", &["Chest", "Shield"][..]),
            ("half_freeze_duration", &["Boots", "Helmet", "Ring"]),
            ("movement_phasing", &["Boots"]),
        ] {
            let affixes = data::data().affixes.values();
            let rows: Vec<_> = affixes.filter(|row| row.group_id == id).collect();
            assert_eq!(rows.len(), 1, "{id}");
            for kind in kinds {
                let mut bases = data::data()
                    .items
                    .values()
                    .filter(|base| base.rarity == "common" && affix_pool_type(base) == Some(kind));
                assert_eq!(
                    affix_allowed(bases.next().unwrap(), rows[0], false),
                    rolled_by.contains(&kind),
                    "{id} on {kind}"
                );
            }
        }
    }

    #[test]
    fn jewels_roll_the_ranges_of_the_game() {
        for (group, ranges) in [
            (
                "jewel_to_all_resistances",
                [(1., 1.), (1., 2.), (1., 3.), (2., 4.), (2., 5.)],
            ),
            (
                "jewel_faster_cast_rate",
                [(1., 1.), (1., 2.), (1., 3.), (1., 4.), (2., 5.)],
            ),
            (
                "jewel_to_minimum_weapon_damage",
                [(2., 4.), (3., 6.), (4., 8.), (5., 10.), (6., 12.)],
            ),
            (
                "jewel_to_maximum_weapon_damage",
                [(2., 4.), (3., 6.), (4., 8.), (5., 10.), (6., 12.)],
            ),
        ] {
            let affixes = data::data().affixes.values();
            let mut rows: Vec<_> = affixes.filter(|row| row.group_id == group).collect();
            rows.sort_by_key(|row| row.tier);
            assert!(rows.iter().all(|row| jewel_affix_allowed(row)), "{group}");
            let rolled: Vec<_> = rows
                .iter()
                .filter_map(|row| row.value_min.zip(row.value_max))
                .collect();
            assert_eq!(rolled, ranges, "{group}");
        }
    }

    #[test]
    fn equipping_gives_an_affix_the_version_of_the_base() {
        let mut ring = make_item(RING).unwrap();
        ring.affixes.push(EquippedAffix {
            affix_id: "15_30_to_life_t3_whale".into(),
            tier: 3,
            roll: 1.,
            ..Default::default()
        });
        let mut snapshot = BuildSnapshot::default();
        commit(&mut snapshot, "ring_1", Some(ring), false, false).unwrap();
        let worn = &snapshot.inventory["ring_1"].affixes[0];
        assert_eq!(
            (worn.affix_id.as_str(), worn.tier),
            ("large_charm_to_life_t4_mammoth", 4)
        );
    }

    #[test]
    fn show_all_offers_an_affix_in_the_version_of_the_base_alone() {
        let ring = data::get_item(RING).unwrap();
        for (id, offered) in [
            ("large_charm_to_life_t3_whale", true),
            ("15_30_to_life_t3_whale", false),
            ("small_charm_to_life_t3_whale", false),
            // Rings roll no Light Radius, so any version of it will do.
            ("1_2_to_light_radius_t3_torch", true),
            ("grand_charm_to_light_radius_t3_torch", true),
        ] {
            let affix = data::get_affix(id).unwrap();
            assert_eq!(affix_allowed(ring, affix, true), offered, "{id}");
        }
    }

    #[test]
    fn a_ring_takes_resistances_of_two_elements() {
        let mut ring = make_item(RING).unwrap();
        for id in [
            "large_charm_to_fire_resistance_t1_fire_cloaking",
            "large_charm_to_cold_resistance_t1_cold_cloaking",
        ] {
            assert_eq!(add_affix(&mut ring, id), Ok(()), "{id}");
        }
    }
}
