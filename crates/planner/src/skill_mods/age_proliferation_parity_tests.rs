//! The engine's dummy hits held to the game's as Age Proliferation's nodes play: a pulse a hit,
//! Scorching Magic's fire balls and Additional Faith's beam rolled at their odds.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "illusionist";
const SKILL: &str = "age_proliferation";
const EONS: &str = "eons_ago";
const FAITH: &str = "additional_faith";
const PULSES: f32 = 7.;
/// Eons Ago's longer beam and Additional Faith's second beam add pulses that the engine's rows
/// leave out (they keep 7 hits a cast): known gaps.
const GAPS: [(&str, u32, f32); 11] = [
    (EONS, 1, 8.),
    (EONS, 2, 10.),
    (EONS, 3, 11.),
    (EONS, 4, 13.),
    (EONS, 5, 14.),
    (EONS, 6, 15.),
    (FAITH, 1, 7.875),
    (FAITH, 2, 8.75),
    (FAITH, 3, 9.625),
    (FAITH, 4, 10.5),
    (FAITH, 5, 11.375),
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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let gap = |line: &String| line.starts_with(EONS) || line.starts_with(FAITH);
    let wrong: Vec<_> = wrong.into_iter().filter(|line| !gap(line)).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_beam_pulses_seven_times() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, PULSES) && near(base, PULSES),
        "sim {sim}, engine {base}"
    );
}

#[test]
fn a_longer_or_second_beam_adds_pulses_the_engine_leaves_out_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .filter_map(|&(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = near(sim, pinned) && near(engine, PULSES);
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
