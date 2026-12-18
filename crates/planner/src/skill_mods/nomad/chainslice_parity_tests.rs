//! The engine's dummy hits held to the sim's as Chainslice's nodes play. What each effect makes
//! runs the other effects again, so the engine's rows, taken at 4 bounces, meet the sim one node
//! at a time: known gaps when two of the nodes that change the hits meet.
use super::cast;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "nomad";
const SKILL: &str = "chainslice";
const BOUNCES: &str = "slice_and_dice";
const SPEED: &str = "vagabond_quickblades";
const SIZE: &str = "extended_blade";
const BURN: &str = "bloodburn";
const GHOST: &str = "ghost_blade";
const SHRED: &str = "critical_shred";
const CEPTION: &str = "chainception";
/// The nodes that change the hits of a use, then those that only move or grow its objects.
const CASCADING: [&str; 5] = [BOUNCES, BURN, GHOST, SHRED, CEPTION];
const SHAPING: [&str; 7] = [BOUNCES, BURN, GHOST, SHRED, CEPTION, SPEED, SIZE];
const DUMMY: [f32; 2] = [64., 0.];
/// Ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 5] = [
    (&[(BOUNCES, 3), (BURN, 3)], 36.25, 33.25),
    (&[(BURN, 3), (GHOST, 3)], 69., 78.),
    (&[(GHOST, 3), (SHRED, 3)], 197.7, 226.5),
    (&[(SHRED, 3), (CEPTION, 3)], 115.1759, 129.),
    (&[(BURN, 3), (CEPTION, 3)], 40.53, 44.85),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, DUMMY)
}

/// Damage-weighted hits a use is expected to land, Chainception's chains at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn has(ranks: &[(&str, u32)], node: &str) -> bool {
    ranks.iter().any(|&(id, rank)| id == node && rank > 0)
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

/// Whether two of the nodes that change the hits meet.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    CASCADING.iter().filter(|node| has(ranks, node)).count() > 1
}

#[test]
fn a_use_lands_the_strike_and_two_chain_hits() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 3.) && near(sim, base), "sim {sim}, engine {base}");
}

#[test]
fn only_the_nodes_whose_objects_deal_their_own_damage_keep_it_off_the_hit() {
    assert_eq!(parity::owned(CLASS, SKILL), [BURN, GHOST, SHRED]);
}

#[test]
fn each_effect_lands_its_objects_and_the_chains_they_make() {
    for rank in 1..=3 {
        let r = rank as f32;
        let sets = [
            (BURN, 3. + 3.75 * r),
            (GHOST, 3. + 2.5 * r),
            (SHRED, 3. + 4. * r * r),
            (CEPTION, 3. + 1.2 * r),
        ];
        for (node, hits) in sets {
            let sim = expected(&[(node, rank)]);
            assert!(near(sim, hits), "{node} r{rank}: sim {sim}, derived {hits}");
        }
    }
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
    pairs.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_known_gaps_hold() {
    let moved = GAPS.iter().filter_map(|&(ranks, sim, base)| {
        let (now, engine) = (expected(ranks), engine(ranks));
        let held = near(now, sim) && near(engine, base);
        (!held).then(|| format!("{ranks:?}: sim {now}, engine {engine}"))
    });
    let moved: Vec<String> = moved.collect();
    assert!(moved.is_empty(), "\n{}", moved.join("\n"));
}
