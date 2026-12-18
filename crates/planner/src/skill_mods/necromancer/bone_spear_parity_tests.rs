//! The engine's dummy hits held to the sim's as Bone Spear's nodes play: the spear, Bone Nova's
//! nova, Bone Splinters' splinters, Plenty of Bone's fan and Raising Spirits' spirit.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "bone_spear";
const NOVA: &str = "bone_nova";
const SPLINTERS: &str = "bone_splinters";
const PLENTY: &str = "plenty_of_bone";
const SPIRITS: &str = "raising_spirits";
/// The nodes that change what a use lands, Plenty of Bone and Raising Spirits left to their gaps.
const SHAPING: [&str; 4] = ["bone_sling", "impaling_spine", NOVA, SPLINTERS];
/// Plenty of Bone aiming right: the spears start 8 px below the player (lengthdir_x for y), so
/// the one 8° above the aim meets the dummy too; the engine holds the mean over the player's
/// azimuths, 1.49 (1 aiming left, 2 aiming right).
const PLENTY_DRAWN: f32 = 2.;
const PLENTY_MEAN: f32 = 1.49;
/// Raising Spirits' 6r % blast: aiming right the spirit flies straight into the dummy; the
/// engine holds 80 % of it, the azimuths whose spirit finds the dummy within its 128 px search.
const SPIRIT_DRAWN: f32 = 0.06;
const SPIRIT_MEAN: f32 = 0.048;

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
fn the_spears_nova_and_splinters_hit_as_they_are_made() {
    let hits = |ranks: &[(&str, u32)]| parity::play(SKILL, &made(ranks), 1).hits;
    assert_eq!(hits(&[]), [8]);
    assert_eq!(hits(&[(NOVA, 1)]), [8, 9]);
    assert_eq!(hits(&[(SPLINTERS, 1)]), [8, 9, 9]);
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [NOVA]);
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !line.starts_with(PLENTY) && !line.starts_with(SPIRITS));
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
fn plenty_of_bones_upper_spear_meets_the_dummy_aiming_right_a_known_gap() {
    for rank in 1..=top(PLENTY) {
        let ranks = [(PLENTY, rank)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(
            (sim - PLENTY_DRAWN).abs() < 1e-3 && (engine - PLENTY_MEAN).abs() < 1e-3,
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn raising_spirits_blast_aiming_right_a_known_gap() {
    for rank in 1..=top(SPIRITS) {
        let ranks = [(SPIRITS, rank)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        let r = rank as f32;
        assert!(
            (sim - 1. - SPIRIT_DRAWN * r).abs() < 1e-3
                && (engine - 1. - SPIRIT_MEAN * r).abs() < 1e-3,
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}
