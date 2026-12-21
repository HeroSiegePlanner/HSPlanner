//! The engine's dummy hits held to the sim's as Shield Slam's nodes play: the throws and the
//! quake that replace the swing, their size, Violent Bash's area at its per-use odds and Rogue
//! Shield's orbit.
use super::slam;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::{Mods, Tree};
use crate::skill_sim::Spawn;

const CLASS: &str = "shield_lancer";
const SKILL: &str = "shield_slam";
const SHAPING: [&str; 6] = [
    "field_coverage",
    "violent_bash",
    "rogue_shield",
    "groundquake_bulwark",
    "knights_templar",
    "captain_tarethiel",
];
const VIOLENT: &str = "violent_bash";

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Captain Tarethiel's, Knights Templar's and Groundquake Bulwark's branches each replace the
/// swing, in that order (TalentsShieldLancer L0x290-L0x2dc): the engine keeps the swing and adds
/// their hits on top. Knights Templar's shield crosses the dummy 64 px out once on its way to
/// landing some 190 px out, where the engine's 2 hits are the card's landing on a dummy 160 px
/// out. Rogue Shield's 64 px circle crosses that dummy on each of its 4 laps; the engine's card
/// dummy, 160 px out, is beyond it, so the engine counts none.
const GAPS: [Gap; 68] = [
    (&[("rogue_shield", 1)], 1.036, 1.0),
    (&[("rogue_shield", 2)], 1.144, 1.0),
    (&[("rogue_shield", 3)], 1.324, 1.0),
    (&[("rogue_shield", 4)], 1.576, 1.0),
    (&[("rogue_shield", 5)], 1.9, 1.0),
    (&[("rogue_shield", 6)], 2.296, 1.0),
    (&[("rogue_shield", 7)], 2.764, 1.0),
    (&[("rogue_shield", 8)], 3.304, 1.0),
    (&[("groundquake_bulwark", 1)], 6.0, 7.0),
    (&[("groundquake_bulwark", 2)], 6.0, 7.0),
    (&[("groundquake_bulwark", 3)], 6.0, 7.0),
    (&[("groundquake_bulwark", 4)], 6.0, 7.0),
    (&[("groundquake_bulwark", 5)], 6.0, 7.0),
    (&[("groundquake_bulwark", 6)], 6.0, 7.0),
    (&[("knights_templar", 1)], 1.0, 3.0),
    (&[("knights_templar", 2)], 1.0, 3.0),
    (&[("knights_templar", 3)], 1.0, 3.0),
    (&[("knights_templar", 4)], 1.0, 3.0),
    (&[("knights_templar", 5)], 1.0, 3.0),
    (&[("knights_templar", 6)], 1.0, 3.0),
    (&[("field_coverage", 1), ("rogue_shield", 1)], 1.036, 1.0),
    (&[("field_coverage", 1), ("rogue_shield", 8)], 3.304, 1.0),
    (&[("field_coverage", 5), ("rogue_shield", 1)], 1.036, 1.0),
    (&[("field_coverage", 5), ("rogue_shield", 8)], 3.304, 1.0),
    (
        &[("field_coverage", 1), ("groundquake_bulwark", 1)],
        6.0,
        7.0,
    ),
    (
        &[("field_coverage", 1), ("groundquake_bulwark", 6)],
        6.0,
        7.0,
    ),
    (
        &[("field_coverage", 5), ("groundquake_bulwark", 1)],
        6.0,
        7.0,
    ),
    (
        &[("field_coverage", 5), ("groundquake_bulwark", 6)],
        6.0,
        7.0,
    ),
    (&[("field_coverage", 1), ("knights_templar", 1)], 1.0, 3.0),
    (&[("field_coverage", 1), ("knights_templar", 6)], 1.0, 3.0),
    (&[("field_coverage", 5), ("knights_templar", 1)], 1.0, 3.0),
    (&[("field_coverage", 5), ("knights_templar", 6)], 1.0, 3.0),
    (&[("violent_bash", 1), ("rogue_shield", 1)], 1.036, 1.0),
    (&[("violent_bash", 1), ("rogue_shield", 8)], 3.304, 1.0),
    (&[("violent_bash", 8), ("rogue_shield", 1)], 1.036, 1.0),
    (&[("violent_bash", 8), ("rogue_shield", 8)], 3.304, 1.0),
    (&[("violent_bash", 1), ("groundquake_bulwark", 1)], 6.0, 7.0),
    (&[("violent_bash", 1), ("groundquake_bulwark", 6)], 6.0, 7.0),
    (&[("violent_bash", 8), ("groundquake_bulwark", 1)], 6.0, 7.0),
    (&[("violent_bash", 8), ("groundquake_bulwark", 6)], 6.0, 7.0),
    (&[("violent_bash", 1), ("knights_templar", 1)], 1.0, 3.0),
    (&[("violent_bash", 1), ("knights_templar", 6)], 1.0, 3.0),
    (&[("violent_bash", 8), ("knights_templar", 1)], 1.0, 3.0),
    (&[("violent_bash", 8), ("knights_templar", 6)], 1.0, 3.0),
    (
        &[("rogue_shield", 1), ("groundquake_bulwark", 1)],
        6.036,
        7.0,
    ),
    (
        &[("rogue_shield", 1), ("groundquake_bulwark", 6)],
        6.036,
        7.0,
    ),
    (
        &[("rogue_shield", 8), ("groundquake_bulwark", 1)],
        8.304,
        7.0,
    ),
    (
        &[("rogue_shield", 8), ("groundquake_bulwark", 6)],
        8.304,
        7.0,
    ),
    (&[("rogue_shield", 1), ("knights_templar", 1)], 1.036, 3.0),
    (&[("rogue_shield", 1), ("knights_templar", 6)], 1.036, 3.0),
    (&[("rogue_shield", 8), ("knights_templar", 1)], 3.304, 3.0),
    (&[("rogue_shield", 8), ("knights_templar", 6)], 3.304, 3.0),
    (&[("rogue_shield", 1), ("captain_tarethiel", 1)], 2.036, 2.0),
    (&[("rogue_shield", 1), ("captain_tarethiel", 6)], 2.036, 2.0),
    (&[("rogue_shield", 8), ("captain_tarethiel", 1)], 4.304, 2.0),
    (&[("rogue_shield", 8), ("captain_tarethiel", 6)], 4.304, 2.0),
    (
        &[("groundquake_bulwark", 1), ("knights_templar", 1)],
        1.0,
        9.0,
    ),
    (
        &[("groundquake_bulwark", 1), ("knights_templar", 6)],
        1.0,
        9.0,
    ),
    (
        &[("groundquake_bulwark", 6), ("knights_templar", 1)],
        1.0,
        9.0,
    ),
    (
        &[("groundquake_bulwark", 6), ("knights_templar", 6)],
        1.0,
        9.0,
    ),
    (
        &[("groundquake_bulwark", 1), ("captain_tarethiel", 1)],
        2.0,
        8.0,
    ),
    (
        &[("groundquake_bulwark", 1), ("captain_tarethiel", 6)],
        2.0,
        8.0,
    ),
    (
        &[("groundquake_bulwark", 6), ("captain_tarethiel", 1)],
        2.0,
        8.0,
    ),
    (
        &[("groundquake_bulwark", 6), ("captain_tarethiel", 6)],
        2.0,
        8.0,
    ),
    (
        &[("knights_templar", 1), ("captain_tarethiel", 1)],
        2.0,
        4.0,
    ),
    (
        &[("knights_templar", 1), ("captain_tarethiel", 6)],
        2.0,
        4.0,
    ),
    (
        &[("knights_templar", 6), ("captain_tarethiel", 1)],
        2.0,
        4.0,
    ),
    (
        &[("knights_templar", 6), ("captain_tarethiel", 6)],
        2.0,
        4.0,
    ),
];

fn tree_of(mods: &Mods) -> Tree<'_> {
    Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    }
}

fn made(ranks: &[(&str, u32)], violent: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    slam(base, &tree_of(&mods), violent)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let chance = (tree_of(&mods).proc(VIOLENT, "area_of_effect")).map_or(0., |(chance, _)| chance);
    let at = |violent: bool| parity::expected(SKILL, &made(ranks, violent));
    let bashed = if chance > 0. { chance * at(true) } else { 0. };
    (1. - chance) * at(false) + bashed
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_slam_lands_once() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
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
