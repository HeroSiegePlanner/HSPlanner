//! The engine's dummy hits held to the game's as Pyro Technician's nodes play: the nova takes the
//! dummy once, Circle of Burning's novas all land on it on one roll, Traveling Pyre's pack hits it
//! once and Burning Surface's ground ticks every 21 Steps while it lasts.
use super::apply;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "bard";
pub(super) const SKILL: &str = "pyro_technician";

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
fn the_nova_takes_the_dummy_once() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
}

#[test]
fn burning_surfaces_ground_ticks_four_times_at_rank_one() {
    // 69 Steps from age 1: ticks at ages 3, 24, 45 and 66, each 40 %.
    let sim = expected(&[("burning_surface", 1)]);
    assert!(near(sim, 1. + 4. * 0.4), "{sim}");
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
