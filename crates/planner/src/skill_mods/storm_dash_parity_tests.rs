//! The engine's dummy hits held to the game's as Storm Dash's nodes play. The leap lands on the
//! cursor 30 px above the dummy: each chain hits it once, the nova and the strike once each and
//! each orb three chains; the trail stops short of it. Storm Gates' storm alone hits, every 0.5 s;
//! the pillar never does.
use super::apply;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "amazon";
pub(super) const SKILL: &str = "storm_dash";
pub(super) const ZAPPER: &str = "agile_zapper";
pub(super) const SURGE: &str = "landing_surge";
pub(super) const STRIKES: &str = "lightning_strikes";
pub(super) const TRAIL: &str = "lightning_trail";
pub(super) const ORBS: &str = "storm_orbs";
pub(super) const GATES: &str = "storm_gates";
pub(super) const PILLAR: &str = "pillar_of_storm";
/// The nodes that change what a use makes.
const SHAPING: [&str; 7] = [ZAPPER, SURGE, STRIKES, TRAIL, ORBS, GATES, PILLAR];

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    apply(&[], &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks), 1))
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
fn a_bare_dash_lands_two_chains() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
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
