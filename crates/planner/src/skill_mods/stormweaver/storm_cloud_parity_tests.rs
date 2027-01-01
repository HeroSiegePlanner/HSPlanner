//! The engine's dummy hits held to the sim's as Storm Cloud's nodes play: Rapid and Intense
//! Glaciation's ticks, Supercell Storm's duration, Maelstorm's size, Thunder's Roar's cloud,
//! Orbiting Tempest's ring, Homing Tempest's pull, Aftershock's cloud, and the procs of Storm
//! Front, Apocalyptic Event, Destructive Cloudburst and Heatcharged Lightning.
use super::cast;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::cell::RefCell;

const CLASS: &str = "stormweaver";
const SKILL: &str = "storm_cloud";
const GLACIATION: &str = "rapid_and_intense_glaciation";
const SUPERCELL: &str = "supercell_storm";
const MAELSTORM: &str = "maelstorm";
const ROAR: &str = "thunders_roar";
const ORBITING: &str = "orbiting_tempest";
const HOMING: &str = "homing_tempest";
const AFTERSHOCK: &str = "aftershock";
const FRONT: &str = "storm_front";
const EVENT: &str = "apocalyptic_event";
const BURST: &str = "destructive_cloudburst";
const HEAT: &str = "heatcharged_lightning";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 11] = [
    GLACIATION, SUPERCELL, MAELSTORM, ROAR, ORBITING, HOMING, AFTERSHOCK, FRONT, EVENT, BURST, HEAT,
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the game's hits part from the engine's rows:
/// - Glaciation's faster ticks and Supercell's longer cloud multiply; the engine adds their rows.
/// - Thunder's Roar's cloud lands floor(80 × size) px past the cursor, beyond the dummy, unless
///   Homing Tempest brings it; the engine counts it as hitting like the first.
/// - Orbiting Tempest's clouds circle 140 px round the player at 1° a frame, so each crosses the
///   dummy for under 60 frames a lap, and a bigger cloud for longer; the engine counts 5 a cloud.
/// - Destructive Cloudburst's ring starts at 0° from the cloud, 30 px above the dummy, so only
///   the bolts heading down pass it; the engine counts every bolt.
/// - Heatcharged Lightning's flames rise from the cloud, 30 px above the dummy, and reach it only
///   once Homing Tempest has brought the cloud onto it; the engine keeps them as a DoT.
/// - A cloud's procs roll on each of its hits, so Glaciation's and Supercell's extra ticks,
///   Aftershock's cloud and Orbiting Tempest's passes change them; the engine adds each row alone.
const GAPS: [Gap; 162] = [
    (&[(GLACIATION, 1), (SUPERCELL, 1)], 25.0, 23.0),
    (&[(GLACIATION, 1), (SUPERCELL, 6)], 49.0, 43.0),
    (&[(GLACIATION, 6), (SUPERCELL, 1)], 89.0, 75.0),
    (&[(GLACIATION, 6), (SUPERCELL, 6)], 175.0, 95.0),
    (&[(ROAR, 1)], 17.0, 17.51),
    (&[(ROAR, 2)], 17.0, 18.02),
    (&[(ROAR, 3)], 17.0, 18.53),
    (&[(ROAR, 4)], 17.0, 19.04),
    (&[(ROAR, 5)], 17.0, 19.55),
    (&[(ROAR, 6)], 17.0, 20.06),
    (&[(ROAR, 7)], 17.0, 20.57),
    (&[(ROAR, 8)], 17.0, 21.08),
    (&[(ORBITING, 1)], 7.0, 10.0),
    (&[(ORBITING, 2)], 13.0, 15.0),
    (&[(ORBITING, 3)], 16.0, 20.0),
    (&[(ORBITING, 4)], 21.0, 25.0),
    (&[(ORBITING, 5)], 25.0, 30.0),
    (&[(ORBITING, 6)], 29.0, 35.0),
    (&[(BURST, 1)], 17.0, 17.51),
    (&[(BURST, 2)], 17.0, 19.04),
    (&[(BURST, 3)], 18.53, 21.59),
    (&[(BURST, 4)], 19.04, 25.16),
    (&[(BURST, 5)], 19.55, 29.75),
    (&[(BURST, 6)], 23.12, 35.36),
    (&[(BURST, 7)], 24.14, 41.99),
    (&[(BURST, 8)], 29.24, 49.64),
    (&[(GLACIATION, 1), (ROAR, 1)], 20.0, 20.51),
    (&[(GLACIATION, 1), (ROAR, 8)], 20.0, 24.08),
    (&[(GLACIATION, 6), (ROAR, 1)], 72.0, 72.51),
    (&[(GLACIATION, 6), (ROAR, 8)], 72.0, 76.08),
    (&[(GLACIATION, 1), (ORBITING, 1)], 8.0, 13.0),
    (&[(GLACIATION, 1), (ORBITING, 6)], 32.0, 38.0),
    (&[(GLACIATION, 6), (ORBITING, 1)], 21.0, 65.0),
    (&[(GLACIATION, 6), (ORBITING, 6)], 85.0, 90.0),
    (&[(GLACIATION, 1), (AFTERSHOCK, 1)], 27.5, 26.0),
    (&[(GLACIATION, 1), (AFTERSHOCK, 6)], 65.0, 56.0),
    (&[(GLACIATION, 6), (AFTERSHOCK, 1)], 98.7001, 78.0),
    (&[(GLACIATION, 6), (AFTERSHOCK, 6)], 232.2002, 108.0),
    (&[(GLACIATION, 1), (FRONT, 1)], 26.24, 25.304),
    (&[(GLACIATION, 1), (FRONT, 6)], 148.64, 129.344),
    (&[(GLACIATION, 6), (FRONT, 1)], 94.464, 77.304),
    (&[(GLACIATION, 6), (FRONT, 6)], 535.1046, 181.344),
    (&[(GLACIATION, 1), (EVENT, 1)], 22.0, 21.7),
    (&[(GLACIATION, 1), (EVENT, 6)], 32.0, 30.2),
    (&[(GLACIATION, 6), (EVENT, 1)], 79.2, 73.7),
    (&[(GLACIATION, 6), (EVENT, 6)], 115.2, 82.2),
    (&[(GLACIATION, 1), (BURST, 1)], 20.0, 20.51),
    (&[(GLACIATION, 1), (BURST, 8)], 34.4, 52.64),
    (&[(GLACIATION, 6), (BURST, 1)], 72.0, 72.51),
    (&[(GLACIATION, 6), (BURST, 8)], 123.84, 104.64),
    (&[(SUPERCELL, 1), (ROAR, 1)], 20.0, 20.51),
    (&[(SUPERCELL, 1), (ROAR, 8)], 20.0, 24.08),
    (&[(SUPERCELL, 6), (ROAR, 1)], 40.0, 40.51),
    (&[(SUPERCELL, 6), (ROAR, 8)], 40.0, 44.08),
    (&[(SUPERCELL, 1), (ORBITING, 1)], 10.0, 13.0),
    (&[(SUPERCELL, 1), (ORBITING, 6)], 35.0, 38.0),
    (&[(SUPERCELL, 6), (ORBITING, 1)], 17.0, 33.0),
    (&[(SUPERCELL, 6), (ORBITING, 6)], 67.0, 58.0),
    (&[(SUPERCELL, 1), (AFTERSHOCK, 1)], 27.2, 26.0),
    (&[(SUPERCELL, 1), (AFTERSHOCK, 6)], 63.2, 56.0),
    (&[(SUPERCELL, 6), (AFTERSHOCK, 1)], 53.2, 46.0),
    (&[(SUPERCELL, 6), (AFTERSHOCK, 6)], 119.2001, 76.0),
    (&[(SUPERCELL, 1), (FRONT, 1)], 26.24, 25.304),
    (&[(SUPERCELL, 1), (FRONT, 6)], 148.64, 129.344),
    (&[(SUPERCELL, 6), (FRONT, 1)], 52.48, 45.304),
    (&[(SUPERCELL, 6), (FRONT, 6)], 297.2802, 149.344),
    (&[(SUPERCELL, 1), (EVENT, 1)], 22.0, 21.7),
    (&[(SUPERCELL, 1), (EVENT, 6)], 32.0, 30.2),
    (&[(SUPERCELL, 6), (EVENT, 1)], 44.0, 41.7),
    (&[(SUPERCELL, 6), (EVENT, 6)], 64.0, 50.2),
    (&[(SUPERCELL, 1), (BURST, 1)], 20.0, 20.51),
    (&[(SUPERCELL, 1), (BURST, 8)], 34.4, 52.64),
    (&[(SUPERCELL, 6), (BURST, 1)], 40.0, 40.51),
    (&[(SUPERCELL, 6), (BURST, 8)], 68.8, 72.64),
    (&[(MAELSTORM, 1), (ROAR, 1)], 17.0, 17.51),
    (&[(MAELSTORM, 1), (ROAR, 8)], 17.0, 21.08),
    (&[(MAELSTORM, 8), (ROAR, 1)], 17.0, 17.51),
    (&[(MAELSTORM, 8), (ROAR, 8)], 17.0, 21.08),
    (&[(MAELSTORM, 1), (ORBITING, 1)], 7.0, 10.0),
    (&[(MAELSTORM, 1), (ORBITING, 6)], 30.0, 35.0),
    (&[(MAELSTORM, 8), (ORBITING, 1)], 14.0, 10.0),
    (&[(MAELSTORM, 8), (ORBITING, 6)], 50.0, 35.0),
    (&[(MAELSTORM, 1), (BURST, 1)], 17.0, 17.51),
    (&[(MAELSTORM, 1), (BURST, 8)], 29.24, 49.64),
    (&[(MAELSTORM, 8), (BURST, 1)], 17.0, 17.51),
    (&[(MAELSTORM, 8), (BURST, 8)], 29.24, 49.64),
    (&[(ROAR, 1), (ORBITING, 1)], 7.21, 10.51),
    (&[(ROAR, 1), (ORBITING, 6)], 29.87, 35.51),
    (&[(ROAR, 8), (ORBITING, 1)], 8.68, 14.08),
    (&[(ROAR, 8), (ORBITING, 6)], 35.96, 39.08),
    (&[(ROAR, 1), (AFTERSHOCK, 1)], 23.18, 23.51),
    (&[(ROAR, 1), (AFTERSHOCK, 6)], 54.08, 53.51),
    (&[(ROAR, 8), (AFTERSHOCK, 1)], 24.44, 27.08),
    (&[(ROAR, 8), (AFTERSHOCK, 6)], 61.64, 57.08),
    (&[(ROAR, 1), (FRONT, 1)], 22.304, 22.814),
    (&[(ROAR, 1), (FRONT, 6)], 126.344, 126.854),
    (&[(ROAR, 8), (FRONT, 1)], 22.304, 26.384),
    (&[(ROAR, 8), (FRONT, 6)], 126.344, 130.424),
    (&[(ROAR, 1), (EVENT, 1)], 18.7, 19.21),
    (&[(ROAR, 1), (EVENT, 6)], 27.2, 27.71),
    (&[(ROAR, 8), (EVENT, 1)], 18.7, 22.78),
    (&[(ROAR, 8), (EVENT, 6)], 27.2, 31.28),
    (&[(ROAR, 1), (BURST, 1)], 17.0, 18.02),
    (&[(ROAR, 1), (BURST, 8)], 29.24, 50.15),
    (&[(ROAR, 8), (BURST, 1)], 17.0, 21.59),
    (&[(ROAR, 8), (BURST, 8)], 29.24, 53.72),
    (&[(ROAR, 1), (HEAT, 1)], 17.0, 17.51),
    (&[(ROAR, 1), (HEAT, 8)], 17.0, 17.51),
    (&[(ROAR, 8), (HEAT, 1)], 17.0, 21.08),
    (&[(ROAR, 8), (HEAT, 8)], 17.0, 21.08),
    (&[(ORBITING, 1), (HOMING, 1)], 7.0, 10.0),
    (&[(ORBITING, 1), (HOMING, 5)], 7.0, 10.0),
    (&[(ORBITING, 6), (HOMING, 1)], 30.0, 35.0),
    (&[(ORBITING, 6), (HOMING, 5)], 30.0, 35.0),
    (&[(ORBITING, 1), (AFTERSHOCK, 1)], 13.0, 16.0),
    (&[(ORBITING, 1), (AFTERSHOCK, 6)], 43.0, 46.0),
    (&[(ORBITING, 6), (AFTERSHOCK, 1)], 35.0, 41.0),
    (&[(ORBITING, 6), (AFTERSHOCK, 6)], 137.0001, 71.0),
    (&[(ORBITING, 1), (FRONT, 1)], 15.248, 15.304),
    (&[(ORBITING, 1), (FRONT, 6)], 39.728, 119.344),
    (&[(ORBITING, 6), (FRONT, 1)], 47.368, 40.304),
    (&[(ORBITING, 6), (FRONT, 6)], 133.048, 144.344),
    (&[(ORBITING, 1), (EVENT, 1)], 7.4, 11.7),
    (&[(ORBITING, 1), (EVENT, 6)], 9.4, 20.2),
    (&[(ORBITING, 6), (EVENT, 1)], 30.4, 36.7),
    (&[(ORBITING, 6), (EVENT, 6)], 37.4, 45.2),
    (&[(ORBITING, 1), (BURST, 1)], 7.03, 10.51),
    (&[(ORBITING, 1), (BURST, 8)], 10.12, 42.64),
    (&[(ORBITING, 6), (BURST, 1)], 29.21, 35.51),
    (&[(ORBITING, 6), (BURST, 8)], 41.96, 67.64),
    (&[(ORBITING, 1), (HEAT, 1)], 7.0525, 10.0),
    (&[(ORBITING, 1), (HEAT, 8)], 10.36, 10.0),
    (&[(ORBITING, 6), (HEAT, 1)], 29.3675, 35.0),
    (&[(ORBITING, 6), (HEAT, 8)], 52.52, 35.0),
    (&[(HOMING, 1), (BURST, 1)], 17.48, 17.51),
    (&[(HOMING, 1), (BURST, 8)], 48.44, 49.64),
    (&[(HOMING, 5), (BURST, 1)], 17.48, 17.51),
    (&[(HOMING, 5), (BURST, 8)], 48.44, 49.64),
    (&[(HOMING, 1), (HEAT, 1)], 17.84, 17.0),
    (&[(HOMING, 1), (HEAT, 8)], 70.76, 17.0),
    (&[(HOMING, 5), (HEAT, 1)], 17.84, 17.0),
    (&[(HOMING, 5), (HEAT, 8)], 70.76, 17.0),
    (&[(AFTERSHOCK, 1), (FRONT, 1)], 30.176, 28.304),
    (&[(AFTERSHOCK, 1), (FRONT, 6)], 170.936, 132.344),
    (&[(AFTERSHOCK, 6), (FRONT, 1)], 69.536, 58.304),
    (&[(AFTERSHOCK, 6), (FRONT, 6)], 393.896, 162.344),
    (&[(AFTERSHOCK, 1), (BURST, 1)], 23.0, 23.51),
    (&[(AFTERSHOCK, 1), (BURST, 8)], 39.56, 55.64),
    (&[(AFTERSHOCK, 6), (BURST, 1)], 53.0, 53.51),
    (&[(AFTERSHOCK, 6), (BURST, 8)], 91.16, 85.64),
    (&[(FRONT, 1), (BURST, 1)], 22.304, 22.814),
    (&[(FRONT, 1), (BURST, 8)], 34.544, 54.944),
    (&[(FRONT, 6), (BURST, 1)], 126.344, 126.854),
    (&[(FRONT, 6), (BURST, 8)], 138.584, 158.984),
    (&[(EVENT, 1), (BURST, 1)], 18.7, 19.21),
    (&[(EVENT, 1), (BURST, 8)], 30.94, 51.34),
    (&[(EVENT, 6), (BURST, 1)], 27.2, 27.71),
    (&[(EVENT, 6), (BURST, 8)], 39.44, 59.84),
    (&[(BURST, 1), (HEAT, 1)], 17.0, 17.51),
    (&[(BURST, 1), (HEAT, 8)], 17.0, 17.51),
    (&[(BURST, 8), (HEAT, 1)], 29.24, 49.64),
    (&[(BURST, 8), (HEAT, 8)], 29.24, 49.64),
];

fn made(ranks: &[(&str, u32)], lucky: bool, odds: super::Odds) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, lucky, odds)
}

