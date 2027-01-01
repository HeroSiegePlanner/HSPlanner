//! The engine's dummy hits held to the sim's as Phantom Blade's nodes play: one blade's swing,
//! Twice the Price's second hitbox at its odds (flash_freeze::Odds), each hit weighted by its
//! share.
use super::{Blade, cast};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

const CLASS: &str = "nomad";
const SKILL: &str = "phantom_blade";
const TWICE: &str = "twice_the_price";
const PULSE: &str = "malevolent_pulse";
const SPIRIT: &str = "spirit_blades";
const REACH: &str = "ghostly_reach";
const GHOSTBLADE: &str = "dimensional_ghostblade";
const AGILITY: &str = "phantom_agility";
const TIME: &str = "essence_of_time";
/// The hitbox 8 px under the blade on the cursor, the engine's base too.
const BASE: f32 = 1.;
/// The nodes that change what a swing lands, or when the circling blade swings.
const SHAPING: [&str; 7] = [TWICE, PULSE, SPIRIT, REACH, GHOSTBLADE, AGILITY, TIME];
/// Malevolent Pulse's lowest rank whose scimitars are big enough for the second to reach the
/// dummy as it wakes 116 px out.
const WAKES_ON_IT: u32 = 4;
/// Ranks, the sim's hits over its base and the engine's over its own: the second scimitar's wake
/// under a big Malevolent Pulse, and the circling blade's swing reaching the dummy once Ghostly
/// Reach lets its test pass and Malevolent Pulse makes the hitbox big enough.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[(PULSE, 4), (GHOSTBLADE, 1)], 3., 2.),
    (&[(PULSE, 5), (GHOSTBLADE, 3)], 5., 4.),
    (&[(PULSE, 8), (GHOSTBLADE, 6)], 8., 7.),
    (&[(SPIRIT, 1), (REACH, 4), (PULSE, 6)], 0., -1.),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let fx = skill_sim::skill(SKILL).expect("skill motion");
    cast(&fx.spawn, &tree, fx.dummy, &mut Odds)
}

/// The age of the first range test that finds the dummy.
fn first_test(ranks: &[(&str, u32)]) -> Option<u32> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let fx = skill_sim::skill(SKILL).expect("skill motion");
    Blade::new(&tree, fx.dummy).test()
}

/// Damage-weighted hits a swing is expected to land, Twice the Price's at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks), 1))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Hits over the base swing.
fn over(hits: impl Fn(&[(&str, u32)]) -> f32) -> impl Fn(&[(&str, u32)]) -> f32 {
    let base = hits(&[]);
    move |ranks| hits(ranks) - base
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

/// Every rank of `a` with every rank of `b`, unlearned included.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        learned.collect()
    };
    ranks.map(set).collect()
}

/// Whether a set holds Dimensional Ghostblade with a Malevolent Pulse that wakes its second
/// scimitar on the dummy.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let rank = |node: &str| ranks.iter().find(|(id, _)| *id == node).map_or(0, |r| r.1);
    rank(GHOSTBLADE) > 0 && rank(PULSE) >= WAKES_ON_IT
}

#[test]
fn a_use_lands_one_hitbox_under_the_blade() {
    let (sim, engine) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE) && near(engine, BASE),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            pairs.extend(grid(a, b));
        }
    }
    pairs.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&pairs, over(expected), over(engine));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_circling_blade_swings_once_a_range_test_finds_the_dummy() {
    assert_eq!(first_test(&[]), Some(16));
    for reach in 0..4 {
        assert_eq!(first_test(&[(SPIRIT, 1), (REACH, reach)]), None, "r{reach}");
    }
    assert_eq!(first_test(&[(SPIRIT, 1), (REACH, 4)]), Some(16));
    assert_eq!(first_test(&[(SPIRIT, 1), (AGILITY, 3)]), Some(184));
}

#[test]
fn the_known_gaps_hold() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    let wrong: Vec<String> = GAPS
        .iter()
        .filter_map(|&(ranks, sim, base)| {
            let (now, engine) = (sim_over(ranks), engine_over(ranks));
            let held = near(now, sim) && near(engine, base);
            (!held).then(|| format!("{ranks:?}: sim {now:.4}, engine {engine:.4}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
