//! The engine's dummy hits held to the sim's as Surgical Blood Letting's nodes play: the
//! scalpel stopping on the dummy, the chain its hit makes, the ripples, shards, stuck scalpels
//! and circling blades of the nodes.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "surgical_blood_letting";
/// The nodes that change the hits.
const SHAPING: [&str; 4] = [
    "sanguine_eruption",
    "surgeons_vortex",
    "blood_thaumaturgist",
    "fracturing_knifestack",
];

/// The engine's base counts 4 chain hits; chainType -1 gives a lone dummy one.
const ENGINE_BASE: f32 = 5.;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The sim against the engine, each pair pinned for its reason (docs/skill-motion/
/// preview-todo-plague_doctor.md): the engine's 4 chain hits a scalpel, the card's 6 px fan skew
/// and blade sweep, and the 5 hits it gives a stuck scalpel against the sim's 4; with Surgeon's
/// Vortex a stuck blade circles on unchained; Sanguine Eruption rolls on every shard and the first
/// hit's eruptions make shards, where the engine's per-hit row grows the base hits only.
const GAPS: &[Gap] = &[
    (&[("sanguine_eruption", 1)], 2.0150, 5.0375),
    (&[("sanguine_eruption", 2)], 2.0600, 5.1500),
    (&[("sanguine_eruption", 3)], 2.1350, 5.3375),
    (&[("sanguine_eruption", 4)], 2.2400, 5.6000),
    (&[("sanguine_eruption", 5)], 2.3750, 5.9375),
    (&[("sanguine_eruption", 6)], 2.5400, 6.3500),
    (&[("sanguine_eruption", 7)], 2.7350, 6.8375),
    (&[("sanguine_eruption", 8)], 2.9600, 7.4000),
    (&[("surgeons_vortex", 1)], 6.0000, 12.7000),
    (&[("surgeons_vortex", 2)], 6.0000, 17.8500),
    (&[("surgeons_vortex", 3)], 8.0000, 21.7000),
    (&[("surgeons_vortex", 4)], 8.0000, 24.7000),
    (&[("surgeons_vortex", 5)], 8.0000, 27.1500),
    (&[("surgeons_vortex", 6)], 10.0000, 29.2100),
    (&[("blood_thaumaturgist", 1)], 8.0000, 10.0000),
    (&[("blood_thaumaturgist", 2)], 4.0000, 10.0000),
    (&[("blood_thaumaturgist", 3)], 8.0000, 10.0000),
    (&[("blood_thaumaturgist", 4)], 4.0000, 10.0000),
    (&[("blood_thaumaturgist", 5)], 8.0000, 10.0000),
    (&[("blood_thaumaturgist", 6)], 4.0000, 10.0000),
    (&[("fracturing_knifestack", 1)], 6.0000, 9.0000),
    (&[("fracturing_knifestack", 2)], 10.0000, 13.0000),
    (&[("fracturing_knifestack", 3)], 14.0000, 17.0000),
    (&[("fracturing_knifestack", 4)], 18.0000, 21.0000),
    (&[("fracturing_knifestack", 5)], 22.0000, 25.0000),
    (&[("fracturing_knifestack", 6)], 26.0000, 29.0000),
    (
        &[("sanguine_eruption", 1), ("surgeons_vortex", 1)],
        6.0450,
        12.7375,
    ),
    (
        &[("sanguine_eruption", 1), ("surgeons_vortex", 6)],
        10.0750,
        29.2475,
    ),
    (
        &[("sanguine_eruption", 8), ("surgeons_vortex", 1)],
        8.8800,
        15.1000,
    ),
    (
        &[("sanguine_eruption", 8), ("surgeons_vortex", 6)],
        14.8000,
        31.6100,
    ),
    (
        &[("sanguine_eruption", 1), ("blood_thaumaturgist", 1)],
        8.0600,
        10.0375,
    ),
    (
        &[("sanguine_eruption", 1), ("blood_thaumaturgist", 6)],
        4.0300,
        10.0375,
    ),
    (
        &[("sanguine_eruption", 8), ("blood_thaumaturgist", 1)],
        11.8400,
        12.4000,
    ),
    (
        &[("sanguine_eruption", 8), ("blood_thaumaturgist", 6)],
        5.9200,
        12.4000,
    ),
    (
        &[("sanguine_eruption", 1), ("fracturing_knifestack", 1)],
        6.0750,
        9.0375,
    ),
    (
        &[("sanguine_eruption", 1), ("fracturing_knifestack", 6)],
        26.3750,
        29.0375,
    ),
    (
        &[("sanguine_eruption", 8), ("fracturing_knifestack", 1)],
        10.8000,
        11.4000,
    ),
    (
        &[("sanguine_eruption", 8), ("fracturing_knifestack", 6)],
        50.0000,
        31.4000,
    ),
    (
        &[("surgeons_vortex", 1), ("blood_thaumaturgist", 1)],
        3.0000,
        17.7000,
    ),
    (
        &[("surgeons_vortex", 1), ("blood_thaumaturgist", 6)],
        7.0000,
        17.7000,
    ),
    (
        &[("surgeons_vortex", 6), ("blood_thaumaturgist", 1)],
        5.0000,
        34.2100,
    ),
    (
        &[("surgeons_vortex", 6), ("blood_thaumaturgist", 6)],
        7.0000,
        34.2100,
    ),
    (
        &[("surgeons_vortex", 1), ("fracturing_knifestack", 1)],
        18.0000,
        16.7000,
    ),
    (
        &[("surgeons_vortex", 1), ("fracturing_knifestack", 6)],
        52.0000,
        36.7000,
    ),
    (
        &[("surgeons_vortex", 6), ("fracturing_knifestack", 1)],
        42.0000,
        33.2100,
    ),
    (
        &[("surgeons_vortex", 6), ("fracturing_knifestack", 6)],
        130.0000,
        53.2100,
    ),
    (
        &[("blood_thaumaturgist", 1), ("fracturing_knifestack", 1)],
        16.0000,
        14.0000,
    ),
    (
        &[("blood_thaumaturgist", 1), ("fracturing_knifestack", 6)],
        56.0000,
        34.0000,
    ),
    (
        &[("blood_thaumaturgist", 6), ("fracturing_knifestack", 1)],
        8.0000,
        14.0000,
    ),
    (
        &[("blood_thaumaturgist", 6), ("fracturing_knifestack", 6)],
        28.0000,
        34.0000,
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
    proc_odds::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_scalpel_and_its_chain_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - ENGINE_BASE).abs() < 1e-3);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn every_node_at_its_top_rank_keeps_the_preview() {
    for node in SHAPING {
        let mods = parity::mods(SKILL, &[(node, top(node))]);
        assert!(crate::skill_sim::uses(SKILL, &mods).is_some(), "{node}");
    }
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
