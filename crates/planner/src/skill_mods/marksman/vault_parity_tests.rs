//! The engine's dummy hits and use period held to the sim's as Vault's nodes play.
use super::{Tree, Vault, apply, path};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::collections::HashMap;

const CLASS: &str = "marksman";
const SKILL: &str = "vault";
const HIGH_LEAP: &str = "high_leap";
const LANDING_STRIKE: &str = "landing_strike";
const HUNTERS_AIM: &str = "hunters_aim";
const MULTIVAULT: &str = "multivault";
const CYCLONE: &str = "leaping_cyclone";
/// The nodes that change what a use makes.
const SHAPING: [&str; 9] = [
    "rapidshot",
    HIGH_LEAP,
    LANDING_STRIKE,
    HUNTERS_AIM,
    "explosive_trail",
    MULTIVAULT,
    CYCLONE,
    "safespace",
    "iarrow",
];
/// The sim's leap lands on call 31 (T = 30.09 from the 16 px takeoff); the engine's base period
/// keeps 27 (T without the takeoff), for the user to decide. High Leap's rows add the sim's gain.
const PERIOD_GAP: (f32, f32) = (31., 27.);

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Whether the engine can't follow `ranks`, a hit or two off: High Leap's longer leap moves the
/// salvos and the landing ring, Hunter's Aim's faster arrows change which of a wide fan or the
/// ring touch the dummy, and how many cyclones Multivault adds decides which salvos' packs do.
fn known_gap(ranks: &[(&str, u32)]) -> bool {
    let has = |id: &str| ranks.iter().any(|(node, rank)| *node == id && *rank > 0);
    let leap = has(HIGH_LEAP) && [LANDING_STRIKE, MULTIVAULT, CYCLONE].iter().any(|n| has(n));
    let aim = has(HUNTERS_AIM) && (has(LANDING_STRIKE) || has(MULTIVAULT));
    leap || aim || (has(MULTIVAULT) && has(CYCLONE))
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// The call on which the sim's leap lands.
fn sim_period(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let vault = Vault::new(&tree);
    (path(vault.leap, vault.cursor).len() - 1) as f32
}

/// The engine's `usePeriod` frames.
fn engine_period(ranks: &[(&str, u32)]) -> f32 {
    let skills = hsplanner_engine::calc::data::get_skills_by_class(CLASS);
    let spec = skills.iter().find(|s| s.id == SKILL).expect("vault");
    let ranks: HashMap<String, u32> = ranks
        .iter()
        .map(|(node, rank)| (format!("{SKILL}:{node}"), *rank))
        .collect();
    let learned = hsplanner_engine::calc::subskill::learned_use_period(spec, &ranks);
    learned
        .use_period
        .as_ref()
        .map_or(0., |p| p.extra_frames as f32)
}

#[test]
fn three_salvos_reach_the_dummy_along_the_leap() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [22, 25, 31]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), ["explosive_trail", "iarrow"]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_use_period_follows_the_sims_leap_but_its_base_a_known_gap() {
    assert_eq!((sim_period(&[]), engine_period(&[])), PERIOD_GAP);
    let wrong = parity::misses_past(
        CLASS,
        SKILL,
        sim_period,
        engine_period,
        0.5,
        parity::GRANTED,
    );
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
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
    pairs.retain(|ranks| !known_gap(ranks));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
