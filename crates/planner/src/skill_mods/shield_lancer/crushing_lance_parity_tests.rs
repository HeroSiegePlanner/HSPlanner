//! The engine's dummy hits held to the sim's as Crushing Lance's nodes play: the landing and its
//! area, Two for One's second lance, Scorching Quake's echo, Marked for Javelinstrike's javelins,
//! Magnetized Glaive's pulses and Seismic Perforation's chains, every use of Dormant Javelin's
//! three-use turn averaged and Scorching Quake's cast roll at its odds.
use super::{CASTS, cast, roll};
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::{Mods, Tree};
use crate::skill_sim::Spawn;

const CLASS: &str = "shield_lancer";
const SKILL: &str = "crushing_lance";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "devastating_impact",
    "dormant_javelin",
    "two_for_one",
    "scorching_quake",
    "magnetized_glaive",
    "seismic_perforation",
    "marked_for_javelinstrike",
];
const QUAKE: &str = "scorching_quake";

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Two for One's lance takes the cast's pulses and projEffect[770] along (the lance's Step_0
/// L0x4e-L0x57), so its AOE echoes with Scorching Quake's and throws its own javelin; each AOE
/// hit, the echo's too, throws a javelin. The engine adds Two for One's, Scorching Quake's and
/// the javelin's one hit apart.
const GAPS: [Gap; 11] = [
    (&[("two_for_one", 1), ("scorching_quake", 8)], 1.3728, 1.36),
    (&[("two_for_one", 8), ("scorching_quake", 1)], 1.3728, 1.36),
    (&[("two_for_one", 8), ("scorching_quake", 8)], 1.7424, 1.64),
    (
        &[("two_for_one", 1), ("marked_for_javelinstrike", 1)],
        1.82,
        1.79,
    ),
    (
        &[("two_for_one", 1), ("marked_for_javelinstrike", 6)],
        5.72,
        5.54,
    ),
    (
        &[("two_for_one", 8), ("marked_for_javelinstrike", 1)],
        2.31,
        2.07,
    ),
    (
        &[("two_for_one", 8), ("marked_for_javelinstrike", 6)],
        7.26,
        5.82,
    ),
    (
        &[("scorching_quake", 1), ("marked_for_javelinstrike", 1)],
        1.82,
        1.79,
    ),
    (
        &[("scorching_quake", 1), ("marked_for_javelinstrike", 6)],
        5.72,
        5.54,
    ),
    (
        &[("scorching_quake", 8), ("marked_for_javelinstrike", 1)],
        2.31,
        2.07,
    ),
    (
        &[("scorching_quake", 8), ("marked_for_javelinstrike", 6)],
        7.26,
        5.82,
    ),
];

fn tree_of(mods: &Mods, cast: u64) -> Tree<'_> {
    Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast,
    }
}

fn made(ranks: &[(&str, u32)], n: u64, quakes: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree_of(&mods, n), quakes)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let chance = roll(&tree_of(&mods, 0), QUAKE);
    let one = |n: u64| {
        let at = |quakes: bool| parity::expected(SKILL, &made(ranks, n, quakes));
        let echoed = if chance > 0. { chance * at(true) } else { 0. };
        (1. - chance) * at(false) + echoed
    };
    (0..CASTS).map(one).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_lance_lands_on_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[], 0, false), 1).hits;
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
