//! The engine's dummy hits held to the game's as Bone Storm's nodes play, every proc laid out at
//! its odds. The dummy stands on the storm's circles, 56 px out on the aim, the cursor 30 px above
//! it. Each bone is replayed on its own (they never meet), so no replay holds more objects than
//! MAX_LIVE.
use super::cast;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "demonspawn";
pub(super) const SKILL: &str = "bone_storm";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 56.;
/// Devils Favourite's Universal_Damage_Return_obj is not read yet: its row stays the card's.
const UNREAD: &str = "devils_favourite";
/// The nodes that change what a cast makes or what its hits make.
const SHAPING: [&str; 7] = [
    "forming_storm",
    "demonic_winds",
    "spontanious_dislocation",
    "cycloning_bones",
    "bone_tornado",
    "everlasting_storm",
    "bone_devils",
];

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks`, every proc at its odds.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], true))
}

/// Damage-weighted hits a cast lands on the dummy.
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

/// Every pair of ranks of the nodes that shape the use.
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            together.extend(grid(&[], a, b));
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
    assert!(
        near(sim, 61.) && near(base, 61.),
        "sim {sim}, engine {base}"
    );
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let wrong: Vec<_> = (wrong.into_iter())
        .filter(|line| !line.starts_with(UNREAD))
        .collect();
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
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_bone_devils_tornado_as_demonic_winds_speeds_it() {
    let sets = grid(&[("bone_devils", 1)], "bone_tornado", "demonic_winds");
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore]
fn print_the_grids() {
    let show = |with: &[(&'static str, u32)], a: &'static str, b: &'static str| {
        println!("{with:?} {a} x {b}");
        for ranks in grid(with, a, b) {
            println!(
                "{ranks:?}: sim {:.4}, engine {:.4}",
                expected(&ranks),
                engine(&ranks)
            );
        }
    };
    show(&[], "forming_storm", "demonic_winds");
    show(&[], "bone_tornado", "demonic_winds");
    show(&[("bone_devils", 1)], "bone_tornado", "demonic_winds");
    show(&[], "bone_devils", "forming_storm");
    show(&[], "cycloning_bones", "spontanious_dislocation");
}
