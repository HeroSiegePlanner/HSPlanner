//! The engine's dummy hits held to the sim's as Earth Totem's nodes play: one totem's first
//! volley, each rock blasting where it lands on or by the dummy, with its bounces, shards and
//! roots, or the stones or tornadoes thrown instead.
use super::{Luck, SHARD_LIFTS, SHARD_SPEEDS, Volley, thrown};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "earth_totem";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "fragmented_volley",
    "runic_earth",
    "wind_totem",
    "the_rolling_stones",
    "dense_earth",
    "fragmenting_totemstones",
    "entangling_roots",
];

/// Ranks, the sim's hits and the engine's. The engine adds Wind Totem's r as one more object a
/// volley, Fragmenting Totemstones' five shards at its chance each and half a hit for Entangling
/// Roots, and nothing for Dense Earth. In the game Alarm_1 throws each series as wide as the
/// volley, and a wide volley throws its outer tornadoes and rolling stones past the dummy; a rock
/// Dense Earth bounces lands 26 and 48 px further on and blasts the dummy at up to three of its
/// landings; the shards arc 20 to 67 px out and their blasts, 0.65 of the rock's scale, reach the
/// dummy only from the nearest; and only a rock that bounced flies past the 54 px or more
/// Entangling Roots leaves between the totem and its first root.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 80] = [
    (&[("dense_earth", 1)], 1.04, 1.0),
    (&[("dense_earth", 2)], 1.16, 1.0),
    (&[("dense_earth", 3)], 1.24, 1.0),
    (&[("dense_earth", 4)], 1.32, 1.0),
    (&[("dense_earth", 5)], 1.4, 1.0),
    (&[("dense_earth", 6)], 1.48, 1.0),
    (&[("dense_earth", 7)], 1.56, 1.0),
    (&[("dense_earth", 8)], 1.64, 1.0),
    (&[("fragmenting_totemstones", 1)], 1.0167, 1.2),
    (&[("fragmenting_totemstones", 2)], 1.0333, 1.4),
    (&[("fragmenting_totemstones", 3)], 1.05, 1.6),
    (&[("fragmenting_totemstones", 4)], 1.0667, 1.8),
    (&[("fragmenting_totemstones", 5)], 1.0833, 2.0),
    (&[("fragmenting_totemstones", 6)], 1.1, 2.2),
    (&[("fragmenting_totemstones", 7)], 1.1167, 2.4),
    (&[("fragmenting_totemstones", 8)], 1.1333, 2.6),
    (&[("entangling_roots", 1)], 1.0, 1.5),
    (&[("entangling_roots", 2)], 1.0, 1.5),
    (&[("entangling_roots", 3)], 1.0, 1.5),
    (&[("entangling_roots", 4)], 1.0, 1.5),
    (&[("entangling_roots", 5)], 1.0, 1.5),
    (&[("entangling_roots", 6)], 1.0, 1.5),
    (&[("fragmented_volley", 1), ("wind_totem", 1)], 6.0, 4.0),
    (&[("fragmented_volley", 1), ("wind_totem", 6)], 21.0, 9.0),
    (&[("fragmented_volley", 6), ("wind_totem", 1)], 12.0, 14.0),
    (&[("fragmented_volley", 6), ("wind_totem", 6)], 42.0, 19.0),
    (
        &[("fragmented_volley", 6), ("the_rolling_stones", 1)],
        7.0,
        13.0,
    ),
    (
        &[("fragmented_volley", 6), ("the_rolling_stones", 6)],
        7.0,
        13.0,
    ),
    (&[("fragmented_volley", 1), ("dense_earth", 1)], 3.12, 3.0),
    (&[("fragmented_volley", 1), ("dense_earth", 8)], 4.92, 3.0),
    (&[("fragmented_volley", 6), ("dense_earth", 1)], 13.36, 13.0),
    (&[("fragmented_volley", 6), ("dense_earth", 8)], 17.48, 13.0),
    (
        &[("fragmented_volley", 1), ("fragmenting_totemstones", 1)],
        3.02,
        3.2,
    ),
    (
        &[("fragmented_volley", 1), ("fragmenting_totemstones", 8)],
        3.16,
        4.6,
    ),
    (
        &[("fragmented_volley", 6), ("fragmenting_totemstones", 1)],
        13.2267,
        13.2,
    ),
    (
        &[("fragmented_volley", 6), ("fragmenting_totemstones", 8)],
        14.8133,
        14.6,
    ),
    (
        &[("fragmented_volley", 1), ("entangling_roots", 1)],
        3.0,
        3.5,
    ),
    (
        &[("fragmented_volley", 1), ("entangling_roots", 6)],
        3.0,
        3.5,
    ),
    (
        &[("fragmented_volley", 6), ("entangling_roots", 1)],
        13.0,
        13.5,
    ),
    (
        &[("fragmented_volley", 6), ("entangling_roots", 6)],
        13.0,
        13.5,
    ),
    (&[("runic_earth", 1), ("dense_earth", 1)], 1.04, 1.0),
    (&[("runic_earth", 1), ("dense_earth", 8)], 1.64, 1.0),
    (&[("runic_earth", 8), ("dense_earth", 1)], 1.04, 1.0),
    (&[("runic_earth", 8), ("dense_earth", 8)], 1.96, 1.0),
    (
        &[("runic_earth", 1), ("fragmenting_totemstones", 1)],
        1.0233,
        1.2,
    ),
    (
        &[("runic_earth", 1), ("fragmenting_totemstones", 8)],
        1.1867,
        2.6,
    ),
    (
        &[("runic_earth", 8), ("fragmenting_totemstones", 1)],
        1.0933,
        1.2,
    ),
    (
        &[("runic_earth", 8), ("fragmenting_totemstones", 8)],
        1.7467,
        2.6,
    ),
    (&[("runic_earth", 1), ("entangling_roots", 1)], 1.0, 1.5),
    (&[("runic_earth", 1), ("entangling_roots", 6)], 1.0, 1.5),
    (&[("runic_earth", 8), ("entangling_roots", 1)], 1.0, 1.5),
    (&[("runic_earth", 8), ("entangling_roots", 6)], 1.0, 1.5),
    (
        &[("wind_totem", 1), ("fragmenting_totemstones", 1)],
        2.0,
        2.2,
    ),
    (
        &[("wind_totem", 1), ("fragmenting_totemstones", 8)],
        2.0,
        3.6,
    ),
    (
        &[("wind_totem", 6), ("fragmenting_totemstones", 1)],
        7.0,
        7.2,
    ),
    (
        &[("wind_totem", 6), ("fragmenting_totemstones", 8)],
        7.0,
        8.6,
    ),
    (&[("wind_totem", 1), ("entangling_roots", 1)], 2.0, 2.5),
    (&[("wind_totem", 1), ("entangling_roots", 6)], 2.0, 2.5),
    (&[("wind_totem", 6), ("entangling_roots", 1)], 7.0, 7.5),
    (&[("wind_totem", 6), ("entangling_roots", 6)], 7.0, 7.5),
    (
        &[("the_rolling_stones", 1), ("fragmenting_totemstones", 1)],
        1.0,
        1.2,
    ),
    (
        &[("the_rolling_stones", 1), ("fragmenting_totemstones", 8)],
        1.0,
        2.6,
    ),
    (
        &[("the_rolling_stones", 6), ("fragmenting_totemstones", 1)],
        1.0,
        1.2,
    ),
    (
        &[("the_rolling_stones", 6), ("fragmenting_totemstones", 8)],
        1.0,
        2.6,
    ),
    (
        &[("the_rolling_stones", 1), ("entangling_roots", 1)],
        1.0,
        1.5,
    ),
    (
        &[("the_rolling_stones", 1), ("entangling_roots", 6)],
        1.0,
        1.5,
    ),
    (
        &[("the_rolling_stones", 6), ("entangling_roots", 1)],
        1.0,
        1.5,
    ),
    (
        &[("the_rolling_stones", 6), ("entangling_roots", 6)],
        1.0,
        1.5,
    ),
    (
        &[("dense_earth", 1), ("fragmenting_totemstones", 1)],
        1.0577,
        1.2,
    ),
    (
        &[("dense_earth", 1), ("fragmenting_totemstones", 8)],
        1.1819,
        2.6,
    ),
    (
        &[("dense_earth", 8), ("fragmenting_totemstones", 1)],
        1.6759,
        1.2,
    ),
    (
        &[("dense_earth", 8), ("fragmenting_totemstones", 8)],
        1.9269,
        2.6,
    ),
    (&[("dense_earth", 1), ("entangling_roots", 1)], 1.24, 1.5),
    (&[("dense_earth", 1), ("entangling_roots", 6)], 1.04, 1.5),
    (&[("dense_earth", 8), ("entangling_roots", 1)], 3.24, 1.5),
    (&[("dense_earth", 8), ("entangling_roots", 6)], 2.92, 1.5),
    (
        &[("fragmenting_totemstones", 1), ("entangling_roots", 1)],
        1.0167,
        1.7,
    ),
    (
        &[("fragmenting_totemstones", 1), ("entangling_roots", 6)],
        1.0167,
        1.7,
    ),
    (
        &[("fragmenting_totemstones", 8), ("entangling_roots", 1)],
        1.1333,
        3.1,
    ),
    (
        &[("fragmenting_totemstones", 8), ("entangling_roots", 6)],
        1.1333,
        3.1,
    ),
];

