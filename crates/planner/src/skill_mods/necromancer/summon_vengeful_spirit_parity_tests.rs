//! The engine's dummy hits held to the sim's as Summon Vengeful Spirit's nodes play: one spirit's
//! chain, Forking Bolts' second chain, Critical Wrath's return hit, Vacuuming Apparation's vortex,
//! Contaminated Spirit's green chain and nova ring and Vengeful Poltergeist's bone spirit and
//! tornado.
use super::{BONE, CHAIN, FORK, GREEN, NOVA, RETURN, Rolls, TORNADO, VORTEX, rolled};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "summon_vengeful_spirit";
const FORKING: &str = "forking_bolts";
const WRATH: &str = "critical_wrath";
const VACUUM: &str = "vacuuming_apparation";
const CONTAMINATED: &str = "contaminated_spirit";
const POLTERGEIST: &str = "vengeful_poltergeist";
/// projEffect 479, 481 and contaminatedChance a rank.
const FORK_PER_RANK: f32 = 0.03;
const VACUUM_PER_RANK: f32 = 0.02;
const NOVA_PER_RANK: f32 = 0.1;
/// The nodes that change what an attack lands.
const SHAPING: [&str; 5] = [FORKING, WRATH, VACUUM, CONTAMINATED, POLTERGEIST];

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    ranks.iter().find(|(id, _)| *id == node).map_or(0, |r| r.1)
}

/// A node's highest rank with the ranks gear can grant past it.
fn top(node: &str) -> u32 {
    let nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .filter(|n| n.id == node)
        .map(|n| n.max_rank + parity::GRANTED)
        .sum()
}

fn made(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, rolls)
    })
}

fn sure(ranks: &[(&str, u32)], rolls: Rolls) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks, rolls), 1))
}

/// Damage-weighted hits an attack is expected to land, each roll at its odds; the vortex needs
/// both of its rolls.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let fork = FORK_PER_RANK * rank(ranks, FORKING) as f32;
    let vortex = (VACUUM_PER_RANK * rank(ranks, VACUUM) as f32).powi(2);
    let novas = NOVA_PER_RANK * rank(ranks, CONTAMINATED) as f32;
    let odds = [fork, vortex, novas];
    let at = |set: usize| {
        let came = |i: usize| set & (1 << i) != 0;
        let chance: f32 = (0..odds.len())
            .map(|i| if came(i) { odds[i] } else { 1. - odds[i] })
            .product();
        let rolls = Rolls {
            fork: came(0),
            vortex: came(1),
            novas: came(2),
        };
        if chance > 0. {
            chance * sure(ranks, rolls)
        } else {
            0.
        }
    };
    (0..1 << odds.len()).map(at).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

const FORKED: Rolls = Rolls {
    fork: true,
    vortex: false,
    novas: false,
};
const VORTEX_ROLLS: Rolls = Rolls {
    fork: false,
    vortex: true,
    novas: false,
};
const NOVAS: Rolls = Rolls {
    fork: false,
    vortex: false,
    novas: true,
};

#[test]
fn a_spirits_chain_strikes_the_dummy_once() {
    let once = sure(&[], Rolls::default());
    assert!(near(once, 1.), "{once}");
    assert!(near(engine(&[]), 1.), "engine {}", engine(&[]));
}

#[test]
fn a_fork_strikes_again_but_the_green_chain_never_forks() {
    assert!(near(sure(&[(FORKING, 1)], FORKED), 2.));
    let ranks = [(FORKING, 1), (CONTAMINATED, 1)];
    let made = made(&ranks, FORKED);
    assert!(made.iter().all(|s| s.object != FORK && s.object != CHAIN));
    assert_eq!(made.iter().filter(|s| s.object == GREEN).count(), 1);
}

#[test]
fn critical_wrath_returns_the_hit_times_one_and_three_quarters_a_rank() {
    let made = made(&[(WRATH, 5)], Rolls::default());
    let back = made.iter().find(|s| s.object == RETURN).expect("a return");
    assert!(back.share.is_some_and(|share| near(share, 4.75)));
    assert!(near(sure(&[(WRATH, 5)], Rolls::default()), 5.75));
}

#[test]
fn the_vortex_deals_a_quarter_every_half_second_for_two_and_a_half() {
    assert!(
        made(&[(VACUUM, 5)], Rolls::default())
            .iter()
            .all(|s| s.object != VORTEX)
    );
    // The chain and five vortex ticks: 2 s and the fade that follows it.
    assert!(near(sure(&[(VACUUM, 5)], VORTEX_ROLLS), 1. + 5. * 0.25));
}

#[test]
fn every_nova_of_the_ring_strikes_the_dummy_it_starts_on() {
    let made = made(&[(CONTAMINATED, 1)], NOVAS);
    assert_eq!(made.iter().filter(|s| s.object == NOVA).count(), 12);
    assert!(near(sure(&[(CONTAMINATED, 1)], NOVAS), 13.));
}

#[test]
fn the_poltergeist_adds_a_blast_three_shreds_and_a_tornado() {
    let made = made(&[(POLTERGEIST, 1)], Rolls::default());
    let bone = made
        .iter()
        .find(|s| s.object == BONE)
        .expect("a bone spirit");
    assert_eq!(bone.on_end.len(), 4);
    assert!(made.iter().any(|s| s.object == TORNADO));
    assert!(near(
        sure(&[(POLTERGEIST, 1)], Rolls::default()),
        1. + 5. * 0.45
    ));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_attack() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn every_set_of_three_shaping_nodes_follows_the_sim() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
