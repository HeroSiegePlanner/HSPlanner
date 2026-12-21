//! The engine's dummy hits held to the sim's as Empire's Slash's nodes play: Cone of
//! Death's fan, Unbridled Rage's cuts on the dummy and Muda Muda's repeated slash.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "empires_slash";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 4] = [
    "bloodcovered_edge",
    "cone_of_death",
    "unbridled_rage",
    "muda_muda_muda_muda_muda",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine repeats Unbridled Rage's cuts 13 times with Muda Muda, where the sim repeats only
/// the slash (case 145 sets mudaMudaMuda on it, L0x5fa), and keeps Cone of Death's misses where
/// Muda Muda's 2.5 widens its outer slashes onto the dummy. It adds one Bloodcovered Edge rebound
/// a use, where every slash and cut that hits rebounds one, and the repeated Muda Muda slash one a
/// hit only while its 5r last.
const GAPS: [Gap; 14] = [
    (
        &[("cone_of_death", 6), ("muda_muda_muda_muda_muda", 1)],
        52.0,
        13.0,
    ),
    (
        &[("cone_of_death", 6), ("muda_muda_muda_muda_muda", 6)],
        52.0,
        13.0,
    ),
    (
        &[("unbridled_rage", 1), ("muda_muda_muda_muda_muda", 1)],
        15.0,
        39.0,
    ),
    (
        &[("unbridled_rage", 1), ("muda_muda_muda_muda_muda", 6)],
        15.0,
        39.0,
    ),
    (
        &[("unbridled_rage", 6), ("muda_muda_muda_muda_muda", 1)],
        25.0,
        169.0,
    ),
    (
        &[("unbridled_rage", 6), ("muda_muda_muda_muda_muda", 6)],
        25.0,
        169.0,
    ),
    (&[("bloodcovered_edge", 1), ("cone_of_death", 1)], 4.0, 3.0),
    (&[("bloodcovered_edge", 6), ("cone_of_death", 1)], 4.0, 3.0),
    (&[("bloodcovered_edge", 1), ("unbridled_rage", 1)], 6.0, 4.0),
    (
        &[("bloodcovered_edge", 1), ("unbridled_rage", 6)],
        26.0,
        14.0,
    ),
    (&[("bloodcovered_edge", 6), ("unbridled_rage", 1)], 6.0, 4.0),
    (
        &[("bloodcovered_edge", 6), ("unbridled_rage", 6)],
        26.0,
        14.0,
    ),
    (
        &[("bloodcovered_edge", 1), ("muda_muda_muda_muda_muda", 1)],
        18.0,
        26.0,
    ),
    (
        &[("bloodcovered_edge", 1), ("muda_muda_muda_muda_muda", 6)],
        18.0,
        26.0,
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
fn the_slash_covers_the_dummy() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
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
