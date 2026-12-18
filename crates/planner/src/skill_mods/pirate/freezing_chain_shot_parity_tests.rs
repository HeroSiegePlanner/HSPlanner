//! The engine's dummy hits held to the sim's as Freezing Chain Shot's nodes play: the
//! shot through the dummy and what its first hit makes there.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "freezing_chain_shot";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "catch_of_the_day",
    "pack_a_punch",
    "coldspot",
    "frozen_chain_rip",
    "coldsnap_vacuum",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Frozen Chain Rip's chain hits the dummy 1 + ⌊(5r + 1)/3⌋ times with the shot's cold part;
/// the engine's row counts none of them.
const GAPS: [Gap; 22] = [
    (&[("frozen_chain_rip", 1)], 4., 1.),
    (&[("frozen_chain_rip", 2)], 5., 1.),
    (&[("frozen_chain_rip", 3)], 7., 1.),
    (&[("frozen_chain_rip", 4)], 9., 1.),
    (&[("frozen_chain_rip", 5)], 10., 1.),
    (&[("frozen_chain_rip", 6)], 12., 1.),
    (&[("catch_of_the_day", 1), ("frozen_chain_rip", 1)], 8., 5.),
    (&[("catch_of_the_day", 1), ("frozen_chain_rip", 6)], 16., 5.),
    (
        &[("catch_of_the_day", 6), ("frozen_chain_rip", 1)],
        28.,
        25.,
    ),
    (
        &[("catch_of_the_day", 6), ("frozen_chain_rip", 6)],
        36.,
        25.,
    ),
    (&[("pack_a_punch", 1), ("frozen_chain_rip", 1)], 4., 1.),
    (&[("pack_a_punch", 1), ("frozen_chain_rip", 6)], 12., 1.),
    (&[("pack_a_punch", 8), ("frozen_chain_rip", 1)], 4., 1.),
    (&[("pack_a_punch", 8), ("frozen_chain_rip", 6)], 12., 1.),
    (&[("coldspot", 1), ("frozen_chain_rip", 1)], 4.12, 1.12),
    (&[("coldspot", 1), ("frozen_chain_rip", 6)], 12.12, 1.12),
    (&[("coldspot", 8), ("frozen_chain_rip", 1)], 4.96, 1.96),
    (&[("coldspot", 8), ("frozen_chain_rip", 6)], 12.96, 1.96),
    (&[("frozen_chain_rip", 1), ("coldsnap_vacuum", 1)], 4., 1.),
    (&[("frozen_chain_rip", 1), ("coldsnap_vacuum", 6)], 4., 1.),
    (&[("frozen_chain_rip", 6), ("coldsnap_vacuum", 1)], 12., 1.),
    (&[("frozen_chain_rip", 6), ("coldsnap_vacuum", 6)], 12., 1.),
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
fn the_shot_hits_once() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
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
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                sets.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &sets {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
