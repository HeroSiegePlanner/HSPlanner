//! The engine's dummy hits held to the game's as Moshpit Massacre's nodes play: one fighter's
//! punch, the hits per entity action the engine counts.
use super::{CROWD, apply};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "bard";
pub(super) const SKILL: &str = "moshpit_massacre";
/// The base replay's crowd passes and whole use against the engine's count: the crowd crosses the
/// dummy once a revolution, which the engine doesn't count (bard.json leaves its ~0.5 hits a second
/// to the entity-rate knob), an open question while the crowd's hit rule waits for the game.
const CROWD_GAP: (f32, f32, f32) = (2., 3., 1.);

/// A use of `ranks`.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

/// Damage-weighted hits of a fighter's action; the crowd's passes are the pinned `CROWD_GAP`.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let action: Vec<Spawn> = (made(ranks).into_iter())
        .filter(|spawn| spawn.object != CROWD)
        .collect();
    parity::expected(SKILL, &action)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{wrong:#?}");
}

#[test]
fn a_fighters_punch_lands_once() {
    assert!((expected(&[]) - 1.).abs() < 1e-3, "sim {}", expected(&[]));
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_crowds_passes_stay_a_gap_the_engine_does_not_count() {
    let crowd: Vec<Spawn> = (made(&[]).into_iter())
        .filter(|spawn| spawn.object == CROWD)
        .collect();
    let passes = parity::weighted(&parity::play(SKILL, &crowd, 1));
    let whole = parity::weighted(&parity::play(SKILL, &made(&[]), 1));
    let got = (passes, whole, engine(&[]));
    let (want_passes, want_whole, want_engine) = CROWD_GAP;
    let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
    assert!(
        near(got.0, want_passes) && near(got.1, want_whole) && near(got.2, want_engine),
        "{got:?}"
    );
}
