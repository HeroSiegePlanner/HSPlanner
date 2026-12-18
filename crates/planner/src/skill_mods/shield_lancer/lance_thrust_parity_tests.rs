//! The engine's dummy hits held to the sim's as Lance Thrust's nodes play: the thrust growing
//! through the dummy, Legion Exterminator's whirl and Trust in the Thrust's ring, every use of
//! Stab Sequence's three-use turn averaged.
use super::{CASTS, apply};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "shield_lancer";
const SKILL: &str = "lance_thrust";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "pole_reach",
    "stab_sequence",
    "head_collector",
    "legion_exterminator",
    "trust_in_the_thrust",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Legion Exterminator's projEffect[773] goes along to Trust in the Thrust's ring, whose Alarm_0
/// turns each lance 90° off the enemy, so only the whirl hits; the engine counts the ring.
const GAPS: [Gap; 4] = [
    (
        &[("legion_exterminator", 1), ("trust_in_the_thrust", 1)],
        1.0,
        2.5,
    ),
    (
        &[("legion_exterminator", 1), ("trust_in_the_thrust", 6)],
        1.0,
        55.0,
    ),
    (
        &[("legion_exterminator", 6), ("trust_in_the_thrust", 1)],
        1.0,
        2.5,
    ),
    (
        &[("legion_exterminator", 6), ("trust_in_the_thrust", 6)],
        1.0,
        55.0,
    ),
];

fn made(ranks: &[(&str, u32)], cast: u64) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let one = |cast: u64| parity::expected(SKILL, &made(ranks, cast));
    (0..CASTS).map(one).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_thrust_runs_the_dummy_through_once() {
    let hits = parity::play(SKILL, &made(&[], 0), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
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
