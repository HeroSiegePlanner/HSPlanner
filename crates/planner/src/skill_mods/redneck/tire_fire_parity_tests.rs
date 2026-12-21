//! The engine's dummy hits held to the sim's as Tire Fire's nodes play: the tires rolling through
//! the dummy, Bouncy Tire's and Loose Tire's landing pulses and Donuts' widening circle. The
//! dummy stands 48 px out, where the tire first lands; the Sep 16 exe makes no pulse there
//! without Bouncy Tire or Loose Tire, so the engine's base is the tire's one hit.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "tire_fire";
const PULSE: &str = "Explosion_Item_obj:Pulse";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "increased_stock",
    "scaling_up",
    "bouncy_tire",
    "monster_truck_tire",
    "mini_tires",
    "donuts",
    "loose_tire",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the engine's rows do not follow the sim.
/// - Bouncy Tire and Donuts, with their pairs, follow the sim with the dummy 8 px further out and
///   8 px closer: at 48 px it stands in the pulse ring's empty middle and the circle passes wide.
/// - The other pairs here keep the single-node rows, since a pair row there pulls sampled builds
///   of three to five nodes further from the sim.
const GAPS: [Gap; 31] = [
    (&[("bouncy_tire", 1)], 1.0, 2.15),
    (&[("bouncy_tire", 2)], 1.0, 2.3),
    (&[("bouncy_tire", 3)], 1.0, 2.45),
    (&[("bouncy_tire", 4)], 1.0, 2.6),
    (&[("bouncy_tire", 5)], 1.0, 2.75),
    (&[("donuts", 1)], 0.0, 1.0),
    (&[("donuts", 2)], 0.0, 1.0),
    (&[("donuts", 3)], 0.0, 1.0),
    (&[("donuts", 4)], 0.0, 1.0),
    (&[("donuts", 5)], 0.0, 1.0),
    (&[("donuts", 6)], 0.0, 1.0),
    (&[("increased_stock", 1), ("donuts", 1)], 0.0, 1.0),
    (&[("increased_stock", 1), ("donuts", 6)], 0.0, 1.0),
    (&[("increased_stock", 6), ("donuts", 1)], 2.0, 1.0),
    (&[("increased_stock", 6), ("donuts", 6)], 2.0, 1.0),
    (&[("scaling_up", 1), ("donuts", 1)], 0.0, 1.0),
    (&[("scaling_up", 1), ("donuts", 6)], 0.0, 1.0),
    (&[("bouncy_tire", 1), ("mini_tires", 6)], 19.95, 17.65),
    (&[("bouncy_tire", 5), ("mini_tires", 6)], 27.75, 24.25),
    (&[("bouncy_tire", 1), ("donuts", 1)], 1.15, 2.3),
    (&[("bouncy_tire", 1), ("donuts", 6)], 1.15, 2.3),
    (&[("bouncy_tire", 5), ("donuts", 1)], 1.75, 3.5),
    (&[("bouncy_tire", 5), ("donuts", 6)], 1.75, 3.5),
    (&[("mini_tires", 6), ("donuts", 1)], 0.0, 5.0),
    (&[("mini_tires", 6), ("donuts", 6)], 0.0, 5.0),
    (&[("mini_tires", 6), ("loose_tire", 1)], 40.0, 22.5),
    (&[("mini_tires", 6), ("loose_tire", 6)], 115.0, 60.0),
    (&[("donuts", 1), ("loose_tire", 1)], 3.5, 6.2501),
    (&[("donuts", 1), ("loose_tire", 6)], 11.0, 17.4996),
    (&[("donuts", 6), ("loose_tire", 1)], 3.5, 6.2501),
    (&[("donuts", 6), ("loose_tire", 6)], 11.0, 17.4996),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn play(ranks: &[(&str, u32)]) -> Timeline {
    parity::play(SKILL, &made(ranks), 1)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Where each `object` is made, by the frame it is made on.
fn made_at(timeline: &Timeline, object: &str) -> Vec<(usize, [f32; 2])> {
    let frames = timeline.frames.iter().enumerate();
    let born = frames.flat_map(|(f, frame)| frame.iter().map(move |shape| (f, shape)));
    born.filter(|(_, shape)| shape.object.name == object && shape.age == 1)
        .map(|(f, shape)| (f, shape.pos))
        .collect()
}

#[test]
fn the_tire_hits_once_and_lands_no_pulse_without_bouncy_or_loose_tire() {
    let timeline = play(&[]);
    assert_eq!(timeline.hits.len(), 1, "{:?}", timeline.hits);
    assert!(made_at(&timeline, PULSE).is_empty());
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn bouncy_tire_pulses_at_every_landing_and_the_tire_keeps_whom_it_hit() {
    let timeline = play(&[("bouncy_tire", 2)]);
    let pulses = made_at(&timeline, PULSE);
    assert_eq!(pulses.len(), 5, "{pulses:?}");
    let apart = pulses
        .windows(2)
        .map(|w| (w[1].0 - w[0].0, w[1].1[0] - w[0].1[0]));
    assert!(
        apart
            .into_iter()
            .all(|(frames, px)| frames == 32 && px == 96.)
    );
    assert_eq!(timeline.hits.len(), 1, "{:?}", timeline.hits);
    let made = made(&[("bouncy_tire", 2)]);
    let pulse = &made[0].hops.as_ref().expect("hops").lands[0][0];
    assert_eq!(pulse.share, Some(1.3));
}

#[test]
fn loose_tire_falls_2_25_times_as_fast_and_two_of_its_pulses_ring_the_dummy() {
    let timeline = play(&[("loose_tire", 1)]);
    let pulses = made_at(&timeline, PULSE);
    assert_eq!(
        (pulses[0].0, pulses[1].0 - pulses[0].0),
        (13, 15),
        "{pulses:?}"
    );
    assert_eq!(timeline.hits.len(), 3, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - (1. + 2. * 1.75)).abs() < 1e-3);
}

#[test]
fn mini_tires_roll_2r_more_tires_8_degrees_apart_at_0_4_of_the_size_and_24_degrees_off_miss() {
    let made = made(&[("mini_tires", 3)]);
    let headings: Vec<f32> = made.iter().filter_map(|tire| tire.heading).collect();
    assert_eq!(headings, [-24., -16., -8., 0., 8., 16., 24.]);
    assert!(made.iter().all(|tire| tire.scale == Some([0.4; 2])));
    assert_eq!(play(&[("mini_tires", 3)]).hits.len(), 5);
}

#[test]
fn donuts_circle_the_player_from_8_px_out_and_pass_wide_of_the_dummy() {
    let timeline = play(&[("donuts", 1)]);
    let tire = |frame: usize| timeline.frames[frame][0].pos;
    let radius = |at: [f32; 2]| at[0].hypot(at[1]);
    assert!((radius(tire(41)) - radius(tire(21)) - 23.).abs() < 0.5);
    assert!(timeline.hits.is_empty(), "{:?}", timeline.hits);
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
