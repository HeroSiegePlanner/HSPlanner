//! The engine's dummy hits held to the game's as Death from Above's nodes play, every roll laid
//! out at its odds. The base rain covers the dummy 30 px under the cursor for 4 hits.
use super::cast;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "amazon";
pub(super) const SKILL: &str = "death_from_above";
pub(super) const DUAL: &str = "dual_spearshower";
pub(super) const DELIVERY: &str = "spear_delivery";
pub(super) const DEVICE: &str = "ancient_device";
pub(super) const DETONATION: &str = "detonation_shower";
pub(super) const STORM: &str = "storm_of_spears";
const SAFEHEAVEN: &str = "safeheaven";
/// The nodes that change what a use makes or how big.
const SHAPING: [&str; 6] = [DUAL, DELIVERY, DEVICE, DETONATION, STORM, SAFEHEAVEN];
/// The area nodes whose wider rains reach more of Spear Delivery's arrows, which the engine's
/// rows leave out.
const WIDENING: [&str; 2] = [STORM, SAFEHEAVEN];
/// Ranks and the sim's and the engine's hits of one of them.
type Pinned = (&'static [(&'static str, u32)], f32, f32);
/// Spear Delivery's hits as a wider rain reaches more arrows.
const WIDENED: [Pinned; 3] = [
    (&[(DELIVERY, 2), (STORM, 2)], 24., 16.),
    (&[(DELIVERY, 3), (STORM, 3)], 33., 25.),
    (&[(DELIVERY, 4), (SAFEHEAVEN, 4)], 32., 16.),
];

/// A cast with `ranks`, every roll at its odds.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, &mut Odds)
}

/// Damage-weighted hits a use lands, its rolls at their odds; what it makes never meets, so
/// each is replayed on its own.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks))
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

/// Whether `ranks` throws Spear Delivery's arrows with an area node, the known gap.
fn widened(ranks: &[(&str, u32)]) -> bool {
    let has = |id: &str| ranks.iter().any(|&(node, _)| node == id);
    has(DELIVERY) && !has(DEVICE) && WIDENING.iter().any(|&id| has(id))
}

/// What the engine's rows count: the sim's hits, with the arrows' rains reaching the dummy as at
/// the bare scale.
fn counted(ranks: &[(&str, u32)]) -> f32 {
    if !widened(ranks) {
        return expected(ranks);
    }
    let bare: Vec<_> = (ranks.iter())
        .filter(|(node, _)| !WIDENING.contains(node))
        .copied()
        .collect();
    expected(&bare)
}

#[test]
fn a_bare_rain_lands_four_hits() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 4.) && near(base, 4.), "sim {sim}, engine {base}");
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
    let wrong = parity::set_misses(&pairs, counted, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, counted, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn spear_deliverys_arrows_a_wider_rain_reaches_are_a_known_gap() {
    let off: Vec<String> = (WIDENED.iter())
        .filter_map(|&(ranks, sim, engine_hits)| {
            let (got, engine) = (expected(ranks), engine(ranks));
            let pinned = near(got, sim) && near(engine, engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}

#[test]
#[ignore]
fn print_the_grids() {
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for set in grid(a, b) {
                let (sim, engine) = (expected(&set), engine(&set));
                let mark = if (sim - engine).abs() > 0.01 {
                    " MISS"
                } else {
                    ""
                };
                println!("{set:?} sim {sim} engine {engine}{mark}");
            }
        }
    }
}
