//! The engine's dummy hits held to the sim's as Pulsing Echo's bursts play.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "viking";
const SKILL: &str = "odins_fury";
const ECHO: &str = "pulsing_echo";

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
fn the_burst_hits_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    let engine = parity::engine_hits(CLASS, SKILL, &[]);
    assert!((engine - parity::expected(SKILL, &made(&[]))).abs() < 0.01);
}

#[test]
fn every_pulse_hits_the_dummy_and_the_engine_follows_each_rank() {
    let top = parity::nodes(CLASS, SKILL)
        .iter()
        .find(|n| n.id == ECHO)
        .map_or(0, |n| n.max_rank + parity::GRANTED);
    let mut wrong = Vec::new();
    for rank in 1..=top {
        let ranks = [(ECHO, rank)];
        let hits = parity::play(SKILL, &made(&ranks), 1).hits.len();
        let (sim, engine) = (
            parity::expected(SKILL, &made(&ranks)),
            parity::engine_hits(CLASS, SKILL, &ranks),
        );
        if hits != rank as usize + 1 || (sim - engine).abs() > 0.01 {
            wrong.push(format!(
                "rank {rank}: {hits} hits, sim {sim:.4}, engine {engine:.4}"
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
