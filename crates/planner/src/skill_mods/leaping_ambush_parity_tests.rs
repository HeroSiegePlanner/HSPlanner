//! The engine's dummy hits held to the game's as Leaping Ambush's nodes play, every proc laid out
//! at its odds. The leap lands on the cursor 30 px above the dummy: each landing's blast hits it
//! once, and Arc of Spears' ring only with the spears that cross it.
use super::cast;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "amazon";
pub(super) const SKILL: &str = "leaping_ambush";
pub(super) const TRIBAL: &str = "tribal_spearnage";
pub(super) const GROUNDSLAM: &str = "envenomous_groundslam";
pub(super) const ARC: &str = "arc_of_spears";
pub(super) const STOMPER: &str = "ground_stomper";
const LANDING: &str = "landing_blast";
/// The nodes that change what a use makes or what its hits make.
const SHAPING: [&str; 5] = [TRIBAL, GROUNDSLAM, ARC, STOMPER, LANDING];

/// A cast with `ranks`; `weighs` lays its procs out at their odds.
pub(super) fn made_with(ranks: &[(&str, u32)], weighs: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, weighs)
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_with(ranks, false)
}

/// Damage-weighted hits a use lands, its procs at their odds; what it makes never meets, so
/// each is replayed on its own.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made_with(ranks, true))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`, unlearned included.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        learned.collect()
    };
    ranks.map(set).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_bare_leap_lands_one_hit() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            pairs.extend(grid(a, b));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
