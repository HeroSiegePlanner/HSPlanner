//! The engine's dummy hits held to the sim's as Raise Skeleton's nodes play: one warrior's strike,
//! the hits per entity action the engine counts, and Winds of the Dead's whirled strike at its
//! odds, which the engine folds into its skill damage.
use super::{STRIKE, WHIRL_STRIKE, rolled};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "raise_skeleton";
const WINDS: &str = "winds_of_the_dead";

fn made(ranks: &[(&str, u32)], winds: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, winds)
    })
}

fn sure(ranks: &[(&str, u32)], winds: bool) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks, winds), 1))
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected_over_rolls(CLASS, SKILL, ranks, |spawns, tree, lucky| {
        rolled(spawns, tree, lucky)
    })
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    let roll = parity::engine_skill_roll(CLASS, SKILL, ranks, WINDS);
    parity::engine_weighted(CLASS, SKILL, ranks) * roll
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_warriors_strike_lands_once() {
    assert!(near(expected(&[]), 1.), "sim {}", expected(&[]));
    assert!(near(engine(&[]), 1.), "engine {}", engine(&[]));
}

#[test]
fn winds_of_the_dead_whirls_a_bigger_strike_now_and_then() {
    let strikes = |winds| {
        let made = made(&[(WINDS, 3)], winds);
        let names = made.into_iter().map(|s| s.object);
        names
            .filter(|o| [STRIKE, WHIRL_STRIKE].contains(&o.as_str()))
            .collect::<Vec<_>>()
    };
    assert_eq!(strikes(false), [STRIKE]);
    assert_eq!(strikes(true), [WHIRL_STRIKE]);
    // 32.5 % × 3 more damage on the 18 % of strikes that whirl.
    assert!(
        near(sure(&[(WINDS, 3)], true), 1.975),
        "{}",
        sure(&[(WINDS, 3)], true)
    );
    assert!(
        near(expected(&[(WINDS, 3)]), 1.1755),
        "{}",
        expected(&[(WINDS, 3)])
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{wrong:#?}");
}
