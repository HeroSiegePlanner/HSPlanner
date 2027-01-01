//! The engine's dummy hits held to the sim's as Explosive Kunai's nodes play: the kunai on the
//! dummy and the explosion it leaves, whose shrapnel share its hit map; Penetration Volley's fan
//! and explosions, piercing kunai, the size nodes, Chainsplosions' chain, Split Up and
//! Doubleforking ending a piercing kunai, and Doubleblast's pulse at its odds.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "explosive_kunai";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "doubleblast",
    "penetration_volley",
    "little_slicers",
    "chainsplosions",
    "doubleforking_kunai",
    "split_up",
    "willful_sacrifice",
    "packed_up_kunai",
    "first_is_best",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Penetration Volley: at rank 3 and up the outer kunai, 24° off, land far past the dummy and one
/// shrapnel kunai of each flies back into it; a size node lets the kunai 8° off on the dummy's
/// other side reach it too, and Willful Sacrifice moves where the outer ones land. Doubleblast
/// pulses Penetration Volley's explosion on each kunai that hits, where the engine adds one pulse a
/// throw; Little Slicers with it keeps its explosions, where the engine counts one hit a kunai.
/// Little Slicers alone: at ranks 3 and 4, or with Willful Sacrifice, the kunai lands 470-520 px
/// out and its shrapnel thrown straight back lands on the dummy, its explosion hitting it; a
/// piercing kunai's own explosion, and Doubleblast's pulse of it, go off far past the dummy.
/// Chainsplosions: the chain hits 1 + (2r + 1)/3 times as the engine counts, but leaves no
/// explosions, as only Penetration Volley's [498] makes one at each of its hits; the chain,
/// Doubleforking's copies and a Split Up roll end a piercing kunai on the dummy, its explosion
/// there too. Split Up's copies carry the kunai's hit map, and a kunai that stops on the dummy
/// explodes there anyway, where the engine adds its copies as hits.
const GAPS: [Gap; 98] = [
    (&[("penetration_volley", 3)], 6.0, 4.0),
    (&[("penetration_volley", 4)], 6.0, 4.0),
    (&[("penetration_volley", 5)], 6.0, 4.0),
    (&[("penetration_volley", 6)], 6.0, 4.0),
    (&[("little_slicers", 3)], 2.0, 1.0),
    (&[("little_slicers", 4)], 2.0, 1.0),
    (&[("chainsplosions", 1)], 4.0, 6.0),
    (&[("chainsplosions", 2)], 4.0, 8.0),
    (&[("chainsplosions", 3)], 5.0, 11.0),
    (&[("chainsplosions", 4)], 6.0, 14.0),
    (&[("chainsplosions", 5)], 6.0, 16.0),
    (&[("chainsplosions", 6)], 7.0, 19.0),
    (&[("split_up", 4)], 2.0, 2.5),
    (&[("split_up", 5)], 2.0, 3.0),
    (&[("split_up", 6)], 2.0, 3.0),
    (&[("doubleblast", 1), ("penetration_volley", 1)], 4.08, 4.04),
    (&[("doubleblast", 1), ("penetration_volley", 6)], 6.08, 4.04),
    (&[("doubleblast", 8), ("penetration_volley", 1)], 4.64, 4.32),
    (&[("doubleblast", 8), ("penetration_volley", 6)], 6.64, 4.32),
    (&[("doubleblast", 1), ("little_slicers", 1)], 1.0, 1.04),
    (&[("doubleblast", 1), ("little_slicers", 6)], 1.0, 1.04),
    (&[("doubleblast", 8), ("little_slicers", 1)], 1.0, 1.32),
    (&[("doubleblast", 8), ("little_slicers", 6)], 1.0, 1.32),
    (&[("doubleblast", 1), ("chainsplosions", 1)], 4.04, 6.04),
    (&[("doubleblast", 1), ("chainsplosions", 6)], 7.04, 19.04),
    (&[("doubleblast", 8), ("chainsplosions", 1)], 4.32, 6.32),
    (&[("doubleblast", 8), ("chainsplosions", 6)], 7.32, 19.32),
    (&[("doubleblast", 1), ("split_up", 6)], 2.04, 3.04),
    (&[("doubleblast", 8), ("split_up", 6)], 2.32, 3.32),
    (
        &[("penetration_volley", 1), ("little_slicers", 1)],
        4.0,
        3.0,
    ),
    (
        &[("penetration_volley", 1), ("little_slicers", 6)],
        4.0,
        3.0,
    ),
    (
        &[("penetration_volley", 6), ("little_slicers", 1)],
        4.0,
        3.0,
    ),
    (
        &[("penetration_volley", 6), ("little_slicers", 6)],
        4.0,
        3.0,
    ),
    (
        &[("penetration_volley", 1), ("chainsplosions", 1)],
        14.0,
        8.0,
    ),
    (
        &[("penetration_volley", 1), ("chainsplosions", 6)],
        26.0,
        21.0,
    ),
    (
        &[("penetration_volley", 6), ("chainsplosions", 1)],
        16.0,
        8.0,
    ),
    (
        &[("penetration_volley", 6), ("chainsplosions", 6)],
        28.0,
        21.0,
    ),
    (
        &[("penetration_volley", 1), ("doubleforking_kunai", 1)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 1), ("doubleforking_kunai", 6)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 6), ("doubleforking_kunai", 1)],
        8.0,
        4.0,
    ),
    (
        &[("penetration_volley", 6), ("doubleforking_kunai", 6)],
        8.0,
        4.0,
    ),
    (&[("penetration_volley", 1), ("split_up", 1)], 4.16, 4.0),
    (&[("penetration_volley", 1), ("split_up", 6)], 4.96, 5.0),
    (&[("penetration_volley", 6), ("split_up", 1)], 6.16, 4.0),
    (&[("penetration_volley", 6), ("split_up", 6)], 6.96, 5.0),
    (
        &[("penetration_volley", 1), ("willful_sacrifice", 1)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 1), ("willful_sacrifice", 5)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 6), ("willful_sacrifice", 1)],
        10.0,
        4.0,
    ),
    (
        &[("penetration_volley", 6), ("willful_sacrifice", 5)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 1), ("packed_up_kunai", 1)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 1), ("packed_up_kunai", 8)],
        6.0,
        4.0,
    ),
    (
        &[("penetration_volley", 6), ("packed_up_kunai", 1)],
        8.0,
        4.0,
    ),
    (
        &[("penetration_volley", 6), ("packed_up_kunai", 8)],
        8.0,
        4.0,
    ),
    (&[("penetration_volley", 1), ("first_is_best", 1)], 6.0, 4.0),
    (&[("penetration_volley", 1), ("first_is_best", 8)], 6.0, 4.0),
    (&[("penetration_volley", 6), ("first_is_best", 1)], 8.0, 4.0),
    (&[("penetration_volley", 6), ("first_is_best", 8)], 8.0, 4.0),
    (&[("little_slicers", 1), ("chainsplosions", 1)], 4.0, 5.0),
    (&[("little_slicers", 1), ("chainsplosions", 6)], 7.0, 18.0),
    (&[("little_slicers", 6), ("chainsplosions", 1)], 4.0, 5.0),
    (&[("little_slicers", 6), ("chainsplosions", 6)], 7.0, 18.0),
    (
        &[("little_slicers", 1), ("doubleforking_kunai", 1)],
        2.0,
        1.0,
    ),
    (
        &[("little_slicers", 1), ("doubleforking_kunai", 6)],
        2.0,
        1.0,
    ),
    (
        &[("little_slicers", 6), ("doubleforking_kunai", 1)],
        2.0,
        1.0,
    ),
    (
        &[("little_slicers", 6), ("doubleforking_kunai", 6)],
        2.0,
        1.0,
    ),
    (&[("little_slicers", 1), ("split_up", 1)], 1.08, 1.0),
    (&[("little_slicers", 1), ("split_up", 6)], 1.48, 1.0),
    (&[("little_slicers", 6), ("split_up", 1)], 1.08, 1.0),
    (&[("little_slicers", 6), ("split_up", 6)], 1.48, 1.0),
    (&[("little_slicers", 1), ("willful_sacrifice", 1)], 2.0, 1.0),
    (
        &[("chainsplosions", 1), ("doubleforking_kunai", 1)],
        4.0,
        6.0,
    ),
    (
        &[("chainsplosions", 1), ("doubleforking_kunai", 6)],
        4.0,
        6.0,
    ),
    (
        &[("chainsplosions", 6), ("doubleforking_kunai", 1)],
        7.0,
        19.0,
    ),
    (
        &[("chainsplosions", 6), ("doubleforking_kunai", 6)],
        7.0,
        19.0,
    ),
    (&[("chainsplosions", 1), ("split_up", 1)], 4.0, 6.0),
    (&[("chainsplosions", 1), ("split_up", 6)], 4.0, 7.0),
    (&[("chainsplosions", 6), ("split_up", 1)], 7.0, 19.0),
    (&[("chainsplosions", 6), ("split_up", 6)], 7.0, 20.0),
    (&[("chainsplosions", 1), ("willful_sacrifice", 1)], 4.0, 6.0),
    (&[("chainsplosions", 1), ("willful_sacrifice", 5)], 4.0, 6.0),
    (
        &[("chainsplosions", 6), ("willful_sacrifice", 1)],
        7.0,
        19.0,
    ),
    (
        &[("chainsplosions", 6), ("willful_sacrifice", 5)],
        7.0,
        19.0,
    ),
    (&[("chainsplosions", 1), ("packed_up_kunai", 1)], 4.0, 6.0),
    (&[("chainsplosions", 1), ("packed_up_kunai", 8)], 4.0, 6.0),
    (&[("chainsplosions", 6), ("packed_up_kunai", 1)], 7.0, 19.0),
    (&[("chainsplosions", 6), ("packed_up_kunai", 8)], 7.0, 19.0),
    (&[("chainsplosions", 1), ("first_is_best", 1)], 4.0, 6.0),
    (&[("chainsplosions", 1), ("first_is_best", 8)], 4.0, 6.0),
    (&[("chainsplosions", 6), ("first_is_best", 1)], 7.0, 19.0),
    (&[("chainsplosions", 6), ("first_is_best", 8)], 7.0, 19.0),
    (&[("doubleforking_kunai", 1), ("split_up", 6)], 2.0, 3.0),
    (&[("doubleforking_kunai", 6), ("split_up", 6)], 2.0, 3.0),
    (&[("split_up", 6), ("willful_sacrifice", 1)], 2.0, 3.0),
    (&[("split_up", 6), ("willful_sacrifice", 5)], 2.0, 3.0),
    (&[("split_up", 6), ("packed_up_kunai", 1)], 2.0, 3.0),
    (&[("split_up", 6), ("packed_up_kunai", 8)], 2.0, 3.0),
    (&[("split_up", 6), ("first_is_best", 1)], 2.0, 3.0),
    (&[("split_up", 6), ("first_is_best", 8)], 2.0, 3.0),
];

fn made(ranks: &[(&str, u32)], pulsing: bool, split: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, pulsing, &|_| split)
    })
}

/// The chance of `node`'s roll among `ranks`, 0 if it is not learned.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned: Vec<(&str, u32)> = ranks
        .iter()
        .filter(|(id, _)| *id == node)
        .copied()
        .collect();
    parity::cast_odds(CLASS, SKILL, &learned)
}

/// Each kunai on its own, so a full volley's shrapnel stays under the sim's object cap; at the
/// odds of Doubleblast's roll a throw and Split Up's a kunai.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (pulse, split) = (odds(ranks, "doubleblast"), odds(ranks, "split_up"));
    let at = |pulsing, split| {
        let made = made(ranks, pulsing, split);
        let alone = |spawn: &Spawn| parity::expected(SKILL, std::slice::from_ref(spawn));
        made.iter().map(alone).sum::<f32>()
    };
    let mixed = |pulsing| at(pulsing, false) + split * (at(pulsing, true) - at(pulsing, false));
    mixed(false) + pulse * (mixed(true) - mixed(false))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_kunai_and_its_explosion_hit() {
    let hits = parity::play(SKILL, &made(&[], false, false), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for &a in &SHAPING {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
