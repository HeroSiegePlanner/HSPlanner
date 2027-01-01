// Nodes that scale a hit by a count, a stat or a chance, or only one part of it.
use super::skill_data_tests::{hit, input, performance, spec, weapon_part, Case, Ranks, MAX_RANK};
use super::BuildPerformance;
use crate::calc::commands::calc_build_performance;
use crate::calc::stats::skill_spec_to_subskill_owner;
use crate::calc::subskill::aggregate_subskill_stats;
use crate::calc::types::{CustomStat, EquippedItem};

/// Class, skill, node and rank, then the critical chance and damage of the physical part and of the rest.
type CritNode = (
    &'static str,
    &'static str,
    &'static str,
    u32,
    [f64; 2],
    [f64; 2],
);

/// Stats the nodes of `STAT_SHARES` read.
const RAISED_STATS: [(&str, &str); 10] = [
    ("to_strength", "1000"),
    ("to_intelligence", "1000"),
    ("to_energy", "1000"),
    ("to_vitality", "1000"),
    ("to_armor", "1000"),
    ("explosion_aoe", "200"),
    ("block_chance", "50"),
    ("damage_return", "300"),
    ("life", "5000"),
    ("mana", "5000"),
];
/// What one hit grows to with nodes whose percent counts shots, entities or stacks, that raise
/// every hit or that halve it; the crowd's own hits are folded into one entity's.
const COUNTED_HITS: &[Case] = &[
    (
        "bard",
        "moshpit_massacre",
        &[],
        &[("pitfighting_colossus", 3)],
        4.8,
    ),
    (
        "demonspawn",
        "blood_bolts",
        &[],
        &[("wave_of_blood", 3)],
        1.0,
    ),
    (
        "illusionist",
        "age_proliferation",
        &[],
        &[("growing_old", 3)],
        1.36,
    ),
    (
        "jotunn",
        "portal_of_ice",
        &[],
        &[("shredding_chillstep", 5)],
        2.0,
    ),
    (
        "marauder",
        "the_big_boom",
        &[],
        &[("scattering_boom", 3)],
        1.0,
    ),
    ("marksman", "gunner_drone", &[], &[("m_e_c_h_a", 1)], 0.4),
    (
        "marksman",
        "gunner_drone",
        &[],
        &[("m_e_c_h_a", 3), ("multitude", 8)],
        17.0,
    ),
    (
        "necromancer",
        "bone_spirit",
        &[],
        &[("follow_the_leader", 5)],
        1.25,
    ),
    (
        "necromancer",
        "bone_spirit",
        &[],
        &[("soul_sacrifice", 3)],
        1.0,
    ),
    (
        "necromancer",
        "raise_skeleton",
        &[],
        &[("horde_of_undead", 3)],
        0.5,
    ),
    (
        "necromancer",
        "raise_skeleton_mage",
        &[],
        &[("summon_archmage", 3)],
        0.75,
    ),
    (
        "necromancer",
        "raise_skeleton_mage",
        &[],
        &[("summon_archmage", 3), ("undead_coven", 3)],
        3.0,
    ),
    (
        "necromancer",
        "summon_vengeful_spirit",
        &[],
        &[("sacrificial_offering", 3)],
        1.45,
    ),
    (
        "paladin",
        "fist_of_the_heavens",
        &[],
        &[("immaculate_warrior", 3)],
        5.5,
    ),
    (
        "paladin",
        "fist_of_the_heavens",
        &[],
        &[("immaculate_warrior", 3), ("one_with_the_faith", 3)],
        14.5,
    ),
    ("pirate", "parrot", &[], &[("captains_parrot", 3)], 3.7),
    (
        "pirate",
        "parrot",
        &[],
        &[("captains_parrot", 3), ("flock_gathering", 4)],
        10.9,
    ),
    (
        "plague_doctor",
        "randy_the_rancid_rat",
        &[],
        &[("vital_division", 5)],
        1.0,
    ),
    ("pyromancer", "hydra", &[], &[("scorching_kraken", 3)], 1.99),
    (
        "pyromancer",
        "hydra",
        &[],
        &[("scorching_kraken", 3), ("more_heads_more_fire", 5)],
        11.89,
    ),
    (
        "samurai",
        "shuriken_throw",
        &[],
        &[("manainfused_shurikens", 5)],
        1.0,
    ),
    ("shaman", "spirit_wolves", &[], &[("alpha", 3)], 1.9),
    (
        "shaman",
        "spirit_wolves",
        &[],
        &[("alpha", 3), ("wolf_pack", 3)],
        7.3,
    ),
    ("shaman", "tornado", &[], &[("storm_growth", 3)], 2.5),
    (
        "stormweaver",
        "storm_bolt",
        &[],
        &[("bouncing_charge", 3)],
        1.75,
    ),
    (
        "stormweaver",
        "storm_bolt",
        &[],
        &[("storm_breeds_storm", 5)],
        1.9,
    ),
];

