//! The engine's dummy hits held to the sim's as Shadow Step's nodes play: the ring the blink
//! leaves, re-armed by Pulsating Shadows' pulses and Sonic Boom's at its odds, Vortex Step's
//! shadows and the daggers Daggerstorms drops on their hits.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "shadow_step";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 4] = [
    "pulsating_shadows",
    "sonic_boom",
    "vortex_step",
    "daggerstorms",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine counts the ring regrowing over the dummy at each pulse, Sonic Boom's included,
/// where its precise mask stays hollow round the landing point 24 px off the dummy. It adds Vortex
/// Step as one object of 1 + 0.3r, where all 12 shadows, 59 × 35 px boxes leaving the landing
/// point, cross the dummy on their first deadly frame (skillsBlink L0x6b-L0x75). Daggerstorms
/// rides the hits of what carries [512]: the ring never hits, and only the 3 shadows heading at
/// the dummy have it under their daggers, 2r each at 0.3r of the shadow's 1 + 0.3r; the engine
/// drops 2r daggers a use at 0.3r.
const GAPS: [Gap; 48] = [
    (&[("pulsating_shadows", 1)], 0.0, 2.0),
    (&[("pulsating_shadows", 2)], 0.0, 3.0),
    (&[("pulsating_shadows", 3)], 0.0, 4.0),
    (&[("pulsating_shadows", 4)], 0.0, 5.0),
    (&[("pulsating_shadows", 5)], 0.0, 6.0),
    (&[("pulsating_shadows", 6)], 0.0, 7.0),
    (&[("sonic_boom", 1)], 0.0, 1.03),
    (&[("sonic_boom", 2)], 0.0, 1.12),
    (&[("sonic_boom", 3)], 0.0, 1.27),
    (&[("sonic_boom", 4)], 0.0, 1.48),
    (&[("sonic_boom", 5)], 0.0, 1.75),
    (&[("sonic_boom", 6)], 0.0, 2.08),
    (&[("vortex_step", 1)], 15.6, 2.3),
    (&[("vortex_step", 2)], 19.2, 2.6),
    (&[("vortex_step", 3)], 22.8, 2.9),
    (&[("vortex_step", 4)], 26.4, 3.2),
    (&[("vortex_step", 5)], 30.0, 3.5),
    (&[("vortex_step", 6)], 33.6, 3.8),
    (&[("daggerstorms", 1)], 0.0, 1.6),
    (&[("daggerstorms", 2)], 0.0, 3.4),
    (&[("daggerstorms", 3)], 0.0, 6.4),
    (&[("daggerstorms", 4)], 0.0, 10.6),
    (&[("daggerstorms", 5)], 0.0, 16.0),
    (&[("daggerstorms", 6)], 0.0, 22.6),
    (&[("pulsating_shadows", 1), ("sonic_boom", 1)], 0.0, 2.03),
    (&[("pulsating_shadows", 1), ("sonic_boom", 6)], 0.0, 3.08),
    (&[("pulsating_shadows", 6), ("sonic_boom", 1)], 0.0, 7.03),
    (&[("pulsating_shadows", 6), ("sonic_boom", 6)], 0.0, 8.08),
    (&[("pulsating_shadows", 1), ("vortex_step", 1)], 15.6, 3.3),
    (&[("pulsating_shadows", 1), ("vortex_step", 6)], 33.6, 4.8),
    (&[("pulsating_shadows", 6), ("vortex_step", 1)], 15.6, 8.3),
    (&[("pulsating_shadows", 6), ("vortex_step", 6)], 33.6, 9.8),
    (&[("pulsating_shadows", 1), ("daggerstorms", 1)], 0.0, 2.6),
    (&[("pulsating_shadows", 1), ("daggerstorms", 6)], 0.0, 23.6),
    (&[("pulsating_shadows", 6), ("daggerstorms", 1)], 0.0, 7.6),
    (&[("pulsating_shadows", 6), ("daggerstorms", 6)], 0.0, 28.6),
    (&[("sonic_boom", 1), ("vortex_step", 1)], 15.6, 2.33),
    (&[("sonic_boom", 1), ("vortex_step", 6)], 33.6, 3.83),
    (&[("sonic_boom", 6), ("vortex_step", 1)], 15.6, 3.38),
    (&[("sonic_boom", 6), ("vortex_step", 6)], 33.6, 4.88),
    (&[("sonic_boom", 1), ("daggerstorms", 1)], 0.0, 1.63),
    (&[("sonic_boom", 1), ("daggerstorms", 6)], 0.0, 22.63),
    (&[("sonic_boom", 6), ("daggerstorms", 1)], 0.0, 2.68),
    (&[("sonic_boom", 6), ("daggerstorms", 6)], 0.0, 23.68),
    (&[("vortex_step", 1), ("daggerstorms", 1)], 17.94, 2.9),
    (&[("vortex_step", 1), ("daggerstorms", 6)], 99.8399, 23.9),
    (&[("vortex_step", 6), ("daggerstorms", 1)], 38.64, 4.4),
    (&[("vortex_step", 6), ("daggerstorms", 6)], 215.0399, 25.4),
];

fn made(ranks: &[(&str, u32)], boomed: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, boomed)
    })
}

/// At the odds of Sonic Boom's roll a cast.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let learned: Vec<(&str, u32)> = ranks
        .iter()
        .filter(|(id, _)| *id == "sonic_boom")
        .copied()
        .collect();
    let chance = parity::cast_odds(CLASS, SKILL, &learned);
    let at = |boomed| parity::expected(SKILL, &made(ranks, boomed));
    let miss = at(false);
    miss + chance * (at(true) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The engine's 1 for a dummy the ring is drawn over; the sim's misses it (see GAPS).
const ENGINE_HITS: f32 = 1.;

#[test]
fn the_hollow_ring_misses_the_dummy_under_it() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert!(hits.is_empty(), "{hits:?}");
    assert!((engine(&[]) - ENGINE_HITS).abs() < 1e-3);
}

#[test]
fn each_of_the_twelve_shadows_hits_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[("vortex_step", 1)], false), 1).hits;
    assert_eq!(hits.len(), 12, "{hits:?}");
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
