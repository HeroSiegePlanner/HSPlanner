//! The engine's dummy hits held to the sim's as Torrent's nodes play: the markers round the
//! cursor and their explosions, the tornado, tsunami and vortex the cast turns into, the splash
//! on the dummy, Collateral Splash's chains and the landings the hits throw the dummy into.
use super::{Rolls, cast};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "torrent";
/// The nodes whose roll the cast makes, in Rolls' order.
const ROLLED: [&str; 4] = [
    "splash_impact",
    "watery_fissure",
    "collateral_splash",
    "pillar_of_water",
];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 10] = [
    "splash_impact",
    "watery_fissure",
    "torrenting_current",
    "collateral_splash",
    "pillar_of_water",
    "oceans_might",
    "ocean_storm",
    "chaotic_wave",
    "whirlpool",
    "storm_pillar",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Pairs the engine adds where the game multiplies: every marker of Ocean Storm's ring and Splash
/// Impact's repeats Torrenting Current's chain, and every explosion carries Collateral Splash's
/// chain and bomb and throws the dummy for Watery Fissure's and Storm Pillar's landings; Ocean's
/// Might and a rolled Pillar of Water (1.75) widen the ring past the explosions' reach; the
/// tornado, tsunami and vortex take the markers' place round the ring, Chaotic Wave and Whirlpool
/// set their hits, and Pillar of Water's roll lengthens the vortex.
const GAPS: [Gap; 93] = [
    (
        &[("splash_impact", 1), ("torrenting_current", 1)],
        3.1200,
        3.0800,
    ),
    (
        &[("splash_impact", 1), ("torrenting_current", 8)],
        10.4000,
        10.0800,
    ),
    (
        &[("splash_impact", 8), ("torrenting_current", 1)],
        3.9600,
        3.6400,
    ),
    (
        &[("splash_impact", 8), ("torrenting_current", 8)],
        13.2000,
        10.6400,
    ),
    (
        &[("splash_impact", 1), ("collateral_splash", 1)],
        2.6624,
        2.6400,
    ),
    (
        &[("splash_impact", 1), ("collateral_splash", 8)],
        6.7392,
        6.5600,
    ),
    (
        &[("splash_impact", 8), ("collateral_splash", 1)],
        3.3792,
        3.2000,
    ),
    (
        &[("splash_impact", 8), ("collateral_splash", 8)],
        8.5536,
        7.1200,
    ),
    (
        &[("watery_fissure", 1), ("torrenting_current", 1)],
        3.0360,
        3.0240,
    ),
    (
        &[("watery_fissure", 1), ("torrenting_current", 8)],
        10.1200,
        10.0240,
    ),
    (
        &[("watery_fissure", 8), ("torrenting_current", 1)],
        5.3040,
        4.5360,
    ),
    (
        &[("watery_fissure", 8), ("torrenting_current", 8)],
        17.6800,
        11.5360,
    ),
    (
        &[("watery_fissure", 1), ("pillar_of_water", 8)],
        4.9184,
        4.9040,
    ),
    (
        &[("watery_fissure", 8), ("pillar_of_water", 1)],
        3.7621,
        3.7160,
    ),
    (
        &[("watery_fissure", 8), ("pillar_of_water", 8)],
        7.3376,
        6.4160,
    ),
    (&[("watery_fissure", 1), ("ocean_storm", 1)], 3.0120, 3.0240),
    (
        &[("watery_fissure", 1), ("ocean_storm", 6)],
        13.0120,
        13.0240,
    ),
    (&[("watery_fissure", 8), ("ocean_storm", 1)], 3.7680, 4.5360),
    (
        &[("watery_fissure", 8), ("ocean_storm", 6)],
        13.7680,
        14.5360,
    ),
    (&[("watery_fissure", 1), ("whirlpool", 1)], 14.0000, 14.0240),
    (&[("watery_fissure", 1), ("whirlpool", 6)], 14.0000, 14.0240),
    (&[("watery_fissure", 8), ("whirlpool", 1)], 14.0000, 15.5360),
    (&[("watery_fissure", 8), ("whirlpool", 6)], 14.0000, 15.5360),
    (
        &[("watery_fissure", 1), ("storm_pillar", 1)],
        3.7620,
        3.7740,
    ),
    (
        &[("watery_fissure", 1), ("storm_pillar", 6)],
        12.5120,
        12.5240,
    ),
    (
        &[("watery_fissure", 8), ("storm_pillar", 1)],
        4.5180,
        5.2860,
    ),
    (
        &[("watery_fissure", 8), ("storm_pillar", 6)],
        13.2680,
        14.0360,
    ),
    (
        &[("torrenting_current", 1), ("collateral_splash", 1)],
        3.8400,
        3.5600,
    ),
    (
        &[("torrenting_current", 1), ("collateral_splash", 8)],
        9.7200,
        7.4800,
    ),
    (
        &[("torrenting_current", 8), ("collateral_splash", 1)],
        12.8000,
        10.5600,
    ),
    (
        &[("torrenting_current", 8), ("collateral_splash", 8)],
        32.4000,
        14.4800,
    ),
    (
        &[("torrenting_current", 1), ("pillar_of_water", 1)],
        3.1500,
        3.1800,
    ),
    (
        &[("torrenting_current", 1), ("pillar_of_water", 8)],
        5.6400,
        5.8800,
    ),
    (
        &[("torrenting_current", 8), ("pillar_of_water", 1)],
        9.9400,
        10.1800,
    ),
    (
        &[("torrenting_current", 8), ("pillar_of_water", 8)],
        10.9600,
        12.8800,
    ),
    (
        &[("torrenting_current", 1), ("ocean_storm", 1)],
        6.0000,
        4.0000,
    ),
    (
        &[("torrenting_current", 1), ("ocean_storm", 6)],
        26.0000,
        14.0000,
    ),
    (
        &[("torrenting_current", 8), ("ocean_storm", 1)],
        27.0000,
        11.0000,
    ),
    (
        &[("torrenting_current", 8), ("ocean_storm", 6)],
        117.0000,
        21.0000,
    ),
    (
        &[("torrenting_current", 1), ("whirlpool", 1)],
        14.0000,
        15.0000,
    ),
    (
        &[("torrenting_current", 1), ("whirlpool", 6)],
        14.0000,
        15.0000,
    ),
    (
        &[("torrenting_current", 8), ("whirlpool", 1)],
        14.0000,
        22.0000,
    ),
    (
        &[("torrenting_current", 8), ("whirlpool", 6)],
        14.0000,
        22.0000,
    ),
    (
        &[("torrenting_current", 1), ("storm_pillar", 1)],
        6.5000,
        4.7500,
    ),
    (
        &[("torrenting_current", 1), ("storm_pillar", 6)],
        24.0000,
        13.5000,
    ),
    (
        &[("torrenting_current", 8), ("storm_pillar", 1)],
        18.7500,
        11.7500,
    ),
    (
        &[("torrenting_current", 8), ("storm_pillar", 6)],
        62.5000,
        20.5000,
    ),
    (
        &[("collateral_splash", 1), ("pillar_of_water", 8)],
        5.3728,
        5.4400,
    ),
    (
        &[("collateral_splash", 8), ("pillar_of_water", 1)],
        6.5928,
        6.6600,
    ),
    (
        &[("collateral_splash", 8), ("pillar_of_water", 8)],
        8.8224,
        9.3600,
    ),
    (
        &[("collateral_splash", 1), ("chaotic_wave", 1)],
        3.2800,
        3.8400,
    ),
    (
        &[("collateral_splash", 1), ("chaotic_wave", 6)],
        3.2800,
        3.8400,
    ),
    (
        &[("collateral_splash", 8), ("chaotic_wave", 1)],
        5.2400,
        9.7200,
    ),
    (
        &[("collateral_splash", 8), ("chaotic_wave", 6)],
        5.2400,
        9.7200,
    ),
    (
        &[("collateral_splash", 1), ("whirlpool", 1)],
        14.2800,
        17.9200,
    ),
    (
        &[("collateral_splash", 1), ("whirlpool", 6)],
        14.2800,
        17.9200,
    ),
    (
        &[("collateral_splash", 8), ("whirlpool", 1)],
        16.2400,
        45.3600,
    ),
    (
        &[("collateral_splash", 8), ("whirlpool", 6)],
        16.2400,
        45.3600,
    ),
    (
        &[("pillar_of_water", 1), ("ocean_storm", 1)],
        2.9100,
        3.1800,
    ),
    (
        &[("pillar_of_water", 1), ("ocean_storm", 6)],
        12.6100,
        13.1800,
    ),
    (
        &[("pillar_of_water", 8), ("ocean_storm", 1)],
        2.2800,
        5.8800,
    ),
    (
        &[("pillar_of_water", 8), ("ocean_storm", 6)],
        9.8800,
        15.8800,
    ),
    (
        &[("pillar_of_water", 1), ("chaotic_wave", 1)],
        3.0000,
        3.1800,
    ),
    (
        &[("pillar_of_water", 1), ("chaotic_wave", 6)],
        3.0000,
        3.1800,
    ),
    (
        &[("pillar_of_water", 8), ("chaotic_wave", 1)],
        3.0000,
        5.8800,
    ),
    (
        &[("pillar_of_water", 8), ("chaotic_wave", 6)],
        3.0000,
        5.8800,
    ),
    (
        &[("pillar_of_water", 1), ("whirlpool", 1)],
        14.0600,
        14.1800,
    ),
    (
        &[("pillar_of_water", 1), ("whirlpool", 6)],
        14.0600,
        14.1800,
    ),
    (
        &[("pillar_of_water", 8), ("whirlpool", 1)],
        17.1200,
        16.8800,
    ),
    (
        &[("pillar_of_water", 8), ("whirlpool", 6)],
        17.1200,
        16.8800,
    ),
    (
        &[("pillar_of_water", 1), ("storm_pillar", 1)],
        4.0350,
        3.9300,
    ),
    (
        &[("pillar_of_water", 1), ("storm_pillar", 6)],
        13.3100,
        12.6800,
    ),
    (
        &[("pillar_of_water", 8), ("storm_pillar", 1)],
        8.3100,
        6.6300,
    ),
    (
        &[("pillar_of_water", 8), ("storm_pillar", 6)],
        25.4600,
        15.3800,
    ),
    (&[("oceans_might", 1), ("ocean_storm", 6)], 11.0000, 13.0000),
    (&[("oceans_might", 8), ("ocean_storm", 1)], 0.0000, 3.0000),
    (&[("oceans_might", 8), ("ocean_storm", 6)], 0.0000, 13.0000),
    (&[("ocean_storm", 1), ("chaotic_wave", 1)], 12.0000, 3.0000),
    (&[("ocean_storm", 1), ("chaotic_wave", 6)], 12.0000, 3.0000),
    (&[("ocean_storm", 6), ("chaotic_wave", 1)], 57.0000, 3.0000),
    (&[("ocean_storm", 6), ("chaotic_wave", 6)], 57.0000, 3.0000),
    (&[("ocean_storm", 1), ("whirlpool", 1)], 52.0000, 14.0000),
    (&[("ocean_storm", 1), ("whirlpool", 6)], 54.0000, 14.0000),
    (&[("ocean_storm", 6), ("whirlpool", 1)], 214.0000, 14.0000),
    (&[("ocean_storm", 6), ("whirlpool", 6)], 249.0000, 14.0000),
    (&[("chaotic_wave", 1), ("storm_pillar", 1)], 6.5000, 4.7500),
    (
        &[("chaotic_wave", 1), ("storm_pillar", 6)],
        24.0000,
        13.5000,
    ),
    (&[("chaotic_wave", 6), ("storm_pillar", 1)], 6.5000, 4.7500),
    (
        &[("chaotic_wave", 6), ("storm_pillar", 6)],
        24.0000,
        13.5000,
    ),
    (&[("whirlpool", 1), ("storm_pillar", 1)], 14.0000, 15.7500),
    (&[("whirlpool", 1), ("storm_pillar", 6)], 14.0000, 24.5000),
    (&[("whirlpool", 6), ("storm_pillar", 1)], 14.0000, 15.7500),
    (&[("whirlpool", 6), ("storm_pillar", 6)], 14.0000, 24.5000),
];

/// Sets whose use holds more objects than a replay keeps, every roll coming up: each explosion
/// of Ocean Storm's ring drops Collateral Splash's bomb and shreds.
const CUT: [&[(&str, u32)]; 2] = [
    &[("collateral_splash", 1), ("ocean_storm", 6)],
    &[("collateral_splash", 8), ("ocean_storm", 6)],
];

/// One use with `ranks`, its rolls coming up as `rolls` says.
fn made(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, rolls)
    })
}

