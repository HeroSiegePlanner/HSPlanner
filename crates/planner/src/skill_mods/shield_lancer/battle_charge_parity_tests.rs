//! The engine's dummy hits held to the sim's as Battle Charge's nodes play: Rocket Boots' faster
//! charge, Rampaging Assault's returns, Spear Dasher's lances, Ground Slammer's quakes, the Fallen
//! Heroes and Hyper Assault's re-charges and leap.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "shield_lancer";
const SKILL: &str = "battle_charge";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "rocket_boots",
    "rampaging_assault",
    "spear_dasher",
    "ground_slammer",
    "call_of_the_fallen_heroes",
    "hyper_assault",
];

/// The engine's steady state: a player already on the dummy leaves one ring.
const ENGINE_HITS: f32 = 1.;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine counts one ring a use, a player already on the dummy: from 160 px out the first
/// charge's second trail ring falls 51.1 px from the dummy and misses, but with Rocket Boots at
/// rank 2 or more the faster steps bring it within reach. Spear Dasher's lances, Ground Slammer's
/// quakes and the Fallen Heroes come with the trail rings and the charges' sides, which the
/// engine's steady state never reaches, so it counts none; here the lances flying on at the
/// dummy, the quake 51 px out ticking 4 times in its 1.3 s and the heroes 32 px out at either
/// side all hit, and Hyper Assault's three re-charges, each run at the dummy from 260 px out,
/// bring them to it three more times. Rampaging Assault rolls on every ring the sim's charges
/// drop on the dummy, the engine on one a use.
const GAPS: [Gap; 83] = [
    (&[("rocket_boots", 2)], 2.0, 1.0),
    (&[("rocket_boots", 3)], 2.0, 1.0),
    (&[("rocket_boots", 4)], 2.0, 1.0),
    (&[("rocket_boots", 5)], 2.0, 1.0),
    (&[("rocket_boots", 6)], 2.0, 1.0),
    (&[("rocket_boots", 7)], 2.0, 1.0),
    (&[("rocket_boots", 8)], 2.0, 1.0),
    (&[("spear_dasher", 1)], 1.8, 1.0),
    (&[("spear_dasher", 2)], 3.4, 1.0),
    (&[("spear_dasher", 3)], 4.6, 1.0),
    (&[("spear_dasher", 4)], 7.4, 1.0),
    (&[("spear_dasher", 5)], 7.0, 1.0),
    (&[("spear_dasher", 6)], 10.6, 1.0),
    (&[("spear_dasher", 7)], 9.4, 1.0),
    (&[("spear_dasher", 8)], 13.8, 1.0),
    (&[("ground_slammer", 1)], 4.6, 1.0),
    (&[("ground_slammer", 2)], 8.2, 1.0),
    (&[("ground_slammer", 3)], 11.8, 1.0),
    (&[("ground_slammer", 4)], 15.4, 1.0),
    (&[("ground_slammer", 5)], 19.0, 1.0),
    (&[("ground_slammer", 6)], 22.6, 1.0),
    (&[("call_of_the_fallen_heroes", 1)], 4.6, 1.0),
    (&[("call_of_the_fallen_heroes", 2)], 6.2, 1.0),
    (&[("call_of_the_fallen_heroes", 3)], 7.8, 1.0),
    (&[("call_of_the_fallen_heroes", 4)], 9.4, 1.0),
    (&[("call_of_the_fallen_heroes", 5)], 11.0, 1.0),
    (&[("call_of_the_fallen_heroes", 6)], 12.6, 1.0),
    (&[("rocket_boots", 8), ("rampaging_assault", 1)], 2.1, 1.05),
    (&[("rocket_boots", 8), ("rampaging_assault", 8)], 2.8, 1.4),
    (&[("rocket_boots", 1), ("spear_dasher", 1)], 1.8, 1.0),
    (&[("rocket_boots", 1), ("spear_dasher", 8)], 10.6, 1.0),
    (&[("rocket_boots", 8), ("spear_dasher", 1)], 2.8, 1.0),
    (&[("rocket_boots", 8), ("spear_dasher", 8)], 14.8, 1.0),
    (&[("rocket_boots", 1), ("ground_slammer", 1)], 4.6, 1.0),
    (&[("rocket_boots", 1), ("ground_slammer", 6)], 22.6, 1.0),
    (&[("rocket_boots", 8), ("ground_slammer", 1)], 5.6, 1.0),
    (&[("rocket_boots", 8), ("ground_slammer", 6)], 23.6, 1.0),
    (
        &[("rocket_boots", 1), ("call_of_the_fallen_heroes", 1)],
        4.6,
        1.0,
    ),
    (
        &[("rocket_boots", 1), ("call_of_the_fallen_heroes", 6)],
        12.6,
        1.0,
    ),
    (
        &[("rocket_boots", 8), ("call_of_the_fallen_heroes", 1)],
        5.6,
        1.0,
    ),
    (
        &[("rocket_boots", 8), ("call_of_the_fallen_heroes", 6)],
        13.6,
        1.0,
    ),
    (&[("rocket_boots", 8), ("hyper_assault", 1)], 10.25, 9.25),
    (&[("rocket_boots", 8), ("hyper_assault", 6)], 16.5, 15.5),
    (&[("rampaging_assault", 1), ("spear_dasher", 1)], 1.85, 1.05),
    (
        &[("rampaging_assault", 1), ("spear_dasher", 8)],
        13.85,
        1.05,
    ),
    (&[("rampaging_assault", 8), ("spear_dasher", 1)], 2.2, 1.4),
    (&[("rampaging_assault", 8), ("spear_dasher", 8)], 14.2, 1.4),
    (
        &[("rampaging_assault", 1), ("ground_slammer", 1)],
        4.65,
        1.05,
    ),
    (
        &[("rampaging_assault", 1), ("ground_slammer", 6)],
        22.65,
        1.05,
    ),
    (&[("rampaging_assault", 8), ("ground_slammer", 1)], 5.0, 1.4),
    (
        &[("rampaging_assault", 8), ("ground_slammer", 6)],
        23.0,
        1.4,
    ),
    (
        &[("rampaging_assault", 1), ("call_of_the_fallen_heroes", 1)],
        4.65,
        1.05,
    ),
    (
        &[("rampaging_assault", 1), ("call_of_the_fallen_heroes", 6)],
        12.65,
        1.05,
    ),
    (
        &[("rampaging_assault", 8), ("call_of_the_fallen_heroes", 1)],
        5.0,
        1.4,
    ),
    (
        &[("rampaging_assault", 8), ("call_of_the_fallen_heroes", 6)],
        13.0,
        1.4,
    ),
    (&[("rampaging_assault", 1), ("hyper_assault", 1)], 9.6, 9.3),
    (
        &[("rampaging_assault", 1), ("hyper_assault", 6)],
        15.85,
        15.55,
    ),
    (
        &[("rampaging_assault", 8), ("hyper_assault", 1)],
        12.05,
        9.65,
    ),
    (
        &[("rampaging_assault", 8), ("hyper_assault", 6)],
        18.3,
        15.9,
    ),
    (&[("spear_dasher", 1), ("ground_slammer", 1)], 5.4, 1.0),
    (&[("spear_dasher", 1), ("ground_slammer", 6)], 23.4, 1.0),
    (&[("spear_dasher", 8), ("ground_slammer", 1)], 17.4, 1.0),
    (&[("spear_dasher", 8), ("ground_slammer", 6)], 35.4, 1.0),
    (
        &[("spear_dasher", 1), ("call_of_the_fallen_heroes", 1)],
        5.4,
        1.0,
    ),
    (
        &[("spear_dasher", 1), ("call_of_the_fallen_heroes", 6)],
        13.4,
        1.0,
    ),
    (
        &[("spear_dasher", 8), ("call_of_the_fallen_heroes", 1)],
        17.4,
        1.0,
    ),
    (
        &[("spear_dasher", 8), ("call_of_the_fallen_heroes", 6)],
        25.4,
        1.0,
    ),
    (&[("spear_dasher", 1), ("hyper_assault", 1)], 14.85, 9.25),
    (&[("spear_dasher", 1), ("hyper_assault", 6)], 21.1, 15.5),
    (&[("spear_dasher", 8), ("hyper_assault", 1)], 70.05, 9.25),
    (&[("spear_dasher", 8), ("hyper_assault", 6)], 76.3, 15.5),
    (
        &[("ground_slammer", 1), ("call_of_the_fallen_heroes", 1)],
        8.2,
        1.0,
    ),
    (
        &[("ground_slammer", 1), ("call_of_the_fallen_heroes", 6)],
        16.2,
        1.0,
    ),
    (
        &[("ground_slammer", 6), ("call_of_the_fallen_heroes", 1)],
        26.2,
        1.0,
    ),
    (
        &[("ground_slammer", 6), ("call_of_the_fallen_heroes", 6)],
        34.2,
        1.0,
    ),
    (&[("ground_slammer", 1), ("hyper_assault", 1)], 23.65, 9.25),
    (&[("ground_slammer", 1), ("hyper_assault", 6)], 29.9, 15.5),
    (&[("ground_slammer", 6), ("hyper_assault", 1)], 95.65, 9.25),
    (&[("ground_slammer", 6), ("hyper_assault", 6)], 101.9, 15.5),
    (
        &[("call_of_the_fallen_heroes", 1), ("hyper_assault", 1)],
        16.45,
        9.25,
    ),
    (
        &[("call_of_the_fallen_heroes", 1), ("hyper_assault", 6)],
        22.7,
        15.5,
    ),
    (
        &[("call_of_the_fallen_heroes", 6), ("hyper_assault", 1)],
        113.65,
        9.25,
    ),
    (
        &[("call_of_the_fallen_heroes", 6), ("hyper_assault", 6)],
        119.9,
        15.5,
    ),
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

/// Its trail rings come 60.1 and 108.9 px out, the second 51.1 px from the dummy, just out of
/// reach; the ring where it stops hits.
#[test]
fn the_first_charge_from_160_px_leaves_one_ring_on_the_dummy() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - ENGINE_HITS).abs() < 1e-3);
}

#[test]
fn hyper_assault_ends_on_its_landing() {
    let hits = parity::play(SKILL, &made(&[("hyper_assault", 1)]), 1).hits;
    assert_eq!(hits.len(), 8, "{hits:?}");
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