/// Nodes that scale the subtree's other damage percents, learned over those: with them, one hit
/// is this many times the plain one.
const SCALED_SUBTREES: &[Case] = &[
    (
        "demonspawn",
        "blood_bolts",
        &[],
        &[("wave_of_blood", 3), ("leukocytes", 5)],
        1.0 + 0.4 * 1.75,
    ),
    (
        "demonspawn",
        "blood_bolts",
        &[],
        &[
            ("wave_of_blood", 3),
            ("leukocytes", 5),
            ("high_hemoglobin", 3),
        ],
        1.0 + 0.4 * 3.25,
    ),
    (
        "jotunn",
        "avalanche",
        &[],
        &[("neverending_winter", 3), ("devastating_snowslide", 5)],
        1.0 + 0.4 * 0.75,
    ),
];

/// Which parts of an attack crit: the weapon's on attack critical strikes, the elemental on
/// spells'. A talent of the element alone uses the spell pool only; Lightning Fury's lightning
/// has crit on it since season 11; the elemental part of the others never crits.
const CRIT_POOLS: &[(&str, &str, bool, bool)] = &[
    ("amazon", "astropes_gift", false, true),
    ("amazon", "rebound", false, true),
    ("amazon", "thunder_fury", false, true),
    ("paladin", "lightning_fury", true, true),
    ("paladin", "vengeance", true, false),
];
const CRITICAL_STATS: [(&str, &str); 4] = [
    ("crit_chance", "20"),
    ("crit_damage", "100"),
    ("spell_crit_chance", "40"),
    ("spell_crit_damage", "150"),
];

