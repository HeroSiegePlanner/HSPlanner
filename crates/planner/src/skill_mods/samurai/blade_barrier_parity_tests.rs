//! The engine's dummy hits held to the sim's as Blade Barrier's nodes play: 5 + Infinite
//! Potential's r blades circling the player, faster with Rotational Force and longer with
//! Barrier Extension, in more rings with Twin Barriers and Spinning Armory, making cursed blades
//! and seeking out the dummy with Body and Soul.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "blade_barrier";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "infinite_potential",
    "rotational_force",
    "barrier_extension",
    "twin_barriers",
    "spinning_armory",
    "cursed_blades",
    "body_and_soul",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine scales its 35 by each node's own row; the sim's dummy stands at 0°, where a blade
/// forgets whom it hit, so each blade but the one made on it hits once more in its first turn.
/// Twin Barriers' and Spinning Armory's rows come from rings touching the dummy within 40 px
/// (34.8, 29.2 and 10.8 hits at 84 px, Spinning Armory's stopping at its third rank); the sim's
/// blades, made at 38 px, hit 39, 37 and 14, and each ring past them still sweeps the dummy about
/// 12 times while it widens out of reach. A cursed blade hits twice, on the enemy and once more
/// after it forgets whom it hit on its way home, where the engine counts one. Body and Soul's row
/// sticks one blade twice for 9.4 hits; in the game every blade seeks the dummy at 0.5 s, stays
/// 2 s with hits 21 frames apart and comes back to turn for 3 s, whatever the speed. The engine
/// adds the rows of two nodes where their rings, blades and rounds multiply in the sim.
const GAPS: [Gap; 133] = [
    (&[("infinite_potential", 1)], 47.0, 42.0),
    (&[("infinite_potential", 2)], 55.0, 49.0),
    (&[("infinite_potential", 3)], 63.0, 56.0),
    (&[("infinite_potential", 4)], 71.0, 63.0),
    (&[("infinite_potential", 5)], 79.0, 70.0),
    (&[("infinite_potential", 6)], 87.0, 77.0),
    (&[("infinite_potential", 7)], 95.0, 84.0),
    (&[("rotational_force", 1)], 45.0, 40.25),
    (&[("rotational_force", 2)], 50.0, 45.5),
    (&[("rotational_force", 3)], 55.0, 50.75),
    (&[("rotational_force", 4)], 60.0, 56.0),
    (&[("rotational_force", 5)], 66.0, 61.25),
    (&[("rotational_force", 6)], 71.0, 66.5),
    (&[("rotational_force", 7)], 76.0, 71.75),
    (&[("rotational_force", 8)], 79.0, 77.0),
    (&[("barrier_extension", 1)], 43.0, 38.5),
    (&[("barrier_extension", 2)], 46.0, 42.0),
    (&[("barrier_extension", 3)], 50.0, 45.5),
    (&[("barrier_extension", 4)], 53.0, 49.0),
    (&[("barrier_extension", 5)], 57.0, 52.5),
    (&[("barrier_extension", 6)], 60.0, 56.0),
    (&[("barrier_extension", 7)], 64.0, 59.5),
    (&[("barrier_extension", 8)], 67.0, 63.0),
    (
        &[("infinite_potential", 1), ("rotational_force", 1)],
        54.0,
        48.3,
    ),
    (
        &[("infinite_potential", 1), ("rotational_force", 8)],
        96.0,
        92.4,
    ),
    (
        &[("infinite_potential", 7), ("rotational_force", 1)],
        108.0,
        96.6,
    ),
    (
        &[("infinite_potential", 7), ("rotational_force", 8)],
        192.0,
        184.8,
    ),
    (
        &[("infinite_potential", 1), ("barrier_extension", 1)],
        51.0,
        46.2,
    ),
    (
        &[("infinite_potential", 1), ("barrier_extension", 8)],
        81.0,
        75.6,
    ),
    (
        &[("infinite_potential", 7), ("barrier_extension", 1)],
        103.0,
        92.4,
    ),
    (
        &[("infinite_potential", 7), ("barrier_extension", 8)],
        162.0,
        151.2,
    ),
    (
        &[("rotational_force", 1), ("barrier_extension", 1)],
        49.0,
        44.275,
    ),
    (
        &[("rotational_force", 1), ("barrier_extension", 8)],
        77.0,
        72.45,
    ),
    (
        &[("rotational_force", 8), ("barrier_extension", 1)],
        87.0,
        84.7,
    ),
    (
        &[("rotational_force", 8), ("barrier_extension", 8)],
        141.0,
        138.6,
    ),
    (&[("twin_barriers", 1)], 101.7, 85.44),
    (&[("twin_barriers", 2)], 113.4, 95.88),
    (&[("twin_barriers", 3)], 125.1, 106.32),
    (&[("twin_barriers", 4)], 136.7999, 116.76),
    (&[("twin_barriers", 5)], 148.5, 127.2),
    (&[("twin_barriers", 6)], 160.2001, 137.64),
    (&[("spinning_armory", 1)], 76.0, 64.2),
    (&[("spinning_armory", 2)], 90.0, 75.0),
    (&[("spinning_armory", 3)], 102.0, 83.4),
    (&[("spinning_armory", 4)], 114.0, 83.4),
    (&[("spinning_armory", 5)], 126.0, 83.4),
    (&[("spinning_armory", 6)], 138.0, 83.4),
    (&[("cursed_blades", 1)], 39.2808, 35.126),
    (&[("cursed_blades", 2)], 40.1232, 35.504),
    (&[("cursed_blades", 3)], 41.5272, 36.134),
    (&[("cursed_blades", 4)], 43.4928, 37.016),
    (&[("cursed_blades", 5)], 46.02, 38.15),
    (&[("cursed_blades", 6)], 49.1088, 39.536),
    (&[("cursed_blades", 7)], 52.7592, 41.174),
    (&[("cursed_blades", 8)], 56.9712, 43.064),
    (&[("body_and_soul", 1)], 50.0, 44.4),
    (&[("body_and_soul", 2)], 50.0, 44.4),
    (&[("body_and_soul", 3)], 50.0, 44.4),
    (&[("body_and_soul", 4)], 50.0, 44.4),
    (&[("body_and_soul", 5)], 50.0, 44.4),
    (&[("body_and_soul", 6)], 50.0, 44.4),
    (
        &[("infinite_potential", 1), ("twin_barriers", 1)],
        120.8001,
        92.44,
    ),
    (
        &[("infinite_potential", 1), ("twin_barriers", 6)],
        189.8001,
        144.64,
    ),
    (
        &[("infinite_potential", 7), ("twin_barriers", 1)],
        242.9002,
        134.44,
    ),
    (
        &[("infinite_potential", 7), ("twin_barriers", 6)],
        382.3997,
        186.64,
    ),
    (
        &[("infinite_potential", 1), ("spinning_armory", 1)],
        90.0,
        71.2,
    ),
    (
        &[("infinite_potential", 1), ("spinning_armory", 6)],
        165.0,
        90.4,
    ),
    (
        &[("infinite_potential", 7), ("spinning_armory", 1)],
        180.0,
        113.2,
    ),
    (
        &[("infinite_potential", 7), ("spinning_armory", 6)],
        330.0,
        132.4,
    ),
    (
        &[("infinite_potential", 1), ("cursed_blades", 1)],
        47.3384,
        42.1512,
    ),
    (
        &[("infinite_potential", 1), ("cursed_blades", 8)],
        68.6576,
        51.6768,
    ),
    (
        &[("infinite_potential", 7), ("cursed_blades", 1)],
        95.684,
        84.3024,
    ),
    (
        &[("infinite_potential", 7), ("cursed_blades", 8)],
        138.7761,
        103.3536,
    ),
    (
        &[("infinite_potential", 1), ("body_and_soul", 1)],
        60.0,
        51.4,
    ),
    (
        &[("infinite_potential", 1), ("body_and_soul", 6)],
        60.0,
        51.4,
    ),
    (
        &[("infinite_potential", 7), ("body_and_soul", 1)],
        120.0,
        93.4,
    ),
    (
        &[("infinite_potential", 7), ("body_and_soul", 6)],
        120.0,
        93.4,
    ),
    (
        &[("rotational_force", 1), ("twin_barriers", 1)],
        113.2001,
        98.256,
    ),
    (
        &[("rotational_force", 1), ("twin_barriers", 6)],
        179.2001,
        158.286,
    ),
    (
        &[("rotational_force", 8), ("twin_barriers", 1)],
        182.7001,
        187.968,
    ),
    (
        &[("rotational_force", 8), ("twin_barriers", 6)],
        301.2,
        302.808,
    ),
    (
        &[("rotational_force", 1), ("spinning_armory", 1)],
        84.0,
        73.83,
    ),
    (
        &[("rotational_force", 1), ("spinning_armory", 6)],
        152.0,
        95.91,
    ),
    (
        &[("rotational_force", 8), ("spinning_armory", 1)],
        136.0,
        141.24,
    ),
    (
        &[("rotational_force", 8), ("spinning_armory", 6)],
        225.0,
        183.48,
    ),
    (
        &[("rotational_force", 1), ("cursed_blades", 1)],
        45.324,
        40.3949,
    ),
    (
        &[("rotational_force", 1), ("cursed_blades", 8)],
        65.736,
        49.5236,
    ),
    (
        &[("rotational_force", 8), ("cursed_blades", 1)],
        79.5688,
        77.2772,
    ),
    (
        &[("rotational_force", 8), ("cursed_blades", 8)],
        115.4033,
        94.7408,
    ),
    (
        &[("rotational_force", 1), ("body_and_soul", 1)],
        53.0,
        51.06,
    ),
    (
        &[("rotational_force", 1), ("body_and_soul", 6)],
        53.0,
        51.06,
    ),
    (
        &[("rotational_force", 8), ("body_and_soul", 1)],
        78.0,
        97.68,
    ),
    (
        &[("rotational_force", 8), ("body_and_soul", 6)],
        78.0,
        97.68,
    ),
    (
        &[("barrier_extension", 1), ("twin_barriers", 1)],
        110.9,
        93.984,
    ),
    (
        &[("barrier_extension", 1), ("twin_barriers", 6)],
        175.4001,
        151.404,
    ),
    (
        &[("barrier_extension", 8), ("twin_barriers", 1)],
        170.1001,
        153.792,
    ),
    (
        &[("barrier_extension", 8), ("twin_barriers", 6)],
        270.6001,
        247.752,
    ),
    (
        &[("barrier_extension", 1), ("spinning_armory", 1)],
        84.0,
        70.62,
    ),
    (
        &[("barrier_extension", 1), ("spinning_armory", 6)],
        146.0,
        91.74,
    ),
    (
        &[("barrier_extension", 8), ("spinning_armory", 1)],
        134.0,
        115.56,
    ),
    (
        &[("barrier_extension", 8), ("spinning_armory", 6)],
        198.0,
        150.12,
    ),
    (
        &[("barrier_extension", 1), ("cursed_blades", 1)],
        43.3096,
        38.6386,
    ),
    (
        &[("barrier_extension", 1), ("cursed_blades", 8)],
        62.8144,
        47.3704,
    ),
    (
        &[("barrier_extension", 8), ("cursed_blades", 1)],
        67.4824,
        63.2268,
    ),
    (
        &[("barrier_extension", 8), ("cursed_blades", 8)],
        97.8737,
        77.5152,
    ),
    (
        &[("barrier_extension", 1), ("body_and_soul", 1)],
        56.0,
        48.84,
    ),
    (
        &[("barrier_extension", 1), ("body_and_soul", 6)],
        56.0,
        48.84,
    ),
    (
        &[("barrier_extension", 8), ("body_and_soul", 1)],
        94.0,
        79.92,
    ),
    (
        &[("barrier_extension", 8), ("body_and_soul", 6)],
        94.0,
        79.92,
    ),
    (
        &[("twin_barriers", 1), ("spinning_armory", 1)],
        113.7001,
        114.64,
    ),
    (
        &[("twin_barriers", 1), ("spinning_armory", 6)],
        173.7001,
        133.84,
    ),
    (
        &[("twin_barriers", 6), ("spinning_armory", 1)],
        172.2001,
        166.84,
    ),
    (
        &[("twin_barriers", 6), ("spinning_armory", 6)],
        232.2001,
        186.04,
    ),
    (
        &[("twin_barriers", 1), ("cursed_blades", 1)],
        105.6915,
        85.566,
    ),
    (
        &[("twin_barriers", 1), ("cursed_blades", 8)],
        168.9922,
        93.504,
    ),
    (
        &[("twin_barriers", 6), ("cursed_blades", 1)],
        164.6127,
        137.766,
    ),
    (
        &[("twin_barriers", 6), ("cursed_blades", 8)],
        254.4489,
        145.704,
    ),
    (
        &[("twin_barriers", 1), ("body_and_soul", 1)],
        146.0001,
        94.84,
    ),
    (
        &[("twin_barriers", 1), ("body_and_soul", 6)],
        146.0001,
        94.84,
    ),
    (
        &[("twin_barriers", 6), ("body_and_soul", 1)],
        221.0001,
        147.04,
    ),
    (
        &[("twin_barriers", 6), ("body_and_soul", 6)],
        221.0001,
        147.04,
    ),
    (
        &[("spinning_armory", 1), ("cursed_blades", 1)],
        76.5472,
        64.326,
    ),
    (
        &[("spinning_armory", 1), ("cursed_blades", 8)],
        111.0209,
        72.264,
    ),
    (
        &[("spinning_armory", 6), ("cursed_blades", 1)],
        138.9936,
        83.526,
    ),
    (
        &[("spinning_armory", 6), ("cursed_blades", 8)],
        201.5903,
        91.464,
    ),
    (&[("spinning_armory", 1), ("body_and_soul", 1)], 97.0, 73.6),
    (&[("spinning_armory", 1), ("body_and_soul", 6)], 97.0, 73.6),
    (&[("spinning_armory", 6), ("body_and_soul", 1)], 260.0, 92.8),
    (&[("spinning_armory", 6), ("body_and_soul", 6)], 260.0, 92.8),
    (&[("cursed_blades", 1), ("body_and_soul", 1)], 50.36, 44.526),
    (&[("cursed_blades", 1), ("body_and_soul", 6)], 50.36, 44.526),
    (&[("cursed_blades", 8), ("body_and_soul", 1)], 73.04, 52.464),
    (&[("cursed_blades", 8), ("body_and_soul", 6)], 73.04, 52.464),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The engine's 35 is for a dummy away from 0°; the sim's stands on it (see GAPS).
const SIM_HITS: usize = 39;
const ENGINE_HITS: f32 = 35.;

#[test]
fn every_blade_passes_the_dummy_each_turn() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), SIM_HITS, "{hits:?}");
    assert!((engine(&[]) - ENGINE_HITS).abs() < 1e-3);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for &a in &SHAPING {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
