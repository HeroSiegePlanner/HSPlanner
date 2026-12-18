//! The engine's dummy hits held to the sim's as Randy the Rancid Rat's nodes play: one attack on
//! the dummy, with the rats and flames its rolls make where Randy stands.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "randy_the_rancid_rat";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 2] = ["rat_invoker", "dragorat"];

type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 0] = [];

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

/// Each roll of the attack made apart, at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    proc_odds::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn rolled(ranks: &[(&str, u32)]) -> crate::skill_sim::Timeline {
    let spawns: Vec<Spawn> = made(ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
    parity::play(SKILL, &spawns, 1)
}

#[test]
fn one_randy_attack_hits() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn rat_invokers_rats_run_on_through_the_dummy_each_hitting_once() {
    let hits = rolled(&[("rat_invoker", 3)]).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
}

#[test]
fn dragorats_six_flames_each_hit_once_at_a_quarter_of_the_attack_a_rank() {
    let timeline = rolled(&[("dragorat", 2)]);
    assert_eq!(timeline.hits.len(), 7, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 4.).abs() < 1e-4);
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