/// What a node at its maximum adds to the critical chance and damage of the physical part of a hit
/// (projEffect[1018] and [1019]), then of the rest ([1004] and [1003]).
const CRIT_NODES: &[CritNode] = &[
    (
        "amazon",
        "caustic_spearhead",
        "caustic_rampage",
        3,
        [30.0, 105.0],
        NO_CRIT,
    ),
    (
        "bard",
        "crowd_dive",
        "dirty_diver",
        5,
        [25.0, 125.0],
        NO_CRIT,
    ),
    (
        "bard",
        "crowd_dive",
        "flying_fists",
        3,
        [0.0, 150.0],
        NO_CRIT,
    ),
    (
        "bard",
        "moshpit_massacre",
        "slamming_around",
        5,
        [20.0, 150.0],
        NO_CRIT,
    ),
    (
        "bard",
        "pyro_technician",
        "concentrated_scorching",
        5,
        [15.0, 112.5],
        [15.0, 112.5],
    ),
    (
        "jotunn",
        "frost_sunder",
        "deaths_touch",
        5,
        [25.0, 0.0],
        NO_CRIT,
    ),
    (
        "jotunn",
        "frost_sunder",
        "frozen_death",
        5,
        [0.0, 100.0],
        NO_CRIT,
    ),
    (
        "jotunn",
        "portal_of_ice",
        "icecold_bloodthirst",
        5,
        NO_CRIT,
        [15.0, 112.5],
    ),
    (
        "marauder",
        "annihilation",
        "brutal_reach",
        5,
        [0.0, 100.0],
        NO_CRIT,
    ),
    (
        "marauder",
        "annihilation",
        "total_annihilation",
        3,
        [0.0, 105.0],
        NO_CRIT,
    ),
    (
        "marksman",
        "arrow_rampage",
        "critical_hit",
        5,
        [25.0, 0.0],
        NO_CRIT,
    ),
    (
        "marksman",
        "arrow_rampage",
        "crucial_strike",
        5,
        [0.0, 50.0],
        NO_CRIT,
    ),
    (
        "paladin",
        "lightning_fury",
        "maximize_fury",
        5,
        NO_CRIT,
        [15.0, 125.0],
    ),
    (
        "paladin",
        "vengeance",
        "copper_plated_blade_edge",
        5,
        [20.0, 150.0],
        [20.0, 150.0],
    ),
    (
        "shaman",
        "chaos_totem",
        "uncontrollable_reaction",
        5,
        NO_CRIT,
        [15.0, 100.0],
    ),
    (
        "shaman",
        "rock_fragments",
        "heavystone_crash",
        5,
        NO_CRIT,
        [15.0, 100.0],
    ),
    (
        "shaman",
        "spirit_wolves",
        "rupturing_slice",
        5,
        NO_CRIT,
        [15.0, 100.0],
    ),
    (
        "shaman",
        "tornado",
        "windstorms_wrath",
        5,
        NO_CRIT,
        [15.0, 100.0],
    ),
    (
        "shaman",
        "twisters",
        "gusts_bite",
        4,
        NO_CRIT,
        [16.0, 100.0],
    ),
    (
        "viking",
        "charge",
        "crushing_impact",
        5,
        NO_CRIT,
        [20.0, 175.0],
    ),
    (
        "viking",
        "ymirs_champion",
        "rending_hatchet",
        5,
        [0.0, 125.0],
        NO_CRIT,
    ),
];
const NO_CRIT: [f64; 2] = [0.0, 0.0];

/// Nodes with a chance to deal double damage, and that chance at rank 5.
const DOUBLED_HITS: &[(&str, &str, &str, f64)] = &[
    (
        "bard",
        "sacrilegious_symphony",
        "double_the_satisfaction",
        35.0,
    ),
    ("prophet", "spirit_of_the_ent", "ents_weight", 25.0),
    ("prophet", "thorned_branch", "concussive_branchblow", 20.0),
    ("prophet", "thorned_roots", "asphyxiating_grasp", 20.0),
    ("shaman", "earth_totem", "double_boulder", 20.0),
];

/// What each part of an attack grows to: the bonus over the plain weapon hit (all of it where the
/// tree scales the full hit), then the elemental part.
const PART_GROWTH: &[(&str, &str, Ranks, f64, f64)] = &[
    (
        "marksman",
        "arrow_rampage",
        &[("arrow_to_the_knee", 5)],
        1.4,
        1.0,
    ),
    (
        "marksman",
        "arrow_rampage",
        &[("exploding_arrowhead", 5)],
        1.4,
        1.0,
    ),
    (
        "marksman",
        "arrow_rampage",
        &[("fiery_rain_of_arrows", 3)],
        1.45,
        1.0,
    ),
    (
        "paladin",
        "lightning_fury",
        &[("million_volt_charge", 5)],
        1.0,
        1.6,
    ),
    ("paladin", "vengeance", &[("amped_amps", 5)], 1.0, 2.0),
    (
        "pirate",
        "cannonball",
        &[("blasting_balls", 5)],
        1.225,
        1.225,
    ),
    (
        "pirate",
        "cannonball",
        &[("blasting_balls", 5), ("shrapnel_count", 5)],
        1.975,
        1.975,
    ),
    (
        "marksman",
        "arrow_rampage",
        &[("arcanum_arrow", 5)],
        1.0,
        1.75,
    ),
    (
        "samurai",
        "blade_barrier",
        &[("damascus_steel_blades", 5)],
        1.625,
        0.25,
    ),
];

