//! The engine's dummy hits held to the sim's as Apocalyptic Thunder's nodes play: Speed of
//! Sound's size, Spontaneous Rupture's strikes, Lightning Rod's waves, Symphony of the Storm's
//! echoes and Superstorm's shockwave.
use super::{ECHO_SPREAD, apply_rolled};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Placement, Spawn};
use std::cell::RefCell;
use std::collections::HashMap;

const CLASS: &str = "stormweaver";
const SKILL: &str = "apocalyptic_thunder";
const ROD: &str = "lightning_rod";
const SYMPHONY: &str = "symphony_of_the_storm";
const STRIKE: &str = "Stormweaver_Apocalyptic_Thunder_obj";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "speed_of_sound",
    "spontanious_rupture",
    ROD,
    SYMPHONY,
    "superstorm",
];

thread_local! {
    /// Odds an echo lands, by its size's bits.
    static LANDS: RefCell<HashMap<u32, f32>> = RefCell::new(HashMap::new());
}

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds each node's row on its own; the sim plays case 396 with the player 160 px left
/// of the dummy and the cursor 30 px above it.
/// - Lightning Rod's waves walk 64 px a strike along the throw, away from the player and up past
///   the cursor, so they miss the dummy unless Speed of Sound makes them big enough to reach back
///   to it; the engine's 0.0624r is a wave landing at every aim from 45° to 135°.
/// - Speed of Sound makes the echoes big enough to land from every spot irandom gives them, where
///   the engine keeps the unchanged size's 3 % misses; Lightning Rod's 0.7 shrinks them, and
///   their odds of landing with it.
/// - Spontaneous Rupture rolls on the hits of every wave and echo too, where the engine rolls it
///   on the first strike's two hits only.
const GAPS: [Gap; 30] = [
    (&[("lightning_rod", 1)], 2.0, 2.0624),
    (&[("lightning_rod", 2)], 2.0, 2.1248),
    (&[("lightning_rod", 3)], 2.0, 2.1872),
    (&[("lightning_rod", 4)], 2.0, 2.2496),
    (&[("lightning_rod", 5)], 2.0, 2.312),
    (&[("lightning_rod", 6)], 2.0, 2.3744),
    (&[("speed_of_sound", 1), ("lightning_rod", 1)], 2.0, 2.0624),
    (&[("speed_of_sound", 1), ("lightning_rod", 6)], 2.0, 2.3744),
    (&[("speed_of_sound", 8), ("lightning_rod", 1)], 2.24, 2.0624),
    (&[("speed_of_sound", 8), ("lightning_rod", 6)], 3.44, 2.3744),
    (
        &[("speed_of_sound", 1), ("symphony_of_the_storm", 1)],
        5.904,
        5.79,
    ),
    (
        &[("speed_of_sound", 1), ("symphony_of_the_storm", 6)],
        9.8559,
        9.62,
    ),
    (
        &[("speed_of_sound", 8), ("symphony_of_the_storm", 1)],
        5.904,
        5.79,
    ),
    (
        &[("speed_of_sound", 8), ("symphony_of_the_storm", 6)],
        9.8559,
        9.62,
    ),
    (
        &[("spontanious_rupture", 1), ("lightning_rod", 1)],
        2.016,
        2.0784,
    ),
    (
        &[("spontanious_rupture", 1), ("lightning_rod", 6)],
        2.016,
        2.3904,
    ),
    (
        &[("spontanious_rupture", 8), ("lightning_rod", 1)],
        3.024,
        3.0864,
    ),
    (
        &[("spontanious_rupture", 8), ("lightning_rod", 6)],
        3.024,
        3.3984,
    ),
    (
        &[("spontanious_rupture", 1), ("symphony_of_the_storm", 1)],
        5.832,
        5.806,
    ),
    (
        &[("spontanious_rupture", 1), ("symphony_of_the_storm", 6)],
        9.6948,
        9.636,
    ),
    (
        &[("spontanious_rupture", 8), ("symphony_of_the_storm", 1)],
        8.748,
        6.814,
    ),
    (
        &[("spontanious_rupture", 8), ("symphony_of_the_storm", 6)],
        14.5422,
        10.644,
    ),
    (
        &[("lightning_rod", 1), ("symphony_of_the_storm", 1)],
        5.6428,
        5.8524,
    ),
    (
        &[("lightning_rod", 1), ("symphony_of_the_storm", 6)],
        9.3303,
        9.6824,
    ),
    (
        &[("lightning_rod", 6), ("symphony_of_the_storm", 1)],
        4.9283,
        6.1644,
    ),
    (
        &[("lightning_rod", 6), ("symphony_of_the_storm", 6)],
        7.8926,
        9.9944,
    ),
    (&[("lightning_rod", 1), ("superstorm", 1)], 3.85, 3.9124),
    (&[("lightning_rod", 1), ("superstorm", 6)], 8.1, 8.1624),
    (&[("lightning_rod", 6), ("superstorm", 1)], 3.85, 4.2244),
    (&[("lightning_rod", 6), ("superstorm", 6)], 8.1, 8.4744),
];