/// The rolls of the nodes picked by `mask`, a bit per ROLLED node.
fn rolls(mask: usize) -> Rolls {
    let came_up = |i: usize| mask & (1 << i) != 0;
    Rolls {
        splash: came_up(0),
        fissure: came_up(1),
        collateral: came_up(2),
        pillar: came_up(3),
    }
}

/// The odds of each ROLLED node's roll with `ranks`.
fn odds(ranks: &[(&str, u32)]) -> [f32; 4] {
    ROLLED.map(|node| {
        let rank = ranks.iter().find(|(id, _)| *id == node);
        rank.map_or(0., |&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
    })
}

/// Damage-weighted hits a use is expected to land over every way its rolls come up.
fn sim(ranks: &[(&str, u32)]) -> f32 {
    let odds = odds(ranks);
    let outcome = |mask: usize| {
        let chance: f32 = (odds.iter().enumerate())
            .map(|(i, p)| if mask & (1 << i) != 0 { *p } else { 1. - p })
            .product();
        if chance == 0. {
            return 0.;
        }
        chance * parity::expected(SKILL, &made(ranks, rolls(mask)))
    };
    (0..1 << ROLLED.len()).map(outcome).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The most objects one use holds at once, every roll of `ranks` coming up.
fn peak(ranks: &[(&str, u32)]) -> usize {
    let lucky = (odds(ranks).iter().enumerate())
        .filter(|(_, p)| **p > 0.)
        .fold(0, |mask, (i, _)| mask | 1 << i);
    let timeline = parity::play(SKILL, &made(ranks, rolls(lucky)), 1);
    timeline.frames.iter().map(Vec::len).max().unwrap_or(0)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_marker_and_its_repeat_explode_on_the_dummy() {
    let hits = parity::play(SKILL, &made(&[], Rolls::default()), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - sim(&[])).abs() < 1e-3);
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                sets.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &sets {
        let cut = peak(ranks) >= parity::UNCUT;
        if cut != CUT.contains(&ranks.as_slice()) {
            wrong.push(format!("cut {cut}: &{ranks:?},"));
        }
        if cut {
            continue;
        }
        let (sim, engine) = (sim(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
