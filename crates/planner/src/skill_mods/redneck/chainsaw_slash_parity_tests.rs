//! The engine's dummy hits held to the sim's as Chainsaw Slash's nodes play: the saws stuck to
//! the dummy, Double The Logging's second saw, Chaining Uppercut's landings, Bigger Saw's growth,
//! Malfunctioning Chainsaw's blast, Woodcutter's Madness's rings and Sawing Momentum's flight.
use super::{CASTS, apply_rolled};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "chainsaw_slash";
const LOGGING: &str = "double_the_logging";
const UPPERCUT: &str = "chaining_uppercut";
const SAW: &str = "Redneck_Chainsaw_Slash_obj";
const BLAST: &str = "Explosion_Item_obj";
const RING: &str = "Redneck_Chainsaw_Massacre_Hit_obj";
const DUMMY: [f32; 2] = [64., 0.];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "double_the_logging",
    "chaining_uppercut",
    "bigger_saw",
    "malfunctioning_chainsaw",
    "woodcutters_madness",
    "sawing_momentum",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds a row per rank on R4's count of the saw; the sim plays case 101 with the dummy
/// 64 px out.
/// - Every set without Bigger Saw or Sawing Momentum keeps the base's gap: the engine's fading saw
///   hits at age 130, back within reach, and again after the clear its spin sets then, where the
///   dummy's pixel edge misses the blade 11.9 px out at 20° at that age, so the sim's saw first
///   touches it after the clear and hits once.
/// - Bigger Saw past rank 5 fades the bigger saw over the next clear, so it hits twice as it
///   shrinks; the engine holds its rank-5 row.
/// - Sawing Momentum's spin of 14 × 1.6° a frame from rank 6 clears the saw's hits while it is
///   still small enough to reach the dummy: a second hit before it flies off.
/// - Double The Logging's second saw counts its spin from half a turn on, so it forgets the dummy
///   13 steps in and hits twice before its fade; flown off by Sawing Momentum it keeps those two,
///   where the engine gives it the first saw's three. Malfunctioning Chainsaw blasts at each saw,
///   where the engine blasts once a cast.
/// - Sawing Momentum flies the saw off before its fade, past the dummy's reach: its blast lands
///   648 px off and Chaining Uppercut's second throw never comes; with Bigger Saw the engine takes
///   both nodes' hits off the one window the flown saw has left.
const GAPS: [Gap; 83] = [
    (&[("double_the_logging", 1)], 3.09, 4.09),
    (&[("double_the_logging", 2)], 3.18, 4.18),
    (&[("double_the_logging", 3)], 3.27, 4.27),
    (&[("double_the_logging", 4)], 3.36, 4.36),
    (&[("double_the_logging", 5)], 3.45, 4.45),
    (&[("double_the_logging", 6)], 3.54, 4.54),
    (&[("double_the_logging", 7)], 3.63, 4.63),
    (&[("double_the_logging", 8)], 3.72, 4.72),
    (&[("chaining_uppercut", 1)], 3.0048, 4.0048),
    (&[("chaining_uppercut", 2)], 3.0192, 4.0192),
    (&[("chaining_uppercut", 3)], 3.0432, 4.0432),
    (&[("chaining_uppercut", 4)], 3.0768, 4.0768),
    (&[("chaining_uppercut", 5)], 3.12, 4.12),
    (&[("chaining_uppercut", 6)], 3.1728, 4.1728),
    (&[("chaining_uppercut", 7)], 3.2352, 4.2352),
    (&[("chaining_uppercut", 8)], 3.3072, 4.3072),
    (&[("bigger_saw", 6)], 4.0, 3.0),
    (&[("bigger_saw", 7)], 4.0, 3.0),
    (&[("bigger_saw", 8)], 4.0, 3.0),
    (&[("malfunctioning_chainsaw", 1)], 3.15, 4.15),
    (&[("malfunctioning_chainsaw", 2)], 3.3, 4.3),
    (&[("malfunctioning_chainsaw", 3)], 3.45, 4.45),
    (&[("malfunctioning_chainsaw", 4)], 3.6, 4.6),
    (&[("malfunctioning_chainsaw", 5)], 3.75, 4.75),
    (&[("malfunctioning_chainsaw", 6)], 3.9, 4.9),
    (&[("malfunctioning_chainsaw", 7)], 4.05, 5.05),
    (&[("malfunctioning_chainsaw", 8)], 4.2, 5.2),
    (&[("woodcutters_madness", 1)], 3.3333, 4.333),
    (&[("woodcutters_madness", 2)], 3.6667, 4.667),
    (&[("woodcutters_madness", 3)], 4.0, 5.0),
    (&[("woodcutters_madness", 4)], 4.3333, 5.334),
    (&[("woodcutters_madness", 5)], 4.6667, 5.667),
    (&[("woodcutters_madness", 6)], 5.0, 6.001),
    (&[("sawing_momentum", 6)], 3.0, 2.0),
    (
        &[("double_the_logging", 1), ("chaining_uppercut", 1)],
        3.0948,
        4.0948,
    ),
    (
        &[("double_the_logging", 1), ("chaining_uppercut", 8)],
        3.3972,
        4.3972,
    ),
    (
        &[("double_the_logging", 8), ("chaining_uppercut", 1)],
        3.7248,
        4.7248,
    ),
    (
        &[("double_the_logging", 8), ("chaining_uppercut", 8)],
        4.0272,
        5.0272,
    ),
    (&[("double_the_logging", 1), ("bigger_saw", 8)], 4.09, 3.09),
    (&[("double_the_logging", 8), ("bigger_saw", 8)], 4.72, 3.72),
    (
        &[("double_the_logging", 1), ("malfunctioning_chainsaw", 1)],
        3.2445,
        4.24,
    ),
    (
        &[("double_the_logging", 1), ("malfunctioning_chainsaw", 8)],
        4.326,
        5.326,
    ),
    (
        &[("double_the_logging", 8), ("malfunctioning_chainsaw", 1)],
        3.906,
        4.906,
    ),
    (
        &[("double_the_logging", 8), ("malfunctioning_chainsaw", 8)],
        5.208,
        6.208,
    ),
    (
        &[("double_the_logging", 1), ("woodcutters_madness", 1)],
        3.4233,
        4.423,
    ),
    (
        &[("double_the_logging", 1), ("woodcutters_madness", 6)],
        5.09,
        6.091,
    ),
    (
        &[("double_the_logging", 8), ("woodcutters_madness", 1)],
        4.0533,
        5.053,
    ),
    (
        &[("double_the_logging", 8), ("woodcutters_madness", 6)],
        5.72,
        6.721,
    ),
    (
        &[("double_the_logging", 1), ("sawing_momentum", 1)],
        2.06,
        2.09,
    ),
    (
        &[("double_the_logging", 1), ("sawing_momentum", 6)],
        3.06,
        2.09,
    ),
    (
        &[("double_the_logging", 8), ("sawing_momentum", 1)],
        2.48,
        2.72,
    ),
    (
        &[("double_the_logging", 8), ("sawing_momentum", 6)],
        3.48,
        2.72,
    ),
    (
        &[("chaining_uppercut", 1), ("bigger_saw", 8)],
        4.0048,
        3.0048,
    ),
    (
        &[("chaining_uppercut", 8), ("bigger_saw", 8)],
        4.3072,
        3.3072,
    ),
    (
        &[("chaining_uppercut", 1), ("malfunctioning_chainsaw", 1)],
        3.1548,
        4.1548,
    ),
    (
        &[("chaining_uppercut", 1), ("malfunctioning_chainsaw", 8)],
        4.2048,
        5.2048,
    ),
    (
        &[("chaining_uppercut", 8), ("malfunctioning_chainsaw", 1)],
        3.4572,
        4.4572,
    ),
    (
        &[("chaining_uppercut", 8), ("malfunctioning_chainsaw", 8)],
        4.5072,
        5.5072,
    ),
    (
        &[("chaining_uppercut", 1), ("woodcutters_madness", 1)],
        3.3381,
        4.3378,
    ),
    (
        &[("chaining_uppercut", 1), ("woodcutters_madness", 6)],
        5.0048,
        6.0058,
    ),
    (
        &[("chaining_uppercut", 8), ("woodcutters_madness", 1)],
        3.6405,
        4.6402,
    ),
    (
        &[("chaining_uppercut", 8), ("woodcutters_madness", 6)],
        5.3072,
        6.3082,
    ),
    (
        &[("chaining_uppercut", 1), ("sawing_momentum", 6)],
        3.0024,
        2.0048,
    ),
    (
        &[("chaining_uppercut", 8), ("sawing_momentum", 1)],
        2.1536,
        2.3072,
    ),
    (
        &[("chaining_uppercut", 8), ("sawing_momentum", 6)],
        3.1536,
        2.3072,
    ),
    (
        &[("bigger_saw", 8), ("malfunctioning_chainsaw", 1)],
        4.15,
        3.15,
    ),
    (
        &[("bigger_saw", 8), ("malfunctioning_chainsaw", 8)],
        5.2,
        4.2,
    ),
    (
        &[("bigger_saw", 8), ("woodcutters_madness", 1)],
        4.3333,
        3.333,
    ),
    (&[("bigger_saw", 8), ("woodcutters_madness", 6)], 6.0, 5.001),
    (&[("bigger_saw", 1), ("sawing_momentum", 1)], 2.0, 1.0),
    (&[("bigger_saw", 1), ("sawing_momentum", 6)], 3.0, 1.0),
    (&[("bigger_saw", 8), ("sawing_momentum", 1)], 2.0, 1.0),
    (&[("bigger_saw", 8), ("sawing_momentum", 6)], 3.0, 1.0),
    (
        &[("malfunctioning_chainsaw", 1), ("woodcutters_madness", 1)],
        3.4833,
        4.483,
    ),
    (
        &[("malfunctioning_chainsaw", 1), ("woodcutters_madness", 6)],
        5.15,
        6.151,
    ),
    (
        &[("malfunctioning_chainsaw", 8), ("woodcutters_madness", 1)],
        4.5333,
        5.533,
    ),
    (
        &[("malfunctioning_chainsaw", 8), ("woodcutters_madness", 6)],
        6.2,
        7.201,
    ),
    (
        &[("malfunctioning_chainsaw", 1), ("sawing_momentum", 1)],
        2.0,
        2.15,
    ),
    (
        &[("malfunctioning_chainsaw", 1), ("sawing_momentum", 6)],
        3.0,
        2.15,
    ),
    (
        &[("malfunctioning_chainsaw", 8), ("sawing_momentum", 1)],
        2.0,
        3.2,
    ),
    (
        &[("malfunctioning_chainsaw", 8), ("sawing_momentum", 6)],
        3.0,
        3.2,
    ),
    (
        &[("woodcutters_madness", 1), ("sawing_momentum", 6)],
        3.3333,
        2.333,
    ),
    (
        &[("woodcutters_madness", 6), ("sawing_momentum", 6)],
        5.0,
        4.001,
    ),
];

