//! The engine's dummy hits held to the sim's as Zeal's Blood Ripple plays.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "viking";
const SKILL: &str = "zeal";
const RIPPLE: &str = "blood_ripple";

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

#[test]
fn the_swing_hits_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    let engine = parity::engine_hits(CLASS, SKILL, &[]);
    assert!((engine - parity::expected(SKILL, &made(&[]))).abs() < 0.01);
}

#[test]
fn each_ripple_lands_on_the_dummy_as_the_engine_counts_it_at_every_rank() {
    for rank in 1..=3 + parity::GRANTED {
        let ranks = [(RIPPLE, rank)];
        let sim = parity::expected(SKILL, &made(&ranks));
        let engine = parity::engine_hits(CLASS, SKILL, &ranks);
        assert!(
            (sim - engine).abs() < 0.01,
            "rank {rank}: sim {sim}, engine {engine}"
        );
    }
}
