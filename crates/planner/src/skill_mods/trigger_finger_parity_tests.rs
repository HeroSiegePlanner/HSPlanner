//! The engine's dummy hits held to the game's as Trigger Finger's nodes play, every proc laid out
//! at its odds. The dummy stands 160 px out on the aim, the cursor 30 px above it. Each volley and
//! rain is replayed on its own (they never meet), so no replay holds more objects than MAX_LIVE.
use super::armed;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "demon_slayer";
pub(super) const SKILL: &str = "trigger_finger";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
pub(super) const SLINGING: &str = "gunslinging_slayer";
pub(super) const FRAGMENTATION: &str = "bullet_fragmentation";
pub(super) const KILLSHOT: &str = "fingertapped_killshot";
pub(super) const RAINING: &str = "its_raining_bullets";
const RAPID: &str = "rapid_gunslinger";
/// The nodes that change what a cast makes or what its hits make.
const SHAPING: [&str; 4] = [SLINGING, FRAGMENTATION, KILLSHOT, RAINING];
/// Ranks, item projectiles, the sim's hits and the engine's where they part.
type Gap = (&'static [(&'static str, u32)], u32, f32, f32);
const GAPS: &[Gap] = &[(&[(RAINING, 1)], 1, 5., 4.), (&[(RAINING, 3)], 2, 12., 9.)];

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks` and `extra` item projectiles, every proc at its odds.
pub(super) fn made_with(ranks: &[(&str, u32)], extra: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| armed(tree, [DUMMY, 0.], true, extra))
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_with(ranks, 0)
}

/// Damage-weighted hits a cast lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks))
}

pub(super) fn expected_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    parity::weighted_apart(SKILL, &made_with(ranks, extra))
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
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_item_projectiles_follow_the_sims_volleys() {
    for slinging in [0, 1, 2, 3] {
        for extra in 0..=6 {
            let ranks = [(SLINGING, slinging)];
            let (sim, engine) = (expected_with(&ranks, extra), engine_with(&ranks, extra));
            assert!(
                near(sim, engine),
                "Gunslinging r{slinging}, {extra} item projectiles: sim {sim}, engine {engine}"
            );
        }
    }
}

/// Item projectiles add two raining bullets each, which the rain's set_hits leave out (known
/// gaps).
#[test]
fn item_projectiles_with_the_rain_are_a_known_gap() {
    for (ranks, extra, sim, engine_hits) in GAPS {
        let (got, engine) = (expected_with(ranks, *extra), engine_with(ranks, *extra));
        assert!(
            near(got, *sim) && near(engine, *engine_hits),
            "{ranks:?} with {extra}: sim {got}, engine {engine}"
        );
    }
}

#[test]
fn fragments_land_however_fast_the_bullet() {
    let sets = grid(&[(FRAGMENTATION, 1)], RAPID, KILLSHOT);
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
    show(&[(FRAGMENTATION, 1)], RAPID, KILLSHOT);
    show(&[], SLINGING, RAINING);
    show(&[], KILLSHOT, RAINING);
    show(&[], FRAGMENTATION, RAINING);
    show(&[], FRAGMENTATION, SLINGING);
    for ranks in [
        [(SLINGING, 2)],
        [(SLINGING, 3)],
        [(RAINING, 1)],
        [(RAINING, 3)],
    ] {
        for extra in 0..=2 {
            println!(
                "{ranks:?} with {extra}: sim {:.4}, engine {:.4}",
                expected_with(&ranks, extra),
                engine_with(&ranks, extra)
            );
        }
    }
}
