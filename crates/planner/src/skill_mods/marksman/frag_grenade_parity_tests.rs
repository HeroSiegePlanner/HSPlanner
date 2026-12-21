//! The engine's dummy hits held to the sim's as Frag Grenade's nodes play, one node at a time:
//! its pairs don't add up, so a few of them stand for the rest as known gaps.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "frag_grenade";
/// Ranks, the sim's hits and the engine's, for the user to decide: the engine's base counts
/// Smart Fuse (a set bonus) landing the grenade short; Grenadier's ring sits on the world axes
/// with the dummy on one, where the engine averages it over aims; a flame lights for each hit
/// that reaches it, so Flames multiplies with what grows the explosion or adds a shard.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[], 2., 2.7),
    (&[("grenadier", 1)], 2., 0.23),
    (
        &[("flames_and_explosions", 1), ("fatal_range", 2)],
        23.,
        13.2,
    ),
    (&[("flames_and_explosions", 1), ("shrapnel", 1)], 24., 14.2),
];
/// The single-node lines those gaps leave in `misses_past`.
const GAP_LINES: [&str; 1] = ["grenadier r"];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_grenade_explodes_by_the_dummy_and_a_shard_hits_it() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [80, 82]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !GAP_LINES.iter().any(|gap| line.starts_with(gap)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_base_grenadier_and_the_flames_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
