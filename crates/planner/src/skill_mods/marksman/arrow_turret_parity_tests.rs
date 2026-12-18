//! The engine's dummy hits held to the sim's as Arrow Turret's nodes play: one turret's first
//! volley, the hits per entity action the engine counts. Cyclone Turret's augment moves past the
//! dummy along the aim, and This Is My Design fires one arrow at each enemy whatever Multishot
//! adds, so one of each stands for the rest as a known gap.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "arrow_turret";
const CYCLONE: &str = "cyclone_turret";
const DESIGN: &str = "this_is_my_design";
const MULTISHOT: &str = "multishot";
/// The nodes that change what a volley makes.
const SHAPING: [&str; 8] = [
    MULTISHOT,
    "burstshot",
    "exploding_arrowhead",
    "explosive_technician",
    "colossalshot",
    DESIGN,
    "piercing_arrowheads",
    "high_velocity",
];
/// Ranks, the sim's hits and the engine's, for the user to decide: the augment's first two rings
/// reach the dummy before it moves on, where the engine counts the node's rings as extra arrows;
/// This Is My Design's one arrow at the dummy leaves Multishot's out.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 3] = [
    (&[(CYCLONE, 1)], 3., 6.),
    (&[(CYCLONE, 1), (MULTISHOT, 5)], 5., 11.),
    (&[(DESIGN, 1), (MULTISHOT, 3)], 1., 4.),
];
/// The single-node lines those gaps leave in `misses_past`.
const GAP_LINES: [&str; 1] = ["cyclone_turret r"];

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
fn the_arrow_lands_on_the_dummy() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [21]);
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), ["exploding_arrowhead"]);
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !GAP_LINES.iter().any(|gap| line.starts_with(gap)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_volley() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    pairs.retain(|ranks| !(ranks[0].0 == MULTISHOT && ranks[1].0 == DESIGN));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_cyclone_and_my_design_with_multishot_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
