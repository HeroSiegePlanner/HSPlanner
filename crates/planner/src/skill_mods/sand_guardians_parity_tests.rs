//! The engine's dummy hits held to the game's as Sand Guardians' nodes play: one guardian's
//! strike, the hits per entity action the engine counts.
use super::{STRIKE, apply};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "illusionist";
const SKILL: &str = "sand_guardians";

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
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{wrong:#?}");
}

#[test]
fn a_guardians_strike_lands_once() {
    assert!((expected(&[]) - 1.).abs() < 1e-3, "sim {}", expected(&[]));
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_dash_adds_its_rolled_share_of_a_strike() {
    let strikes = |ranks| (made(ranks).iter()).filter(|s| s.object == STRIKE).count();
    assert_eq!(strikes(&[]), 1);
    assert_eq!(strikes(&[("dashing_sandstrike", 5)]), 2);
    // 3 % × 5 of attacks dash for 0.45 × 5 of the strike.
    let dashed = expected(&[("dashing_sandstrike", 5)]);
    assert!((dashed - 1.3375).abs() < 1e-3, "sim {dashed}");
}
