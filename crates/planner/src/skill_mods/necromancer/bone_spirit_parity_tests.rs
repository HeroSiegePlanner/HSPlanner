//! The engine's dummy hits held to the sim's as Bone Spirit's nodes play: the spirit's blast, its
//! shreds and Ghouls of Agony's ghoul.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "bone_spirit";
const GHOULS: &str = "ghouls_of_agony";
const FESTIVAL: &str = "spirit_festival";
/// The nodes that change what a use makes.
const SHAPING: [&str; 4] = ["divide_soul", "furnace_of_souls", GHOULS, "life_infusion"];
/// Spirit Festival's spirits rise from Meat Bomb's corpses near the player, which the sim's scene
/// lacks: the engine adds their 1.02 / 1.18 / 1.38 hits a use from rank 1, a known gap.
const FESTIVAL_ENGINE: [f32; 3] = [1.02, 1.18, 1.38];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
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

#[test]
fn the_spirit_meets_the_dummy_and_its_shred_and_blast_hit() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [32, 34]);
    assert!((engine(&[]) - 2.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn every_shred_turns_back_onto_the_dummy() {
    let timeline = parity::play(SKILL, &made(&[("divide_soul", 3)]), 1);
    assert_eq!(timeline.hits, [32, 32, 32, 33, 34]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [GHOULS, FESTIVAL]);
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !line.starts_with(FESTIVAL));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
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
fn spirit_festivals_corpses_are_not_in_the_scene_a_known_gap() {
    for (rank, more) in (1..).zip(FESTIVAL_ENGINE) {
        let ranks = [(FESTIVAL, rank)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(
            (sim - 2.).abs() < 1e-3 && (engine - 2. - more).abs() < 1e-3,
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}