/// Nodes that raise the hit with a stat: the percent every 100 points of it add at that rank to
/// the bonus part of an attack and to elemental damage.
const STAT_SHARES: &[(&str, &str, &str, u32, &str, f64)] = &[
    (
        "demon_slayer",
        "slice_of_shadows",
        "strenghtened_veil",
        5,
        "strength",
        12.5,
    ),
    (
        "jotunn",
        "avalanche",
        "colossus_of_yggdrasil",
        5,
        "vitality",
        10.0,
    ),
    (
        "necromancer",
        "bone_spear",
        "spiritual_tradeoff",
        5,
        "energy",
        10.0,
    ),
    (
        "necromancer",
        "bone_spirit",
        "spirits_unleashed",
        5,
        "explosion_aoe",
        35.0,
    ),
    (
        "necromancer",
        "summon_vengeful_spirit",
        "hostile_intelligence",
        5,
        "intelligence",
        25.0,
    ),
    ("nomad", "eye_of_ra", "rays_of_wisdom", 5, "energy", 10.0),
    (
        "nomad",
        "phantom_blade",
        "spectral_ghostblade",
        3,
        "energy",
        12.0,
    ),
    (
        "paladin",
        "holy_nova",
        "warriors_light",
        5,
        "vitality",
        12.5,
    ),
    (
        "paladin",
        "lightning_fury",
        "retribution",
        5,
        "strength",
        15.0,
    ),
    (
        "pirate",
        "bomb_barrage",
        "scaled_blastradius",
        5,
        "explosion_aoe",
        75.0,
    ),
    (
        "pirate",
        "land_ahoy",
        "fuel_to_the_fire",
        5,
        "explosion_aoe",
        100.0,
    ),
    (
        "plague_doctor",
        "jar_of_leeches",
        "blood_infused_leeches",
        3,
        "vitality",
        9.0,
    ),
    // Only the last of a knife's five hits, its way back, carries the 75 %.
    (
        "plague_doctor",
        "surgical_blood_letting",
        "blood_thaumaturgist",
        3,
        "vitality",
        15.0,
    ),
    (
        "redneck",
        "chainsaw_slash",
        "strengthened_bloodlust",
        5,
        "strength",
        25.0,
    ),
    // Two stacks, the average of one a second over its life.
    (
        "shaman",
        "chaos_totem",
        "manafunneled_chaos",
        3,
        "mana",
        1.2,
    ),
    (
        "shaman",
        "meteor_storm",
        "manaburning_meteorology",
        5,
        "energy",
        40.0,
    ),
    (
        "shield_lancer",
        "battle_charge",
        "concrete_wall",
        5,
        "armor",
        50.0,
    ),
    (
        "shield_lancer",
        "shield_slam",
        "groundquake_bulwark",
        3,
        "armor",
        18.0,
    ),
    (
        "shield_lancer",
        "shield_slam",
        "offensive_safeguard",
        5,
        "block_chance",
        250.0,
    ),
    ("viking", "odins_fury", "tormenting_shout", 5, "life", 2.125),
    ("viking", "throw", "colossal_liftoff", 5, "life", 10.0),
    (
        "white_mage",
        "black_mass",
        "cult_bishops",
        3,
        "energy",
        75.0,
    ),
    ("white_mage", "mana_orb", "energy_orbit", 3, "energy", 105.0),
];

