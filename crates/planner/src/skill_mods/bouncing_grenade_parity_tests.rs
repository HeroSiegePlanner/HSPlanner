//! The engine's dummy hits held to the game's as Bouncing Grenade's nodes play: the grenade's
//! landings and their blasts.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "bouncing_grenade";
const COAST: &str = "coast_to_coast";
/// The first landing's blast, 1.1 D.
const DRAWN: f32 = 1.1;
/// The engine's base adds its shrapnel, 0.31 hits of 1.3 D: a mean over 72 aims, while the
/// dummy straight ahead sees none of the six.
const MEAN: f32 = 1.5;
/// Ace Up Your Sleeve's second throw, Big Boy Bombs' and Heavy Weight's second blast and Fiery
/// Charge's molten ground are not drawn, so the engine's rows (its hits a use, from rank 1 to the
/// granted max) stand unchecked: known gaps.
const GAPS: [(&str, &[f32]); 4] = [
    (
        "ace_up_your_sleeve",
        &[1.56, 1.62, 1.68, 1.74, 1.8, 1.86, 1.92, 1.98],
    ),
    ("big_boy_bombs", &[2.7; 8]),
    ("heavy_weight", &[1.5, 2.7, 2.7, 2.7, 4., 4., 4., 4.]),
    ("fiery_charge", &[4.8; 6]),
];
/// Coast to Coast's 2 to 7 grenades as drawn, and the engine's fan table (+0.403 shrapnel a
/// grenade, its second blasts landing nearer): a known gap.
const COAST_SIM: [f32; 6] = [2.2, 4.6, 3.3, 7., 4.4, 7.];
const COAST_ENGINE: [f32; 6] = [4.2, 5.71, 6.11, 6.11, 6.11, 6.11];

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
    let gap = |line: &String| {
        line.starts_with(COAST) || GAPS.iter().any(|(node, _)| line.starts_with(node))
    };
    let wrong: Vec<_> = wrong.into_iter().filter(|line| !gap(line)).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_first_blast_hits_the_dummy_and_the_shrapnel_misses_it_a_known_gap() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - DRAWN).abs() < 1e-3 && (base - MEAN).abs() < 1e-3,
        "sim {sim}, engine {base}"
    );
}

#[test]
fn coast_to_coasts_fan_lands_fewer_hits_than_the_engines_table_a_known_gap() {
    let ranks = 1..=COAST_SIM.len() as u32;
    let rows: Vec<(f32, f32)> = ranks
        .map(|rank| (expected(&[(COAST, rank)]), engine(&[(COAST, rank)])))
        .collect();
    let pinned: Vec<(f32, f32)> = COAST_SIM.into_iter().zip(COAST_ENGINE).collect();
    let off = rows
        .iter()
        .zip(&pinned)
        .any(|(row, pin)| (row.0 - pin.0).abs() > 1e-3 || (row.1 - pin.1).abs() > 1e-3);
    assert!(!off, "{rows:?}");
}

#[test]
fn the_undrawn_nodes_keep_their_engine_rows_a_known_gap() {
    let off: Vec<String> = (GAPS.iter())
        .flat_map(|&(node, pinned)| (1..).zip(pinned).map(move |(rank, &row)| (node, rank, row)))
        .filter_map(|(node, rank, pinned)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let held = (sim - DRAWN).abs() < 1e-3 && (engine - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
