//! The engine's dummy hits held to the sim's as Earth Bind's nodes play: the roots at the
//! cursor hitting the dummy once.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "earth_bind";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "lasting_roots",
    "rooting_wave",
    "expanding_roots",
    "lingering_oak",
    "field_of_roots",
    "wildfire_growth",
];

/// Ranks, the sim's hits and the engine's. Each ring that reaches the dummy rolls Expanding Roots
/// and Wildfire Growth on its own hit, Rooting Wave's extra rings too; the engine rolls them once
/// a use. Rooting Wave's rings past the first lie 128 px apart along the aim, and Lingering Oak's
/// or Field of Roots' bigger rings bring one to four more of them over the dummy; the engine keeps
/// one. Wildfire Growth's flame dropped over the dummy burns 7 times in its 90 frames and 14 frames
/// of shrinking, the next one 6 times, 13 hits a hellfire; the engine counts 12.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 30] = [
    (&[("wildfire_growth", 1)], 2.95, 2.8),
    (&[("wildfire_growth", 2)], 4.9, 4.6),
    (&[("wildfire_growth", 3)], 6.85, 6.4),
    (&[("wildfire_growth", 4)], 8.8, 8.2),
    (&[("wildfire_growth", 5)], 10.75, 10.0),
    (&[("wildfire_growth", 6)], 12.7, 11.8),
    (&[("lasting_roots", 1), ("wildfire_growth", 1)], 2.95, 2.8),
    (&[("lasting_roots", 1), ("wildfire_growth", 6)], 12.7, 11.8),
    (&[("lasting_roots", 8), ("wildfire_growth", 1)], 2.95, 2.8),
    (&[("lasting_roots", 8), ("wildfire_growth", 6)], 12.7, 11.8),
    (&[("rooting_wave", 8), ("expanding_roots", 8)], 1.6368, 1.56),
    (&[("rooting_wave", 8), ("lingering_oak", 8)], 1.48, 1.24),
    (&[("rooting_wave", 8), ("field_of_roots", 1)], 1.48, 1.24),
    (&[("rooting_wave", 8), ("field_of_roots", 6)], 1.96, 1.24),
    (&[("rooting_wave", 1), ("wildfire_growth", 1)], 3.0385, 2.83),
    (
        &[("rooting_wave", 1), ("wildfire_growth", 6)],
        13.081,
        11.83,
    ),
    (&[("rooting_wave", 8), ("wildfire_growth", 1)], 3.658, 3.04),
    (
        &[("rooting_wave", 8), ("wildfire_growth", 6)],
        15.748,
        12.04,
    ),
    (
        &[("expanding_roots", 1), ("wildfire_growth", 1)],
        2.99,
        2.84,
    ),
    (
        &[("expanding_roots", 1), ("wildfire_growth", 6)],
        12.74,
        11.84,
    ),
    (
        &[("expanding_roots", 8), ("wildfire_growth", 1)],
        3.27,
        3.12,
    ),
    (
        &[("expanding_roots", 8), ("wildfire_growth", 6)],
        13.02,
        12.12,
    ),
    (&[("lingering_oak", 1), ("wildfire_growth", 1)], 2.95, 2.8),
    (&[("lingering_oak", 1), ("wildfire_growth", 6)], 12.7, 11.8),
    (&[("lingering_oak", 8), ("wildfire_growth", 1)], 2.95, 2.8),
    (&[("lingering_oak", 8), ("wildfire_growth", 6)], 12.7, 11.8),
    (&[("field_of_roots", 1), ("wildfire_growth", 1)], 2.95, 2.8),
    (&[("field_of_roots", 1), ("wildfire_growth", 6)], 12.7, 11.8),
    (&[("field_of_roots", 6), ("wildfire_growth", 1)], 2.95, 2.8),
    (&[("field_of_roots", 6), ("wildfire_growth", 6)], 12.7, 11.8),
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
fn the_roots_hit_the_dummy_once() {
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
