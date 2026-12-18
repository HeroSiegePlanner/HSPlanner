//! The engine's dummy hits held to the sim's as Anchor Swing's nodes play: the anchors swung
//! round the player with their chains, satellites and baby anchor, or thrown at the cursor with
//! what their landing leaves, averaged over the aim's angle off the dummy as the engine's rows are.
use super::{Rolls, cast};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "anchor_swing";
/// The nodes whose roll the cast makes, in Rolls' order.
const ROLLED: [&str; 2] = ["baby_anchor", "ianchor"];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "spin_to_win",
    "man_of_war",
    "aerodynamic_chain",
    "baby_anchor",
    "ianchor",
    "extended_weight",
    "colossal_anchor",
    "anchoring_the_anchor",
    "trembling_smash",
];
/// The nodes that throw the anchor instead of swinging it.
const THROWN: [&str; 2] = ["anchoring_the_anchor", "trembling_smash"];
/// Aims the sim is averaged over, evenly round the dummy.
const AIMS: u32 = 24;
/// The engine's base 2.65 over the sim's aim average: the card counts the chain twice at every
/// aim, the sim 1.39 times.
const BASE_GAP: f32 = 0.1708;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds the rows, the sim plays the nodes together: a longer, faster or bigger swing
/// keeps more passes in reach, satellites and the second anchor take every other node, and
/// Spin to Win or Colossal Anchor bring the baby anchor to the dummy.
const GAPS: [Gap; 85] = [
    (&[("spin_to_win", 1), ("man_of_war", 1)], 3.0875, 3.05),
    (&[("spin_to_win", 1), ("man_of_war", 8)], 4.9208, 4.82),
    (
        &[("spin_to_win", 1), ("aerodynamic_chain", 1)],
        3.4000,
        3.28,
    ),
    (
        &[("spin_to_win", 1), ("aerodynamic_chain", 8)],
        6.1708,
        5.94,
    ),
    (
        &[("spin_to_win", 8), ("aerodynamic_chain", 1)],
        5.4416,
        5.03,
    ),
    (
        &[("spin_to_win", 8), ("aerodynamic_chain", 8)],
        9.4833,
        7.69,
    ),
    (&[("spin_to_win", 1), ("baby_anchor", 8)], 2.9058, 2.88),
    (&[("spin_to_win", 8), ("baby_anchor", 1)], 4.7433, 4.63),
    (&[("spin_to_win", 8), ("baby_anchor", 8)], 5.5425, 4.63),
    (&[("spin_to_win", 1), ("ianchor", 8)], 3.5291, 3.475),
    (&[("spin_to_win", 8), ("ianchor", 1)], 4.7629, 4.7044),
    (&[("spin_to_win", 8), ("ianchor", 8)], 5.6991, 5.225),
    (
        &[("spin_to_win", 1), ("extended_weight", 6)],
        10.5666,
        10.48,
    ),
    (
        &[("spin_to_win", 8), ("extended_weight", 6)],
        12.2750,
        12.23,
    ),
    (&[("spin_to_win", 1), ("colossal_anchor", 1)], 2.9833, 2.94),
    (&[("spin_to_win", 1), ("colossal_anchor", 6)], 3.2958, 3.13),
    (&[("spin_to_win", 8), ("colossal_anchor", 1)], 4.7333, 4.69),
    (&[("spin_to_win", 8), ("colossal_anchor", 6)], 5.2958, 4.88),
    (&[("man_of_war", 1), ("aerodynamic_chain", 1)], 3.2541, 3.22),
    (&[("man_of_war", 1), ("aerodynamic_chain", 8)], 6.2333, 5.88),
    (&[("man_of_war", 8), ("aerodynamic_chain", 1)], 5.3583, 4.99),
    (
        &[("man_of_war", 8), ("aerodynamic_chain", 8)],
        10.2125,
        7.65,
    ),
    (&[("man_of_war", 8), ("baby_anchor", 1)], 4.6058, 4.59),
    (&[("man_of_war", 8), ("baby_anchor", 8)], 4.7341, 4.59),
    (&[("man_of_war", 1), ("ianchor", 8)], 3.4516, 3.415),
    (&[("man_of_war", 8), ("ianchor", 1)], 4.6900, 4.6644),
    (&[("man_of_war", 8), ("ianchor", 8)], 5.4075, 5.185),
    (&[("man_of_war", 1), ("extended_weight", 1)], 4.1916, 4.09),
    (&[("man_of_war", 1), ("extended_weight", 6)], 10.9000, 10.42),
    (&[("man_of_war", 8), ("extended_weight", 1)], 6.0875, 5.86),
    (&[("man_of_war", 8), ("extended_weight", 6)], 13.5875, 12.19),
    (&[("man_of_war", 1), ("colossal_anchor", 1)], 2.7958, 2.88),
    (&[("man_of_war", 1), ("colossal_anchor", 6)], 2.9833, 3.07),
    (&[("man_of_war", 8), ("colossal_anchor", 1)], 4.6708, 4.65),
    (&[("man_of_war", 8), ("colossal_anchor", 6)], 4.0041, 4.84),
    (
        &[("man_of_war", 1), ("anchoring_the_anchor", 1)],
        6.1875,
        6.1,
    ),
    (
        &[("man_of_war", 8), ("anchoring_the_anchor", 1)],
        7.0000,
        6.1,
    ),
    (
        &[("man_of_war", 8), ("anchoring_the_anchor", 6)],
        7.0417,
        6.81,
    ),
    (&[("aerodynamic_chain", 1), ("ianchor", 8)], 3.7358, 3.645),
    (&[("aerodynamic_chain", 8), ("ianchor", 1)], 5.8787, 5.7844),
    (&[("aerodynamic_chain", 8), ("ianchor", 8)], 7.0425, 6.305),
    (
        &[("aerodynamic_chain", 1), ("extended_weight", 1)],
        4.3375,
        4.32,
    ),
    (
        &[("aerodynamic_chain", 1), ("extended_weight", 6)],
        10.5875,
        10.65,
    ),
    (
        &[("aerodynamic_chain", 8), ("extended_weight", 1)],
        7.0041,
        6.98,
    ),
    (
        &[("aerodynamic_chain", 8), ("extended_weight", 6)],
        13.2958,
        13.31,
    ),
    (
        &[("aerodynamic_chain", 1), ("colossal_anchor", 1)],
        3.1500,
        3.11,
    ),
    (
        &[("aerodynamic_chain", 1), ("colossal_anchor", 6)],
        3.4208,
        3.3,
    ),
    (
        &[("aerodynamic_chain", 8), ("colossal_anchor", 1)],
        5.5250,
        5.77,
    ),
    (
        &[("aerodynamic_chain", 8), ("colossal_anchor", 6)],
        5.7750,
        5.96,
    ),
    (
        &[("aerodynamic_chain", 1), ("anchoring_the_anchor", 1)],
        6.0833,
        6.1,
    ),
    (
        &[("aerodynamic_chain", 1), ("anchoring_the_anchor", 6)],
        6.7708,
        6.81,
    ),
    (
        &[("aerodynamic_chain", 8), ("anchoring_the_anchor", 1)],
        5.7500,
        6.1,
    ),
    (
        &[("aerodynamic_chain", 8), ("anchoring_the_anchor", 6)],
        6.1458,
        6.81,
    ),
    (
        &[("aerodynamic_chain", 1), ("trembling_smash", 1)],
        7.8750,
        7.92,
    ),
    (
        &[("aerodynamic_chain", 1), ("trembling_smash", 6)],
        42.2500,
        42.5,
    ),
    (&[("baby_anchor", 1), ("colossal_anchor", 1)], 2.7241, 2.71),
    (&[("baby_anchor", 1), ("colossal_anchor", 6)], 2.9625, 2.9),
    (&[("baby_anchor", 8), ("colossal_anchor", 1)], 2.8058, 2.71),
    (&[("baby_anchor", 8), ("colossal_anchor", 6)], 3.4000, 2.9),
    (
        &[("baby_anchor", 1), ("anchoring_the_anchor", 1)],
        6.1325,
        6.1,
    ),
    (
        &[("baby_anchor", 1), ("anchoring_the_anchor", 6)],
        6.8858,
        6.81,
    ),
    (
        &[("baby_anchor", 8), ("anchoring_the_anchor", 1)],
        6.3308,
        6.1,
    ),
    (
        &[("baby_anchor", 8), ("anchoring_the_anchor", 6)],
        7.3992,
        6.81,
    ),
    (&[("ianchor", 1), ("extended_weight", 1)], 4.0333, 3.9944),
    (&[("ianchor", 1), ("extended_weight", 6)], 10.5566, 10.3244),
    (&[("ianchor", 8), ("extended_weight", 1)], 4.8208, 4.515),
    (&[("ianchor", 8), ("extended_weight", 6)], 12.6741, 10.845),
    (&[("ianchor", 8), ("colossal_anchor", 1)], 3.3225, 3.305),
    (&[("ianchor", 8), ("colossal_anchor", 6)], 3.4750, 3.495),
    (&[("ianchor", 1), ("anchoring_the_anchor", 1)], 6.2317, 6.1),
    (&[("ianchor", 1), ("anchoring_the_anchor", 6)], 6.9500, 6.81),
    (&[("ianchor", 8), ("anchoring_the_anchor", 1)], 7.1242, 6.1),
    (&[("ianchor", 8), ("anchoring_the_anchor", 6)], 7.9125, 6.81),
    (&[("ianchor", 1), ("trembling_smash", 1)], 8.0504, 7.92),
    (&[("ianchor", 1), ("trembling_smash", 6)], 43.1150, 42.5),
    (&[("ianchor", 8), ("trembling_smash", 1)], 8.9867, 7.92),
    (&[("ianchor", 8), ("trembling_smash", 6)], 47.4200, 42.5),
    (
        &[("extended_weight", 1), ("colossal_anchor", 1)],
        3.9416,
        3.98,
    ),
    (
        &[("extended_weight", 1), ("colossal_anchor", 6)],
        4.1500,
        4.17,
    ),
    (
        &[("extended_weight", 6), ("colossal_anchor", 1)],
        10.4000,
        10.31,
    ),
    (
        &[("extended_weight", 6), ("colossal_anchor", 6)],
        10.4208,
        10.5,
    ),
    (
        &[("colossal_anchor", 1), ("anchoring_the_anchor", 1)],
        6.0000,
        6.1,
    ),
    (
        &[("colossal_anchor", 1), ("anchoring_the_anchor", 6)],
        6.9167,
        6.81,
    ),
    (
        &[("colossal_anchor", 6), ("anchoring_the_anchor", 1)],
        6.5000,
        6.1,
    ),
    (
        &[("colossal_anchor", 6), ("anchoring_the_anchor", 6)],
        7.2500,
        6.81,
    ),
];