fn made(ranks: &[(&str, u32)], cast: u64, logging: bool, uppercut: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, cast, |spawns, tree| {
        apply_rolled(spawns, tree, logging, uppercut)
    })
}

fn play(ranks: &[(&str, u32)], cast: u64, logging: bool, uppercut: bool) -> Timeline {
    parity::play(SKILL, &made(ranks, cast, logging, uppercut), 1)
}

/// The odds of `node`'s roll among `ranks`.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let rolled = ranks.iter().filter(|(n, _)| *n == node);
    rolled
        .map(|&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
        .sum()
}

/// Hits a cast is expected to land, both rolls at their odds, averaged over a turn of casts.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (logging, uppercut) = (odds(ranks, LOGGING), odds(ranks, UPPERCUT));
    let at = |p: f32, lucky: bool| if lucky { p } else { 1. - p };
    let cast = |cast| {
        let outcomes = [(false, false), (true, false), (false, true), (true, true)];
        let weighed = outcomes
            .into_iter()
            .map(|(l, u)| (at(logging, l) * at(uppercut, u), l, u));
        weighed
            .filter(|&(odds, ..)| odds > 0.)
            .map(|(odds, l, u)| odds * parity::weighted(&play(ranks, cast, l, u)))
            .sum::<f32>()
    };
    (0..CASTS).map(cast).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Each frame's shapes of `object`, by frame.
