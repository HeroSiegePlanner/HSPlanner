//! The engine's dummy hits held to the sim's as Plague Master's nodes play: the area
//! on the dummy and the second hit its touch of the poisoned dummy makes.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "plague_master";
const SHAPING: [&str; 2] = ["pathogens", "bulbonic_plague"];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sim then engine where the game parts from the engine's rows: a pathogen hits a third time as
/// it shrinks after its 60 frames (the rows count 2), and the pathogens and the plague each inherit
/// the other's case, so their hits roll each other once more (the rows add the two apart).
const GAPS: [Gap; 12] = [
    (&[("pathogens", 1)], 2.0600, 2.0400),
    (&[("pathogens", 2)], 2.2400, 2.1600),
    (&[("pathogens", 3)], 2.5400, 2.3600),
    (&[("pathogens", 4)], 2.9600, 2.6400),
    (&[("pathogens", 5)], 3.5000, 3.0000),
    (&[("pathogens", 6)], 4.1600, 3.4400),
    (&[("pathogens", 7)], 4.9400, 3.9600),
    (&[("pathogens", 8)], 5.8400, 4.5600),
    (&[("pathogens", 1), ("bulbonic_plague", 1)], 2.3568, 2.3200),
    (
        &[("pathogens", 1), ("bulbonic_plague", 6)],
        12.7448,
        12.1200,
    ),
    (&[("pathogens", 8), ("bulbonic_plague", 1)], 7.1952, 4.8400),
    (
        &[("pathogens", 8), ("bulbonic_plague", 6)],
        54.6272,
        14.6400,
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
    proc_odds::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_area_and_its_second_hit_land() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_pathogen_hits_three_times_before_it_shrinks_away_and_the_plague_five() {
    let sure = |ranks: &[(&str, u32)]| {
        let spawns: Vec<Spawn> = made(ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
        parity::play(SKILL, &spawns, 1).hits.len()
    };
    assert_eq!(sure(&[("pathogens", 1)]), 2 + 2 * 3);
    assert_eq!(sure(&[("bulbonic_plague", 1)]), 2 + 2 * 5);
    assert_eq!(
        sure(&[("pathogens", 1), ("bulbonic_plague", 1)]),
        2 + 2 * (3 + 5 + 3 * 5 + 5 * 3)
    );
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
