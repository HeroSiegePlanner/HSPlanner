//! The engine's dummy hits held to the game's as Annihilation's nodes play: the explosion on the
//! dummy and Explosive Delivery's ripple.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "annihilation";
const SYMPHONY: &str = "symphony_of_chains";
const MEGADEATH: &str = "megadeath";
const TOTAL: &str = "total_annihilation";
/// Symphony of Chains' and Total Annihilation's hooks and Megadeath's bombs are not drawn, so the
/// engine's rows (hits a use, ranks 1 to 6) stand unchecked: known gaps.
const GAPS: [(&str, [f32; 6]); 3] = [
    (SYMPHONY, [4., 9., 12.5, 12.5, 12.5, 12.5]),
    (MEGADEATH, [3.5, 4., 4.5, 4.5, 5., 5.]),
    (TOTAL, [2.; 6]),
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
    let gap = |line: &String| GAPS.iter().any(|(node, _)| line.starts_with(node));
    let wrong: Vec<_> = wrong.into_iter().filter(|line| !gap(line)).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_explosion_hits_the_dummy_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - 1.).abs() < 1e-3 && (base - 1.).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn the_hooks_and_the_bombs_keep_their_engine_rows_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .flat_map(|&(node, pinned)| {
            (1..=6).map(move |rank| (node, rank, pinned[rank as usize - 1]))
        })
        .filter_map(|(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = (sim - 1.).abs() < 1e-3 && (engine - 1. - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