fn made(ranks: &[(&str, u32)], cast: u64, lucky: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply_rolled(base, &tree, lucky)
}

/// Damage-weighted hits of a use, Lightning Rod's and Spontaneous Rupture's rolls at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let rolled = ranks.iter().filter(|(node, _)| *node == ROD);
    let rod: f32 = rolled
        .map(|&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
        .sum();
    let outcomes = [(false, 1. - rod), (true, rod)].into_iter();
    outcomes
        .filter(|&(_, odds)| odds > 0.)
        .map(|(lucky, odds)| odds * cast(ranks, lucky))
        .sum()
}

/// Hits of a cast whose Lightning Rod roll comes up `lucky`, its echoes struck where the first
/// strikes and counted at the odds they land.
fn cast(ranks: &[(&str, u32)], lucky: bool) -> f32 {
    let quiet = ranks.iter().filter(|(node, _)| *node != SYMPHONY).copied();
    let quiet: Vec<_> = quiet.collect();
    let without = parity::expected(SKILL, &made(&quiet, 0, lucky));
    if quiet.len() == ranks.len() {
        return without;
    }
    let spawns = made(ranks, 0, lucky);
    let with = parity::expected(SKILL, &spawns);
    without + lands(&spawns[0]) * (with - without)
}

/// Odds an echo as big as `first` lands on the dummy from the 65 × 65 spots irandom gives it.
fn lands(first: &Spawn) -> f32 {
    let size = first.scale.unwrap_or([1., 1.])[0];
    let known = LANDS.with(|lands| lands.borrow().get(&size.to_bits()).copied());
    known.unwrap_or_else(|| {
        let half = ECHO_SPREAD as i32 / 2;
        let spots = (-half..=half).flat_map(|x| (-half..=half).map(move |y| [x, y]));
        let hits = |[x, y]: [i32; 2]| {
            let echo = Spawn {
                layout: vec![Placement {
                    frame: 0,
                    offset: [x as f32, y as f32],
                }],
                procs: Vec::new(),
                ..first.clone()
            };
            !parity::play(SKILL, &[echo], 1).hits.is_empty()
        };
        let landed = spots.clone().filter(|&spot| hits(spot)).count();
        let odds = landed as f32 / spots.count() as f32;
        LANDS.with(|lands| lands.borrow_mut().insert(size.to_bits(), odds));
        odds
    })
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The frames on which strikes first show, counted from the first.
fn strikes(ranks: &[(&str, u32)], lucky: bool) -> Vec<usize> {
    let timeline = parity::play(SKILL, &made(ranks, 0, lucky), 1);
    let frames = timeline.frames.iter().enumerate();
    let born = frames.flat_map(|(frame, shapes)| {
        let new = shapes
            .iter()
            .filter(|s| s.object.name == STRIKE && s.age == 1);
        new.map(move |_| frame)
    });
    let born: Vec<usize> = born.collect();
    born.iter().map(|frame| frame - born[0]).collect()
}

#[test]
fn the_bolt_strikes_twice() {
    let hits = parity::play(SKILL, &made(&[], 0, false), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn each_echo_and_wave_strikes_ten_steps_after_the_one_before() {
    assert_eq!(
        strikes(&[("symphony_of_the_storm", 1)], false),
        [0, 10, 20, 30]
    );
    assert_eq!(strikes(&[(ROD, 1)], true), [0, 10, 20, 30, 40]);
}

#[test]
fn superstorms_shockwave_hits_once_with_its_share() {
    let timeline = parity::play(SKILL, &made(&[("superstorm", 1)], 0, false), 1);
    assert_eq!(timeline.hits.len(), 3, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 3.85).abs() < 1e-3);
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
