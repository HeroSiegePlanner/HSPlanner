//! The engine's dummy hits held to the sim's as Rocket Turret's nodes play: one turret's first
//! volley, the hits per entity action the engine counts.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "rocket_turret";
const SARMAT: &str = "mini_sarmat";
const BARRET: &str = "barret_shot";
const BERTHA: &str = "big_bertha";
const BLASTWAVE: &str = "blastwave";
/// The nodes that change what a volley makes.
const SHAPING: [&str; 5] = [SARMAT, "locked_on", BARRET, BERTHA, "the_boom_box"];
/// The turret stands 30 px from the dummy, so Blastwave's wave, 64 px past the missile, clears it
/// and Big Bertha's missiles at 24+ px a frame skip it on their first move; from farther away
/// both hit, so the engine keeps its rows. Ranks, the sim's hits and the engine's: known gaps.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 3] = [
    (&[(BLASTWAVE, 5)], 1., 1.15),
    (&[(BERTHA, 3)], 0., 1.),
    (&[(SARMAT, 2), (BERTHA, 2)], 2., 3.),
];
/// The single-node lines those gaps leave in `misses_past`.
const GAP_LINES: [&str; 5] = [
    "blastwave r",
    "big_bertha r3:",
    "big_bertha r4:",
    "big_bertha r5:",
    "big_bertha r6:",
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

/// Whether Big Bertha's missiles fly 24+ px a frame: from rank 2, or rank 1 with Barret Shot.
fn known_gap(ranks: &[(&str, u32)]) -> bool {
    let rank = |id: &str| {
        ranks
            .iter()
            .find(|(node, _)| *node == id)
            .map_or(0, |(_, r)| *r)
    };
    rank(BERTHA) >= 2 || rank(BERTHA) >= 1 && rank(BARRET) >= 1
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_missile_explodes_on_the_dummy() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [25]);
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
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
    pairs.retain(|ranks| !known_gap(ranks));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_wave_and_the_fast_missiles_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
