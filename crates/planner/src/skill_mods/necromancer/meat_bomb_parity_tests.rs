//! The engine's dummy hits held to the sim's as Meat Bomb's nodes play: the bombs, Elastic Meat's
//! bounces, Double the Meat's second bombs and Fleshy Leftovers' leftovers, these last counted by
//! quadrature over their rolls.
use super::{Cast, Chunk, rolled};
use crate::skill_hops::Hops;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::cell::RefCell;
use std::collections::HashMap;

const CLASS: &str = "necromancer";
const SKILL: &str = "meat_bomb";
const ELASTIC: &str = "elastic_meat";
const PRESSURE: &str = "high_blood_pressure";
const TOSSING: &str = "tossing_the_meat";
const DOUBLE: &str = "double_the_meat";
const FLESHY: &str = "fleshy_leftovers";
const MULTI: &str = "multi_lumps";
const COLOSSAL: &str = "colossal_carcass";
/// The nodes that change what a use lands.
const SHAPING: [&str; 7] = [ELASTIC, PRESSURE, TOSSING, DOUBLE, FLESHY, MULTI, COLOSSAL];
/// Leftovers Create_0's rolls, laid out: each zSpeed, and speeds and headings at the middles of
/// even steps.
const LIFTS: [f32; 4] = [3., 4., 5., 6.];
const SPEEDS: usize = 8;
const HEADINGS: usize = 36;
const LEFTOVERS: f32 = 5.;
/// Fleshy Leftovers at a rank whose explosions deal the bomb's full damage.
const FULL_LEFTOVERS: u32 = 5;
const LEFTOVER_SHARE: f32 = 0.2;
/// Colossal Carcass' landing row, an enemy state the sim leaves to the engine: counted as the
/// engine counts it, under Double the Meat's and Elastic Meat's multipliers.
const LANDING: [f32; 6] = [0.75, 1.5, 2.25, 3.0, 3.75, 4.5];
const BOUNCE_SHARE: f32 = 0.15;
/// Two projectiles in the volley: case 112 reads none past the first, while the engine counts
/// each as a bomb (its perExtraProjectile 1).
const VOLLEY: u32 = 2;
const VOLLEY_ENGINE: f32 = 2.;
/// Three nodes whose pairs' rows don't add up: High Blood Pressure reaches more of Double the
/// Meat's second bombs round Multi Lumps' arc, and leftovers land as the bombs' flights and sizes
/// together place them.
const GAPPED: [[&str; 3]; 5] = [
    [PRESSURE, DOUBLE, MULTI],
    [ELASTIC, FLESHY, MULTI],
    [DOUBLE, FLESHY, MULTI],
    [ELASTIC, FLESHY, COLOSSAL],
    [FLESHY, MULTI, COLOSSAL],
];
/// The sets of three or more shaping nodes that hold none.
const PLAIN: usize = 110;
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 5] = [
    (&[(PRESSURE, 5), (DOUBLE, 5), (MULTI, 3)], 4.8, 4.6),
    (&[(ELASTIC, 5), (FLESHY, 5), (MULTI, 3)], 3., 3.026),
    (&[(DOUBLE, 5), (FLESHY, 5), (MULTI, 3)], 4.6675, 4.6481),
    (&[(ELASTIC, 5), (FLESHY, 5), (COLOSSAL, 3)], 2.4375, 2.5987),
    (&[(FLESHY, 5), (MULTI, 3), (COLOSSAL, 3)], 7.1658, 6.4996),
];

thread_local! {
    /// Leftover hits by the bombs' flights, as the quadrature is slow.
    static THROWN: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
}

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    let learned = ranks.iter().find(|(id, _)| *id == node);
    learned.map_or(0, |&(_, rank)| rank)
}

fn made(ranks: &[(&str, u32)], double: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, double, None)
    })
}

/// Each bomb of a use with only a leftover thrown as `chunk` where it ends.
fn leftover_only(ranks: &[(&str, u32)], double: bool, chunk: Chunk) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        let cast = Cast::new(tree);
        let quiet = |hops: &Hops| {
            Box::new(Hops {
                lands: Vec::new(),
                ..hops.clone()
            })
        };
        let bomb = |bomb: Spawn| Spawn {
            on_end: vec![cast.leftover(chunk)],
            hops: bomb.hops.as_deref().map(quiet),
            ..bomb
        };
        rolled(spawns, tree, double, None)
            .into_iter()
            .map(bomb)
            .collect()
    })
}

/// What the flights of a use's bombs key the quadrature by.
fn flights(bombs: &[Spawn]) -> String {
    let flight = |bomb: &Spawn| {
        let gravity = bomb.fall.map_or(0., |fall| fall.gravity);
        let hops = bomb.hops.as_ref().map_or(0, |hops| hops.count);
        let scale = bomb.scale.map_or(1., |[scale, _]| scale);
        let heading = bomb.heading.unwrap_or(0.);
        format!("{heading:.4}/{:.4}/{scale}/{gravity:.4}/{hops}", bomb.speed)
    };
    bombs.iter().map(flight).collect::<Vec<_>>().join(";")
}

