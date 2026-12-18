//! The engine's dummy hits held to the sim's as Glorious Strike's nodes play: Valiant Combo's
//! swings and wave, the swing's size, Punisher's impales at its per-use odds and Javelin
//! Harbinger's javelins.
use super::swing;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::{Mods, Tree};
use crate::skill_sim::Spawn;

const CLASS: &str = "shield_lancer";
const SKILL: &str = "glorious_strike";
const SHAPING: [&str; 5] = [
    "jousting_master",
    "punisher",
    "unstoppable_piker",
    "javelin_harbinger",
    "valiant_combo",
];
const PUNISHER: &str = "punisher";

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Valiant Combo's wave carries only projEffects 1022, 103 and 104 (attackClasses
/// L0x1f5-L0x1f7), so only its four swings leave Punisher's impales and throw Javelin
/// Harbinger's javelins; the engine's hits_mult 5 multiplies them by all five hits.
const GAPS: [Gap; 8] = [
    (&[("punisher", 1), ("valiant_combo", 1)], 6.6, 7.0),
    (&[("punisher", 1), ("valiant_combo", 6)], 6.6, 7.0),
    (&[("punisher", 6), ("valiant_combo", 1)], 14.6, 17.0),
    (&[("punisher", 6), ("valiant_combo", 6)], 14.6, 17.0),
    (&[("javelin_harbinger", 1), ("valiant_combo", 1)], 5.48, 5.6),
    (&[("javelin_harbinger", 1), ("valiant_combo", 6)], 5.48, 5.6),
    (&[("javelin_harbinger", 6), ("valiant_combo", 1)], 7.88, 8.6),
    (&[("javelin_harbinger", 6), ("valiant_combo", 6)], 7.88, 8.6),
];

fn tree_of(mods: &Mods) -> Tree<'_> {
    Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    }
}

fn made(ranks: &[(&str, u32)], punishes: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    swing(base, &tree_of(&mods), punishes)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let chance = (tree_of(&mods).proc(PUNISHER, "area_of_effect")).map_or(0., |(chance, _)| chance);
    let at = |punishes: bool| parity::expected(SKILL, &made(ranks, punishes));
    let punished = if chance > 0. { chance * at(true) } else { 0. };
    (1. - chance) * at(false) + punished
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_strike_lands_once() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for &a in &SHAPING {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
