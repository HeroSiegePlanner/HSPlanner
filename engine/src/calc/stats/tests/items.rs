//! What one item is worth: the level of the character, stars, Defense and block.
use super::super::*;
use super::empty_input;
use super::engine::{stats_of, uncut_jewel, worn};
use crate::calc::{subskill::subskill_key, types::Affix};

const CHEST: &str = "armors_boneweave";
const RING: &str = "rings_normal_bronze_ring";
const WOODEN_SHIELD: &str = "shields_normal_wooden_shield";
const FALLEN_SENTRY: &str = "50_enhanced_defense_based_on_level_t1_fallen_sentry";
const RUGGED_COLOSSUS: &str = "25_defense_based_on_level_t1_rugged_colossus";
const SHIELDWALL: &str = "5_10_increased_chance_of_blocking_t5_shieldwall";

#[derive(Default)]
struct Hero<'a> {
    class: Option<&'a str>,
    skills: &'a [(&'a str, u32)],
    /// The skill in use and the rank of one of its nodes.
    node: Option<(&'a str, &'a str, u32)>,
    switched_on: &'a [&'a str],
    custom: &'a [(&'a str, f64)],
    jewels: &'a [TreeSocketContent],
}

fn stats_at(level: u32, inventory: &Inventory, hero: &Hero) -> ComputedStats {
    let owned = |list: &[(&str, u32)]| -> HashMap<String, u32> {
        list.iter().map(|(id, n)| (id.to_string(), *n)).collect()
    };
    let mut ranks = owned(hero.skills);
    let mut nodes = HashMap::new();
    if let Some((skill, node, rank)) = hero.node {
        ranks.insert(skill.into(), 1);
        nodes.insert(subskill_key(skill, node), rank);
    }
    let on: HashMap<_, _> = hero
        .switched_on
        .iter()
        .map(|key| (key.to_string(), true))
        .collect();
    let custom: Vec<_> = hero
        .custom
        .iter()
        .map(|(key, value)| CustomStat {
            stat_key: key.to_string(),
            value: value.to_string(),
        })
        .collect();
    let mut sockets: Vec<_> = data::tree_jewelry_ids().iter().copied().collect();
    sockets.sort_unstable();
    let sockets: HashMap<_, _> = sockets
        .into_iter()
        .zip(hero.jewels.iter().cloned())
        .collect();
    let tree = sockets.keys().copied().collect();
    let none = HashMap::new();
    compute_build_stats(&BuildStatsInput {
        class_id: hero.class,
        level,
        main_skill_id: hero.node.map(|(skill, ..)| skill),
        ..empty_input(
            &none, inventory, &ranks, &on, &custom, &tree, &sockets, &on, &nodes, &on,
        )
    })
}

/// What the item adds to a total of the character.
fn added(level: u32, inventory: &Inventory, key: &str) -> Ranged {
    let total = |inventory: &Inventory| {
        let hero = stats_at(level, inventory, &Hero::default());
        let total = hero.stats.get(key).or(hero.attributes.get(key));
        total.copied().unwrap_or_default()
    };
    let (with, without) = (total(inventory), total(&Inventory::new()));
    (with.0 - without.0, with.1 - without.1)
}

#[test]
fn a_row_per_level_names_a_stat_per_level() {
    let rows = data::data().affixes.values();
    let mut wrong: Vec<_> = rows
        .chain(data::data().crystals.values())
        .filter(|row| row.description.contains("(Based on Level)"))
        .filter(|row| {
            let key = row.stat_key.as_deref();
            key.is_some_and(|key| !key.ends_with("_based_on_level"))
        })
        .map(|row| &row.id)
        .collect();
    wrong.sort();
    assert!(wrong.is_empty(), "{} rows: {wrong:#?}", wrong.len());
}

#[test]
fn affixes_per_level_grow_with_the_character() {
    for (slot, base, affix, stat, at_100) in [
        (
            "belt",
            "belts_normal_sash",
            "100_to_life_based_on_level_t5_apex_mastodon",
            "life",
            500.,
        ),
        (
            "belt",
            "belts_normal_sash",
            "100_to_mana_based_on_level_t5_king_wyrm",
            "mana",
            500.,
        ),
        (
            "ring_1",
            RING,
            "10_magic_find_based_on_level_t3_hobgoblin",
            "magic_find",
            20.,
        ),
        (
            "ring_1",
            RING,
            "20_enhanced_damage_based_on_level_t5_ronin",
            "enhanced_damage",
            100.,
        ),
        (
            "ring_1",
            RING,
            "30_to_strength_based_on_level_t5_king",
            "strength",
            50.,
        ),
        (
            "ring_1",
            RING,
            "30_to_armor_based_on_level_t5_defender",
            "armor",
            50.,
        ),
        ("armor", CHEST, "random_unholy_life_bol", "life", 800.),
    ] {
        for level in [1, 50, 100] {
            let gain = added(level, &worn(&[(slot, base, &[affix], &[])]), stat).1;
            let expected = at_100 * f64::from(level) / 100.;
            assert!(
                (gain - expected).abs() < 1.,
                "{affix} at level {level}: {gain} for {expected}"
            );
        }
    }
}

