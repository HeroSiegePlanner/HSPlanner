//! The engine's dummy hits held to the sim's as Maelstrom of Frost's nodes play: the growing
//! maelstrom ticking on the dummy and Meteor of Ice's meteors falling on it.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "prophet";
const SKILL: &str = "maelstrom_of_frost";
const METEOR: &str = "meteor_of_ice";
const FALLING: &str = "Prophet_Maelstrom_Meteor_obj";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 2] = ["intense_temperature", METEOR];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's Intense Temperature row scales the hits by 1 / (1 - 0.1r); the sim's shorter tick
/// still waits for the 3-frame collision cadence, so it re-hits a little later each time, and
/// Meteor of Ice rolls once on each of those hits.
const GAPS: [Gap; 12] = [
    (&[("intense_temperature", 1)], 40.0, 41.107),
    (&[("intense_temperature", 2)], 44.0, 46.25),
    (&[("intense_temperature", 3)], 51.0, 52.873),
    (&[("intense_temperature", 4)], 59.0, 61.679),
    (&[("intense_temperature", 5)], 71.0, 74.0),
    (&[("intense_temperature", 6)], 85.0, 92.5),
    (&[("intense_temperature", 7)], 111.0, 123.321),
    (&[("intense_temperature", 8)], 161.0, 185.0),
    (
        &[("intense_temperature", 1), ("meteor_of_ice", 1)],
        42.4,
        43.5734,
    ),
    (
        &[("intense_temperature", 1), ("meteor_of_ice", 6)],
        78.4,
        80.5697,
    ),
    (
        &[("intense_temperature", 8), ("meteor_of_ice", 1)],
        170.66,
        196.1,
    ),
    (
        &[("intense_temperature", 8), ("meteor_of_ice", 6)],
        315.56,
        362.6,
    ),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_maelstrom_ticks_through_its_life() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 37, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn every_rolled_meteor_falls_on_the_dummy_and_explodes_there() {
    let rolled: Vec<Spawn> = (made(&[(METEOR, 1)]).iter())
        .map(|s| parity::rolled(s, 1.))
        .collect();
    let timeline = parity::play(SKILL, &rolled, 1);
    assert_eq!(timeline.hits.len(), 2 * 37, "{:?}", timeline.hits);
    let meteor = (timeline.frames.iter().flatten())
        .find(|s| s.object.name == FALLING)
        .expect("a meteor");
    assert!((meteor.pos[0] - 160.).abs() < 1e-3 && meteor.pos[1].abs() < 1e-3);
    let falls = (timeline.frames.iter().flatten())
        .filter(|s| s.object.name == FALLING)
        .map(|s| s.age)
        .max();
    assert_eq!(falls, Some(1 + 23));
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
