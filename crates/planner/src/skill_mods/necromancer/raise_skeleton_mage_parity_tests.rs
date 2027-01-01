//! The engine's dummy hits held to the sim's as Raise Skeleton Mage's nodes play: one mage's bolt
//! and its explosion, Reflection's second salvo at its odds, Dark Bolts' quarter bolts, Cursed
//! Blast's nova and Chaining Scorn's chain on each hitting projectile and Unholy Lightning's
//! beams; the base attack's 1 % second salvo, which the engine leaves out, a known gap.
use super::{BEAM, BOLT, rolled};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "raise_skeleton_mage";
const REFLECTION: &str = "reflection";
const DARK_BOLTS: &str = "dark_bolts";
const CURSED_BLAST: &str = "cursed_blast";
const CHAINING_SCORN: &str = "chaining_scorn";
const UNHOLY_LIGHTNING: &str = "unholy_lightning";
/// burstShotChance: 1 % and Reflection's 3 % a rank.
const BURST: f32 = 0.01;
const BURST_PER_RANK: f32 = 0.03;
/// The nodes that change what an attack lands.
const SHAPING: [&str; 5] = [
    DARK_BOLTS,
    CURSED_BLAST,
    CHAINING_SCORN,
    UNHOLY_LIGHTNING,
    REFLECTION,
];

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    ranks.iter().find(|(id, _)| *id == node).map_or(0, |r| r.1)
}

/// A node's highest rank with the ranks gear can grant past it.
fn top(node: &str) -> u32 {
    let nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .filter(|n| n.id == node)
        .map(|n| n.max_rank + parity::GRANTED)
        .sum()
}

fn made(ranks: &[(&str, u32)], burst: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, burst)
    })
}

fn sure(ranks: &[(&str, u32)], burst: bool) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks, burst), 1))
}

/// Damage-weighted hits an attack is expected to land, its second salvo at burstShotChance.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let chance = BURST + BURST_PER_RANK * rank(ranks, REFLECTION) as f32;
    let single = sure(ranks, false);
    single + chance * (sure(ranks, true) - single)
}

/// The engine's hits with the base attack's second salvo it leaves out folded in, so that its
/// rows meet the sim's; Reflection's rows count that salvo.
fn engine(ranks: &[(&str, u32)]) -> f32 {
    let left_out = if rank(ranks, REFLECTION) == 0 {
        1. + BURST
    } else {
        1.
    };
    parity::engine_weighted(CLASS, SKILL, ranks) * left_out
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_bolt_and_its_explosion_land_once_each_the_engine_leaving_out_the_burst() {
    assert!(near(sure(&[], false), 2.), "{}", sure(&[], false));
    assert!(near(expected(&[]), 2.02), "{}", expected(&[]));
    let engine = parity::engine_weighted(CLASS, SKILL, &[]);
    assert!(near(engine, 2.), "engine {engine}");
}

#[test]
fn reflection_fires_a_second_salvo_at_its_odds() {
    assert!(near(sure(&[(REFLECTION, 5)], true), 4.));
    // (1 + 3 × 5) % of attacks fire twice.
    let odds = expected(&[(REFLECTION, 5)]);
    assert!(near(odds, 2.32), "{odds}");
}

#[test]
fn dark_bolts_fan_quarter_bolts_eight_degrees_apart() {
    let made = made(&[(DARK_BOLTS, 2)], false);
    let bolts = made.iter().filter(|s| s.object == BOLT);
    let fanned: Vec<_> = bolts.map(|s| (s.heading, s.share)).collect();
    let quarter = Some(0.25);
    let headings = [172., 180., 188.].map(|h| (Some(h), quarter));
    assert_eq!(fanned, headings);
    assert!(near(sure(&[(DARK_BOLTS, 2)], false), 1.5));
}

#[test]
fn unholy_lightnings_beam_hits_twice_and_never_explodes() {
    let made = made(&[(UNHOLY_LIGHTNING, 1)], false);
    let beams = made.iter().filter(|s| s.object == BEAM);
    assert!(beams.clone().count() == 1 && beams.clone().all(|s| s.on_end.is_empty()));
    assert!(made.iter().all(|s| s.object != BOLT));
    assert!(near(sure(&[(UNHOLY_LIGHTNING, 1)], false), 2.));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [CHAINING_SCORN]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{wrong:#?}");
}

#[test]
fn each_dark_bolts_rank_with_each_shaping_node_follows_the_sim() {
    let others = SHAPING.iter().filter(|node| **node != DARK_BOLTS);
    let pairs = others.flat_map(|&node| {
        (1..=top(DARK_BOLTS)).flat_map(move |bolts| {
            [1, top(node)].map(|other| vec![(DARK_BOLTS, bolts), (node, other)])
        })
    });
    let wrong = parity::set_misses(&pairs.collect::<Vec<_>>(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn every_set_of_three_shaping_nodes_follows_the_sim() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