/// Every roll of a use made one way: whether rocks bounce and landings break, and each shard's
/// throw.
struct Forced {
    bounces: bool,
    breaks: bool,
    throw: (f32, f32),
}

impl Luck for Forced {
    fn bounces(&mut self, _: f32) -> bool {
        self.bounces
    }

    fn breaks(&mut self, _: f32) -> bool {
        self.breaks
    }

    fn throw(&mut self) -> (f32, f32) {
        self.throw
    }
}

const SURE: Forced = Forced {
    bounces: false,
    breaks: false,
    throw: (SHARD_SPEEDS[0], SHARD_LIFTS[0]),
};

fn volley(ranks: &[(&str, u32)]) -> Volley {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    Volley::of(&tree)
}

fn made(ranks: &[(&str, u32)], luck: &mut Forced) -> Vec<Spawn> {
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    thrown(base, &volley(ranks), luck)
}

fn hits(ranks: &[(&str, u32)], mut luck: Forced) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks, &mut luck), 1))
}

/// The hits a use averages. Rocks, landings and shards never meet, so each roll weighs in on its
/// own: Dense Earth's for every rock at once, Fragmenting Totemstones' for every landing at once,
/// and the shards' throws over their twelve.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let volley = volley(ranks);
    let throws = SHARD_SPEEDS.map(|speed| SHARD_LIFTS.map(|lift| (speed, lift)));
    let throws = throws.as_flattened();
    let at = |bounces: bool| {
        let whole = hits(ranks, Forced { bounces, ..SURE });
        if volley.breaks == 0. {
            return whole;
        }
        let broken = |&throw| {
            hits(
                ranks,
                Forced {
                    bounces,
                    breaks: true,
                    throw,
                },
            )
        };
        let broken = throws.iter().map(broken).sum::<f32>() / throws.len() as f32;
        whole + volley.breaks * (broken - whole)
    };
    let bounce = volley.bounce.map_or(0., |(chance, _)| chance);
    let bounced = if bounce > 0. { bounce * at(true) } else { 0. };
    (1. - bounce) * at(false) + bounced
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_totems_first_rock_blasts_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[], &mut { SURE }), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_bouncing_rock_drops_a_root_past_the_dummy_that_ticks_on_it() {
    let ranks = [("dense_earth", 1), ("entangling_roots", 1)];
    let luck = &mut Forced {
        bounces: true,
        ..SURE
    };
    let roots = made(&ranks, luck);
    let roots = roots.iter().filter(|spawn| spawn.object == super::ROOT);
    let offsets: Vec<_> = roots.map(|root| root.layout[0].offset[1]).collect();
    assert_eq!(offsets.len(), 1, "{offsets:?}");
    assert!((54.0..56.).contains(&offsets[0]), "{offsets:?}");
    let bounced = hits(
        &ranks,
        Forced {
            bounces: true,
            ..SURE
        },
    );
    assert!(bounced > 3., "{bounced}");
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
