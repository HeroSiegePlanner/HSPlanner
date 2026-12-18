//! The engine's dummy hits held to the game's as Bullet Hell's nodes play, Slipping
//! Triggerfinger's roll laid out at its odds (flash_freeze::Odds). The dummy stands 160 px out on
//! the aim. Demon's Hurricane's mean is each pellet's share of the turns its rolls can give that
//! land, summed: its pellets share no pack.
use super::{Cast, PELLETS, armed};
use crate::skill_effects::Dice;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use std::cell::RefCell;
use std::collections::HashMap;

pub(super) const CLASS: &str = "demon_slayer";
pub(super) const SKILL: &str = "bullet_hell";
pub(super) const MORE: &str = "more_bullets";
pub(super) const SLIPPING: &str = "slipping_triggerfinger";
pub(super) const BARREL: &str = "barrel_maintenance";
pub(super) const CALIBER: &str = "higher_caliber";
pub(super) const STORM: &str = "bullet_storm";
pub(super) const NOWHERE: &str = "nowhere_to_hide";
pub(super) const HURRICANE: &str = "demons_hurricane";
/// The nodes that change what a use makes or how its pellets fly.
const SHAPING: [&str; 7] = [MORE, SLIPPING, BARREL, CALIBER, STORM, NOWHERE, HURRICANE];
const FULL_TURN: f32 = 360.;
/// irandom(360) and irandom(10) − 5: the turns a hurricane pellet's rolls give, past its place.
const STARTS: u32 = 360;
const JITTERS: u32 = 10;
const JITTER_BACK: f32 = 5.;
/// Degrees off the aim past which a hurricane pellet surely misses the dummy.
const MISSES_PAST: f32 = 30.;
/// Ranks learned, the sim's hits, the engine's hits.
type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Demon's Hurricane 3 rings 7 pellets, 360/7° apart: their rolls fall off whole degrees, so
/// Caliber changes its hits less than at the whole-degree counts its row holds.
const GAPS: [Gap; 7] = [
    (&[(CALIBER, 1), (HURRICANE, 3)], 0.4644, 0.4880),
    (&[(CALIBER, 2), (HURRICANE, 3)], 0.4815, 0.5287),
    (&[(CALIBER, 3), (HURRICANE, 3)], 0.4981, 0.5287),
    (&[(CALIBER, 4), (HURRICANE, 3)], 0.5147, 0.5287),
    (&[(CALIBER, 6), (HURRICANE, 3)], 0.5480, 0.5690),
    (&[(CALIBER, 7), (HURRICANE, 3)], 0.5651, 0.6098),
    (&[(CALIBER, 8), (HURRICANE, 3)], 0.5817, 0.6098),
];
/// The largest pellet count Demon's Hurricane's table reaches: Hurricane 6 with More 11, Nowhere 6
/// and Storm 6 make 51, and items add on.
const TABLE_TOP: u32 = 64;

thread_local! {
    static LANDS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
}

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// Damage-weighted hits of a use with `ranks` and `extra` item projectiles, every roll at its
/// odds.
pub(super) fn expected_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| {
        if tree.learned(HURRICANE) {
            return hurricane(&Cast::new(tree, &mut Odds, extra));
        }
        let spawns = armed(tree, &mut Odds, &mut Dice::of_cast(0), extra);
        parity::weighted_apart(SKILL, &spawns)
    })
}

pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_with(ranks, 0)
}

/// Demon's Hurricane's rings: each pellet's odds of landing, by the rings' weights.
fn hurricane(cast: &Cast) -> f32 {
    let rings: f32 = cast.weights().map(|(_, weight)| weight).sum();
    let place = |j: u32| FULL_TURN * j as f32 / cast.n as f32;
    let ring: f32 = (0..cast.n).map(|j| odds(cast, place(j))).sum();
    rings * ring
}

/// Share of the turns s + `place` − 5 + irandom(10), s = irandom(360), on which a pellet lands.
fn odds(cast: &Cast, place: f32) -> f32 {
    let turns = (0..=STARTS).flat_map(|s| (0..=JITTERS).map(move |j| (s, j)));
    let landed: f32 = turns
        .map(|(s, j)| lands(cast, place + s as f32 + j as f32 - JITTER_BACK))
        .sum();
    landed / ((STARTS + 1) * (JITTERS + 1)) as f32
}