/// The weapon and the elemental part of a hit, as `after` over `before`.
pub(super) fn growth(
    class: &str,
    skill: &str,
    before: &BuildPerformance,
    after: &BuildPerformance,
) -> [Option<f64>; 2] {
    let weapon = |perf| weapon_part(class, skill, perf);
    let elemental =
        |perf: &BuildPerformance| perf.damage.as_ref().map(|damage| damage.hit_max as f64);
    let over = |after: Option<f64>, before: Option<f64>| Some(after? / before?);
    [
        over(weapon(after), weapon(before)),
        over(elemental(after), elemental(before)),
    ]
}

pub(super) fn near(what: &str, part: &str, dealt: Option<f64>, expected: f64) -> Option<String> {
    let dealt = dealt?;
    ((dealt / expected - 1.0).abs() > 2e-3)
        .then(|| format!("{what} {part}: {dealt} for {expected}"))
}

#[test]
fn a_node_that_counts_others_multiplies_its_percent_by_them() {
    let grown = |cases: &[Case]| -> Vec<String> {
        let miss = |(class, skill, _, ranks, expected): &Case| {
            let plain = performance(class, skill, &[], None);
            let parts = growth(
                class,
                skill,
                &plain,
                &performance(class, skill, ranks, None),
            );
            let what = format!("{ranks:?}");
            let [weapon, elemental] = parts;
            near(&what, "weapon", weapon, *expected)
                .or_else(|| near(&what, "elemental", elemental, *expected))
        };
        cases.iter().filter_map(miss).collect()
    };
    assert_eq!(grown(COUNTED_HITS), Vec::<String>::new());
    assert_eq!(grown(SCALED_SUBTREES), Vec::<String>::new());
}

#[test]
fn an_entity_that_stands_for_the_crowd_fights_alone() {
    let count = |class, skill, ranks| performance(class, skill, ranks, None).entity_count;
    let crowd = [("more_heads_more_fire", 5)];
    let kraken = [("more_heads_more_fire", 5), ("scorching_kraken", 3)];
    assert_eq!(count("pyromancer", "hydra", &crowd), Some((11.0, 11.0)));
    assert_eq!(count("pyromancer", "hydra", &kraken), Some((1.0, 1.0)));
}

#[test]
fn a_chance_to_deal_double_damage_raises_the_average_hit() {
    fn average(class: &str, skill: &str, ranks: &[(&str, u32)]) -> f64 {
        let perf = performance(class, skill, ranks, None);
        let attack = perf.attack_damage.map(|attack| attack.combined_avg_max);
        attack.unwrap_or_else(|| perf.damage.expect("damage").avg_max) as f64
    }
    let miss = |(class, skill, node, chance): &(&str, &str, &str, f64)| {
        let ratio = average(class, skill, &[(*node, MAX_RANK)]) / average(class, skill, &[]);
        near(node, "average", Some(ratio), 1.0 + chance / 100.0)
    };
    let missed: Vec<_> = DOUBLED_HITS.iter().filter_map(miss).collect();
    assert_eq!(missed, Vec::<String>::new());
}

#[test]
fn a_node_raises_only_the_part_of_the_attack_it_names() {
    let miss = |(class, skill, ranks, weapon, elemental): &(&str, &str, Ranks, f64, f64)| {
        let plain = performance(class, skill, &[], None);
        let parts = growth(
            class,
            skill,
            &plain,
            &performance(class, skill, ranks, None),
        );
        let what = format!("{ranks:?}");
        near(&what, "weapon", parts[0], *weapon)
            .or_else(|| near(&what, "elemental", parts[1], *elemental))
    };
    let missed: Vec<_> = PART_GROWTH.iter().filter_map(miss).collect();
    assert_eq!(missed, Vec::<String>::new());
}

fn with(
    class: &str,
    skill: &str,
    ranks: &[(&str, u32)],
    stats: &[(&str, &str)],
) -> BuildPerformance {
    let mut build = input(class, skill, ranks, None);
    let stats = stats.iter().map(|(key, value)| CustomStat {
        stat_key: (*key).into(),
        value: (*value).into(),
    });
    build.custom_stats.extend(stats);
    calc_build_performance(build)
}

