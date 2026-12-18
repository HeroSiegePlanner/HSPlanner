//! The engine's dummy hits held to the sim's as Chain of Holy Lightning's nodes play: Recursive
//! Light's smite and Celestial Light's jumps, God's Altar's chains, and the chain's hit rolls of
//! Holy Discharge, Divine Divergence, Echo of Heavens and God's Grasp, each laid out at its odds.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "chain_of_holy_lightning";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "holy_discharge",
    "divine_divergence",
    "celestial_light",
    "gods_altar",
    "recursive_light",
    "echo_of_heavens",
    "gods_grasp",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part: Recursive Light's 0.6r carries
/// into the hits the chain makes, and its smite plays once more for each of Celestial Light's
/// jumps, where the rows count four; God's Altar's chains carry Holy Discharge alone and leave no
/// smite, where the rows add Divine Divergence, Echo of Heavens, God's Grasp and Recursive Light's
/// pulses to its shots; Holy Discharge rolls on Divine Divergence's chain and God's Grasp's
/// explosion as well, where its row rolls on the chain's own hit only.
const GAPS: [Gap; 37] = [
    (
        &[("holy_discharge", 6), ("divine_divergence", 8)],
        2.2792,
        2.0200,
    ),
    (
        &[("holy_discharge", 1), ("recursive_light", 6)],
        21.6540,
        21.6150,
    ),
    (
        &[("holy_discharge", 6), ("recursive_light", 1)],
        3.9240,
        4.1400,
    ),
    (
        &[("holy_discharge", 6), ("recursive_light", 6)],
        23.5440,
        22.1400,
    ),
    (&[("holy_discharge", 1), ("gods_grasp", 1)], 2.9435, 2.9150),
    (&[("holy_discharge", 1), ("gods_grasp", 6)], 7.5110, 7.4150),
    (&[("holy_discharge", 6), ("gods_grasp", 1)], 4.4660, 3.4400),
    (&[("holy_discharge", 6), ("gods_grasp", 6)], 11.3960, 7.9400),
    (
        &[("divine_divergence", 8), ("gods_altar", 1)],
        3.0000,
        3.4800,
    ),
    (
        &[("divine_divergence", 8), ("gods_altar", 6)],
        11.0000,
        11.4800,
    ),
    (
        &[("divine_divergence", 1), ("recursive_light", 6)],
        21.6270,
        21.6075,
    ),
    (
        &[("divine_divergence", 8), ("recursive_light", 1)],
        3.8880,
        4.0800,
    ),
    (
        &[("divine_divergence", 8), ("recursive_light", 6)],
        23.3280,
        22.0800,
    ),
    (
        &[("celestial_light", 1), ("recursive_light", 1)],
        5.4000,
        3.6000,
    ),
    (
        &[("celestial_light", 1), ("recursive_light", 6)],
        32.4000,
        21.6000,
    ),
    (
        &[("celestial_light", 6), ("recursive_light", 1)],
        13.8000,
        3.6000,
    ),
    (
        &[("celestial_light", 6), ("recursive_light", 6)],
        82.8000,
        21.6000,
    ),
    (&[("gods_altar", 1), ("recursive_light", 1)], 1.8000, 5.6000),
    (
        &[("gods_altar", 1), ("recursive_light", 6)],
        10.8000,
        23.6000,
    ),
    (
        &[("gods_altar", 6), ("recursive_light", 1)],
        6.6000,
        13.6000,
    ),
    (
        &[("gods_altar", 6), ("recursive_light", 6)],
        39.6000,
        31.6000,
    ),
    (&[("gods_altar", 1), ("echo_of_heavens", 1)], 3.0000, 4.5000),
    (
        &[("gods_altar", 1), ("echo_of_heavens", 6)],
        3.0000,
        12.0000,
    ),
    (
        &[("gods_altar", 6), ("echo_of_heavens", 1)],
        11.0000,
        16.5000,
    ),
    (
        &[("gods_altar", 6), ("echo_of_heavens", 6)],
        11.0000,
        44.0000,
    ),
    (&[("gods_altar", 1), ("gods_grasp", 1)], 3.0000, 4.9000),
    (&[("gods_altar", 1), ("gods_grasp", 6)], 3.0000, 9.4000),
    (&[("gods_altar", 6), ("gods_grasp", 1)], 11.0000, 12.9000),
    (&[("gods_altar", 6), ("gods_grasp", 6)], 11.0000, 17.4000),
    (
        &[("recursive_light", 1), ("echo_of_heavens", 1)],
        3.9000,
        4.1000,
    ),
    (
        &[("recursive_light", 1), ("echo_of_heavens", 6)],
        5.4000,
        6.6000,
    ),
    (
        &[("recursive_light", 6), ("echo_of_heavens", 1)],
        23.4000,
        22.1000,
    ),
    (
        &[("recursive_light", 6), ("echo_of_heavens", 6)],
        32.4000,
        24.6000,
    ),
    (&[("recursive_light", 1), ("gods_grasp", 1)], 4.7400, 5.5000),
    (
        &[("recursive_light", 1), ("gods_grasp", 6)],
        7.4400,
        10.0000,
    ),
    (
        &[("recursive_light", 6), ("gods_grasp", 1)],
        28.4400,
        23.5000,
    ),
    (
        &[("recursive_light", 6), ("gods_grasp", 6)],
        44.6400,
        28.0000,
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

/// Every roll of `spawns` made, so each object their hits can make is there.
fn sure(spawns: &[Spawn]) -> Vec<Spawn> {
    spawns
        .iter()
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect()
}

fn hits(spawns: &[Spawn]) -> Vec<u32> {
    parity::play(SKILL, spawns, 1).hits
}

#[test]
fn the_chain_strikes_a_lone_dummy_once() {
    assert_eq!(hits(&made(&[])).len(), 1);
    assert!((engine(&[]) - expected(&[])).abs() < 0.01);
}

#[test]
fn recursive_light_leaves_a_smite_that_plays_once_for_each_jump_and_once_more() {
    let alone = hits(&made(&[("recursive_light", 1)]));
    assert_eq!(alone.len(), 1 + 5, "{alone:?}");
    let longer = hits(&made(&[("recursive_light", 1), ("celestial_light", 1)]));
    assert_eq!(longer.len(), 1 + 8, "{longer:?}");
    assert!((expected(&[("recursive_light", 1)]) - 0.6 * 6.).abs() < 1e-3);
}

#[test]
fn gods_altar_sends_its_chains_as_the_engine_counts_them() {
    let shots = |rank| hits(&made(&[("gods_altar", rank)])).len();
    assert_eq!([1, 2, 3, 4].map(shots), [3, 5, 9, 11]);
}

#[test]
fn the_chains_hit_rolls_each_add_their_object() {
    for node in ["holy_discharge", "divine_divergence", "gods_grasp"] {
        let struck = hits(&sure(&made(&[(node, 1)])));
        assert_eq!(struck.len(), 2, "{node}: {struck:?}");
    }
}

#[test]
fn echo_of_heavens_sends_its_bolt_east_from_the_dummy() {
    let made = made(&[("echo_of_heavens", 1)]);
    let bolt = &made[1].procs[0].spawn;
    assert_eq!(bolt.heading, Some(0.));
    assert!(bolt.share.is_some_and(|share| (share - 0.5).abs() < 1e-6));
}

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
