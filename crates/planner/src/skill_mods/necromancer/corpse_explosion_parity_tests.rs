//! The engine's dummy hits held to the sim's as Corpse Explosion's nodes play: the explosion on
//! Meat Bomb's corpse, Assured Passing's pulse, Lich's Command's fire and Devouring Aura's aura.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "corpse_explosion";
const VOLATILE: &str = "volatile_magic";
const ASSURED: &str = "assured_passing";
const DEVOURING: &str = "devouring_aura";
const LICH: &str = "lichs_command";
/// The nodes that change what a use lands.
const SHAPING: [&str; 4] = [VOLATILE, ASSURED, DEVOURING, LICH];
/// Volatile Magic under r3 aimed right: the corpse lies 56.6 px from the dummy, past a 1.25
/// explosion's reach and inside a 1.4375 one's; the engine holds the card's means over the
/// player's azimuths.
const DRAWN: [f32; 3] = [0., 1., 1.];
const MEANS: [f32; 3] = [0.35, 0.52, 0.71];
const PULSE: f32 = 0.02;
/// Lich's Command's fire aimed right, by rank: maxScale 0.66 × (1 + 25r %) meets the dummy from
/// r2 and with a fourth tick from r4; the engine holds the card's mean, 2.2 at every rank.
const FIRE_DRAWN: [f32; 6] = [0., 3., 3., 4., 4., 4.];
const FIRE_MEAN: f32 = 2.2;
/// The sets of three or more shaping nodes out of the azimuth means: those with Devouring Aura.
const PLAIN: usize = 8;

fn made(ranks: &[(&str, u32)], pulse: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, pulse)
    })
}

/// Damage-weighted hits a use is expected to land, Assured Passing's cast roll at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let at = |pulse| parity::expected(SKILL, &made(ranks, pulse));
    let learned = ranks.iter().find(|(id, rank)| *id == ASSURED && *rank > 0);
    let odds = learned.map_or(0., |&(id, rank)| {
        parity::cast_odds(CLASS, SKILL, &[(id, rank)])
    });
    at(false) + odds * (at(true) - at(false))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    let learned = ranks.iter().find(|(id, _)| *id == node);
    learned.map_or(0, |&(_, rank)| rank)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Whether the engine holds a mean over the player's azimuths for the set: the fire, or the
/// explosion under Volatile Magic r3, unless Devouring Aura leaves neither.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let shown = rank(ranks, LICH) > 0 || rank(ranks, VOLATILE) < 3;
    rank(ranks, DEVOURING) == 0 && shown
}

/// Every shaping node alone and every pair of them, at every rank.
fn singles_and_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets: Vec<Vec<(&str, u32)>> = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        sets.extend((1..=top(a)).map(|ra| vec![(a, ra)]));
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            sets.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    sets
}

#[test]
fn the_corpse_explodes_right_of_where_the_bomb_lands() {
    let hits = |ranks: &[(&str, u32)], pulse| parity::play(SKILL, &made(ranks, pulse), 1).hits;
    assert!(hits(&[], false).is_empty());
    assert_eq!(hits(&[(VOLATILE, 1)], false), [4]);
    assert_eq!(hits(&[(VOLATILE, 1)], true), [4, 13]);
    assert_eq!(hits(&[(LICH, 3)], true), [2, 65, 125]);
    assert_eq!(hits(&[(LICH, 4)], false), [2, 65, 125, 185]);
    assert!(made(&[(DEVOURING, 1), (VOLATILE, 5)], true).is_empty());
    assert!(near(engine(&[]), 0.35), "engine {}", engine(&[]));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use_but_the_azimuth_means() {
    let mut sets = singles_and_pairs();
    sets.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_azimuth_means() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    assert_eq!(plain.len(), PLAIN);
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_explosion_aimed_right_under_volatile_magic_r3_a_known_gap() {
    for volatile in 0..3 {
        for assured in 0..=top(ASSURED) {
            let ranks = [(VOLATILE, volatile), (ASSURED, assured)];
            let more = 1. + PULSE * assured as f32;
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            let i = volatile as usize;
            assert!(
                near(sim, DRAWN[i] * more) && near(engine, MEANS[i] * more),
                "{ranks:?}: sim {sim}, engine {engine}"
            );
        }
    }
}

#[test]
fn lichs_commands_fire_aimed_right_a_known_gap() {
    for lich in 1..=top(LICH) {
        for assured in 0..=top(ASSURED) {
            let ranks = [(LICH, lich), (ASSURED, assured)];
            let (sim, engine) = (expected(&ranks), engine(&ranks));
            assert!(
                near(sim, FIRE_DRAWN[lich as usize - 1]) && near(engine, FIRE_MEAN),
                "{ranks:?}: sim {sim}, engine {engine}"
            );
        }
    }
}
