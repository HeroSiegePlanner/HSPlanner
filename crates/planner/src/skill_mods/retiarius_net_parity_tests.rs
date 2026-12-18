//! The engine's dummy hits held to the game's as Retiarius Net's nodes play: the net's blast
//! where it lands, on the cursor.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "retiarius_net";
const BOMB: &str = "target_for_destruction";
const CHAIN: &str = "ricocheting_net";
/// Target for Destruction's falling bomb and Ricocheting Net's chain are not drawn, so the engine's
/// rows (hits a use, from rank 1 to the granted max) stand unchecked: known gaps.
const GAPS: [(&str, &[f32]); 2] = [
    (BOMB, &[0.03, 0.06, 0.09, 0.12, 0.15, 0.18, 0.21, 0.24]),
    (CHAIN, &[1.08, 1.16, 1.24, 1.32, 1.4, 1.48]),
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
fn the_landed_net_hits_the_dummy_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - 1.).abs() < 1e-3 && (base - 1.).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn the_bomb_and_the_chain_keep_their_engine_rows_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .flat_map(|&(node, pinned)| (1..).zip(pinned).map(move |(rank, &row)| (node, rank, row)))
        .filter_map(|(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = (sim - 1.).abs() < 1e-3 && (engine - 1. - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
