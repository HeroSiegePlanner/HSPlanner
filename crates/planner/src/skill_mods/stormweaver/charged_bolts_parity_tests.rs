//! The engine's dummy hits held to the sim's as Charged Bolts' nodes play: Flash Bolt's and
//! Railgun's speed, Static Buildup's size, Bigger Outlet's, Additive Voltage's and Electric
//! Field's bolts, World Ender's big bolt and its shards, Railgun's stream, Electric Field's
//! return, and Halting Storm's and Loaded Thunder's procs.
use super::{RETURN, STORM, cast};
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "stormweaver";
const SKILL: &str = "charged_bolts";
const VOLTAGE: &str = "additive_voltage";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "flash_bolt",
    "static_buildup",
    "bigger_outlet",
    VOLTAGE,
    "electric_field",
    "world_ender",
    "railgun",
    "halting_storm",
    "loaded_thunder",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds each node's row on its own; the sim plays case 380 with the dummy 160 px
/// ahead on the aim.
/// - An even count of bolts (Bigger Outlet's and Additive Voltage's odd ranks) leaves none on
///   the aim: the nearest two pass 26 px either side of the dummy, past its mask, unless Static
///   Buildup makes them bigger.
/// - Railgun's bolts carry no pack and every fifth flies straight, so each of those hits; with
///   Electric Field each comes back through the dummy for a second hit, but one woken after its
///   turn flies away from it. The engine counts one bolt.
/// - Halting Storm's return and Loaded Thunder's storm are made where the bolt is; a bolt Static
///   Buildup or World Ender makes bigger touches the dummy further out, so they miss it, where
///   the shockwave's ring still reaches.
const GAPS: [Gap; 44] = [
    (&[("bigger_outlet", 1)], 0.0, 1.0),
    (&[("bigger_outlet", 3)], 0.0, 1.0),
    (&[("bigger_outlet", 5)], 0.0, 1.0),
    (&[("additive_voltage", 1)], 0.95, 1.0),
    (&[("additive_voltage", 3)], 0.85, 1.0),
    (&[("additive_voltage", 5)], 0.75, 1.0),
    (&[("additive_voltage", 7)], 0.65, 1.0),
    (&[("flash_bolt", 1), ("bigger_outlet", 1)], 0.0, 1.0),
    (&[("flash_bolt", 6), ("bigger_outlet", 1)], 0.0, 1.0),
    (&[("flash_bolt", 1), ("additive_voltage", 1)], 0.95, 1.0),
    (&[("flash_bolt", 6), ("additive_voltage", 1)], 0.95, 1.0),
    (&[("static_buildup", 1), ("bigger_outlet", 1)], 0.0, 1.0),
    (&[("static_buildup", 1), ("additive_voltage", 1)], 0.95, 1.0),
    (&[("static_buildup", 8), ("halting_storm", 8)], 1.0, 1.288),
    (&[("static_buildup", 8), ("loaded_thunder", 1)], 1.06, 1.12),
    (&[("bigger_outlet", 1), ("additive_voltage", 1)], 0.05, 1.0),
    (&[("bigger_outlet", 1), ("additive_voltage", 8)], 0.0, 1.0),
    (&[("bigger_outlet", 6), ("additive_voltage", 1)], 0.95, 1.0),
    (&[("bigger_outlet", 1), ("railgun", 1)], 2.0, 1.0),
    (&[("bigger_outlet", 1), ("railgun", 6)], 2.0, 1.0),
    (&[("bigger_outlet", 6), ("railgun", 1)], 5.0, 1.0),
    (&[("bigger_outlet", 6), ("railgun", 6)], 5.0, 1.0),
    (&[("bigger_outlet", 1), ("halting_storm", 1)], 0.0, 1.0045),
    (&[("bigger_outlet", 1), ("halting_storm", 8)], 0.0, 1.288),
    (&[("bigger_outlet", 1), ("loaded_thunder", 1)], 0.0, 1.12),
    (&[("bigger_outlet", 1), ("loaded_thunder", 6)], 0.0, 5.32),
    (&[("additive_voltage", 1), ("railgun", 1)], 1.05, 1.0),
    (&[("additive_voltage", 1), ("railgun", 6)], 1.05, 1.0),
    (&[("additive_voltage", 8), ("railgun", 1)], 3.0, 1.0),
    (&[("additive_voltage", 8), ("railgun", 6)], 3.0, 1.0),
    (
        &[("additive_voltage", 1), ("halting_storm", 1)],
        0.9543,
        1.0045,
    ),
    (
        &[("additive_voltage", 1), ("halting_storm", 8)],
        1.2236,
        1.288,
    ),
    (
        &[("additive_voltage", 1), ("loaded_thunder", 1)],
        1.064,
        1.12,
    ),
    (
        &[("additive_voltage", 1), ("loaded_thunder", 6)],
        5.054,
        5.32,
    ),
    (&[("electric_field", 1), ("railgun", 1)], 4.0, 1.0),
    (&[("electric_field", 1), ("railgun", 6)], 4.0, 1.0),
    (&[("electric_field", 6), ("railgun", 1)], 4.0, 1.0),
    (&[("electric_field", 6), ("railgun", 6)], 6.0, 1.0),
    (&[("world_ender", 1), ("halting_storm", 8)], 1.0, 1.288),
    (&[("world_ender", 6), ("halting_storm", 8)], 1.0, 1.288),
    (&[("world_ender", 1), ("loaded_thunder", 1)], 1.06, 1.12),
    (&[("world_ender", 1), ("loaded_thunder", 6)], 3.16, 5.32),
    (&[("world_ender", 6), ("loaded_thunder", 1)], 1.06, 1.12),
    (&[("world_ender", 6), ("loaded_thunder", 6)], 3.16, 5.32),
];