#[test]
fn a_crystal_per_level_grows_with_the_character() {
    let mut chest = worn(&[("armor", CHEST, &[], &[])]);
    let crystal = crate::calc::types::EquippedAffix {
        affix_id: "crystal_satanic_life_based_on_level".into(),
        tier: 1,
        roll: 1.,
        custom_value: Some(600.),
        ..Default::default()
    };
    chest.get_mut("armor").unwrap().base_id = "body_armor_satanic_redneck_s_shirt".into();
    let bare = added(50, &chest, "life");
    chest.get_mut("armor").unwrap().forged_mods.push(crystal);
    assert_eq!(added(50, &chest, "life").0 - bare.0, 300.);
}

#[test]
fn enhanced_defense_per_level_raises_its_item_with_the_character() {
    let chest = worn(&[("armor", CHEST, &[FALLEN_SENTRY], &[])]);
    assert_eq!(added(100, &chest, "defense"), (315., 360.));
    assert_eq!(added(50, &chest, "defense"), (263., 300.));
}

#[test]
fn defense_per_level_joins_the_flat_defense_of_the_character() {
    let carapace = worn(&[(
        "armor",
        "body_armor_satanic_black_knight_s_carapace",
        &[],
        &[],
    )]);
    // 22-48 with 80-100%, then 125 per 100 levels past that percent.
    assert_eq!(added(100, &carapace, "defense"), (40. + 125., 96. + 125.));
    assert_eq!(added(40, &carapace, "defense"), (40. + 50., 96. + 50.));

    let chest = worn(&[("armor", CHEST, &[RUGGED_COLOSSUS], &[])]);
    assert_eq!(added(100, &chest, "defense"), (235., 265.));
    let hero = stats_at(100, &chest, &Hero::default());
    let jewel = [uncut_jewel("jewel_enhanced_defense_t5_guardian_s")];
    let raised = stats_at(
        100,
        &chest,
        &Hero {
            jewels: &jewel,
            ..Hero::default()
        },
    );
    let percent = data::get_affix("jewel_enhanced_defense_t5_guardian_s")
        .and_then(|row| row.value_max)
        .unwrap();
    let expected = (hero.stats["defense"].0 * (1. + percent / 100.)).floor();
    assert_eq!(raised.stats["defense"].0, expected);
}

#[test]
fn skills_that_raise_defense_multiply_all_of_it() {
    let chest = worn(&[("armor", CHEST, &[], &[])]);
    let spartan = worn(&[
        ("armor", CHEST, &[], &[]),
        ("potion_1", "potion_satanic_blood_of_spartan", &[], &[]),
    ]);
    let ring = worn(&[
        ("armor", CHEST, &[], &[]),
        (
            "ring_1",
            RING,
            &["large_grand_charm_enhanced_defense_t5_guardian_s"],
            &[],
        ),
    ]);
    let ring_percent = data::get_affix("large_grand_charm_enhanced_defense_t5_guardian_s")
        .and_then(|row| row.value_max)
        .unwrap();
    let factor = |inventory: &Inventory, hero: Hero| {
        let without = Hero {
            class: hero.class,
            ..Hero::default()
        };
        let mut no_ring = inventory.clone();
        no_ring.remove("ring_1");
        let plain = stats_at(100, &no_ring, &without).stats["defense"];
        let raised = stats_at(100, inventory, &hero).stats["defense"];
        (plain.0, raised.0 / plain.0)
    };
    for (name, inventory, hero, expected) in [
        (
            "Stoneskin",
            &chest,
            Hero {
                class: Some("viking"),
                skills: &[("stoneskin", 5)],
                ..Hero::default()
            },
            1.225,
        ),
        (
            "Durable Wear",
            &chest,
            Hero {
                class: Some("redneck"),
                skills: &[("durable_wear", 4)],
                ..Hero::default()
            },
            1.2,
        ),
        // Its passive is Increased Defense, its buff after a kill Enhanced Defense.
        (
            "Ossification",
            &chest,
            Hero {
                class: Some("demonspawn"),
                skills: &[("ossification", 4)],
                ..Hero::default()
            },
            1.1 * 1.1,
        ),
        (
            "Defensive Shout",
            &chest,
            Hero {
                class: Some("viking"),
                skills: &[("defensive_shout", 6)],
                switched_on: &["defensive_shout"],
                ..Hero::default()
            },
            1.2,
        ),
        // Enhanced Defense of jewelry and of buffs adds up before it multiplies.
        (
            "Defensive Shout with a ring",
            &ring,
            Hero {
                class: Some("viking"),
                skills: &[("defensive_shout", 6)],
                switched_on: &["defensive_shout"],
                ..Hero::default()
            },
            1.2 + ring_percent / 100.,
        ),
        (
            "Rapid Retreat",
            &chest,
            Hero {
                class: Some("paladin"),
                node: Some(("ball_lightning", "rapid_retreat", 5)),
                ..Hero::default()
            },
            1.2,
        ),
        (
            "Spartan Defense",
            &spartan,
            Hero {
                switched_on: &["spartan_defense_buff"],
                ..Hero::default()
            },
            1.22,
        ),
    ] {
        let (plain, factor) = factor(inventory, hero);
        assert!(plain > 200., "{name}: {plain}");
        assert!((factor - expected).abs() < 0.01, "{name}: {factor}");
    }
}

