//! The engine's dummy hits held to the game's as Shredder Trap's nodes play, every proc laid out
//! at its odds. The dummy stands 160 px out on the aim and the cursor on it.
use super::armed;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, Timeline};

pub(super) const CLASS: &str = "demon_slayer";
pub(super) const SKILL: &str = "shredder_trap";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
pub(super) const BLOOD: &str = "blood_hungry_blades";
pub(super) const BITS: &str = "bits_and_pieces";
pub(super) const BIGGER: &str = "bigger_and_sharper_blades";
pub(super) const COMEBACK: &str = "comeback_with_a_cut";
pub(super) const WOODSHOP: &str = "woodshop";
pub(super) const CIRCULAR: &str = "circular_cutting";
pub(super) const GIGA: &str = "gigashredder";
/// The nodes that change what a use makes or what its hits make.
const SHAPING: [&str; 6] = [BITS, BIGGER, COMEBACK, WOODSHOP, CIRCULAR, GIGA];
/// The nodes whose rows count the use's traps or blades.
const FANNED: [&str; 5] = [BIGGER, COMEBACK, WOODSHOP, CIRCULAR, GIGA];
/// Three or more of Bigger, Comeback, Woodshop and Gigashredder: the engine keeps the last node's
/// row, which knows two of them, so the third's larger or smaller traps, or their way back, are
/// lost (known gap).
const GAPS: [Gap; 12] = [
    (&[(BIGGER, 5), (COMEBACK, 3), (WOODSHOP, 3)], 33.975, 26.325),
    (
        &[(BITS, 5), (BIGGER, 5), (COMEBACK, 3), (WOODSHOP, 3)],
        74.745,
        57.915,
    ),
    (&[(BIGGER, 5), (WOODSHOP, 3), (GIGA, 3)], 109.5, 99.),
    (
        &[(BITS, 5), (BIGGER, 5), (WOODSHOP, 3), (GIGA, 3)],
        240.9005,
        217.8,
    ),
    (&[(COMEBACK, 1), (WOODSHOP, 1), (GIGA, 1)], 20.25, 21.525),
    (&[(COMEBACK, 3), (WOODSHOP, 3), (GIGA, 3)], 311.25, 333.375),
    (
        &[(BITS, 1), (COMEBACK, 1), (WOODSHOP, 1), (GIGA, 1)],
        23.166,
        24.6246,
    ),
    (
        &[(BITS, 5), (COMEBACK, 3), (WOODSHOP, 3), (GIGA, 3)],
        684.7521,
        733.425,
    ),
    (
        &[(BIGGER, 1), (COMEBACK, 1), (WOODSHOP, 1), (GIGA, 1)],
        20.25,
        21.525,
    ),
    (
        &[(BIGGER, 5), (COMEBACK, 3), (WOODSHOP, 3), (GIGA, 3)],
        341.0251,
        333.375,
    ),
    (
        &[
            (BITS, 1),
            (BIGGER, 1),
            (COMEBACK, 1),
            (WOODSHOP, 1),
            (GIGA, 1),
        ],
        23.166,
        24.6246,
    ),
    (
        &[
            (BITS, 5),
            (BIGGER, 5),
            (COMEBACK, 3),
            (WOODSHOP, 3),
            (GIGA, 3),
        ],
        750.2579,
        733.425,
    ),
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A use with `ranks` and `extra` item projectiles, every proc at its odds.
pub(super) fn made_with(ranks: &[(&str, u32)], extra: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| armed(tree, [DUMMY, 0.], true, extra))
}

/// The use with `ranks` and `extra` item projectiles replayed against the dummy.
pub(super) fn played(ranks: &[(&str, u32)], extra: u32) -> Timeline {
    parity::play(SKILL, &made_with(ranks, extra), 1)
}

/// Damage-weighted hits a use lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_with(ranks, 0)
}

pub(super) fn expected_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    parity::weighted(&played(ranks, extra))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The engine's hits with `extra` item projectiles over the planner's one.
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

/// Every rank of `a` with every rank of `b`, unlearned included.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        learned.collect()
    };
    ranks.map(set).collect()
}

/// Every pair of ranks of the nodes that shape the use.
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            together.extend(grid(a, b));
        }
    }
    together
}

/// Within the rounding of the rows and of f32 sums.
fn near(sim: f32, engine: f32) -> bool {
    (sim - engine).abs() <= 0.01 + sim.abs() / 1000.
}

fn gap(set: &[(&str, u32)]) -> Option<&'static Gap> {
    GAPS.iter().find(|(ranks, ..)| ranks[..] == set[..])
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 10.) && near(base, 10.),
        "sim {sim}, engine {base}"
    );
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
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let sets: Vec<_> = sets.into_iter().filter(|set| gap(set).is_none()).collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_item_projectiles_follow_the_sims_fan() {
    let ranked = |node| [vec![(node, 1)], vec![(node, top(node))]];
    let sets = std::iter::once(Vec::new()).chain(FANNED.into_iter().flat_map(ranked));
    let mut wrong = Vec::new();
    for ranks in sets {
        for extra in 0..=6 {
            let (sim, engine) = (expected_with(&ranks, extra), engine_with(&ranks, extra));
            if !near(sim, engine) {
                wrong.push(format!(
                    "{ranks:?} with {extra}: sim {sim}, engine {engine}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn sets_whose_rows_only_hold_in_pairs_are_a_known_gap() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let pinned = |(ranks, _, _): &Gap| sets.iter().any(|set| set[..] == ranks[..]);
    assert!(GAPS.iter().all(pinned));
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(got, sim) && near(engine, engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
