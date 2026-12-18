//! The engine's dummy hits held to the sim's as Trickshot's nodes play: the arrow, its chain and
//! Splitting Trickshot's arrows.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "trickshot";
const LOOPING: &str = "looping_shot";
/// The nodes that change what a use makes.
const SHAPING: [&str; 4] = [
    "archery_skills",
    LOOPING,
    "snipers_touch",
    "splitting_trickshot",
];
/// Looping Shot's chain: the engine counts max_bounces hits at 25 % a rank (its row's rules
/// 17/21/23), the sim the plain chain's hits every 3 frames. Ranks, the sim's hits and the
/// engine's: known gaps.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 3] = [
    (&[(LOOPING, 1)], 1.75, 2.25),
    (&[(LOOPING, 3)], 3.25, 4.75),
    (&[(LOOPING, 6)], 5.5, 8.5),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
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
fn the_arrow_hits_and_its_chain_hits_every_3_frames_until_its_jumps_run_out() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [15, 17, 20, 23]);
    assert!((engine(&[]) - 4.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [LOOPING]);
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !line.starts_with(LOOPING));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let shaping = SHAPING.iter().filter(|node| **node != LOOPING);
    let nodes: Vec<&str> = shaping.copied().collect();
    let mut pairs = Vec::new();
    for (i, &a) in nodes.iter().enumerate() {
        for &b in &nodes[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn looping_shots_chain_keeps_its_engine_row_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
