//! The engine's dummy hits held to the game's as Visceral Growl's nodes play: a lone growl takes
//! the dummy at 160 px twice, its 15-Step tick clearing between; Unleash the Metal's three take it
//! twice each; Echo in the Darkness leaves the growl on the player and its echoes reach on.
use super::apply;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "bard";
const SKILL: &str = "visceral_growl";

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    apply(
        &crate::skill_sim::skill(SKILL).expect("skill motion").spawn,
        &tree,
    )
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

#[test]
fn a_lone_growl_takes_the_dummy_twice() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
}

#[test]
fn unleash_the_metals_three_growls_take_it_twice_each() {
    let ranks = [("unleash_the_metal", 1)];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(
        near(sim, 6.) && near(engine, 6.),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
