//! The engine's dummy hits held to the game's as Spearnage's nodes play, every proc laid out at
//! its odds. The dummy stands 160 px out on the aim; the fan's spears start 6 px under the player
//! and lean about half their turn, so whether an edge spear clips it is the sim's to say.
use super::{AIM, aimed, cast};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "amazon";
pub(super) const SKILL: &str = "spearnage";
pub(super) const STORM: &str = "spear_storm";
pub(super) const SWIFT: &str = "swift_glaives";
pub(super) const SPIN: &str = "spinning_to_win";
pub(super) const BACK: &str = "boomerang_spears";
pub(super) const TIPS: &str = "explosive_speartips";
pub(super) const BALLS: &str = "lightning_ball";
pub(super) const FUNNEL: &str = "timefunneling_spears";
/// The nodes that change what a use makes or what its hits make.
const SHAPING: [&str; 6] = [TIPS, BALLS, FUNNEL, SPIN, BACK, SWIFT];
/// Extra spears from the build the tables run to.
const EXTRAS: u32 = 24;
/// Ten spears with Boomerang Spears and a node that rides each landed spear: every copy of a
/// landed spear hits again, as the engine's x2 says.
const TEN_SPEARS: [&[(&str, u32)]; 3] = [
    &[(STORM, 4), (BACK, 1), (TIPS, 3)],
    &[(STORM, 4), (BACK, 1), (BALLS, 3)],
    &[(STORM, 4), (BACK, 1), (FUNNEL, 3)],
];
/// Spinning, the throws turn 30° each, so which ball's line meets the dummy and which spears and
/// copies come back over it turn with the item spears, while the rows hold the base use's (known
/// gap): ranks, item spears, the sim's hits and the engine's.
const SPIN_GAPS: [Gap; 2] = [
    (&[(SPIN, 1), (BALLS, 3)], 4, 2., 2.2069),
    (&[(SPIN, 1), (BACK, 1), (BALLS, 3)], 17, 6., 6.4139),
];

type Gap = (&'static [(&'static str, u32)], u32, f32, f32);

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks` and `extra` spears from the build.
pub(super) fn made(ranks: &[(&str, u32)], extra: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, extra))
}

/// Hits a cast lands on the dummy.
pub(super) fn hits(ranks: &[(&str, u32)], extra: u32) -> usize {
    parity::play(SKILL, &made(ranks, extra), 1).hits.len()
}

/// Damage-weighted hits a cast with `extra` spears lands, its procs at their odds; spears never
/// meet, so each is replayed on its own.
pub(super) fn expected_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let spawns = with_mods(&mods, |tree| aimed(tree, AIM, extra, true));
    parity::weighted_apart(SKILL, &spawns)
}

pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_with(ranks, 0)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Each of `gaps` whose sim or engine hits no longer hold their pinned values.
fn unpinned(gaps: &[Gap]) -> Vec<String> {
    let off = |&(ranks, extra, sim, engine): &Gap| {
        let (got, engine_hits) = (expected_with(ranks, extra), engine_with(ranks, extra));
        let pinned = near(got, sim) && near(engine_hits, engine);
        (!pinned).then(|| format!("{ranks:?} with {extra}: sim {got}, engine {engine_hits}"))
    };
    gaps.iter().filter_map(off).collect()
}

#[test]
fn the_six_spears_all_hit_but_two_aimed_three_degrees_low() {
    assert_eq!(hits(&[], 0), 6);
    let mods = parity::mods(SKILL, &[]);
    let low = with_mods(&mods, |tree| aimed(tree, -3., 0, false));
    assert_eq!(parity::play(SKILL, &low, 1).hits.len(), 4);
}

#[test]
fn the_engine_follows_the_fan_spin_and_copies_over_every_spear_count() {
    for ranks in [
        vec![],
        vec![(SPIN, 1)],
        vec![(BACK, 1)],
        vec![(SPIN, 1), (BACK, 1)],
    ] {
        for extra in 0..=EXTRAS {
            let engine = engine_with(&ranks, extra);
            let sim = hits(&ranks, extra) as f32;
            assert!(
                (engine - sim).abs() < 1e-3,
                "{ranks:?} +{extra}: {engine} vs {sim}"
            );
        }
    }
}

#[test]
fn the_engine_follows_every_spear_storm_and_swift_glaives_rank() {
    let storm = (1..=top(STORM)).map(|r| vec![(STORM, r)]);
    let swift = (1..=top(SWIFT)).map(|r| vec![(SWIFT, r)]);
    for ranks in storm.chain(swift) {
        let (engine, sim) = (engine(&ranks), hits(&ranks, 0));
        assert!(
            (engine - sim as f32).abs() < 1e-3,
            "{ranks:?}: {engine} vs {sim}"
        );
    }
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 6.) && near(base, 6.), "sim {sim}, engine {base}");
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

#[test]
fn the_engine_follows_spinning_balls_over_every_swift_glaives_rank() {
    let mut sets = Vec::new();
    for swift in 0..=top(SWIFT) {
        for back in [0, 1] {
            for balls in [1, top(BALLS)] {
                let ranks = [(SPIN, 1), (BALLS, balls), (SWIFT, swift), (BACK, back)];
                sets.push(ranks.into_iter().filter(|(_, rank)| *rank > 0).collect());
            }
        }
    }
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn boomerang_past_ten_spears_follows_the_engine() {
    let wrong = parity::set_misses(&TEN_SPEARS.map(<[_]>::to_vec), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn spinning_with_item_spears_is_a_known_gap() {
    let off = unpinned(&SPIN_GAPS);
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