fn with_stats(class: &str, skill: &str, ranks: &[(&str, u32)]) -> BuildPerformance {
    with(class, skill, ranks, &RAISED_STATS)
}

#[test]
fn a_node_that_reads_a_stat_adds_its_percent_for_every_hundred_points() {
    let miss = |(class, skill, node, rank, stat, percent): &(&str, &str, &str, u32, &str, f64)| {
        let before = with_stats(class, skill, &[]);
        let after = with_stats(class, skill, &[(*node, *rank)]);
        let value = (after.attributes.get(*stat)).or(after.stats.get(*stat));
        let expected = 1.0 + value.expect("the stat").1 * percent / 1e4;
        let [weapon, elemental] = growth(class, skill, &before, &after);
        assert!(
            expected > 1.01 && (weapon.is_some() || elemental.is_some()),
            "{node}"
        );
        near(node, "weapon", weapon, expected)
            .or_else(|| near(node, "elemental", elemental, expected))
    };
    let missed: Vec<_> = STAT_SHARES.iter().filter_map(miss).collect();
    assert_eq!(missed, Vec::<String>::new());
}

#[test]
fn burning_air_burns_for_a_part_of_the_hit_set_by_attack_speed() {
    let speed = [("increased_attack_speed", "1000")];
    let plain = with("viking", "whirlwind", &[], &speed);
    let burning = with("viking", "whirlwind", &[("burning_air", MAX_RANK)], &speed);
    assert_eq!(hit(&burning), hit(&plain));
    // So many uses a second that the burn never ends: 0.25% a rank of the attack speed.
    let share = burning.ailment_dps_max.unwrap_or(0.0) / hit(&burning);
    let expected = burning.stats["increased_attack_speed"].1 * 0.25 * 5.0 / 100.0;
    assert!(
        (share / expected - 1.0).abs() < 0.01,
        "{share}, not {expected}"
    );
}

#[test]
fn serrated_annihilation_raises_the_whole_hit_of_every_target() {
    let hit = |ranks: &[_]| hit(&performance("marauder", "annihilation", ranks, None));
    let ratio = hit(&[("serrated_annihilation", MAX_RANK)]) / hit(&[]);
    assert!((ratio - 1.5).abs() < 1e-3, "{ratio}");
}

#[test]
fn corrosive_reach_raises_the_weapon_part_with_a_polearm_only() {
    let hits = |ranks: &[_], weapon: &str| {
        let mut build = input("amazon", "noxious_strike", ranks, None);
        let weapon = EquippedItem {
            base_id: weapon.into(),
            ..Default::default()
        };
        build.inventory.insert("weapon".into(), weapon);
        calc_build_performance(build)
    };
    let grown = |weapon: &str| {
        let learned = hits(&[("corrosive_reach", MAX_RANK)], weapon);
        let parts = growth("amazon", "noxious_strike", &hits(&[], weapon), &learned);
        parts.map(|part| (part.expect("a part") * 1e3).round())
    };
    assert_eq!(grown("base_polearm_spear"), [1200.0, 1000.0]);
    assert_eq!(grown("base_sword_short_sword"), [1000.0, 1000.0]);
}

#[test]
fn each_part_of_an_attack_crits_on_the_pool_of_its_talent() {
    let missed: Vec<_> = (CRIT_POOLS.iter())
        .flat_map(|(class, skill, weapon, elemental)| {
            let perf = with(class, skill, &[], &CRITICAL_STATS);
            let expected = |crits: bool, chance: &str, damage: &str| {
                let part = perf.stats[chance].1 * perf.stats[damage].1 / 1e4;
                1.0 + if crits { part } else { 0.0 }
            };
            let attack = perf.attack_damage.as_ref().expect("an attack");
            let damage = perf.damage.as_ref().expect("elemental damage");
            let average = |average: i64, hit: i64| Some(average as f64 / hit as f64);
            let physical = average(attack.physical_avg_max, attack.physical_hit_max);
            [
                near(
                    skill,
                    "weapon",
                    physical,
                    expected(*weapon, "crit_chance", "crit_damage"),
                ),
                near(
                    skill,
                    "elemental",
                    average(damage.avg_max, damage.hit_max),
                    expected(*elemental, "spell_crit_chance", "spell_crit_damage"),
                ),
            ]
        })
        .flatten()
        .collect();
    assert_eq!(missed, Vec::<String>::new());
}

