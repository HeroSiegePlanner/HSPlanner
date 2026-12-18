//! The engine's dummy hits held to the game's as Slice of Shadows' nodes play, Shadow Duality's
//! roll laid out at its odds. The dummy stands 160 px out on the aim.
use super::armed;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, Timeline};

pub(super) const CLASS: &str = "demon_slayer";
pub(super) const SKILL: &str = "slice_of_shadows";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
pub(super) const FLOATING: &str = "floating_shadow";
pub(super) const DUALITY: &str = "shadow_duality";
pub(super) const LOOMING: &str = "looming_mist";
pub(super) const EXTRACTION: &str = "shadow_extraction";
pub(super) const ARC: &str = "shadows_arc";
pub(super) const SCORCHING: &str = "scorching_shadow";
/// The nodes that change what a use makes or what its hits make.
const SHAPING: [&str; 6] = [FLOATING, DUALITY, LOOMING, EXTRACTION, ARC, SCORCHING];

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A use with `ranks` at `dummy` px, Shadow Duality's roll at its odds.
pub(super) fn made_at(ranks: &[(&str, u32)], dummy: f32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| armed(tree, [dummy, 0.], &mut Odds))
}

/// The use with `ranks` replayed against the dummy.
pub(super) fn played(ranks: &[(&str, u32)]) -> Timeline {
    parity::play(SKILL, &made_at(ranks, DUMMY), 1)
}

/// Damage-weighted hits a use lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted(&played(ranks))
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

/// `set` without its unlearned nodes.
fn learned(set: &[(&'static str, u32)]) -> Vec<(&'static str, u32)> {
    set.iter().copied().filter(|(_, rank)| *rank > 0).collect()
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

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!((expected(&[]), engine(&[])), (1., 1.));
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
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_seven_wave_fan_follows_looming_mist_and_floating_shadow() {
    let ranks = (0..=top(FLOATING)).flat_map(|f| (0..=top(LOOMING)).map(move |l| (f, l)));
    let sets: Vec<_> = ranks
        .map(|(f, l)| learned(&[(ARC, top(ARC)), (FLOATING, f), (LOOMING, l), (DUALITY, 1)]))
        .collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_case_reads_no_item_projectiles() {
    let sets = [vec![], vec![(ARC, 3)], vec![(SCORCHING, 3), (ARC, 1)]];
    for ranks in sets {
        let engine = engine(&ranks);
        for extra in 1..=6 {
            let with = parity::engine_volley_hits(CLASS, SKILL, &ranks, Some(1 + extra));
            assert_eq!(with, engine, "{ranks:?} with {extra}");
        }
    }
}
