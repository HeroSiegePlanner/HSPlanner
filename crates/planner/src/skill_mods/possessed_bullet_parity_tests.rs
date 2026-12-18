//! The engine's dummy hits held to the game's as Possessed Bullet's nodes play, every roll laid
//! out at its odds (flash_freeze::Odds). The dummy stands 160 px out on the aim. Each bullet is
//! replayed on its own (they never share a pack), so no replay holds more objects than MAX_LIVE.
use super::armed;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "demon_slayer";
pub(super) const SKILL: &str = "possessed_bullet";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
pub(super) const SECONDARY: &str = "secondary_haunting";
pub(super) const SPIRITS: &str = "spirits_within_rounds";
pub(super) const RIPPLES: &str = "blood_ripples";
pub(super) const BARREL: &str = "longlasting_barrel";
pub(super) const WITHIN: &str = "the_demon_within";
pub(super) const WHIRL: &str = "ghostwhirl";
pub(super) const SEEKING: &str = "seeking_host";
pub(super) const HAUNTING: &str = "haunting";
pub(super) const MALIGNANCE: &str = "malignance";
/// The nodes that change what a use makes or what its hits make.
const SHAPING: [&str; 8] = [
    SECONDARY, SPIRITS, RIPPLES, WITHIN, WHIRL, SEEKING, HAUNTING, MALIGNANCE,
];
/// Item projectiles join the ring (L0x1d2): with Seeking Host each turns back for a hit of its
/// own, which the engine's perExtraProjectile 0 leaves out (known gap): ranks, item projectiles,
/// the sim's hits and the engine's.
const ITEM_GAPS: [Gap; 4] = [
    (&[], 3, 2., 2.),
    (&[(SEEKING, 1)], 1, 8.3, 7.6),
    (&[(SEEKING, 1)], 3, 9.7, 7.6),
    (&[(SEEKING, 3), (HAUNTING, 2)], 2, 64.4, 52.64),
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

/// A use with `ranks` and `extra` item projectiles, every roll at its odds.
pub(super) fn made_with(ranks: &[(&str, u32)], extra: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| armed(tree, [DUMMY, 0.], &mut Odds, extra))
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_with(ranks, 0)
}

/// Damage-weighted hits a use lands on the dummy.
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
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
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
fn faster_bullets_land_what_slower_ones_do() {
    let sets = grid(&[(SEEKING, 1), (HAUNTING, 1)], BARREL, SECONDARY);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn item_projectiles_under_seeking_host_are_a_known_gap() {
    let off: Vec<String> = ITEM_GAPS
        .iter()
        .filter_map(|&(ranks, extra, sim, engine_hits)| {
            let (got, engine) = (expected_with(ranks, extra), engine_with(ranks, extra));
            let pinned = near(got, sim) && near(engine, engine_hits);
            (!pinned).then(|| format!("{ranks:?} with {extra}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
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
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            show(&[], a, b);
        }
    }
    for extra in 0..=3 {
        for ranks in [
            vec![],
            vec![(SEEKING, 1)],
            vec![(SEEKING, 3), (HAUNTING, 2)],
        ] {
            println!(
                "{ranks:?} with {extra}: sim {:.4}, engine {:.4}",
                expected_with(&ranks, extra),
                engine_with(&ranks, extra)
            );
        }
    }
}
