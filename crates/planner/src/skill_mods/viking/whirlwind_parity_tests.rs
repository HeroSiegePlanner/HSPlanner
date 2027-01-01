//! The engine's dummy hits held to the sim's as Whirlwind's nodes play: the wedge Typhoon,
//! Sharpened Blades and Negative Pressure grow, Sharpened Blades' second blade, Second Wind's
//! tornadoes and Detonation's pooled blast.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "viking";
const SKILL: &str = "whirlwind";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "detonation",
    "negative_pressure",
    "second_wind",
    "sharpened_blades",
    "typhoon",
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
fn the_wedge_hits_the_dummy_once_in_its_sweep() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 0.01);
}

#[test]
fn the_wedge_turns_22_degrees_a_step_from_338_to_8() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    let turns: Vec<f32> = timeline
        .frames
        .iter()
        .flatten()
        .filter(|shape| shape.active)
        .map(|shape| shape.angle.rem_euclid(360.))
        .collect();
    assert_eq!(turns.len(), 16, "{turns:?}");
    assert_eq!((turns[0], turns[15]), (338., 8.));
}

#[test]
fn the_sharpened_edge_and_the_detonation_each_hit_the_dummy_once() {
    let hits = parity::play(
        SKILL,
        &made(&[("sharpened_blades", 1), ("detonation", 1)]),
        1,
    )
    .hits;
    assert_eq!(hits.len(), 3, "{hits:?}");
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
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        if (sim - engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