fn made(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, lucky)
}

/// `spawn` with only the procs that make `object` going off, every time.
fn forced(spawn: &Spawn, object: Option<&str>) -> Spawn {
    let procs = spawn.procs.iter().map(|proc| Proc {
        chance: f32::from(u8::from(object == Some(proc.spawn.object.as_str()))),
        ..proc.clone()
    });
    Spawn {
        procs: procs.collect(),
        on_end: spawn.on_end.iter().map(|s| forced(s, object)).collect(),
        ..spawn.clone()
    }
}

/// The chance of the bolts' proc that makes `object`.
fn chance(spawns: &[Spawn], object: &str) -> f32 {
    let mut procs = spawns.iter().flat_map(|spawn| &spawn.procs);
    procs
        .find(|proc| proc.spawn.object == object)
        .map_or(0., |proc| proc.chance)
}

/// Damage-weighted hits of a cast, each proc counted at its odds: the procs add up on their own.
fn landed(spawns: &[Spawn]) -> f32 {
    let play = |object| {
        let spawns: Vec<Spawn> = spawns.iter().map(|s| forced(s, object)).collect();
        parity::weighted(&parity::play(SKILL, &spawns, 1))
    };
    let none = play(None);
    let procs = [RETURN, STORM].map(|object| chance(spawns, object) * (play(Some(object)) - none));
    none + procs.iter().sum::<f32>()
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let voltage = ranks.iter().filter(|(id, _)| *id == VOLTAGE);
    let odds = parity::cast_odds(CLASS, SKILL, &voltage.copied().collect::<Vec<_>>());
    let miss = landed(&made(ranks, false));
    miss + odds * (landed(&made(ranks, true)) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_middle_bolt_hits_once() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn railgun_streams_the_bolts_from_the_player_as_their_alarms_wake_them() {
    let bolts = made(&[("railgun", 1)], false);
    let wakes: Vec<u32> = bolts.iter().map(|b| b.layout[0].frame).collect();
    let turns: Vec<f32> = bolts.iter().filter_map(|b| b.heading).collect();
    assert_eq!(wakes, [0, 4, 9]);
    assert_eq!(turns, [0., 12., 24.]);
    assert!(
        bolts
            .iter()
            .all(|b| b.pack.is_none() && b.layout[0].offset == [0., 0.])
    );
}

#[test]
fn electric_fields_ring_turns_back_without_a_second_hit_from_its_pack() {
    let bolts = made(&[("electric_field", 1)], false);
    assert_eq!(bolts.len(), 7);
    let back = &bolts[0].on_end[0];
    assert_eq!(
        (bolts[0].life, back.turn, back.pack),
        (Some(60), Some(180.), Some(1))
    );
    assert_eq!(parity::play(SKILL, &bolts, 1).hits.len(), 1);
}

#[test]
fn each_straight_railgun_bolt_turned_back_by_electric_field_hits_again() {
    let bolts = made(&[("railgun", 1), ("electric_field", 1)], false);
    let straight = bolts.iter().filter(|b| b.heading == Some(0.)).count();
    assert_eq!(parity::play(SKILL, &bolts, 1).hits.len(), 2 * straight);
}

#[test]
fn world_ender_folds_the_cast_into_one_bolt_that_rings_its_shards() {
    let bolts = made(&[("world_ender", 1)], false);
    assert_eq!(bolts.len(), 1);
    let turns: Vec<Option<f32>> = bolts[0].on_end.iter().map(|s| s.turn).collect();
    assert_eq!(turns, [Some(0.), Some(120.), Some(240.)]);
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
