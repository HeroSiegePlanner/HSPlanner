//! The engine's dummy hits held to the sim's as Heavenly Fire's nodes play: Word of God's size,
//! which first lets the flame reach the dummy, Flame of the Heavens' quicker tick, Essence of the
//! Heavens' orb leaving flames along the aim, Righteous Path's flames left only by a walking player
//! and Chain of Fire's chains at their odds.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "heavenly_fire";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "word_of_god",
    "flame_of_the_heavens",
    "essence_of_heavens",
    "righteous_path",
    "chain_of_fire",
    "ascendant_flame",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Word of God's first rank that lets the flame reach the dummy.
const REACHING: u32 = 2;

/// Sets where the sim's hits (second) and the engine's (third) part: Flame of the Heavens' fifth
/// rank keeps the R3 card's 11 hits; the engine adds Word of God's 7 hits to Essence of the
/// Heavens' and Righteous Path's rows of none, where the orb's flames reach the dummy only from
/// maxScale 2.35 and a standing player lights none; Chain of Fire's row counts on the flame's
/// hits without Word of God, which are none, so it adds no chain to the hits Word of God brings;
/// Ascendant Flame has no row, where its rises bring the flame onto the dummy without Word of God
/// and its quicker tick adds hits with it.
const GAPS: [Gap; 50] = [
    (&[("ascendant_flame", 1)], 1.0000, 0.0000),
    (&[("ascendant_flame", 2)], 5.0000, 0.0000),
    (&[("ascendant_flame", 3)], 6.0000, 0.0000),
    (&[("ascendant_flame", 4)], 7.0000, 0.0000),
    (&[("ascendant_flame", 5)], 8.0000, 0.0000),
    (&[("ascendant_flame", 6)], 9.0000, 0.0000),
    (
        &[("word_of_god", 2), ("flame_of_the_heavens", 5)],
        10.0000,
        11.0000,
    ),
    (
        &[("word_of_god", 2), ("essence_of_heavens", 1)],
        0.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("essence_of_heavens", 2)],
        0.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("essence_of_heavens", 3)],
        0.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("essence_of_heavens", 4)],
        0.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("essence_of_heavens", 5)],
        0.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("essence_of_heavens", 6)],
        0.0000,
        7.0000,
    ),
    (&[("word_of_god", 2), ("righteous_path", 1)], 0.0000, 7.0000),
    (&[("word_of_god", 2), ("righteous_path", 2)], 0.0000, 7.0000),
    (&[("word_of_god", 2), ("righteous_path", 3)], 0.0000, 7.0000),
    (&[("word_of_god", 2), ("righteous_path", 4)], 0.0000, 7.0000),
    (&[("word_of_god", 2), ("righteous_path", 5)], 0.0000, 7.0000),
    (&[("word_of_god", 2), ("righteous_path", 6)], 0.0000, 7.0000),
    (&[("word_of_god", 2), ("chain_of_fire", 1)], 7.4375, 7.0000),
    (&[("word_of_god", 2), ("chain_of_fire", 2)], 8.0500, 7.0000),
    (&[("word_of_god", 2), ("chain_of_fire", 3)], 8.8375, 7.0000),
    (&[("word_of_god", 2), ("chain_of_fire", 4)], 9.8000, 7.0000),
    (&[("word_of_god", 2), ("chain_of_fire", 5)], 10.9375, 7.0000),
    (&[("word_of_god", 2), ("chain_of_fire", 6)], 12.2500, 7.0000),
    (
        &[("word_of_god", 2), ("ascendant_flame", 2)],
        8.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("ascendant_flame", 3)],
        8.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("ascendant_flame", 4)],
        9.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("ascendant_flame", 5)],
        9.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 2), ("ascendant_flame", 6)],
        10.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 8), ("essence_of_heavens", 1)],
        6.0000,
        7.0000,
    ),
    (
        &[("word_of_god", 8), ("essence_of_heavens", 6)],
        6.0000,
        7.0000,
    ),
    (&[("word_of_god", 8), ("righteous_path", 1)], 0.0000, 7.0000),
    (&[("word_of_god", 8), ("righteous_path", 6)], 0.0000, 7.0000),
    (&[("word_of_god", 8), ("chain_of_fire", 1)], 7.4375, 7.0000),
    (&[("word_of_god", 8), ("chain_of_fire", 6)], 12.2500, 7.0000),
    (
        &[("word_of_god", 1), ("ascendant_flame", 1)],
        4.0000,
        0.0000,
    ),
    (
        &[("word_of_god", 1), ("ascendant_flame", 6)],
        9.0000,
        0.0000,
    ),
    (
        &[("word_of_god", 8), ("ascendant_flame", 6)],
        10.0000,
        7.0000,
    ),
    (
        &[("flame_of_the_heavens", 1), ("ascendant_flame", 1)],
        1.0000,
        0.0000,
    ),
    (
        &[("flame_of_the_heavens", 1), ("ascendant_flame", 6)],
        10.0000,
        0.0000,
    ),
    (
        &[("flame_of_the_heavens", 8), ("ascendant_flame", 1)],
        2.0000,
        0.0000,
    ),
    (
        &[("flame_of_the_heavens", 8), ("ascendant_flame", 6)],
        21.0000,
        0.0000,
    ),
    (
        &[("essence_of_heavens", 1), ("ascendant_flame", 6)],
        11.0000,
        0.0000,
    ),
    (
        &[("essence_of_heavens", 6), ("ascendant_flame", 1)],
        3.0000,
        0.0000,
    ),
    (
        &[("essence_of_heavens", 6), ("ascendant_flame", 6)],
        25.0000,
        0.0000,
    ),
    (
        &[("chain_of_fire", 1), ("ascendant_flame", 1)],
        1.0625,
        0.0000,
    ),
    (
        &[("chain_of_fire", 1), ("ascendant_flame", 6)],
        9.5625,
        0.0000,
    ),
    (
        &[("chain_of_fire", 6), ("ascendant_flame", 1)],
        1.7500,
        0.0000,
    ),
    (
        &[("chain_of_fire", 6), ("ascendant_flame", 6)],
        15.7500,
        0.0000,
    ),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    proc_odds::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn hits(spawns: &[Spawn]) -> Vec<u32> {
    parity::play(SKILL, spawns, 1).hits
}