/// Damage-weighted hits of a lone ring pellet heading `heading`.
fn lands(cast: &Cast, heading: f32) -> f32 {
    let off = (heading + FULL_TURN / 2.).rem_euclid(FULL_TURN) - FULL_TURN / 2.;
    if off.abs() > MISSES_PAST {
        return 0.;
    }
    let pellet = cast.whirled(0, heading, 1.);
    let flight = pellet.orbit.and_then(|orbit| orbit.breakout);
    let key = format!(
        "{off:.4} {:?} {:?} {:?}",
        pellet.scale,
        flight.map(|f| f.speed),
        pellet.life
    );
    LANDS.with(|cache| {
        if let Some(&hits) = cache.borrow().get(&key) {
            return hits;
        }
        let hits = parity::weighted_apart(SKILL, &[pellet]);
        cache.borrow_mut().insert(key, hits);
        hits
    })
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
    let known = |set: &Vec<(&str, u32)>| GAPS.iter().any(|(gap, ..)| set.as_slice() == *gap);
    let pairs: Vec<_> = shaping_pairs()
        .into_iter()
        .filter(|set| !known(set))
        .collect();
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn whole_degree_rows_miss_the_hurricanes_seven_pellets_a_known_gap() {
    let off: Vec<String> = GAPS
        .iter()
        .filter_map(|(ranks, sim, engine_hits)| {
            let (got, engine) = (expected(ranks), engine(ranks));
            let pinned = near(got, *sim) && near(engine, *engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}

#[test]
fn the_engines_item_projectiles_follow_the_sims_salvos() {
    let sets = [
        vec![],
        vec![(MORE, 1)],
        vec![(STORM, 1)],
        vec![(NOWHERE, 3)],
    ];
    for ranks in sets
        .into_iter()
        .chain([vec![(HURRICANE, 1)], vec![(HURRICANE, 2), (MORE, 3)]])
    {
        for extra in 0..=4 {
            let (sim, engine) = (expected_with(&ranks, extra), engine_with(&ranks, extra));
            assert!(
                near(sim, engine),
                "{ranks:?} with {extra}: sim {sim}, engine {engine}"
            );
        }
    }
}

/// Demon's Hurricane's hits follow the use's pellet count, not the sum of each node's: three nodes
/// at once, from the fewest pellets (n = 5) to the most the nodes make (n = 51).
#[test]
fn the_engine_reads_the_hurricanes_hits_at_the_uses_pellet_count() {
    let sets = [
        vec![(HURRICANE, 1)],
        vec![(HURRICANE, 1), (MORE, 2), (NOWHERE, 1)],
        vec![(HURRICANE, 3), (STORM, 2), (SLIPPING, 4)],
        vec![(HURRICANE, 6), (MORE, 11), (NOWHERE, 6), (STORM, 6)],
    ];
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore]
fn print_the_grids() {
    let show = |a: &'static str, b: &'static str| {
        println!("{a} x {b}");
        for ranks in grid(&[], a, b) {
            println!(
                "{ranks:?}: sim {:.4}, engine {:.4}",
                expected(&ranks),
                engine(&ranks)
            );
        }
    };
    let pairs = std::env::var("HS_BH_PAIRS").unwrap_or_default();
    for pair in pairs.split(';').filter(|p| !p.is_empty()) {
        let (a, b) = pair.split_once(',').expect("a,b");
        let find = |id: &str| *SHAPING.iter().find(|n| **n == id).expect("node");
        show(find(a), find(b));
    }
}

/// Demon's Hurricane's `byProjectiles`: its hits at each pellet count from the base 3 up, with
/// Caliber, Barrel and Slipping unlearned.
#[test]
#[ignore]
fn print_the_hurricane_table() {
    let mods = parity::mods(SKILL, &[(HURRICANE, 1)]);
    let at = |n: u32| {
        let hits = with_mods(&mods, |tree| {
            hurricane(&Cast {
                n,
                ..Cast::new(tree, &mut Odds, 0)
            })
        });
        format!("{hits:.4}")
    };
    let table: Vec<String> = (PELLETS..=TABLE_TOP).map(at).collect();
    println!("[{}]", table.join(", "));
}
