//! The engine's dummy hits held to the game's as Headbanger's nodes play. Every attack's swing
//! lands on the dummy, the headbang's disc as the whip; Hair Tornado's tornado flies through it
//! once with every attack.
use super::{CASTS, apply};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "bard";
const SKILL: &str = "headbanger";

/// The `cast`-th use with `mods`.
fn made_over(mods: &Mods, cast: u64) -> Vec<Spawn> {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast,
    };
    apply(
        &crate::skill_sim::skill(SKILL).expect("skill motion").spawn,
        &tree,
    )
}

pub(super) fn made(ranks: &[(&str, u32)], cast: u64) -> Vec<Spawn> {
    made_over(&parity::mods(SKILL, ranks), cast)
}

/// Damage-weighted hits a use lands, over a whole turn of the attack counter.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let turn = (0..CASTS).map(|cast| parity::expected(SKILL, &made(ranks, cast)));
    turn.sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

#[test]
fn every_attack_lands_its_swing_on_the_dummy() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let headbangs = parity::expected(SKILL, &made(&[], CASTS - 1));
    assert!(near(headbangs, 1.), "headbang {headbangs}");
}

#[test]
fn the_tornado_hits_once_with_every_attack() {
    for ranks in [
        &[("hair_tornado", 1)][..],
        &[("hair_tornado", 1), ("hair_whipper", 1)],
    ] {
        let (sim, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(sim, 2.) && near(engine, 2.),
            "{ranks:?}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