#[test]
fn the_flame_never_reaches_the_dummy_below_it() {
    assert!(hits(&made(&[])).is_empty());
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn righteous_path_lights_nothing_for_a_standing_player() {
    assert!(made(&[("word_of_god", REACHING), ("righteous_path", 1)]).is_empty());
}

#[test]
fn essence_of_the_heavens_orb_leaves_a_flame_every_22_steps_along_the_aim() {
    let made = made(&[("essence_of_heavens", 1)]);
    let orb = &made[0];
    let trail = orb.trail.as_deref().expect("flames");
    let dropped: Vec<u32> = (0..orb.life.expect("life"))
        .filter(|&moves| trail.due(orb, moves))
        .map(|moves| moves + 1)
        .collect();
    assert_eq!(dropped, [22, 44, 66, 88, 110]);
    assert_eq!(trail.spawn.grow.and_then(|grow| grow.max), Some(1.15));
}

#[test]
fn chain_of_fire_adds_one_chain_hit_to_each_flame_hit() {
    let ranks = [("word_of_god", REACHING), ("chain_of_fire", 1)];
    let sure: Vec<Spawn> = made(&ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
    let flames = hits(&made(&[("word_of_god", REACHING)])).len();
    assert_eq!(hits(&sure).len(), 2 * flames);
    let more = 0.05 * 1.25 * flames as f32;
    assert!((expected(&ranks) - (flames as f32 + more)).abs() < 1e-3);
}

#[test]
fn ascendant_flame_lifts_the_flame_onto_the_dummy_without_word_of_god() {
    assert_eq!(hits(&made(&[("ascendant_flame", 1)])), [195]);
    let rising = hits(&made(&[("ascendant_flame", 2)]));
    assert_eq!(rising, [105, 120, 147, 174, 198]);
    assert_eq!(engine(&[("ascendant_flame", 2)]), 0.);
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
    for &node in &SHAPING[1..] {
        pairs.extend((1..=top(node)).map(|r| vec![(SHAPING[0], REACHING), (node, r)]));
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