fn shapes<'a>(
    timeline: &'a Timeline,
    object: &'a str,
) -> impl Iterator<Item = (usize, &'a crate::skill_sim::Shape)> {
    let frames = timeline.frames.iter().enumerate();
    frames.flat_map(move |(f, frame)| {
        let own = frame
            .iter()
            .filter(move |shape| shape.object.name == object);
        own.map(move |shape| (f, shape))
    })
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_saw_hits_on_its_first_touch_and_once_its_fade_brings_it_back_into_reach() {
    let timeline = play(&[], 0, false, false);
    assert_eq!(timeline.hits, [2, 5, 133]);
    let (_, last) = shapes(&timeline, SAW).last().expect("a saw");
    assert!(last.scale[0] < 0.05, "{}", last.scale[0]);
}

#[test]
fn double_the_logging_sticks_a_second_saw_on_the_far_side_of_the_dummy() {
    let timeline = play(&[(LOGGING, 1)], 0, true, false);
    let born: Vec<_> = shapes(&timeline, SAW).filter(|(_, s)| s.age == 1).collect();
    assert_eq!(born.len(), 2);
    assert!(
        born.iter()
            .all(|(_, s)| (distance(s.pos, DUMMY) - 8.).abs() < 1e-3)
    );
    let apart = (born[1].1.angle - born[0].1.angle).rem_euclid(360.);
    assert!((apart - 180.).abs() < 1e-3, "{apart}");
    // Its spin counts from half a turn on, so it forgets the dummy 13 steps in, still small.
    assert_eq!(timeline.hits, [2, 5, 5, 17, 133, 133]);
}

#[test]
fn chaining_uppercut_lands_the_dummy_for_eight_percent_a_rank_after_each_low_throw() {
    let timeline = play(&[(UPPERCUT, 2)], 0, false, true);
    let shares = timeline.effects.damage.iter().map(|d| d.share);
    assert_eq!(shares.filter(|s| (s - 0.16).abs() < 1e-6).count(), 2);
    let missed = play(&[(UPPERCUT, 2)], 0, false, false);
    assert!(missed.effects.damage.iter().all(|d| d.share == 1.));
}

#[test]
fn bigger_saw_grows_the_saw_and_its_fade_by_fifteen_percent_a_rank() {
    let spawns = made(&[("bigger_saw", 2)], 0, false, false);
    let saw = &spawns[0].procs[0].spawn;
    let max = saw.grow.and_then(|grow| grow.max).unwrap_or(0.);
    assert!((max - 0.65).abs() < 1e-6, "{max}");
    assert_eq!(saw.fade, 26);
}

#[test]
fn malfunctioning_chainsaw_blasts_where_the_saw_ends() {
    let timeline = play(&[("malfunctioning_chainsaw", 2)], 0, false, false);
    let (_, saw) = shapes(&timeline, SAW).last().expect("a saw");
    let (_, blast) = shapes(&timeline, BLAST).next().expect("a blast");
    assert!(distance(blast.pos, saw.pos) < 1e-3);
    let shares: Vec<f32> = timeline.effects.damage.iter().map(|d| d.share).collect();
    assert!(shares.iter().any(|s| (s - 0.3).abs() < 1e-6), "{shares:?}");
}

#[test]
fn woodcutters_madness_rings_the_player_on_every_third_cast_ten_steps_apart() {
    let ranks = [("woodcutters_madness", 2)];
    let rings = |cast| {
        let made = made(&ranks, cast, false, false).into_iter();
        made.filter(|s| s.object == RING).collect::<Vec<_>>()
    };
    assert!(rings(0).is_empty() && rings(1).is_empty());
    let ring = &rings(2)[0];
    let frames: Vec<u32> = ring.layout.iter().map(|place| place.frame).collect();
    assert_eq!(frames, [2, 12]);
    let max = ring.grow.and_then(|grow| grow.max).unwrap_or(0.);
    assert!((max - 2.25).abs() < 1e-5, "{max}");
    assert_eq!(play(&ranks, 2, false, false).hits.len(), 3 + 2);
}

#[test]
fn sawing_momentum_spins_the_saw_faster_and_sends_it_off_along_its_blade() {
    let timeline = play(&[("sawing_momentum", 1)], 0, false, false);
    let saw: Vec<_> = shapes(&timeline, SAW).map(|(_, s)| s).collect();
    assert!((saw[2].angle - saw[1].angle - 15.4).abs() < 1e-3);
    let off = |i: usize| distance(saw[i].pos, DUMMY);
    let flown = (0..saw.len())
        .find(|&i| off(i) > 8.5)
        .expect("it flies off");
    assert_eq!(saw[flown].age, 123);
    assert!((off(flown + 1) - off(flown) - 8.).abs() < 1e-3);
    assert_eq!(timeline.hits, [2, 5]);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Each shaping node at every rank, and every pair of them at their lowest and highest ranks.
fn sets() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for ra in [1, top(a)] {
                sets.extend([1, top(b)].map(|rb| vec![(a, ra), (b, rb)]));
            }
        }
    }
    sets
}

#[test]
#[ignore]
fn print_sweep() {
    for ranks in sets() {
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        println!("(&{ranks:?}, {sim:.4}, {engine:.4}),");
    }
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &sets() {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