#[test]
fn a_shield_blocks_with_the_chance_of_its_base() {
    for (base, affixes, sockets, expected) in [
        (WOODEN_SHIELD, &[][..], &[][..], (18., 18.)),
        // Increased Chance of Blocking raises the chance of its own shield, rounded up.
        (WOODEN_SHIELD, &[SHIELDWALL], &[], (27., 27.)),
        ("shields_normal_kite_shield", &[SHIELDWALL], &[], (83., 83.)),
        // Overgrowth has its 80% both in the base and in its stats.
        ("s10_overgrowth", &[], &[], (80., 80.)),
        ("shield_satanic_blessed_defender", &[], &[], (66., 72.)),
        ("shield_satanic_pandemic_shield", &[], &[], (64., 64.)),
        ("shield_satanic_the_templar", &[], &[], (50., 50.)),
    ] {
        let stats = stats_of(&worn(&[("offhand", base, affixes, sockets)]));
        let sources = &stats["block_chance"];
        assert_eq!(sources.len(), 1, "{base}: {sources:?}");
        assert_eq!(sources[0].value, expected, "{base} {affixes:?}");
        assert!(!stats.contains_key("increased_block_chance"), "{base}");
    }
}

#[test]
fn a_runeword_raises_the_block_of_its_shield() {
    for (runes, raised) in [
        (&["rune_co", "rune_co", "rune_mal"], 60.),
        (&["rune_drax", "rune_zed", "rune_sur"], 58.),
    ] {
        let aegis = stats_of(&worn(&[("offhand", "shields_normal_aegis", &[], runes)]));
        assert_eq!(
            sum_ranged_from_map(&aegis, "block_chance"),
            (raised, raised)
        );
    }
}

#[test]
fn no_one_blocks_more_than_ninety_percent() {
    let shield = worn(&[("offhand", "s10_overgrowth", &[], &[])]);
    let hero = Hero {
        custom: &[("block_chance", 50.)],
        ..Hero::default()
    };
    assert_eq!(
        stats_at(100, &shield, &hero).stats["block_chance"],
        (90., 90.)
    );
}

#[test]
fn unholy_rolls_take_no_stars() {
    let row = |id: &str| data::get_affix(id).unwrap();
    let starred = |affix: &Affix| rolled_affix_value_with_stars(affix, 1., Some(5.));
    let unholy = row("random_unholy_to_strength");
    assert_eq!(starred(unholy), unholy.value_max.unwrap());
    let fury = row("1_5_to_strength_t5_fury");
    assert!(starred(fury) > fury.value_max.unwrap());
}

#[test]
fn stats_of_one_item_stay_off_the_sheet() {
    let on_sheet = |key: &str| stat_def(key).is_some_and(|def| def.is_on_sheet());
    assert!(on_sheet("life_regen_flask"));
    assert!(stat_def("flask_life").is_some());
    assert!(!on_sheet("flask_life"));
    assert!(!on_sheet("skill_mana_recovery_from_max_mana_pct"));
}

#[test]
fn affixes_of_potions_and_of_monster_packs_feed_no_stat_of_the_character() {
    let affixes = [
        "life_regenerated_over_time_t5_flow",
        "mana_regenerated_over_time_t5_ether",
        "life_regeneration_increased_by_17_22_t5_consuming",
        "mana_regeneration_increased_by_21_t5_lightburning",
        "19_of_life_regeneration_happens_instantly_t5_vital_funneled",
        "19_of_mana_regeneration_happens_instantly_t5_soul_funneled",
        "17_faster_regeneration_t5_entangled",
        "potion_effect_duration_t5_ancient",
        "3_chance_to_gain_a_potion_stack_on_kill_t5_soul_reaper",
        "0_05_potion_stacks_per_second_t5_dimension",
        "ancient_monster_pack_size_increased_by_25_50_t1_dwelling",
    ];
    for id in affixes {
        assert!(data::get_affix(id).is_some(), "{id}");
    }
    let base = "potion_normal_life_potion";
    assert!(data::get_item(base).is_some());
    let fed = stats_of(&worn(&[("potion_1", base, &affixes, &[])]));
    assert!(fed.is_empty(), "{:?}", fed.keys());
}