/// Hits one leftover of each bomb lands at the bomb's full damage, over the leftover's rolls.
fn thrown(ranks: &[(&str, u32)], double: bool) -> f32 {
    let mut full: Vec<(&str, u32)> = ranks
        .iter()
        .copied()
        .filter(|(id, _)| *id != FLESHY)
        .collect();
    full.push((FLESHY, FULL_LEFTOVERS));
    let key = flights(&made(&full, double));
    if let Some(hits) = THROWN.with(|known| known.borrow().get(&key).copied()) {
        return hits;
    }
    let throws = LIFTS.iter().flat_map(|&lift| {
        (0..SPEEDS).flat_map(move |i| {
            let speed = 0.75 + (i as f32 + 0.5) / SPEEDS as f32;
            (0..HEADINGS).map(move |j| Chunk {
                heading: 360. * (j as f32 + 0.5) / HEADINGS as f32,
                speed,
                lift,
            })
        })
    });
    let landed: f32 = throws
        .map(|chunk| parity::weighted_apart(SKILL, &leftover_only(&full, double, chunk)))
        .sum();
    let hits = landed / (LIFTS.len() * SPEEDS * HEADINGS) as f32;
    THROWN.with(|known| known.borrow_mut().insert(key, hits));
    hits
}

/// The odds of `node`'s cast roll at its rank in `ranks`, none when it isn't learned.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, rank)| *id == node && *rank > 0);
    learned.map_or(0., |&(id, rank)| {
        parity::cast_odds(CLASS, SKILL, &[(id, rank)])
    })
}

/// Damage-weighted hits a use is expected to land, both cast rolls counted at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (double, fleshy) = (odds(ranks, DOUBLE), odds(ranks, FLESHY));
    let share = LEFTOVER_SHARE * rank(ranks, FLESHY) as f32;
    let at = |two: bool| {
        let bombs = parity::expected(SKILL, &made(ranks, two));
        let leftovers = if fleshy > 0. {
            fleshy * LEFTOVERS * share * thrown(ranks, two)
        } else {
            0.
        };
        bombs + leftovers
    };
    let one = at(false);
    let thrown = if double > 0. {
        one + double * (at(true) - one)
    } else {
        one
    };
    thrown + landing(ranks, double)
}

fn landing(ranks: &[(&str, u32)], double: f32) -> f32 {
    let (colossal, elastic) = (rank(ranks, COLOSSAL), rank(ranks, ELASTIC));
    let bounced = if elastic > 0 {
        BOUNCE_SHARE * elastic as f32
    } else {
        1.
    };
    let row = colossal.checked_sub(1).map_or(0., |i| LANDING[i as usize]);
    row * (1. + double) * bounced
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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Whether a set holds three nodes whose pairs' rows don't add up.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let holds = |node: &&str| ranks.iter().any(|(id, _)| id == node);
    GAPPED.iter().any(|three| three.iter().all(holds))
}

#[test]
fn the_bombs_explode_where_they_land() {
    let hits = |ranks: &[(&str, u32)], double| parity::play(SKILL, &made(ranks, double), 1).hits;
    assert_eq!(hits(&[], false), [40]);
    assert_eq!(hits(&[], true), [40, 40]);
    assert_eq!(hits(&[(TOSSING, 8)], false), [24]);
    assert_eq!(hits(&[(MULTI, 5)], false).len(), 5);
    assert_eq!(hits(&[(ELASTIC, 2), (COLOSSAL, 1)], false), [40, 81]);
    let bounced = parity::weighted(&parity::play(SKILL, &made(&[(ELASTIC, 2)], false), 1));
    assert!(near(bounced, 0.3), "Elastic Meat r2: {bounced}");
    assert!(near(engine(&[]), 1.), "engine {}", engine(&[]));
}

#[test]
fn leftovers_reach_the_dummy_from_the_cursor_only_colossal() {
    assert_eq!(thrown(&[], false), 0.);
    let colossal = thrown(&[(COLOSSAL, 1)], false);
    assert!(near(colossal, 0.17188), "Colossal Carcass: {colossal}");
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [FLESHY, COLOSSAL]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn an_extra_projectile_throws_no_bomb_but_the_engine_counts_one_a_known_gap() {
    let sim = parity::play(SKILL, &made(&[], false), VOLLEY).hits.len();
    let engine = parity::engine_volley_hits(CLASS, SKILL, &[], Some(VOLLEY));
    assert_eq!(sim, 1);
    assert!(near(engine, VOLLEY_ENGINE), "engine {engine}");
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    assert_eq!(plain.len(), PLAIN);
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn three_nodes_whose_pairs_rows_dont_add_up_a_known_gap() {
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