#[test]
fn a_node_raises_the_crit_of_the_part_the_game_gives_it_to() {
    let crit = |class: &str, skill: &str, ranks: &[_]| {
        let perf = with(class, skill, ranks, &CRITICAL_STATS);
        let weapon = perf
            .attack_damage
            .map(|hit| [hit.crit_chance, hit.crit_damage_pct]);
        [
            weapon,
            perf.damage
                .map(|hit| [hit.crit_chance, hit.crit_damage_pct]),
        ]
    };
    let missed: Vec<_> = (CRIT_NODES.iter())
        .filter_map(|(class, skill, node, rank, weapon, rest)| {
            let [plain, learned] = [&[][..], &[(*node, *rank)][..]].map(|r| crit(class, skill, r));
            let added = [0, 1].map(|part| {
                let [before, after] = [plain[part], learned[part]].map(Option::unwrap_or_default);
                [0, 1].map(|i| ((after[i] - before[i]) * 1e6).round() / 1e6)
            });
            (added != [*weapon, *rest])
                .then(|| format!("{node}: {added:?} for {weapon:?}, {rest:?}"))
        })
        .collect();
    assert!(missed.is_empty(), "\n{}", missed.join("\n"));
}

#[test]
fn a_talent_of_one_element_breaks_like_a_spell() {
    let broken = |class: &str, skill: &str, stat: &str| {
        let damage = |stats: &[_]| with(class, skill, &[], stats).damage.unwrap().hit_max as f64;
        (damage(&[(stat, "50")]) / damage(&[]) * 1e3).round()
    };
    let pools = |class, skill| {
        ["elemental_break_on_spell", "elemental_break_on_strike"].map(|s| broken(class, skill, s))
    };
    assert_eq!(pools("amazon", "thunder_fury"), [1500.0, 1000.0]);
    assert_eq!(pools("paladin", "vengeance"), [1000.0, 1500.0]);
}

#[test]
fn vengeance_reads_strength_for_its_swing_and_damage_return_for_its_bolts() {
    let parts = |ranks: &[_]| {
        let after = with_stats("paladin", "vengeance", ranks);
        growth(
            "paladin",
            "vengeance",
            &with_stats("paladin", "vengeance", &[]),
            &after,
        )
    };
    let stat = |key: &str| {
        let perf = with_stats("paladin", "vengeance", &[]);
        (perf.attributes.get(key))
            .or(perf.stats.get(key))
            .expect("the stat")
            .1
    };
    let swing = parts(&[("power_surge", 5)]);
    let strength = 1.0 + stat("strength") * 75.0 / 1e4;
    let bolts = parts(&[("amped_amps", 5), ("self_shock", 3)]);
    let shocked = 2.0 * (1.0 + stat("damage_return") * 9.0 / 1e4);
    let missed = [
        near("power_surge", "weapon", swing[0], strength),
        near("power_surge", "elemental", swing[1], 1.0),
        near("self_shock", "weapon", bolts[0], 1.0),
        near("self_shock", "elemental", bolts[1], shocked),
    ];
    assert_eq!(missed, [None, None, None, None]);
}

#[test]
fn self_shock_counts_the_increased_damage_returned() {
    let hit = |flat: &str, increased: &str| {
        let stats = [("damage_return", flat), ("damage_return_more", increased)];
        let ranks = [("amped_amps", 5), ("self_shock", 3)];
        hit(&with("paladin", "vengeance", &ranks, &stats))
    };
    assert_eq!(hit("2000", "50"), hit("3000", "0"));
    assert_ne!(hit("2000", "0"), hit("3000", "0"));
}

