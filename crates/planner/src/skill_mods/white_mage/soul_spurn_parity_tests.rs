//! The engine's dummy hits held to the sim's as Soul Spurn's nodes add to the use: Last Mortal
//! Act's soul on each AoE hit and Consume's second AoE at its odds.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "soul_spurn";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 2] = ["last_mortal_act", "consume"];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part: the second AoE carries its
/// own soul, while the engine adds the two rows a use.
const GAPS: [Gap; 3] = [
    (&[("last_mortal_act", 1), ("consume", 8)], 1.3640, 1.3400),
    (&[("last_mortal_act", 6), ("consume", 1)], 1.6480, 1.6300),
    (&[("last_mortal_act", 6), ("consume", 8)], 1.9840, 1.8400),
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
fn the_area_hits_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 0.01);
}

#[test]
fn last_mortal_act_leaves_a_soul_that_hits_the_dummy_once() {
    let timeline = parity::play(SKILL, &made(&[("last_mortal_act", 3)]), 1);
    assert_eq!(timeline.hits.len(), 2, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 1.3).abs() < 1e-4);
}

#[test]
fn consume_adds_a_second_area_at_its_odds() {
    let spawns = made(&[("consume", 1)]);
    let again = spawns.last().expect("the second area");
    assert_eq!((again.chance, again.active_from), (Some(0.03), Some(11)));
    assert!((expected(&[("consume", 1)]) - 1.03).abs() < 1e-4);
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
