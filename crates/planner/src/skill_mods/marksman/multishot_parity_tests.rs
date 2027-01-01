//! The engine's dummy hits held to the sim's as Multishot's nodes play: the salvo's one hit or
//! Concentration Volley's own packs, Tornadoshot's tornados and Arrow Nova's arrows.
use super::{apply, arrows};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "multishot";
const NOVA: &str = "arrow_nova";
const VOLLEY: &str = "concentration_volley";
/// The nodes that change what a use makes.
const SHAPING: [&str; 4] = ["stacked_quiver", "tornadoshot", NOVA, VOLLEY];
/// Concentration Volley's six hits are the base fan's: Stacked Quiver's wider fan lands five and
/// Arrow Nova's thinner fan its own count, which the engine's set_hits can't follow. Ranks, the
/// sim's hits and the engine's: known gaps.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[("stacked_quiver", 1), (VOLLEY, 1)], 5., 6.),
    (&[(NOVA, 1), (VOLLEY, 1)], 20., 30.),
    (&[(NOVA, 3), (VOLLEY, 3)], 45., 54.),
    (&[(NOVA, 6), (VOLLEY, 6)], 60., 90.),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Whether `ranks` fan Concentration Volley's arrows other than the engine counts them.
fn volley_gap(ranks: &[(&str, u32)]) -> bool {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let learned = |id: &str| ranks.iter().any(|(node, _)| *node == id);
    learned(VOLLEY) && (learned(NOVA) || arrows(&tree) % 2 == 1)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`, both learned.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

#[test]
fn the_salvo_hits_the_dummy_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - 1.).abs() < 1e-3 && (base - 1.).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            pairs.extend(grid(a, b));
        }
    }
    pairs.retain(|ranks| !volley_gap(ranks));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn an_odd_or_thinned_volley_keeps_its_engine_row_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
