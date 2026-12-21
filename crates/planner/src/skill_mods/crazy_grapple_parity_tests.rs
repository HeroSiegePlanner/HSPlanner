//! The engine's dummy hits held to the game's as Crazy Grapple's nodes play: the ball lobbed onto
//! the cursor and the burst it lands as.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "crazy_grapple";
const BASE: f32 = 2.;
/// In Flames' flames, Thorns of Sorrow's thorns, Cannonade Grapple's bombs, Arena Master's
/// orbiting ball and Explosive Grapple's landing blast are not drawn, so the engine's rows (its
/// hits a use, from rank 1 to the granted max) stand unchecked: known gaps.
const GAPS: [(&str, &[f32]); 5] = [
    ("in_flames", &[4., 6., 8., 10., 12., 14.]),
    ("thorns_of_sorrow", &[5.; 6]),
    ("cannonade_grapple", &[2., 3., 4., 4., 4., 4.]),
    ("arena_master", &[1., 1., 0., 1., 1., 1.]),
    ("explosive_grapple", &[3.; 6]),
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
fn the_ball_and_the_burst_it_lands_as_hit_the_dummy_once_each() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - BASE).abs() < 1e-3 && (base - BASE).abs() < 1e-3,
        "sim {sim}, engine {base}"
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
