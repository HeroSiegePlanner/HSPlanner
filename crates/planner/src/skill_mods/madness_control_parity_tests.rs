//! The engine's dummy hits held to the game's as Madness Control's nodes play: the hook, the
//! dropped bomb's blast and its shreds.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "madness_control";
const SURGING: &str = "surging_madness";
const BASE: f32 = 6.;
/// Ground Zero's bigger bomb (the engine's mean over the shreds' random flights, which one drawn
/// flight cannot follow), Boom Boom BOOM's bomb on the hooked enemy and Area Control's bomb at the
/// cursor are not drawn, so the engine's rows (its hits a use, from rank 1 to the granted max)
/// stand unchecked: known gaps.
const GAPS: [(&str, &[f32]); 3] = [
    ("ground_zero", &[6.5, 7., 7.5, 7.5, 7.5, 7.5, 7.5, 7.5]),
    (
        "boom_boom_boom",
        &[6.09, 6.18, 6.27, 6.36, 6.45, 6.54, 6.63, 6.72],
    ),
    ("area_control", &[6.8, 7.8, 8., 8., 8., 8.]),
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
fn the_hook_the_blast_and_four_of_six_shreds_hit_the_dummy_in_the_bombs_zone() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - BASE).abs() < 1e-3 && (base - BASE).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn surging_madness_grows_the_bombs_five_hits_as_the_engine_does() {
    let ranks = [(SURGING, 3)];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(
        (sim - 12.).abs() < 1e-3 && (engine - 12.).abs() < 1e-3,
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn the_undrawn_nodes_keep_their_engine_rows_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .flat_map(|&(node, pinned)| (1..).zip(pinned).map(move |(rank, &row)| (node, rank, row)))
        .filter_map(|(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = (sim - BASE).abs() < 1e-3 && (engine - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
