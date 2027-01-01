//! The engine's dummy hits held to the game's as The Big Boom's nodes play: the lobbed bomb's
//! blast and its shreds.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marauder";
const SKILL: &str = "the_big_boom";
/// The blast and the two shreds of the drawn flights that land on the dummy.
const DRAWN: f32 = 3.;
/// The engine's mean: the blast and 11 of the 12 shred flights for each of the two shreds thrown
/// toward the dummy.
const MEAN: f32 = 2.8;
/// Even Bigger Bo-om's bigger bomb (a mean over the shreds' random flights), Double Charges'
/// second bounce, the rolling Molten Ground, Crashboom's ring of bombs and Molten Boom's trails are
/// not drawn, so the engine's rows (its hits a use, from rank 1 to the granted max) stand
/// unchecked: known gaps.
const GAPS: [(&str, &[f32]); 5] = [
    (
        "even_bigger_bo_om",
        &[2.8, 2.9, 3.1, 3.2, 3.4, 3.6, 3.7, 3.8],
    ),
    ("double_charges", &[1.; 8]),
    (
        "rollin_rollin_rollin",
        &[5.2, 7.6, 10., 12.4, 14.8, 17.2, 19.6, 22.],
    ),
    ("crashboom", &[0.75, 1.5, 4.5, 6., 11.25, 11.25]),
    ("molten_boom", &[9.7, 12., 14.3, 16.6, 18.9, 21.2]),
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
fn the_blast_and_the_shreds_falling_toward_the_dummy_hit_it() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - DRAWN).abs() < 1e-3 && (base - MEAN).abs() < 1e-3,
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
            let held = (sim - DRAWN).abs() < 1e-3 && (engine - pinned).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
