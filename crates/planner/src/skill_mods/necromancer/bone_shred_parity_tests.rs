//! The engine's dummy hits held to the sim's as Bone Shred's nodes play: the fan, Orbiting
//! Remains' spiral, Osteochondroma's growth, Bone Spurs' second volley and the shards Skeletal
//! Split and Shattering Carcass make.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "bone_shred";
const ENDOCHONDRAL: &str = "endochondral_ossification";
const DISRUPTION: &str = "bone_disruption";
const OSTEO: &str = "osteochondroma";
const SPURS: &str = "bone_spurs";
const BOMB: &str = "bomb_of_bones";
const CARCASS: &str = "shattering_carcass";
const ORBITING: &str = "orbiting_remains";
const SPLIT: &str = "skeletal_split";
/// The nodes that change what a use lands, Bomb of Bones left to its gap.
const SHAPING: [&str; 7] = [
    ENDOCHONDRAL,
    DISRUPTION,
    OSTEO,
    SPURS,
    CARCASS,
    ORBITING,
    SPLIT,
];
/// The shaping nodes but Bone Spurs, whose second volley only repeats the first.
const GEOMETRY: [&str; 6] = [ENDOCHONDRAL, DISRUPTION, OSTEO, CARCASS, ORBITING, SPLIT];
/// Endochondral Ossification's even fans (n = 18 at r3, 28 at r5) aimed right: all four shards
/// within 7.5° of the aim meet the dummy; the engine holds the card's mean over the player's
/// azimuths, 2.9.
const EVEN_FANS: [u32; 2] = [3, 5];
const EVEN_DRAWN: f32 = 4.;
const EVEN_MEAN: f32 = 2.9;
/// Bomb of Bones aimed right lands 36 px above the dummy, its ring meeting it with one to five
/// of its shards; the engine holds the card's mean over the player's azimuths, 1 + 0.4 N.
const BOMB_DRAWN: [f32; 6] = [2., 3., 3., 4., 4., 6.];
const BOMB_MEAN: [f32; 6] = [3.4, 4.5, 5.8, 7., 8.1, 8.1];
/// Three geometry nodes together, whose pairs' rows only add up.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 3] = [
    (&[(ENDOCHONDRAL, 1), (CARCASS, 1), (SPLIT, 1)], 11., 9.),
    (
        &[
            (ENDOCHONDRAL, 1),
            (DISRUPTION, 1),
            (CARCASS, 1),
            (ORBITING, 1),
        ],
        12.,
        7.,
    ),
    (
        &[(DISRUPTION, 5), (CARCASS, 3), (ORBITING, 3), (SPLIT, 3)],
        6.,
        29.,
    ),
];

fn made(ranks: &[(&str, u32)], big: bool, again: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, big, again)
    })
}

/// The odds of `node`'s cast roll at its rank in `ranks`, none when it isn't learned.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, rank)| *id == node && *rank > 0);
    learned.map_or(0., |&(id, rank)| {
        parity::cast_odds(CLASS, SKILL, &[(id, rank)])
    })
}

/// Damage-weighted hits a use is expected to land, both cast rolls counted at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (big, again) = (odds(ranks, OSTEO), odds(ranks, SPURS));
    let outcomes = [
        (false, false, (1. - big) * (1. - again)),
        (true, false, big * (1. - again)),
        (false, true, (1. - big) * again),
        (true, true, big * again),
    ];
    let at = |&(b, a, p): &(bool, bool, f32)| {
        if p > 0. {
            p * parity::expected(SKILL, &made(ranks, b, a))
        } else {
            0.
        }
    };
    outcomes.iter().map(at).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Whether a set holds Bomb of Bones, an even fan or three geometry nodes.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let even = (ranks.iter()).any(|&(id, rank)| id == ENDOCHONDRAL && EVEN_FANS.contains(&rank));
    let geometry = ranks.iter().filter(|(id, _)| GEOMETRY.contains(id)).count();
    ranks.iter().any(|&(id, _)| id == BOMB) || even || geometry >= 3
}

#[test]
fn the_fan_its_shards_and_the_bomb_hit_as_they_are_made() {
    let hits = |ranks: &[(&str, u32)]| parity::play(SKILL, &made(ranks, false, false), 1).hits;
    assert_eq!(hits(&[]), [33]);
    assert_eq!(hits(&[(SPLIT, 1)]), [33, 35]);
    assert_eq!(hits(&[(CARCASS, 1)]), [33, 35]);
    assert_eq!(hits(&[(ORBITING, 1)]), [91]);
    assert_eq!(hits(&[(BOMB, 1)]), [40, 40]);
    let again = parity::play(SKILL, &made(&[(SPURS, 1)], false, true), 1).hits;
    assert_eq!(again, [33, 42]);
    assert!(near(engine(&[]), 1.), "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), ["bonerang"]);
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let even = EVEN_FANS.map(|rank| format!("{ENDOCHONDRAL} r{rank}:"));
    wrong.retain(|line| !line.starts_with(BOMB) && !even.iter().any(|e| line.starts_with(e)));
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
    pairs.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    assert_eq!(plain.len(), 25);
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn endochondrals_even_fans_meet_the_dummy_aiming_right_a_known_gap() {
    for rank in EVEN_FANS {
        let ranks = [(ENDOCHONDRAL, rank)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(
            near(sim, EVEN_DRAWN) && near(engine, EVEN_MEAN),
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn bomb_of_bones_lands_above_the_dummy_aiming_right_a_known_gap() {
    for rank in 1..=top(BOMB) {
        let ranks = [(BOMB, rank)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        let i = rank as usize - 1;
        assert!(
            near(sim, BOMB_DRAWN[i]) && near(engine, BOMB_MEAN[i]),
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn three_geometry_nodes_together_are_the_pairs_rows_added_up_a_known_gap() {
    let off: Vec<String> = GAPS
        .iter()
        .filter_map(|(ranks, sim, engine_hits)| {
            let (got, engine) = (expected(ranks), engine(ranks));
            let pinned = near(got, *sim) && near(engine, *engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
