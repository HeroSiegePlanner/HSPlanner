//! The engine's dummy hits held to the game's as Bombardment's nodes play: the waves of bombs and
//! their blasts.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "bombardment";
const FUEL: &str = "solid_explosive_fuel";
const BASE: f32 = 5.;
/// Spikeballrdment's spiked bombs, Casual Bombing's close salvo, All Around Annihilation's ring,
/// Clusterbombing, Big Bo-ombing and ICBM are not drawn, so the engine's rows (its hits a use,
/// from rank 1 to the granted max) stand unchecked: known gaps.
const GAPS: [(&str, &[f32]); 6] = [
    (
        "spikeballrdment",
        &[5.1125, 5.45, 6.0125, 6.8, 7.8125, 9.05, 10.25, 11.],
    ),
    ("casual_bombing", &[0.; 5]),
    (
        "all_around_annihilation",
        &[2.72, 3.59, 4.62, 5.82, 7.21, 8.81],
    ),
    ("clusterbombing", &[1.; 6]),
    ("big_bo_ombing", &[7.8, 10.2, 11.3, 12., 13.6, 13.6]),
    ("icbm", &[6.25, 6.5, 6.75, 6.75, 6.75, 6.75]),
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
fn waves_two_and_three_drop_five_bombs_on_the_dummy() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - BASE).abs() < 1e-3 && (base - BASE).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn solid_explosive_fuels_bigger_blasts_reach_the_engines_hits() {
    let hits: Vec<f32> = (3..=5).map(|rank| expected(&[(FUEL, rank)])).collect();
    assert_eq!(hits, [8., 10., 11.]);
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
