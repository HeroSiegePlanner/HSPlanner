//! The engine's dummy hits held to the sim's as Eye of Ra's nodes play: Lightbringer's beams at
//! the odds of their irandom spots, each spot replayed once. Its beams follow only the chain,
//! which Pillar of Light and Orbiting the Sun do away with, and the engine's rows each replace
//! the chain apart: known gaps when they meet.
use super::{Beam, beams, cast, chain};
use crate::skill_mods::{Tree, parity_tests as parity, pyro};
use crate::skill_sim::{Placement, Spawn};
use std::sync::LazyLock;

const CLASS: &str = "nomad";
const SKILL: &str = "eye_of_ra";
const GOD: &str = "god_of_gods";
const PILLAR: &str = "pillar_of_light";
const ORBS: &str = "orbiting_the_sun";
const LIGHT: &str = "lightbringer";
/// The nodes that change what a use lands.
const SHAPING: [&str; 4] = [GOD, PILLAR, ORBS, LIGHT];
const DUMMY: [f32; 2] = [64., 0.];
/// A beam's spots: 8 + irandom(64) px out at irandom(360)°.
const NEAR: f32 = 8.;
const SPREAD: u32 = 64;
const TURN: u32 = 360;
/// Spots replayed in one use, to keep each timeline small.
const BATCH: usize = 2048;
/// Ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[(PILLAR, 3), (LIGHT, 3)], 2., 20.856),
    (&[(ORBS, 3), (LIGHT, 3)], 14., 32.856),
    (&[(PILLAR, 3), (ORBS, 3)], 15., 14.),
    (&[(GOD, 3), (PILLAR, 3), (ORBS, 3), (LIGHT, 3)], 15., 32.856),
];

/// The share of a beam's spots from which it lands on the dummy.
static BEAM_ODDS: LazyLock<f32> = LazyLock::new(|| {
    let spot = |(k, heading): (u32, u32)| {
        let [x, y] = pyro::lengthdir(NEAR + k as f32, heading as f32);
        [DUMMY[0] + x, DUMMY[1] + y]
    };
    let spots = (0..=SPREAD).flat_map(|k| (0..=TURN).map(move |heading| (k, heading)));
    let spots: Vec<[f32; 2]> = spots.map(spot).collect();
    let landed: f32 = spots.chunks(BATCH).map(placed).sum();
    landed / spots.len() as f32
});

/// Damage-weighted hits of a beam at each of `spots`.
fn placed(spots: &[[f32; 2]]) -> f32 {
    let at_dummy = Beam {
        out: 0.,
        heading: 0.,
    };
    let beam = chain(&[at_dummy]).on_end.swap_remove(0);
    let layout = spots.iter().map(|&offset| Placement { frame: 0, offset });
    let spawn = Spawn {
        layout: layout.collect(),
        ..beam
    };
    parity::weighted(&parity::play(SKILL, &[spawn], 1))
}

fn made(ranks: &[(&str, u32)]) -> (Vec<Spawn>, u32) {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    (cast(&tree, DUMMY, &[]), beams(&tree))
}

fn has(ranks: &[(&str, u32)], node: &str) -> bool {
    ranks.iter().any(|&(id, rank)| id == node && rank > 0)
}

/// Damage-weighted hits a use is expected to land, the beams at the odds of their spots.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (spawns, beams) = made(ranks);
    let chained = !has(ranks, PILLAR) && !has(ranks, ORBS);
    let beamed = if chained {
        beams as f32 * *BEAM_ODDS
    } else {
        0.
    };
    parity::weighted(&parity::play(SKILL, &spawns, 1)) + beamed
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

/// Whether a set holds the beams without their chain, or both of what replaces it.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let replaced = has(ranks, PILLAR) || has(ranks, ORBS);
    (has(ranks, LIGHT) && replaced) || (has(ranks, PILLAR) && has(ranks, ORBS))
}

#[test]
fn a_use_lands_the_strike_and_the_chain() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(sim, base), "sim {sim}, engine {base}");
}

#[test]
fn only_the_nodes_whose_objects_deal_their_own_damage_keep_it_off_the_hit() {
    assert_eq!(parity::owned(CLASS, SKILL), [LIGHT]);
}

#[test]
fn only_the_first_pillar_lands_on_the_enemy() {
    let (spawns, _) = made(&[(PILLAR, 3)]);
    let timeline = parity::play(SKILL, &spawns, 1);
    assert_eq!(timeline.hits.len(), 2, "{:?}", timeline.hits);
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
    for (ranks, sim, base) in GAPS {
        let (now, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(now, sim) && near(engine, base),
            "{ranks:?}: sim {now}, engine {engine}"
        );
    }
}