/// One use with `ranks`, its rolls coming up as `rolls` says, aimed `turn`° off the dummy.
fn made(ranks: &[(&str, u32)], rolls: Rolls, turn: f32) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, rolls, turn)
    })
}

/// The rolls of the nodes picked by `mask`, a bit per ROLLED node.
fn rolls(mask: usize) -> Rolls {
    Rolls {
        baby: mask & 1 != 0,
        ianchor: mask & 2 != 0,
    }
}

/// The odds of each ROLLED node's roll with `ranks`.
fn odds(ranks: &[(&str, u32)]) -> [f32; 2] {
    ROLLED.map(|node| {
        let rank = ranks.iter().find(|(id, _)| *id == node);
        rank.map_or(0., |&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
    })
}

/// Damage-weighted hits a use is expected to land over every way its rolls come up and every aim.
fn sim(ranks: &[(&str, u32)]) -> f32 {
    let odds = odds(ranks);
    let aimed = |mask: usize, k: u32| {
        let turn = 360. * k as f32 / AIMS as f32;
        parity::expected(SKILL, &made(ranks, rolls(mask), turn))
    };
    let outcome = |mask: usize| {
        let chance: f32 = (odds.iter().enumerate())
            .map(|(i, p)| if mask & (1 << i) != 0 { *p } else { 1. - p })
            .product();
        if chance == 0. {
            return 0.;
        }
        chance * (0..AIMS).map(|k| aimed(mask, k)).sum::<f32>() / AIMS as f32
    };
    (0..1 << ROLLED.len()).map(outcome).sum()
}

/// The sim's hits as the engine counts them: a swung cast on the engine's base.
fn as_counted(ranks: &[(&str, u32)]) -> f32 {
    let thrown = ranks.iter().any(|(id, _)| THROWN.contains(id));
    sim(ranks) + if thrown { 0. } else { BASE_GAP }
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_anchor_passes_the_dummy_once_and_its_chain_twice() {
    let timeline = parity::play(SKILL, &made(&[], Rolls::default(), 0.), 1);
    assert_eq!(timeline.hits.len(), 3, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 2.).abs() < 1e-3);
    assert!((engine(&[]) - as_counted(&[])).abs() < 1e-3);
}

#[test]
fn a_thrown_anchor_hits_on_its_way_and_its_landing_anchor_shares_a_hit_with_its_chain_for_a_turn() {
    let timeline = parity::play(
        SKILL,
        &made(&[("anchoring_the_anchor", 1)], Rolls::default(), 0.),
        1,
    );
    let lands = super::landing_age();
    let turn = (360. / super::ANCHORED_TURN) as u32;
    let hits = &timeline.effects.damage;
    assert!(
        hits[0].frame < lands && hits[0].share == 1.,
        "{:?}",
        hits[0].frame
    );
    let chain = hits.iter().find(|hit| hit.share < 1.).expect("a chain hit");
    assert!(chain.frame >= lands + turn, "chain at {}", chain.frame);
}

#[test]
fn every_trembling_ray_s_first_blast_lands_on_the_dummy() {
    let timeline = parity::play(
        SKILL,
        &made(&[("trembling_smash", 1)], Rolls::default(), 0.),
        1,
    );
    let blast = super::landing_age() + super::MARKER_LIFE + super::BLAST_ACTIVE;
    let first = timeline
        .effects
        .damage
        .iter()
        .filter(|hit| hit.frame == blast);
    assert_eq!(first.count(), 5);
}

#[test]
fn every_roll_and_node_stays_under_the_drawn_objects() {
    let lucky = Rolls {
        baby: true,
        ianchor: true,
    };
    for node in SHAPING {
        let timeline = parity::play(SKILL, &made(&[(node, top(node))], lucky, 0.), 1);
        let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
        assert!(peak < parity::UNCUT, "{node}: {peak} objects at once");
    }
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
        let (sim, engine) = (as_counted(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Each node's sim hits, rank by rank, for the engine's rows: over the base for a swung cast.
#[test]
#[ignore]
fn print_rows() {
    let base = sim(&[]);
    println!("BASE {base:.4}");
    for &node in &SHAPING {
        let less = if THROWN.contains(&node) { 0. } else { base };
        let rows: Vec<String> = (1..=top(node))
            .map(|r| format!("{:.4}", sim(&[(node, r)]) - less))
            .collect();
        println!("ROW {node}: [{}]", rows.join(", "));
    }
}
