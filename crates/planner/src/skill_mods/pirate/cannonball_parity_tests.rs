//! The engine's dummy hits held to the sim's as Cannonball's nodes play. The dummy stands at 160
//! px on the aim; balls are replayed on their own (they never meet). The engine's base 5 counts
//! three shards falling on the dummy; in the game they land 61-102 px out, so the sim is held to
//! the engine with them added back for each ball that stops on it (a base decision).
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "cannonball";
/// The nodes that change what a use lands.
const SHAPING: [&str; 9] = [
    "shrapnel_count",
    "slowmode",
    "empowered_blasting_powder",
    "blasting_balls",
    "bomb_trail",
    "blast_the_horizon",
    "mega_shot",
    "rolling_balls",
    "mayday",
];

/// The shards the engine's base 5 counts on the dummy; in the game they land 61-102 px out.
const BASE_SHARDS: f32 = 3.;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Pairs the engine's use-wide rows can't follow: Mega Shot's balls come out of every ball of
/// Blast the Horizon's volley that lands, and bigger balls land more of its fan.
const GAPS: [Gap; 6] = [
    (&[("blast_the_horizon", 1), ("mega_shot", 1)], 18., 14.),
    (&[("blast_the_horizon", 1), ("mega_shot", 6)], 48., 29.),
    (&[("blast_the_horizon", 6), ("mega_shot", 6)], 72., 24.),
    (&[("blast_the_horizon", 1), ("rolling_balls", 6)], 4., 2.),
    (&[("blast_the_horizon", 6), ("rolling_balls", 6)], 3., 1.),
    (&[("blast_the_horizon", 6), ("mayday", 8)], 15., 5.),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks))
}

/// The sim's hits with the base's 3 shards landing on the dummy for each ball that stops on it,
/// as the engine counts them.
fn as_counted(ranks: &[(&str, u32)]) -> f32 {
    let made = made(ranks).into_iter();
    let stopping = made.filter(|ball| ball.hops.is_some() && !ball.on_end.is_empty());
    let bare: Vec<Spawn> = stopping
        .map(|ball| Spawn {
            procs: Vec::new(),
            on_end: Vec::new(),
            ..ball
        })
        .collect();
    expected(ranks) + BASE_SHARDS * parity::weighted_apart(SKILL, &bare)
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

#[test]
fn the_ball_and_the_chains_bomb_hit_and_the_shards_land_out_of_reach() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - as_counted(&[])).abs() < 1e-3);
    assert!((as_counted(&[]) - 5.).abs() < 1e-3, "{}", as_counted(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, as_counted, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (as_counted(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
