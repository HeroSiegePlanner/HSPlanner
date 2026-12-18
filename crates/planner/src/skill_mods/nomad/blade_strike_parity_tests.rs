//! The engine's dummy hits held to the sim's as Blade Strike's nodes play: Catch-up Blade's and
//! Agile Striker's rolls at their odds, buff 34's stacks at each count a use can find alike, as
//! a walk round its six leaves them.
use super::{Rolls, STACKS, cast};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "nomad";
const SKILL: &str = "blade_strike";
const CATCH_UP: &str = "catch_up_blade";
const AGILE: &str = "agile_striker";
const SKEWERING: &str = "skewering_blades";
const STACKED: &str = "stacked_blade";
/// The nodes that change what a use lands.
const SHAPING: [&str; 4] = [CATCH_UP, AGILE, SKEWERING, STACKED];
/// Ranks, the sim's hits and the engine's: Agile Striker's row also repeats the throw, which the
/// case makes once a use, and the engine leaves out the stacks the throw piles and the fans its
/// hit fires.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 2] = [
    (&[(CATCH_UP, 5), (AGILE, 5)], 1.9, 2.08),
    (&[(CATCH_UP, 5), (STACKED, 3)], 6.64, 4.6),
];

fn made(ranks: &[(&str, u32)], rolls: Rolls, from: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, rolls, from)
}

/// The odds of `node`'s roll at its rank in `ranks`, none when it isn't learned.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, rank)| *id == node && *rank > 0);
    learned.map_or(0., |&(id, rank)| {
        parity::cast_odds(CLASS, SKILL, &[(id, rank)])
    })
}

/// Damage-weighted hits of one use with `rolls`, averaged over the stacks it can find.
fn landed(ranks: &[(&str, u32)], rolls: Rolls) -> f32 {
    let stacking = ranks.iter().any(|&(id, rank)| id == STACKED && rank > 0);
    let froms = if stacking { STACKS + 1 } else { 1 };
    let one = |from| parity::weighted(&parity::play(SKILL, &made(ranks, rolls, from), 1));
    (0..froms).map(one).sum::<f32>() / froms as f32
}

/// Damage-weighted hits a use is expected to land, both rolls at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (throw, again) = (odds(ranks, CATCH_UP), odds(ranks, AGILE));
    let odds = |up: bool, chance: f32| if up { chance } else { 1. - chance };
    let outcome = |(throws, twice): (bool, bool)| {
        let p = odds(throws, throw) * odds(twice, again);
        let rolls = Rolls {
            throws,
            again: twice,
        };
        if p > 0. { p * landed(ranks, rolls) } else { 0. }
    };
    [(false, false), (true, false), (false, true), (true, true)]
        .into_iter()
        .map(outcome)
        .sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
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

/// Whether a set holds Catch-up Blade with Agile Striker or Stacked Blade, the gaps' nodes.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let has = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    has(CATCH_UP) && (has(AGILE) || has(STACKED))
}

#[test]
fn a_use_swings_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(sim, base), "sim {sim}, engine {base}");
}

#[test]
fn a_skewering_blade_hits_on_its_way_and_bursts_where_it_lands() {
    let skewer = Rolls::default();
    let timeline = parity::play(SKILL, &made(&[(SKEWERING, 1)], skewer, 0), 1);
    assert_eq!(timeline.hits.len(), 3, "{:?}", timeline.hits);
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
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let mut sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    sets.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_known_gaps_hold() {
    for (ranks, sim, base) in GAPS {
        let (now, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(now, sim) && near(engine, base),
            "{ranks:?}: sim {now}, engine {engine}"
        );
    }
}
