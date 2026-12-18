//! The engine's dummy hits held to the sim's as Tectonic Boulder's nodes play: the boulder
//! touching the dummy midway between its first two landings before the first, after its clear
//! and again after the second.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "tectonic_boulder";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "bouncy_boulder",
    "boulder_momentum",
    "stone_slinger",
    "tiny_stones",
    "molten_boulder",
    "chunky_stone",
    "colossal_boulder",
];

/// Ranks, the sim's hits and the engine's, for the user to decide. The dummy stands midway
/// between the boulder's first two landings, where its 3 hits need the third segment to start
/// within reach: a faster boulder lands past it (the engine keeps 3 to Boulder Momentum's r4);
/// Tiny Stones' half-size boulders reach it on one segment where the engine counts 2 hits a
/// boulder at 160 px; Molten Boulder's patches fall every 32 px of the way, 4 within reach.
/// Chunky Stone's and Colossal Boulder's bigger boulder, which the engine does not read, reaches
/// the dummy on more of its segments once it bounces more or splits into Tiny Stones.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 81] = [
    (&[("boulder_momentum", 1)], 2.0000, 3.0000),
    (&[("boulder_momentum", 2)], 2.0000, 3.0000),
    (&[("boulder_momentum", 3)], 2.0000, 3.0000),
    (&[("boulder_momentum", 4)], 2.0000, 3.0000),
    (&[("boulder_momentum", 7)], 1.0000, 2.0000),
    (&[("boulder_momentum", 8)], 1.0000, 2.0000),
    (&[("stone_slinger", 1)], 2.0000, 1.5000),
    (&[("tiny_stones", 1)], 2.0000, 5.0000),
    (&[("tiny_stones", 2)], 1.0000, 7.0000),
    (&[("tiny_stones", 3)], 2.0000, 5.0000),
    (&[("tiny_stones", 4)], 1.0000, 5.0000),
    (&[("tiny_stones", 5)], 2.0000, 5.0000),
    (&[("tiny_stones", 6)], 1.0000, 5.0000),
    (&[("molten_boulder", 1)], 15.0000, 14.2500),
    (&[("molten_boulder", 2)], 15.0000, 14.2500),
    (&[("molten_boulder", 3)], 15.0000, 14.2500),
    (&[("molten_boulder", 4)], 15.0000, 14.2500),
    (&[("molten_boulder", 5)], 15.0000, 14.2500),
    (&[("molten_boulder", 6)], 15.0000, 14.2500),
    (
        &[("bouncy_boulder", 1), ("boulder_momentum", 1)],
        2.0000,
        3.0000,
    ),
    (
        &[("bouncy_boulder", 1), ("boulder_momentum", 8)],
        1.0000,
        2.0000,
    ),
    (
        &[("bouncy_boulder", 8), ("boulder_momentum", 1)],
        2.0000,
        3.0000,
    ),
    (
        &[("bouncy_boulder", 8), ("boulder_momentum", 8)],
        1.0000,
        2.0000,
    ),
    (
        &[("bouncy_boulder", 1), ("stone_slinger", 1)],
        2.0000,
        1.5000,
    ),
    (
        &[("bouncy_boulder", 8), ("stone_slinger", 1)],
        2.0000,
        1.5000,
    ),
    (&[("bouncy_boulder", 1), ("tiny_stones", 1)], 2.0000, 5.0000),
    (&[("bouncy_boulder", 1), ("tiny_stones", 6)], 1.0000, 5.0000),
    (&[("bouncy_boulder", 8), ("tiny_stones", 1)], 2.0000, 5.0000),
    (&[("bouncy_boulder", 8), ("tiny_stones", 6)], 1.0000, 5.0000),
    (
        &[("bouncy_boulder", 1), ("molten_boulder", 1)],
        15.0000,
        14.2500,
    ),
    (
        &[("bouncy_boulder", 1), ("molten_boulder", 6)],
        15.0000,
        14.2500,
    ),
    (
        &[("bouncy_boulder", 8), ("molten_boulder", 1)],
        15.0000,
        14.2500,
    ),
    (
        &[("bouncy_boulder", 8), ("molten_boulder", 6)],
        15.0000,
        14.2500,
    ),
    (
        &[("boulder_momentum", 1), ("stone_slinger", 1)],
        2.0000,
        1.5000,
    ),
    (
        &[("boulder_momentum", 8), ("stone_slinger", 1)],
        1.0000,
        0.5000,
    ),
    (
        &[("boulder_momentum", 8), ("stone_slinger", 6)],
        1.0000,
        0.0000,
    ),
    (
        &[("boulder_momentum", 1), ("tiny_stones", 1)],
        4.0000,
        5.0000,
    ),
    (
        &[("boulder_momentum", 1), ("tiny_stones", 6)],
        2.0000,
        5.0000,
    ),
    (
        &[("boulder_momentum", 8), ("tiny_stones", 1)],
        2.0000,
        4.0000,
    ),
    (
        &[("boulder_momentum", 8), ("tiny_stones", 6)],
        1.0000,
        4.0000,
    ),
    (
        &[("boulder_momentum", 1), ("molten_boulder", 1)],
        14.0000,
        14.2500,
    ),
    (
        &[("boulder_momentum", 1), ("molten_boulder", 6)],
        14.0000,
        14.2500,
    ),
    (
        &[("boulder_momentum", 8), ("molten_boulder", 1)],
        10.0000,
        13.2500,
    ),
    (
        &[("boulder_momentum", 8), ("molten_boulder", 6)],
        10.0000,
        13.2500,
    ),
    (&[("stone_slinger", 1), ("tiny_stones", 1)], 2.0000, 3.5000),
    (&[("stone_slinger", 1), ("tiny_stones", 6)], 1.0000, 3.5000),
    (&[("stone_slinger", 6), ("tiny_stones", 1)], 2.0000, 3.0000),
    (&[("stone_slinger", 6), ("tiny_stones", 6)], 1.0000, 3.0000),
    (
        &[("stone_slinger", 1), ("molten_boulder", 1)],
        14.0000,
        12.7500,
    ),
    (
        &[("stone_slinger", 1), ("molten_boulder", 6)],
        14.0000,
        12.7500,
    ),
    (
        &[("stone_slinger", 6), ("molten_boulder", 1)],
        10.0000,
        12.2500,
    ),
    (
        &[("stone_slinger", 6), ("molten_boulder", 6)],
        10.0000,
        12.2500,
    ),
    (
        &[("tiny_stones", 1), ("molten_boulder", 1)],
        26.0000,
        16.2500,
    ),
    (
        &[("tiny_stones", 1), ("molten_boulder", 6)],
        26.0000,
        16.2500,
    ),
    (
        &[("tiny_stones", 6), ("molten_boulder", 1)],
        25.0000,
        16.2500,
    ),
    (
        &[("tiny_stones", 6), ("molten_boulder", 6)],
        25.0000,
        16.2500,
    ),
    (
        &[("bouncy_boulder", 1), ("colossal_boulder", 6)],
        4.0000,
        3.0000,
    ),
    (
        &[("bouncy_boulder", 8), ("colossal_boulder", 6)],
        5.0000,
        3.0000,
    ),
    (
        &[("boulder_momentum", 1), ("chunky_stone", 1)],
        2.0000,
        3.0000,
    ),
    (
        &[("boulder_momentum", 8), ("chunky_stone", 1)],
        1.0000,
        2.0000,
    ),
    (
        &[("boulder_momentum", 8), ("colossal_boulder", 1)],
        1.0000,
        2.0000,
    ),
    (&[("stone_slinger", 1), ("chunky_stone", 1)], 2.0000, 1.5000),
    (&[("stone_slinger", 1), ("chunky_stone", 8)], 2.0000, 1.5000),
    (
        &[("stone_slinger", 1), ("colossal_boulder", 1)],
        2.0000,
        1.5000,
    ),
    (
        &[("stone_slinger", 1), ("colossal_boulder", 6)],
        3.0000,
        1.5000,
    ),
    (&[("tiny_stones", 1), ("chunky_stone", 1)], 2.0000, 5.0000),
    (&[("tiny_stones", 1), ("chunky_stone", 8)], 6.0000, 5.0000),
    (&[("tiny_stones", 6), ("chunky_stone", 1)], 1.0000, 5.0000),
    (&[("tiny_stones", 6), ("chunky_stone", 8)], 9.0000, 5.0000),
    (
        &[("tiny_stones", 1), ("colossal_boulder", 1)],
        4.0000,
        5.0000,
    ),
    (
        &[("tiny_stones", 1), ("colossal_boulder", 6)],
        6.0000,
        5.0000,
    ),
    (
        &[("tiny_stones", 6), ("colossal_boulder", 1)],
        6.0000,
        5.0000,
    ),
    (
        &[("tiny_stones", 6), ("colossal_boulder", 6)],
        15.0000,
        5.0000,
    ),
    (
        &[("molten_boulder", 1), ("chunky_stone", 1)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 1), ("chunky_stone", 8)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 6), ("chunky_stone", 1)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 6), ("chunky_stone", 8)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 1), ("colossal_boulder", 1)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 1), ("colossal_boulder", 6)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 6), ("colossal_boulder", 1)],
        15.0000,
        14.2500,
    ),
    (
        &[("molten_boulder", 6), ("colossal_boulder", 6)],
        15.0000,
        14.2500,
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

#[test]
fn the_boulder_hits_before_and_after_each_of_its_first_two_landings() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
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
