//! The engine's dummy hits held to the game's as Blood Surge's nodes play. The dummy stands at
//! 160 px on the aim, along the beam.
use super::{aimed, cast};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

pub(super) const CLASS: &str = "demonspawn";
pub(super) const SKILL: &str = "blood_surge";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
pub(super) const WIDE: &str = "wide_veins";
pub(super) const CELLS: &str = "white_blood_cells";
pub(super) const HEMATOPOIESIS: &str = "hematopoiesis";
pub(super) const CHANNEL: &str = "channeling_surge";
pub(super) const LINE: &str = "blood_line";
pub(super) const POWER: &str = "unlimited_power";
/// The nodes that change what a cast makes; the channel is a known gap of its own.
const SHAPING: [&str; 5] = [WIDE, CELLS, HEMATOPOIESIS, LINE, POWER];
/// A channelled beam held its growth + 240 frames, the sim's hits and the engine's by
/// Hematopoiesis' rank: the engine keeps a beam's hits a use (known gap).
const HELD: [(f32, f32); 7] = [
    (16., 2.),
    (20., 2.),
    (25., 3.),
    (36., 4.),
    (36., 7.),
    (36., 10.),
    (36., 10.),
];

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks`.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, [DUMMY, 0.]))
}

/// Hits a cast lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks))
}

/// The same with the beams aimed at the cursor, on the dummy's middle.
pub(super) fn expected_at_cursor(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let aim = TARGET_ABOVE.atan2(DUMMY).to_degrees();
    let spawns = with_mods(&mods, |tree| aimed(tree, [DUMMY, 0.], aim));
    parity::weighted_apart(SKILL, &spawns)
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

/// `with` at every rank of each of `nodes`, unlearned ones too.
fn grid(with: &[(&'static str, u32)], nodes: &[&'static str]) -> Vec<Vec<(&'static str, u32)>> {
    nodes.iter().fold(vec![with.to_vec()], |sets, &node| {
        let ranked = |set: Vec<(&'static str, u32)>| {
            (0..=top(node)).map(move |rank| {
                let learned = (rank > 0).then_some((node, rank));
                set.iter().copied().chain(learned).collect::<Vec<_>>()
            })
        };
        sets.into_iter().flat_map(ranked).collect()
    })
}

/// Every pair of ranks of the nodes that shape the use.
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            together.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    together
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let wrong: Vec<String> = wrong
        .into_iter()
        .filter(|w| !w.starts_with(CHANNEL))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn at_the_cursor_the_beam_passes_over_the_dummy_unless_it_is_wider_or_sweeps() {
    let at = |ranks: &[(&str, u32)]| expected_at_cursor(ranks);
    assert!(near(at(&[]), 0.));
    assert!(near(at(&[(WIDE, 1)]), 2.));
    assert!(near(at(&[(LINE, 1)]), 1.));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_sim_over_the_beams_and_the_orbs() {
    let sets = [
        grid(&[], &[HEMATOPOIESIS, WIDE, CELLS]),
        grid(&[(LINE, 1)], &[HEMATOPOIESIS, WIDE, CELLS]),
        grid(&[(POWER, 1)], &[HEMATOPOIESIS, CELLS]),
        grid(&[], &[POWER, HEMATOPOIESIS, WIDE]),
        grid(&[(LINE, 1)], &[POWER, HEMATOPOIESIS]),
        grid(&[(CHANNEL, 1), (LINE, 1)], &[POWER, HEMATOPOIESIS]),
        grid(&[(CHANNEL, 1), (POWER, 1)], &[HEMATOPOIESIS]),
    ];
    let wrong = parity::set_misses(&sets.concat(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_channelled_beam_is_a_known_gap() {
    let off: Vec<String> = (0..)
        .zip(HELD)
        .filter_map(|(hematopoiesis, (sim, engine_hits))| {
            let mut ranks = vec![(CHANNEL, 1)];
            ranks.extend((hematopoiesis > 0).then_some((HEMATOPOIESIS, hematopoiesis)));
            let (got, engine) = (expected(&ranks), engine(&ranks));
            let pinned = near(got, sim) && near(engine, engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}

#[test]
#[ignore]
fn print_the_grids() {
    let show = |name: &str, sets: Vec<Vec<(&'static str, u32)>>| {
        for set in sets {
            let (sim, engine) = (expected(&set), engine(&set));
            let mark = if (sim - engine).abs() > 0.01 {
                " MISS"
            } else {
                ""
            };
            println!("{name} {set:?} sim {sim} engine {engine}{mark}");
        }
    };
    show("BEAM", grid(&[], &[HEMATOPOIESIS, WIDE, CELLS]));
    show("LINE", grid(&[(LINE, 1)], &[HEMATOPOIESIS, WIDE, CELLS]));
    show("POWER", grid(&[], &[POWER, HEMATOPOIESIS, WIDE]));
    show("POWERLINE", grid(&[(LINE, 1)], &[POWER, HEMATOPOIESIS]));
    show("CHANNEL", grid(&[], &[CHANNEL, HEMATOPOIESIS, WIDE]));
    for set in grid(&[], &[WIDE, LINE]) {
        println!("CURSOR {set:?} sim {}", expected_at_cursor(&set));
    }
}