#[test]
fn increased_damage_returned_of_two_items_adds_up_before_it_multiplies() {
    let mut build = input("paladin", "vengeance", &[("self_shock", 3)], None);
    for (slot, base_id) in [
        ("belt", "belt_satanic_knight_s_girdle"),
        ("armor", "body_armor_heroic_dragon_knight_s_vanguard"),
    ] {
        let item = EquippedItem {
            base_id: base_id.into(),
            ..Default::default()
        };
        build.inventory.insert(slot.into(), item);
    }
    let perf = calc_build_performance(build);
    assert_eq!(perf.stats["damage_return"], (40., 65.));
    assert_eq!(perf.stats["damage_return_more"], (70., 110.));
    assert_eq!(perf.stats_combined["damage_return"], (68., 136.5));
}

#[test]
fn damage_reflect_joins_the_increased_damage_returned_of_the_items() {
    let wearing = |slot: &str, base_id: &str, ranks: &[(&str, u32)]| {
        let mut build = input("shield_lancer", "shield_slam", &[], None);
        (build.skill_ranks).extend(ranks.iter().map(|(id, rank)| ((*id).into(), *rank)));
        let item = EquippedItem {
            base_id: base_id.into(),
            ..Default::default()
        };
        build.inventory.insert(slot.into(), item);
        calc_build_performance(build)
    };
    let learned = wearing(
        "boots",
        "boots_satanic_spiked_greaves",
        &[("damage_reflect", 10)],
    );
    assert_eq!(learned.stats["damage_return"], (70. + 35., 70. + 60.));
    assert_eq!(learned.stats["damage_return_more"], (55., 55.));
    assert_eq!(learned.stats_combined["damage_return"], (162.75, 201.5));
    let lent = wearing("weapon", "polearm_satanic_jousting_lance", &[]);
    assert_eq!(lent.stats["damage_return_more"], (6., 15.));
}

#[test]
fn some_nodes_turn_an_attribute_into_critical_damage() {
    let cases = [
        (
            "amazon",
            "thunder_fury",
            "storms_wisdom",
            2,
            "intelligence",
            50.0,
        ),
        (
            "white_mage",
            "mana_orb",
            "burst_of_energy",
            5,
            "energy",
            50.0,
        ),
    ];
    for (class, skill, node, rank, stat, percent) in cases {
        let critical = |ranks: &[_]| {
            let perf = with_stats(class, skill, ranks);
            let damage = perf.damage.expect("elemental damage");
            (
                damage.crit_damage_pct,
                damage.hit_max,
                perf.attributes[stat].1,
            )
        };
        let (plain, learned) = (critical(&[]), critical(&[(node, rank)]));
        assert_eq!(learned.1, plain.1, "{node} leaves the plain hit");
        let gained = learned.0 - plain.0;
        assert!(
            (gained - learned.2 * percent / 100.0).abs() < 1e-6,
            "{node}: {gained}"
        );
    }
}

#[test]
fn a_node_that_raises_anothers_proc_adds_its_chance_to_it() {
    let owner = skill_spec_to_subskill_owner(spec("bard", "visceral_growl"));
    let stasis = |ranks: &[(&str, u32)]| {
        let learned = (ranks.iter())
            .map(|(node, rank)| (format!("visceral_growl:{node}"), *rank))
            .collect();
        let applied = aggregate_subskill_stats(&owner, &learned, None).applied_states;
        applied
            .iter()
            .map(|state| (state.chance, state.amount))
            .collect::<Vec<_>>()
    };
    let (own, raise) = (("stuttering_frequency", MAX_RANK), ("tinnitus", 3));
    assert_eq!(stasis(&[own]), [(25.0, Some(150.0))]);
    assert_eq!(stasis(&[own, raise]), [(55.0, Some(150.0))]);
    assert_eq!(stasis(&[raise]), []);
}