fn weighted(spawns: &[Spawn]) -> f32 {
    parity::weighted(&parity::play(SKILL, spawns, 1))
}

/// Damage-weighted hits of a cast, each proc counted at its odds: the procs add up on their own.
fn landed(ranks: &[(&str, u32)], lucky: bool) -> f32 {
    let seen = RefCell::new(Vec::new());
    let none = weighted(&made(ranks, lucky, &|node, chance| {
        seen.borrow_mut().push((node.to_string(), chance));
        0.
    }));
    let mut procs = seen.into_inner();
    procs.sort_by(|a, b| a.0.cmp(&b.0));
    procs.dedup_by(|a, b| a.0 == b.0);
    let forced = |node: &str| {
        weighted(&made(ranks, lucky, &|id, _| {
            f32::from(u8::from(id == node))
        }))
    };
    let added = procs
        .iter()
        .map(|(node, chance)| chance * (forced(node) - none));
    none + added.sum::<f32>()
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let roar: Vec<_> = ranks
        .iter()
        .filter(|(id, _)| *id == ROAR)
        .copied()
        .collect();
    let odds = parity::cast_odds(CLASS, SKILL, &roar);
    let miss = landed(ranks, false);
    if odds == 0. {
        return miss;
    }
    miss + odds * (landed(ranks, true) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn hits(ranks: &[(&str, u32)], lucky: bool) -> usize {
    let spawns = made(ranks, lucky, &|_, _| 0.);
    parity::play(SKILL, &spawns, 1).hits.len()
}

#[test]
fn the_cloud_ticks_on_the_dummy() {
    assert_eq!(hits(&[], false), 17);
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn thunders_roars_cloud_stands_past_the_dummy_until_homing_tempest_brings_it() {
    assert_eq!(hits(&[(ROAR, 1)], true), 17);
    assert!(hits(&[(ROAR, 1), (HOMING, 1)], true) > 30);
}

#[test]
fn orbiting_tempest_rings_its_clouds_round_the_player() {
    let clouds = made(&[(ORBITING, 2)], false, &|_, chance| chance);
    let starts: Vec<f32> = clouds
        .iter()
        .filter_map(|c| c.orbit.map(|o| o.at))
        .collect();
    assert_eq!(starts, [0., 120., 240.]);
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
