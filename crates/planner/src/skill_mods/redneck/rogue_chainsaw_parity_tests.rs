//! The engine's dummy hits held to the sim's as Rogue Chainsaw's nodes play: the saw's spin and
//! life, Slice Em Up's creep, Gone Wild's flight, Shredding Squad's launched saws, Circle of
//! Cutting's ring and return, Homing Chainsaws, Empty The Workbag's second saw and the chain.
use super::apply_rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "rogue_chainsaw";
const WORKBAG: &str = "empty_the_workbag";
const CHAIN: &str = "Redneck_Rogue_Chainsaw_Chain_obj";
const DUMMY: [f32; 2] = [160., 0.];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "overheating_engine",
    "full_gas_tank",
    "slice_em_up",
    "engine_gone_wild",
    "shredding_squad",
    "circle_of_cutting",
    "homing_chainsaws",
    "empty_the_workbag",
    "chaining_chainsaws",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the engine's rows do not follow the sim.
/// - Empty The Workbag, with its pairs, follows the sim with the dummy 8 px further out: at
///   160 px its second saw passes wide of it.
/// - The other pairs here keep the single-node rows, since a pair row there pulls sampled builds
///   of three to five nodes further from the sim.
#[allow(clippy::approx_constant)]
const GAPS: [Gap; 40] = [
    (&[("empty_the_workbag", 1)], 4.0, 4.32),
    (&[("empty_the_workbag", 2)], 4.0, 4.64),
    (&[("empty_the_workbag", 3)], 4.0, 4.96),
    (&[("empty_the_workbag", 4)], 4.0, 5.28),
    (&[("empty_the_workbag", 5)], 4.0, 5.6),
    (&[("empty_the_workbag", 6)], 4.0, 5.92),
    (
        &[("overheating_engine", 1), ("engine_gone_wild", 1)],
        4.0,
        5.15,
    ),
    (
        &[("overheating_engine", 1), ("engine_gone_wild", 8)],
        4.0,
        6.2,
    ),
    (
        &[("overheating_engine", 8), ("engine_gone_wild", 1)],
        8.0,
        10.3,
    ),
    (
        &[("overheating_engine", 8), ("engine_gone_wild", 8)],
        8.0,
        12.4,
    ),
    (
        &[("overheating_engine", 1), ("empty_the_workbag", 1)],
        4.0,
        4.32,
    ),
    (
        &[("overheating_engine", 1), ("empty_the_workbag", 6)],
        4.0,
        5.92,
    ),
    (
        &[("overheating_engine", 8), ("empty_the_workbag", 1)],
        8.0,
        8.64,
    ),
    (
        &[("overheating_engine", 8), ("empty_the_workbag", 6)],
        8.0,
        11.84,
    ),
    (&[("full_gas_tank", 1), ("empty_the_workbag", 1)], 4.0, 4.32),
    (&[("full_gas_tank", 1), ("empty_the_workbag", 6)], 4.0, 5.92),
    (
        &[("full_gas_tank", 8), ("empty_the_workbag", 1)],
        10.0,
        10.8,
    ),
    (
        &[("full_gas_tank", 8), ("empty_the_workbag", 6)],
        10.0,
        14.8,
    ),
    (
        &[("full_gas_tank", 8), ("chaining_chainsaws", 1)],
        10.14,
        10.35,
    ),
    (
        &[("full_gas_tank", 8), ("chaining_chainsaws", 8)],
        15.04,
        22.6,
    ),
    (&[("slice_em_up", 1), ("shredding_squad", 1)], 2.02, 1.515),
    (&[("slice_em_up", 1), ("shredding_squad", 6)], 2.02, 1.515),
    (&[("slice_em_up", 1), ("empty_the_workbag", 1)], 3.0, 3.24),
    (&[("slice_em_up", 1), ("empty_the_workbag", 6)], 3.0, 4.44),
    (&[("slice_em_up", 6), ("empty_the_workbag", 1)], 4.24, 4.32),
    (&[("slice_em_up", 6), ("empty_the_workbag", 6)], 5.44, 5.92),
    (
        &[("slice_em_up", 1), ("chaining_chainsaws", 1)],
        3.14,
        3.105,
    ),
    (&[("slice_em_up", 1), ("chaining_chainsaws", 8)], 8.04, 6.78),
    (
        &[("engine_gone_wild", 1), ("empty_the_workbag", 1)],
        5.15,
        5.47,
    ),
    (
        &[("engine_gone_wild", 1), ("empty_the_workbag", 6)],
        5.15,
        7.07,
    ),
    (
        &[("engine_gone_wild", 8), ("empty_the_workbag", 1)],
        6.2,
        6.52,
    ),
    (
        &[("engine_gone_wild", 8), ("empty_the_workbag", 6)],
        6.2,
        8.12,
    ),
    (
        &[("shredding_squad", 1), ("empty_the_workbag", 1)],
        2.1816,
        2.1009,
    ),
    (
        &[("shredding_squad", 1), ("empty_the_workbag", 6)],
        2.9896,
        2.5047,
    ),
    (
        &[("circle_of_cutting", 6), ("empty_the_workbag", 1)],
        2.32,
        1.32,
    ),
    (
        &[("circle_of_cutting", 6), ("empty_the_workbag", 6)],
        3.92,
        2.92,
    ),
    (
        &[("empty_the_workbag", 1), ("chaining_chainsaws", 1)],
        4.14,
        4.4712,
    ),
    (
        &[("empty_the_workbag", 1), ("chaining_chainsaws", 8)],
        9.04,
        9.7632,
    ),
    (
        &[("empty_the_workbag", 6), ("chaining_chainsaws", 1)],
        4.14,
        6.1272,
    ),
    (
        &[("empty_the_workbag", 6), ("chaining_chainsaws", 8)],
        9.04,
        13.3792,
    ),
];

