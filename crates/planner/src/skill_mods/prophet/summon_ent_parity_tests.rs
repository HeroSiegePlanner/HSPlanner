//! The engine's dummy hits held to the sim's as Summon Ent's nodes play: one ent's attack on the
//! dummy, with the pulse and branch its rolls make where the ent stands.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "prophet";
const SKILL: &str = "summon_ent";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 2] = ["flaming_branch", "throwing_branches"];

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
fn one_ent_attack_hits() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn flaming_branchs_pulse_on_the_ent_hits_the_dummy_once() {
    let hits = rolled(&[("flaming_branch", 3)]).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
}

#[test]
fn a_thrown_branch_hits_the_dummy_once_before_it_forgets_it() {
    let hits = rolled(&[("throwing_branches", 5)]).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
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
