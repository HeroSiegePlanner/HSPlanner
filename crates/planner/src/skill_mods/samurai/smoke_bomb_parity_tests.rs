//! The engine's dummy hits held to the sim's as Smoke Bomb's nodes play: the cloud the bomb
//! leaves on the cursor, Stealth Zone's ring of bombs, Preparation's bounce and Smoke Trail's
//! clouds under the player.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "smoke_bomb";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "preparation",
    "stealth_zone",
    "smoke_trail",
    "thick_clouds",
    "key_to_precision",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Smoke Trail lobs no bomb: its 15 clouds are left where the player stands, 160 px from the
/// dummy, where the engine keeps the lobbed cloud's 4 hits. Preparation's bounced bomb lands
/// ~103 px past the first cloud, and only Thick Clouds' 2.2× cloud there reaches the dummy, a
/// cloud the engine does not count.
const GAPS: [Gap; 24] = [
    (&[("smoke_trail", 1)], 0.0, 4.0),
    (&[("smoke_trail", 2)], 0.0, 4.0),
    (&[("smoke_trail", 3)], 0.0, 4.0),
    (&[("smoke_trail", 4)], 0.0, 4.0),
    (&[("smoke_trail", 5)], 0.0, 4.0),
    (&[("smoke_trail", 6)], 0.0, 4.0),
    (&[("preparation", 1), ("smoke_trail", 1)], 0.0, 4.0),
    (&[("preparation", 1), ("smoke_trail", 6)], 0.0, 4.0),
    (&[("preparation", 8), ("smoke_trail", 1)], 0.0, 4.0),
    (&[("preparation", 8), ("smoke_trail", 6)], 0.0, 4.0),
    (&[("preparation", 1), ("thick_clouds", 8)], 4.12, 4.0),
    (&[("preparation", 8), ("thick_clouds", 8)], 4.96, 4.0),
    (&[("stealth_zone", 1), ("smoke_trail", 1)], 0.0, 4.0),
    (&[("stealth_zone", 1), ("smoke_trail", 6)], 0.0, 4.0),
    (&[("stealth_zone", 6), ("smoke_trail", 1)], 0.0, 4.0),
    (&[("stealth_zone", 6), ("smoke_trail", 6)], 0.0, 4.0),
    (&[("smoke_trail", 1), ("thick_clouds", 1)], 0.0, 4.0),
    (&[("smoke_trail", 1), ("thick_clouds", 8)], 0.0, 4.0),
    (&[("smoke_trail", 6), ("thick_clouds", 1)], 0.0, 4.0),
    (&[("smoke_trail", 6), ("thick_clouds", 8)], 0.0, 4.0),
    (&[("smoke_trail", 1), ("key_to_precision", 1)], 0.0, 4.0),
    (&[("smoke_trail", 1), ("key_to_precision", 8)], 0.0, 4.0),
    (&[("smoke_trail", 6), ("key_to_precision", 1)], 0.0, 4.0),
    (&[("smoke_trail", 6), ("key_to_precision", 8)], 0.0, 4.0),
];

fn made(ranks: &[(&str, u32)], bounces: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, bounces)
    })
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let learned: Vec<(&str, u32)> = ranks
        .iter()
        .filter(|(id, _)| *id == "preparation")
        .copied()
        .collect();
    let chance = parity::cast_odds(CLASS, SKILL, &learned);
    let at = |bounces| parity::expected(SKILL, &made(ranks, bounces));
    let miss = at(false);
    miss + chance * (at(true) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_cloud_ticks_four_times() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn the_bounced_bomb_leaves_its_second_cloud_past_the_dummy() {
    let hits = parity::play(SKILL, &made(&[("preparation", 1)], true), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
}

#[test]
fn smoke_trail_leaves_its_clouds_under_the_player() {
    let hits = parity::play(SKILL, &made(&[("smoke_trail", 1)], false), 1).hits;
    assert!(hits.is_empty(), "{hits:?}");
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