fn made(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        apply_rolled(spawns, tree, lucky)
    })
}

fn play(ranks: &[(&str, u32)], lucky: bool) -> Timeline {
    parity::play(SKILL, &made(ranks, lucky), 1)
}

/// Hits a cast is expected to land, Empty The Workbag's second throws and the chains at their
/// odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let at = |lucky| parity::expected(SKILL, &made(ranks, lucky));
    let workbag = ranks.iter().filter(|(node, _)| *node == WORKBAG);
    let odds = workbag
        .map(|&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
        .sum::<f32>();
    let miss = at(false);
    miss + odds * (at(true) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Each spawn among `spawns` and every one they make, depth first.
fn every(spawns: &[Spawn]) -> Vec<&Spawn> {
    let mut all = Vec::new();
    for spawn in spawns {
        all.push(spawn);
        all.extend(every(&spawn.on_end));
        all.extend(spawn.procs.iter().map(|proc| &proc.spawn));
    }
    all
}

/// The saws spinning on the ground: the pieces that turn.
fn spinning(spawns: &[Spawn]) -> Vec<&Spawn> {
    let turns = |spawn: &&Spawn| spawn.orbit.is_some_and(|orbit| orbit.speed > 0.);
    every(spawns).into_iter().filter(turns).collect()
}

/// Where a spinning saw stands on its last frame.
fn last_place(saw: &Spawn) -> [f32; 2] {
    let from = saw
        .orbit
        .and_then(|orbit| orbit.drift)
        .map_or([0.; 2], |d| d.from);
    let offset = saw.route.last().copied().unwrap_or([0.; 2]);
    [from[0] + offset[0], from[1] + offset[1]]
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn aim() -> f32 {
    let fx = crate::skill_sim::skill(SKILL).expect("motion");
    fx.spawn[0].heading.unwrap_or(0.)
}

#[test]
fn the_spinning_saw_hits_once_a_turn() {
    let hits = play(&[], false).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn overheating_engine_and_full_gas_tank_spin_the_saw_faster_and_longer() {
    let saw = |ranks: &[(&str, u32)]| {
        let spawns = made(ranks, false);
        let saw = spinning(&spawns)[0];
        (saw.orbit.map_or(0., |orbit| orbit.speed), saw.life)
    };
    assert_eq!(saw(&[]), (12., Some(113)));
    assert_eq!(saw(&[("overheating_engine", 2)]).0, 12. * 1.3);
    // destroyTimer floor(150 × 1.3) = 195 frames from the cast, 37 of them before the spin.
    assert_eq!(saw(&[("full_gas_tank", 2)]).1, Some(158));
}

#[test]
fn shredding_squad_launches_its_saws_ten_degrees_apart_round_the_aim() {
    let spawns = made(&[("shredding_squad", 2)], false);
    let ways: Vec<f32> = spawns.iter().filter_map(|spawn| spawn.heading).collect();
    assert_eq!(ways.len(), 7);
    assert!((ways[3] - aim()).abs() < 1e-3, "{ways:?}");
    assert!(
        ways.windows(2)
            .all(|pair| (pair[1] - pair[0] - 10.).abs() < 1e-3)
    );
    let launched = |spawn: &&Spawn| !spawn.ability && spawn.share == Some(1.01);
    assert!(
        every(&spawns)
            .iter()
            .filter(|s| s.chance.is_none())
            .all(launched)
    );
    assert!(spinning(&spawns).is_empty());
}

#[test]
fn circle_of_cutting_rings_the_saws_round_the_player_and_brings_them_back() {
    let spawns = made(&[("circle_of_cutting", 1)], false);
    let saws = spinning(&spawns);
    assert_eq!(saws.len(), 5);
    for saw in saws {
        assert!(
            distance(last_place(saw), [0., 0.]) < 8.,
            "{:?}",
            last_place(saw)
        );
    }
}

#[test]
fn homing_chainsaws_pull_the_landed_saw_onto_the_dummy() {
    let spawns = made(&[("homing_chainsaws", 1)], false);
    let saw = spinning(&spawns)[0];
    assert!(
        distance(last_place(saw), DUMMY) <= 4.,
        "{:?}",
        last_place(saw)
    );
}

#[test]
fn engine_gone_wild_flies_the_saw_off_along_its_blade_faster_each_frame() {
    let spawns = made(&[("engine_gone_wild", 2)], false);
    let saw = spinning(&spawns)[0];
    let flight = &saw.on_end[0];
    assert_eq!(flight.share, Some(1.3));
    assert_eq!(flight.speed, 16.);
    assert_eq!(flight.accel.map(|accel| accel.from), Some(0.275));
    // Spun once on landing and each of its 113 frames after the hop.
    let blade = (aim() + 12. * 114.).rem_euclid(360.);
    assert!((flight.heading.unwrap_or(0.).rem_euclid(360.) - blade).abs() < 1e-2);
    assert!(play(&[("engine_gone_wild", 2)], false).hits.len() > play(&[], false).hits.len());
}

#[test]
fn empty_the_workbag_throws_a_second_saw_96_px_past_the_first() {
    let lucky = made(&[(WORKBAG, 1)], true);
    let unlucky = made(&[(WORKBAG, 1)], false);
    assert_eq!((lucky.len(), unlucky.len()), (3, 2));
    let reach = lucky[0].speed * 27.5;
    assert!((lucky[2].speed / lucky[0].speed - (1. + 96. / reach)).abs() < 1e-4);
    let past = spinning(&lucky);
    assert!((distance(last_place(past[1]), last_place(past[0])) - 96. * 149.6 / reach).abs() < 1.);
}

#[test]
fn chaining_chainsaws_rolls_its_chain_once_for_the_whole_saw() {
    let ranks = [("engine_gone_wild", 1), ("chaining_chainsaws", 1)];
    let spawns: Vec<Spawn> = made(&ranks, false)
        .iter()
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect();
    let rolling = every(&spawns).into_iter().filter(|spawn| {
        let chain = |proc: &crate::skill_effects::Proc| proc.once && proc.spawn.object == CHAIN;
        spawn.procs.iter().any(chain)
    });
    assert_eq!(rolling.count(), 3);
    // The saw's 4 turns and the flight's hit, and one chain of 3 jumps padding twice on the dummy.
    assert_eq!(parity::play(SKILL, &spawns, 1).hits.len(), 4 + 1 + 2);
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
