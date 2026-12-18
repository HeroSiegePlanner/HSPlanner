//! The engine's dummy hits held to the sim's as Powder Trail's nodes play: the barrels rolling
//! through the dummy, the puddles they leave exploding round it and what the explosions leave.
use super::cast;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "powder_trail";
const DUAL: &str = "dual_barrel";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 10] = [
    "spinning_barrel",
    "blowing_up",
    "colliding_barrel",
    "powder_detonation",
    "dual_barrel",
    "shortened_fuse",
    "barrel_of_barrels",
    "fragmenting_barrel",
    "heavy_barrel",
    "flaming_barrels",
];
/// The sim's base and the engine's: the 160 px dummy meets the puddles at 130, 160 and 190 px,
/// where the engine's base counts 2 of them; it stays the engine's until it is settled.
const BASE: (f32, f32) = (4., 3.);

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Pairs the engine adds where the game multiplies: the damage nodes (Blowing Up, Colliding
/// Barrel, Powder Detonation) reach every object another node adds or takes away, Barrel of
/// Barrels' small barrels copy damage[3] and explosionDamage, Flaming Barrels leaves a blaze on
/// every puddle explosion the size and track nodes bring onto the dummy, and Spinning Barrel,
/// Shortened Fuse and Heavy Barrel move the puddles round it.
const GAPS: [Gap; 108] = [
    (&[("spinning_barrel", 8), ("blowing_up", 1)], -0.8, -0.7),
    (&[("spinning_barrel", 8), ("blowing_up", 8)], 0.6, 1.4),
    (
        &[("spinning_barrel", 8), ("powder_detonation", 8)],
        -0.232,
        0.152,
    ),
    (&[("spinning_barrel", 1), ("shortened_fuse", 1)], 0.0, -1.0),
    (&[("spinning_barrel", 1), ("shortened_fuse", 8)], 1.0, 0.0),
    (&[("spinning_barrel", 8), ("shortened_fuse", 1)], -1.0, -2.0),
    (&[("spinning_barrel", 8), ("shortened_fuse", 8)], 1.0, -1.0),
    (
        &[("spinning_barrel", 8), ("barrel_of_barrels", 6)],
        37.0,
        33.0,
    ),
    (
        &[("spinning_barrel", 8), ("fragmenting_barrel", 1)],
        0.0,
        -1.0,
    ),
    (
        &[("spinning_barrel", 8), ("fragmenting_barrel", 6)],
        0.0,
        -1.0,
    ),
    (&[("spinning_barrel", 1), ("heavy_barrel", 1)], -1.0, -2.0),
    (&[("spinning_barrel", 8), ("heavy_barrel", 1)], -1.0, -3.0),
    (&[("spinning_barrel", 8), ("heavy_barrel", 6)], 1.0, -1.0),
    (
        &[("spinning_barrel", 8), ("flaming_barrels", 1)],
        26.6,
        21.0,
    ),
    (
        &[("blowing_up", 1), ("powder_detonation", 8)],
        1.5672,
        1.452,
    ),
    (
        &[("blowing_up", 8), ("powder_detonation", 1)],
        2.4324,
        2.418,
    ),
    (
        &[("blowing_up", 8), ("powder_detonation", 8)],
        4.4736,
        3.552,
    ),
    (&[("blowing_up", 1), ("shortened_fuse", 1)], -0.9, -0.7),
    (&[("blowing_up", 1), ("shortened_fuse", 8)], 0.2, 0.3),
    (&[("blowing_up", 8), ("shortened_fuse", 1)], -0.2, 1.4),
    (&[("blowing_up", 8), ("shortened_fuse", 8)], 1.6, 2.4),
    (&[("blowing_up", 1), ("barrel_of_barrels", 1)], 6.5, 6.3),
    (&[("blowing_up", 1), ("barrel_of_barrels", 6)], 35.5, 34.3),
    (&[("blowing_up", 8), ("barrel_of_barrels", 1)], 10.0, 8.4),
    (&[("blowing_up", 8), ("barrel_of_barrels", 6)], 46.0, 36.4),
    (&[("blowing_up", 1), ("fragmenting_barrel", 1)], 0.1, 0.3),
    (&[("blowing_up", 1), ("fragmenting_barrel", 6)], 0.1, 0.3),
    (&[("blowing_up", 8), ("fragmenting_barrel", 1)], 0.8, 2.4),
    (&[("blowing_up", 8), ("fragmenting_barrel", 6)], 0.8, 2.4),
    (&[("blowing_up", 1), ("heavy_barrel", 1)], -2.0, -1.7),
    (&[("blowing_up", 1), ("heavy_barrel", 6)], 0.2, 0.3),
    (&[("blowing_up", 8), ("heavy_barrel", 1)], -2.0, 0.4),
    (&[("blowing_up", 8), ("heavy_barrel", 6)], 1.6, 2.4),
    (&[("blowing_up", 1), ("flaming_barrels", 1)], 24.3, 22.3),
    (&[("blowing_up", 1), ("flaming_barrels", 6)], 123.3, 112.3),
    (&[("blowing_up", 8), ("flaming_barrels", 1)], 40.4, 24.4),
    (
        &[("blowing_up", 8), ("flaming_barrels", 6)],
        202.3999,
        114.4,
    ),
    (
        &[("colliding_barrel", 1), ("shortened_fuse", 1)],
        -0.76,
        -0.88,
    ),
    (
        &[("colliding_barrel", 1), ("shortened_fuse", 8)],
        0.24,
        0.12,
    ),
    (
        &[("colliding_barrel", 8), ("shortened_fuse", 1)],
        0.92,
        -0.04,
    ),
    (
        &[("colliding_barrel", 8), ("shortened_fuse", 8)],
        1.92,
        0.96,
    ),
    (
        &[("colliding_barrel", 1), ("barrel_of_barrels", 1)],
        6.6,
        6.12,
    ),
    (
        &[("colliding_barrel", 1), ("barrel_of_barrels", 6)],
        36.76,
        34.12,
    ),
    (
        &[("colliding_barrel", 8), ("barrel_of_barrels", 1)],
        10.8,
        6.96,
    ),
    (
        &[("colliding_barrel", 8), ("barrel_of_barrels", 6)],
        56.08,
        34.96,
    ),
    (
        &[("colliding_barrel", 1), ("fragmenting_barrel", 1)],
        0.36,
        0.12,
    ),
    (
        &[("colliding_barrel", 1), ("fragmenting_barrel", 6)],
        0.36,
        0.12,
    ),
    (
        &[("colliding_barrel", 8), ("fragmenting_barrel", 1)],
        2.88,
        0.96,
    ),
    (
        &[("colliding_barrel", 8), ("fragmenting_barrel", 6)],
        2.88,
        0.96,
    ),
    (
        &[("colliding_barrel", 1), ("heavy_barrel", 1)],
        -1.76,
        -1.88,
    ),
    (&[("colliding_barrel", 1), ("heavy_barrel", 6)], 0.24, 0.12),
    (
        &[("colliding_barrel", 8), ("heavy_barrel", 1)],
        -0.08,
        -1.04,
    ),
    (&[("colliding_barrel", 8), ("heavy_barrel", 6)], 1.92, 0.96),
    (
        &[("colliding_barrel", 1), ("flaming_barrels", 1)],
        22.36,
        22.12,
    ),
    (
        &[("colliding_barrel", 1), ("flaming_barrels", 6)],
        112.36,
        112.12,
    ),
    (
        &[("colliding_barrel", 8), ("flaming_barrels", 1)],
        24.88,
        22.96,
    ),
    (
        &[("colliding_barrel", 8), ("flaming_barrels", 6)],
        114.88,
        112.96,
    ),
    (
        &[("powder_detonation", 1), ("shortened_fuse", 1)],
        -0.994,
        -0.982,
    ),
    (
        &[("powder_detonation", 8), ("shortened_fuse", 1)],
        -0.616,
        0.152,
    ),
    (
        &[("powder_detonation", 8), ("shortened_fuse", 8)],
        0.768,
        1.152,
    ),
    (
        &[("powder_detonation", 1), ("barrel_of_barrels", 1)],
        6.030,
        6.018,
    ),
    (
        &[("powder_detonation", 1), ("barrel_of_barrels", 6)],
        34.084,
        34.018,
    ),
    (
        &[("powder_detonation", 8), ("barrel_of_barrels", 1)],
        7.920,
        7.152,
    ),
    (
        &[("powder_detonation", 8), ("barrel_of_barrels", 6)],
        39.760,
        35.152,
    ),
    (
        &[("powder_detonation", 1), ("fragmenting_barrel", 1)],
        0.006,
        0.018,
    ),
    (
        &[("powder_detonation", 1), ("fragmenting_barrel", 6)],
        0.006,
        0.018,
    ),
    (
        &[("powder_detonation", 8), ("fragmenting_barrel", 1)],
        0.384,
        1.152,
    ),
    (
        &[("powder_detonation", 8), ("fragmenting_barrel", 6)],
        0.384,
        1.152,
    ),
    (
        &[("powder_detonation", 1), ("heavy_barrel", 1)],
        -2.0,
        -1.982,
    ),
    (
        &[("powder_detonation", 8), ("heavy_barrel", 1)],
        -2.0,
        -0.848,
    ),
    (
        &[("powder_detonation", 8), ("heavy_barrel", 6)],
        0.768,
        1.152,
    ),
    (
        &[("powder_detonation", 1), ("flaming_barrels", 1)],
        22.03,
        22.018,
    ),
    (
        &[("powder_detonation", 1), ("flaming_barrels", 6)],
        112.03,
        112.018,
    ),
    (
        &[("powder_detonation", 8), ("flaming_barrels", 1)],
        23.92,
        23.152,
    ),
    (
        &[("powder_detonation", 8), ("flaming_barrels", 6)],
        113.92,
        113.152,
    ),
    (&[("shortened_fuse", 1), ("barrel_of_barrels", 1)], 6.0, 5.0),
    (
        &[("shortened_fuse", 1), ("barrel_of_barrels", 6)],
        34.0,
        33.0,
    ),
    (&[("shortened_fuse", 8), ("barrel_of_barrels", 1)], 7.0, 6.0),
    (
        &[("shortened_fuse", 8), ("barrel_of_barrels", 6)],
        35.0,
        34.0,
    ),
    (
        &[("shortened_fuse", 1), ("fragmenting_barrel", 1)],
        0.0,
        -1.0,
    ),
    (
        &[("shortened_fuse", 1), ("fragmenting_barrel", 6)],
        0.0,
        -1.0,
    ),
    (
        &[("shortened_fuse", 8), ("fragmenting_barrel", 1)],
        1.0,
        0.0,
    ),
    (
        &[("shortened_fuse", 8), ("fragmenting_barrel", 6)],
        1.0,
        0.0,
    ),
    (&[("shortened_fuse", 1), ("heavy_barrel", 1)], -4.0, -3.0),
    (&[("shortened_fuse", 1), ("heavy_barrel", 6)], -2.0, -1.0),
    (&[("shortened_fuse", 8), ("heavy_barrel", 6)], -2.0, 0.0),
    (&[("shortened_fuse", 1), ("flaming_barrels", 1)], 15.8, 21.0),
    (
        &[("shortened_fuse", 1), ("flaming_barrels", 6)],
        71.8,
        111.0,
    ),
    (&[("shortened_fuse", 8), ("flaming_barrels", 1)], 29.6, 22.0),
    (
        &[("shortened_fuse", 8), ("flaming_barrels", 6)],
        279.2002,
        112.0,
    ),
    (
        &[("barrel_of_barrels", 1), ("fragmenting_barrel", 1)],
        7.0,
        6.0,
    ),
    (
        &[("barrel_of_barrels", 1), ("fragmenting_barrel", 6)],
        7.0,
        6.0,
    ),
    (
        &[("barrel_of_barrels", 6), ("fragmenting_barrel", 1)],
        35.0,
        34.0,
    ),
    (
        &[("barrel_of_barrels", 6), ("fragmenting_barrel", 6)],
        35.0,
        34.0,
    ),
    (&[("barrel_of_barrels", 1), ("heavy_barrel", 6)], 2.0, 6.0),
    (&[("barrel_of_barrels", 6), ("heavy_barrel", 6)], 14.0, 34.0),
    (
        &[("barrel_of_barrels", 1), ("flaming_barrels", 1)],
        21.6,
        28.0,
    ),
    (
        &[("fragmenting_barrel", 1), ("heavy_barrel", 1)],
        -1.0,
        -2.0,
    ),
    (&[("fragmenting_barrel", 1), ("heavy_barrel", 6)], 1.0, 0.0),
    (
        &[("fragmenting_barrel", 6), ("heavy_barrel", 1)],
        -1.0,
        -2.0,
    ),
    (&[("fragmenting_barrel", 6), ("heavy_barrel", 6)], 1.0, 0.0),
    (
        &[("fragmenting_barrel", 1), ("flaming_barrels", 1)],
        7.6,
        22.0,
    ),
    (
        &[("fragmenting_barrel", 1), ("flaming_barrels", 6)],
        25.6,
        112.0,
    ),
    (
        &[("fragmenting_barrel", 6), ("flaming_barrels", 1)],
        7.6,
        22.0,
    ),
    (&[("heavy_barrel", 1), ("flaming_barrels", 1)], 2.0, 20.0),
    (&[("heavy_barrel", 1), ("flaming_barrels", 6)], 4.0, 110.0),
    (&[("heavy_barrel", 6), ("flaming_barrels", 1)], 29.6, 22.0),
    (
        &[("heavy_barrel", 6), ("flaming_barrels", 6)],
        285.2002,
        112.0,
    ),
];

/// Sets whose use holds more objects than a replay keeps, every roll coming up: each barrel of
/// Flaming Barrels' volley rolls its own Barrel of Barrels ring.
const CUT: [&[(&str, u32)]; 7] = [
    &[("spinning_barrel", 8), ("flaming_barrels", 6)],
    &[("dual_barrel", 1), ("flaming_barrels", 6)],
    &[("dual_barrel", 8), ("flaming_barrels", 6)],
    &[("barrel_of_barrels", 1), ("flaming_barrels", 6)],
    &[("barrel_of_barrels", 6), ("flaming_barrels", 1)],
    &[("barrel_of_barrels", 6), ("flaming_barrels", 6)],
    &[("fragmenting_barrel", 6), ("flaming_barrels", 6)],
];

/// One use with `ranks`, Dual Barrel's second volley thrown as `dual` says.
fn made(ranks: &[(&str, u32)], dual: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, dual)
    })
}

