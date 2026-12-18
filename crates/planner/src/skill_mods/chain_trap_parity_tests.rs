//! The engine's dummy hits held to the game's as Chain Trap's nodes play: the hook the landed trap
//! reels out to the dummy, Double Trouble's second trap and the C4 blast.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "chain_trap";
const C4: &str = "c4_charged_trap";
const BETRAYAL: &str = "betrayal";
const SPIN: &str = "spinning_trap";
const PREY: &str = "wait_for_the_prey";
/// Spinning Trap's spinning hooks and Wait for the Prey's held traps are not drawn, so the
/// engine's rows (its hits a use, from rank 1 to the granted max) stand unchecked: known gaps.
const GAPS: [(&str, &[f32]); 2] = [
    (SPIN, &[18.5; 6]),
    (PREY, &[0.41, 0.61, 0.82, 1.02, 1.23, 1.43]),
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
fn the_landed_traps_hook_hits_the_dummy_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - 1.).abs() < 1e-3 && (base - 1.).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn betrayal_charges_the_c4_blast_as_the_engine_adds_it() {
    let ranks = [(C4, 5), (BETRAYAL, 3)];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!((sim - engine).abs() < 0.01, "sim {sim}, engine {engine}");
}

#[test]
fn the_spinning_and_held_traps_keep_their_engine_rows_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .flat_map(|&(node, pinned)| (1..).zip(pinned).map(move |(rank, &row)| (node, rank, row)))
        .filter_map(|(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = (sim - 1.).abs() < 1e-3 && (engine - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
