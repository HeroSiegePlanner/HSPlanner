//! The engine's dummy hits held to the game's as Caustic Spearhead's nodes play, every proc laid
//! out at its odds. The arrows fan out round the aim: those that cross the dummy hit it once.
use super::{STACKS, cast, weighed};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "amazon";
pub(super) const SKILL: &str = "caustic_spearhead";
pub(super) const QUIVER: &str = "stocked_quiver";
pub(super) const RAMPAGE: &str = "caustic_rampage";
pub(super) const WOUND: &str = "arrow_wound";
pub(super) const ERUPT: &str = "erupting_spearheads";
pub(super) const ARC: &str = "caustic_arc";
pub(super) const TOUCH: &str = "venomous_touch";
pub(super) const BURST: &str = "venomous_burst";
/// The nodes that change what a use makes or what its hits make, Venomous Touch and Burst apart.
const SHAPING: [&str; 5] = [QUIVER, RAMPAGE, WOUND, ERUPT, ARC];
/// Ranks, the sim's hits and the engine's where a wound, made before the arrow's explosion and
/// still holding [575], explodes on its first tick: 3 × 0.045 r_w² / 10 × 0.0045 r_e² × 10 hits
/// the engine has no row for.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: &[Gap] = &[
    (&[(WOUND, 2), (ERUPT, 8)], 4.4196, 4.404),
    (&[(WOUND, 5), (ERUPT, 5)], 6.7505, 6.7125),
    (&[(WOUND, 8), (ERUPT, 8)], 12.7528, 12.504),
];

/// A cast with `ranks` and `extra` item arrows, finding `from` venom stacks; `weighs` lays its
/// rolls out at their odds.
pub(super) fn made_with(ranks: &[(&str, u32)], extra: u32, from: u32, weighs: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    if weighs {
        weighed(&tree, extra, from)
    } else {
        cast(&tree, extra, from)
    }
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_with(ranks, 0, 0, false)
}

/// Damage-weighted hits of a use with `extra` item arrows, its rolls at their odds and the venom
/// stacks it finds any count from none to ten alike, as a long run of casts leaves them.
pub(super) fn expected_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    let stacking = [TOUCH, BURST]
        .iter()
        .all(|n| ranks.iter().any(|r| r.0 == *n));
    let counts = if stacking { STACKS + 1 } else { 1 };
    let found = |from: u32| {
        let spawns = made_with(ranks, extra, from, true);
        parity::weighted(&parity::play(SKILL, &spawns, 1))
    };
    (0..counts).map(found).sum::<f32>() / counts as f32
}

pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_with(ranks, 0)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The engine's hits with `extra` item arrows over the planner's one.
fn engine_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    parity::engine_volley_hits(CLASS, SKILL, ranks, Some(1 + extra))
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// `with` and every rank of `a` with every rank of `b`, unlearned included.
fn grid(
    with: &[(&'static str, u32)],
    a: &'static str,
    b: &'static str,
) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        with.iter().copied().chain(learned).collect()
    };
    ranks.map(set).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Every pair of ranks of the nodes that shape the use, but Arrow Wound with Erupting
/// Spearheads (GAPS).
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            if (a, b) != (WOUND, ERUPT) {
                together.extend(grid(&[], a, b));
            }
        }
    }
    together
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 3.) && near(base, 3.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    for apart in [WOUND, ERUPT] {
        let nodes = [QUIVER, RAMPAGE, apart, ARC, TOUCH, BURST];
        let sets = parity::proc_sets(CLASS, SKILL, &nodes);
        let wrong = parity::set_misses(&sets, expected, engine);
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    }
}

#[test]
fn venom_bursts_follow_the_sim_at_every_rank_of_venomous_touch() {
    let mut sets = Vec::new();
    for touch in 1..=top(TOUCH) {
        sets.extend([
            vec![(TOUCH, touch), (BURST, 1)],
            vec![(TOUCH, touch), (BURST, top(BURST))],
        ]);
    }
    for touch in [1, top(TOUCH)] {
        sets.extend(grid(&[(TOUCH, touch), (BURST, 1)], QUIVER, RAMPAGE));
        for node in [WOUND, ERUPT, ARC] {
            sets.extend(grid(&[(TOUCH, touch)], BURST, node));
        }
    }
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_item_projectiles_follow_the_sims_volleys() {
    for ranks in [
        [(QUIVER, 0), (RAMPAGE, 0)],
        [(QUIVER, 1), (RAMPAGE, 0)],
        [(QUIVER, 0), (RAMPAGE, 1)],
        [(QUIVER, 2), (RAMPAGE, 2)],
    ] {
        let ranks: Vec<(&str, u32)> = ranks.into_iter().filter(|r| r.1 > 0).collect();
        for extra in 0..=8 {
            let (sim, engine) = (expected_with(&ranks, extra), engine_with(&ranks, extra));
            assert!(
                near(sim, engine),
                "{ranks:?} with {extra} items: sim {sim}, engine {engine}"
            );
        }
    }
}

#[test]
fn a_wounds_own_explosion_is_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(got, *sim) && near(engine, *engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