/// Dual Barrel's chance with `ranks`.
fn dual(ranks: &[(&str, u32)]) -> f32 {
    let rank = ranks.iter().find(|(id, _)| *id == DUAL);
    rank.map_or(0., |&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
}

fn sim(ranks: &[(&str, u32)]) -> f32 {
    let miss = parity::expected(SKILL, &made(ranks, false));
    let chance = dual(ranks);
    if chance > 0. {
        miss + chance * (parity::expected(SKILL, &made(ranks, true)) - miss)
    } else {
        miss
    }
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// What `ranks` add to a side's base, the base thrown again as often as Dual Barrel comes up.
fn added(side: impl Fn(&[(&str, u32)]) -> f32, ranks: &[(&str, u32)]) -> f32 {
    side(ranks) - side(&[]) * (1. + dual(ranks))
}

/// The most objects one use holds at once, every roll coming up.
fn peak(ranks: &[(&str, u32)]) -> usize {
    let rolled: Vec<Spawn> = (made(ranks, dual(ranks) > 0.).iter())
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect();
    let timeline = parity::play(SKILL, &rolled, 1);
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
fn the_barrel_and_three_puddles_hit() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert!((sim(&[]) - BASE.0).abs() < 1e-3 && (engine(&[]) - BASE.1).abs() < 1e-3);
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
        let (sim, engine) = (added(sim, ranks), added(engine, ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
