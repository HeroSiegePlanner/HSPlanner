//! The engine's dummy hits held to the sim's as Tornado's nodes play: the tornadoes
//! of Sudden Winds' and Afterflow's rolls at their odds, each passing the dummy once.
use super::{Rolls, rolled};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "tornado";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "sudden_winds",
    "afterflow",
    "cyclone_radius",
    "orbital_winds",
    "storm_growth",
    "splitting_cyclone",
    "absolute_tempest",
];

/// Ranks, the sim's hits and the engine's. Afterflow repeats the whole volley and both rolls
/// together repeat Sudden Winds' tornadoes, where the engine adds Afterflow's 3r % to one.
/// Sudden Winds' extra tornadoes join Orbital Winds' circle and each passes the dummy once; the
/// engine drops them there. Every Storm Growth storm, Sudden Winds' at ±15° and Afterflow's again
/// on the dummy, ticks it 10 times and bursts for one more hit; the engine adds one hit for each
/// extra. With Orbital Winds the storms stand round the player at the cursor's distance: the
/// burst of the one opposite still reaches the dummy, and bigger storms grow over it; the engine
/// keeps one. Splitting Cyclone ends a storm at its first hit, so it bursts at once. Absolute
/// Tempest's tornado replaces the storm (L0x231 comes after L0x228), never circles, and carries
/// off what it catches; the engine adds a landing hit for the throw, which the dummy held where
/// it stands never takes, and counts each of Orbital Winds' tempests.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 55] = [
    (&[("absolute_tempest", 1)], 1.0, 1.275),
    (&[("absolute_tempest", 2)], 1.0, 1.55),
    (&[("absolute_tempest", 3)], 1.0, 1.825),
    (&[("absolute_tempest", 4)], 1.0, 2.1),
    (&[("absolute_tempest", 5)], 1.0, 2.375),
    (&[("absolute_tempest", 6)], 1.0, 2.65),
    (&[("sudden_winds", 8), ("afterflow", 1)], 3.6668, 3.59),
    (&[("sudden_winds", 8), ("afterflow", 8)], 4.4144, 3.8),
    (&[("sudden_winds", 1), ("orbital_winds", 1)], 2.04, 2.0),
    (&[("sudden_winds", 1), ("orbital_winds", 6)], 7.04, 7.0),
    (&[("sudden_winds", 8), ("orbital_winds", 1)], 4.56, 4.0),
    (&[("sudden_winds", 8), ("orbital_winds", 6)], 9.56, 9.0),
    (&[("sudden_winds", 1), ("storm_growth", 1)], 11.44, 11.04),
    (&[("sudden_winds", 1), ("storm_growth", 6)], 11.44, 11.04),
    (&[("sudden_winds", 8), ("storm_growth", 1)], 39.16, 13.56),
    (&[("sudden_winds", 8), ("storm_growth", 6)], 39.16, 13.56),
    (&[("sudden_winds", 1), ("absolute_tempest", 1)], 1.04, 1.315),
    (&[("sudden_winds", 1), ("absolute_tempest", 6)], 1.04, 2.69),
    (&[("sudden_winds", 8), ("absolute_tempest", 1)], 3.56, 3.835),
    (&[("sudden_winds", 8), ("absolute_tempest", 6)], 3.56, 5.21),
    (&[("afterflow", 1), ("orbital_winds", 1)], 2.06, 2.03),
    (&[("afterflow", 1), ("orbital_winds", 6)], 7.21, 7.03),
    (&[("afterflow", 8), ("orbital_winds", 1)], 2.48, 2.24),
    (&[("afterflow", 8), ("orbital_winds", 6)], 8.68, 7.24),
    (&[("afterflow", 1), ("storm_growth", 1)], 11.33, 11.03),
    (&[("afterflow", 1), ("storm_growth", 6)], 11.33, 11.03),
    (&[("afterflow", 8), ("storm_growth", 1)], 13.64, 11.24),
    (&[("afterflow", 8), ("storm_growth", 6)], 13.64, 11.24),
    (&[("afterflow", 1), ("absolute_tempest", 1)], 1.03, 1.305),
    (&[("afterflow", 1), ("absolute_tempest", 6)], 1.03, 2.68),
    (&[("afterflow", 8), ("absolute_tempest", 1)], 1.24, 1.515),
    (&[("afterflow", 8), ("absolute_tempest", 6)], 1.24, 2.89),
    (
        &[("cyclone_radius", 1), ("absolute_tempest", 1)],
        1.0,
        1.275,
    ),
    (&[("cyclone_radius", 1), ("absolute_tempest", 6)], 1.0, 2.65),
    (
        &[("cyclone_radius", 8), ("absolute_tempest", 1)],
        1.0,
        1.275,
    ),
    (&[("cyclone_radius", 8), ("absolute_tempest", 6)], 1.0, 2.65),
    (&[("orbital_winds", 1), ("storm_growth", 1)], 12.0, 11.0),
    (&[("orbital_winds", 1), ("storm_growth", 6)], 12.0, 11.0),
    (&[("orbital_winds", 6), ("storm_growth", 6)], 35.0, 11.0),
    (&[("orbital_winds", 1), ("absolute_tempest", 1)], 1.0, 2.275),
    (&[("orbital_winds", 1), ("absolute_tempest", 6)], 1.0, 3.65),
    (&[("orbital_winds", 6), ("absolute_tempest", 1)], 1.0, 7.275),
    (&[("orbital_winds", 6), ("absolute_tempest", 6)], 2.0, 8.65),
    (&[("storm_growth", 1), ("splitting_cyclone", 1)], 2.0, 11.0),
    (&[("storm_growth", 1), ("splitting_cyclone", 6)], 2.0, 11.0),
    (&[("storm_growth", 6), ("splitting_cyclone", 1)], 2.0, 11.0),
    (&[("storm_growth", 6), ("splitting_cyclone", 6)], 2.0, 11.0),
    (&[("storm_growth", 1), ("absolute_tempest", 1)], 1.0, 11.275),
    (&[("storm_growth", 1), ("absolute_tempest", 6)], 1.0, 12.65),
    (&[("storm_growth", 6), ("absolute_tempest", 1)], 1.0, 11.275),
    (&[("storm_growth", 6), ("absolute_tempest", 6)], 1.0, 12.65),
    (
        &[("splitting_cyclone", 1), ("absolute_tempest", 1)],
        1.0,
        1.275,
    ),
    (
        &[("splitting_cyclone", 1), ("absolute_tempest", 6)],
        1.0,
        2.65,
    ),
    (
        &[("splitting_cyclone", 6), ("absolute_tempest", 1)],
        1.0,
        1.275,
    ),
    (
        &[("splitting_cyclone", 6), ("absolute_tempest", 6)],
        1.0,
        2.65,
    ),
];

fn made(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    rolled(base, &tree, rolls)
}

/// Damage-weighted hits a use is expected to land, both rolls at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let odds = |node: &str| {
        let rank = ranks.iter().find(|(id, _)| *id == node);
        rank.map_or(0., |&ranked| parity::cast_odds(CLASS, SKILL, &[ranked]))
    };
    let (sudden, after) = (odds("sudden_winds"), odds("afterflow"));
    let mut sum = 0.;
    for (s, a) in [(false, false), (true, false), (false, true), (true, true)] {
        let p = if s { sudden } else { 1. - sudden } * if a { after } else { 1. - after };
        if p > 0. {
            let rolls = Rolls {
                sudden: s,
                after: a,
            };
            sum += p * parity::weighted(&parity::play(SKILL, &made(ranks, rolls), 1));
        }
    }
    sum
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_tornado_passes_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[], Rolls::default()), 1).hits;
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
