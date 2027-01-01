//! The engine's dummy hits held to the sim's as Lightning Surge's nodes play: Supercharged's fan
//! of rays, Surging Comeback's return, and the hit effects of Grounding Surge, Storm Summoner and
//! Concurrent Current.
use super::cast;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::cell::RefCell;

const CLASS: &str = "stormweaver";
const SKILL: &str = "lightning_surge";
const SUPERCHARGED: &str = "supercharged";
const COMEBACK: &str = "surging_comeback";
const GROUNDING: &str = "grounding_surge";
const SUMMONER: &str = "storm_summoner";
const CURRENT: &str = "concurrent_current";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [SUPERCHARGED, COMEBACK, GROUNDING, SUMMONER, CURRENT];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the game's hits part from the engine's rows:
/// - Surging Comeback's ray turns back through the dummy for a second hit at (1 + its %); the
///   engine counts none.
/// - Grounding Surge's rays start where the hit ray is, about 90 px short of the dummy, 22° apart,
///   so only those within about 11° of the line reach it, and from a returning ray more of them;
///   the engine counts every one.
/// - Concurrent Current's tether hits the dummy every 0.4 s for 2 s; the engine keeps it as a
///   DoT. Each later hit's damage, which the game adds to the tether, is a tether of its own.
/// - Storm Summoner's cloud stands where the ray is, out of the dummy's reach unless a returning
///   ray made it; the engine keeps its row out of the hits.
const GAPS: [Gap; 51] = [
    (&[(COMEBACK, 1)], 2.5, 1.0),
    (&[(COMEBACK, 2)], 3.0, 1.0),
    (&[(COMEBACK, 3)], 3.5, 1.0),
    (&[(COMEBACK, 4)], 4.0, 1.0),
    (&[(COMEBACK, 5)], 4.5, 1.0),
    (&[(COMEBACK, 6)], 5.0, 1.0),
    (&[(GROUNDING, 3)], 1.126, 1.378),
    (&[(GROUNDING, 4)], 1.448, 1.896),
    (&[(GROUNDING, 5)], 1.35, 2.75),
    (&[(GROUNDING, 6)], 2.008, 4.024),
    (&[(GROUNDING, 7)], 1.686, 5.802),
    (&[(GROUNDING, 8)], 2.792, 8.168),
    (&[(CURRENT, 1)], 2.5, 1.0),
    (&[(CURRENT, 2)], 4.0, 1.0),
    (&[(CURRENT, 3)], 5.5, 1.0),
    (&[(CURRENT, 4)], 7.0, 1.0),
    (&[(CURRENT, 5)], 8.5, 1.0),
    (&[(CURRENT, 6)], 10.0, 1.0),
    (&[(SUPERCHARGED, 1), (COMEBACK, 1)], 2.5, 1.0),
    (&[(SUPERCHARGED, 1), (COMEBACK, 6)], 5.0, 1.0),
    (&[(SUPERCHARGED, 6), (COMEBACK, 1)], 16.5, 3.0),
    (&[(SUPERCHARGED, 6), (COMEBACK, 6)], 39.0, 3.0),
    (&[(SUPERCHARGED, 1), (GROUNDING, 8)], 1.896, 8.168),
    (&[(SUPERCHARGED, 6), (GROUNDING, 1)], 3.042, 3.014),
    (&[(SUPERCHARGED, 6), (GROUNDING, 8)], 8.376, 10.168),
    (&[(SUPERCHARGED, 1), (CURRENT, 1)], 2.5, 1.0),
    (&[(SUPERCHARGED, 1), (CURRENT, 6)], 10.0, 1.0),
    (&[(SUPERCHARGED, 6), (CURRENT, 1)], 7.5, 3.0),
    (&[(SUPERCHARGED, 6), (CURRENT, 6)], 30.0, 3.0),
    (&[(COMEBACK, 1), (GROUNDING, 1)], 2.535, 1.014),
    (&[(COMEBACK, 1), (GROUNDING, 8)], 15.044, 8.168),
    (&[(COMEBACK, 6), (GROUNDING, 1)], 5.07, 1.014),
    (&[(COMEBACK, 6), (GROUNDING, 8)], 35.464, 8.168),
    (&[(COMEBACK, 1), (SUMMONER, 1)], 2.5068, 1.0),
    (&[(COMEBACK, 1), (SUMMONER, 8)], 2.932, 1.0),
    (&[(COMEBACK, 6), (SUMMONER, 1)], 5.018, 1.0),
    (&[(COMEBACK, 6), (SUMMONER, 8)], 6.152, 1.0),
    (&[(COMEBACK, 1), (CURRENT, 1)], 6.25, 1.0),
    (&[(COMEBACK, 1), (CURRENT, 6)], 25.0, 1.0),
    (&[(COMEBACK, 6), (CURRENT, 1)], 12.5, 1.0),
    (&[(COMEBACK, 6), (CURRENT, 6)], 50.0, 1.0),
    (&[(GROUNDING, 8), (SUMMONER, 1)], 2.792, 8.168),
    (&[(GROUNDING, 8), (SUMMONER, 8)], 2.792, 8.168),
    (&[(GROUNDING, 1), (CURRENT, 1)], 2.514, 1.014),
    (&[(GROUNDING, 1), (CURRENT, 6)], 10.014, 1.014),
    (&[(GROUNDING, 8), (CURRENT, 1)], 4.292, 8.168),
    (&[(GROUNDING, 8), (CURRENT, 6)], 11.792, 8.168),
    (&[(SUMMONER, 1), (CURRENT, 1)], 2.5, 1.0),
    (&[(SUMMONER, 1), (CURRENT, 6)], 10.0, 1.0),
    (&[(SUMMONER, 8), (CURRENT, 1)], 2.5, 1.0),
    (&[(SUMMONER, 8), (CURRENT, 6)], 10.0, 1.0),
];

fn made(ranks: &[(&str, u32)], odds: super::Odds) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, odds)
}

fn weighted(spawns: &[Spawn]) -> f32 {
    parity::weighted(&parity::play(SKILL, spawns, 1))
}

/// Damage-weighted hits of a cast, each proc counted at its odds: the procs add up on their own.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let seen = RefCell::new(Vec::new());
    let none = weighted(&made(ranks, &|node, chance| {
        seen.borrow_mut().push((node.to_string(), chance));
        0.
    }));
    let mut procs = seen.into_inner();
    procs.sort_by(|a, b| a.0.cmp(&b.0));
    procs.dedup_by(|a, b| a.0 == b.0);
    let forced = |node: &str| weighted(&made(ranks, &|id, _| f32::from(u8::from(id == node))));
    let added = procs
        .iter()
        .map(|(node, chance)| chance * (forced(node) - none));
    none + added.sum::<f32>()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn hits(ranks: &[(&str, u32)], forced: &str) -> usize {
    let spawns = made(ranks, &|id, _| f32::from(u8::from(id == forced)));
    parity::play(SKILL, &spawns, 1).hits.len()
}

#[test]
fn the_ray_reaches_the_dummy_once() {
    assert_eq!(hits(&[], ""), 1);
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn surging_comebacks_ray_turns_back_through_the_dummy() {
    assert_eq!(hits(&[(COMEBACK, 1)], ""), 2);
}

#[test]
fn grounding_surges_rays_fan_on_the_hit_rays_line() {
    let rays = made(&[(GROUNDING, 3)], &|_, chance| chance);
    let split = &rays[0].procs[0].spawn.on_end;
    let turns: Vec<_> = split.iter().filter_map(|ray| ray.turn).collect();
    assert_eq!(turns, [-22., 0., 22.]);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for &a in &SHAPING {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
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
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
