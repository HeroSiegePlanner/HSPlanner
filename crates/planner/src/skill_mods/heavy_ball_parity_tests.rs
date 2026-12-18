//! The engine's dummy hits held to the game's as Heavy Ball's nodes play: the balls of the fan
//! whose line passes within reach of the dummy.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "heavy_ball";
const SWING: &str = "heavy_swing";
const WARLORD: &str = "warlord_lees_apprentice";
/// Heavy Swing's orbiting ball and Warlord Lee's Apprentice are not drawn, so the engine's rows
/// (1.5 hits a use, and the Warlord's damage-weighted hits) stand unchecked: known gaps.
const GAPS: [(&str, u32, f32); 12] = [
    (SWING, 1, 1.5),
    (SWING, 2, 1.5),
    (SWING, 3, 1.5),
    (SWING, 4, 1.5),
    (SWING, 5, 1.5),
    (SWING, 6, 1.5),
    (WARLORD, 1, 0.675),
    (WARLORD, 2, 1.7),
    (WARLORD, 3, 3.075),
    (WARLORD, 4, 4.8),
    (WARLORD, 5, 6.875),
    (WARLORD, 6, 9.3),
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

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let gap = |line: &String| line.starts_with(SWING) || line.starts_with(WARLORD);
    let wrong: Vec<_> = wrong.into_iter().filter(|line| !gap(line)).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn one_ball_hits_the_dummy_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - 1.).abs() < 1e-3 && (base - 1.).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn the_swing_and_the_warlord_keep_their_engine_rows_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .filter_map(|&(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = (sim - 1.).abs() < 1e-3 && (engine - 1. - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
