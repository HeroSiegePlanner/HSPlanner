//! The engine's dummy hits held to the sim's as Exploding Bolas' nodes play: the bolas on the
//! dummy and the explosion of the bola it leaves, Loaded Charge's stacks, Longer Ropes' damage,
//! the explosion's size, Clusterducks' ducks, and Another One's pulse at its odds.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "exploding_bolas";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "another_one",
    "multibolas",
    "fastbol",
    "loaded_charge",
    "longer_ropes",
    "clusterducks",
    "explosive_outburst",
    "bolad_stasis",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds 2 a bolas past 5 of them, where a fan of 6 or 8 aimed through the dummy
/// misses with its outer two; it takes Loaded Charge's k = 4-5 stacks as 4.5 where the sim's
/// 225-frame bola gets 5, and once a use where every bolas leaves its own bola. Another One pulses
/// only the explosion ([117] is read by the attach's and the duck's Destroy_0), where the engine
/// repeats the bolas' hit too. Longer Ropes' [250] sets the attach's damage, which Loaded Charge's
/// stacks then grow, on every bola; the engine adds 0.2r once a use. Clusterducks: Multibolas adds
/// ducks as it adds bolas (L0x4d1, L0x4ea), the ducks get neither Longer Ropes' [250] nor Loaded
/// Charge's [514] (L0x51f-L0x523), and from Fastbol rank 4 a duck's second of straight flight ends
/// 240 px or more past the dummy, out of its reach, so it never turns back; the engine counts
/// 1 + r ducks and keeps every other node's rows. Explosive Outburst and Bola'd Stasis only grow
/// the explosion, which stands on the dummy.
const GAPS: [Gap; 85] = [
    (&[("another_one", 1)], 2.03, 2.06),
    (&[("another_one", 2)], 2.06, 2.12),
    (&[("another_one", 3)], 2.09, 2.18),
    (&[("another_one", 4)], 2.12, 2.24),
    (&[("another_one", 5)], 2.15, 2.3),
    (&[("another_one", 6)], 2.18, 2.36),
    (&[("another_one", 7)], 2.21, 2.42),
    (&[("another_one", 8)], 2.24, 2.48),
    (&[("multibolas", 5)], 8.0, 12.0),
    (&[("multibolas", 6)], 10.0, 14.0),
    (&[("multibolas", 7)], 8.0, 16.0),
    (&[("loaded_charge", 1)], 2.9, 2.825),
    (&[("loaded_charge", 2)], 3.8, 3.65),
    (&[("loaded_charge", 3)], 4.7, 4.475),
    (&[("loaded_charge", 4)], 5.6, 5.3),
    (&[("loaded_charge", 5)], 6.5, 6.125),
    (&[("loaded_charge", 6)], 7.4, 6.95),
    (&[("another_one", 1), ("multibolas", 1)], 4.06, 4.12),
    (&[("another_one", 1), ("multibolas", 7)], 8.12, 16.48),
    (&[("another_one", 8), ("multibolas", 1)], 4.48, 4.96),
    (&[("another_one", 8), ("multibolas", 7)], 8.96, 19.84),
    (&[("another_one", 1), ("fastbol", 1)], 2.03, 2.06),
    (&[("another_one", 1), ("fastbol", 8)], 2.03, 2.06),
    (&[("another_one", 8), ("fastbol", 1)], 2.24, 2.48),
    (&[("another_one", 8), ("fastbol", 8)], 2.24, 2.48),
    (&[("another_one", 1), ("loaded_charge", 1)], 2.957, 2.9097),
    (&[("another_one", 1), ("loaded_charge", 6)], 7.592, 7.1585),
    (&[("another_one", 8), ("loaded_charge", 1)], 3.356, 3.503),
    (&[("another_one", 8), ("loaded_charge", 6)], 8.936, 8.618),
    (&[("another_one", 1), ("longer_ropes", 1)], 2.236, 2.266),
    (&[("another_one", 1), ("longer_ropes", 8)], 3.678, 3.708),
    (&[("another_one", 8), ("longer_ropes", 1)], 2.488, 2.728),
    (&[("another_one", 8), ("longer_ropes", 8)], 4.224, 4.464),
    (&[("another_one", 1), ("explosive_outburst", 1)], 2.03, 2.06),
    (&[("another_one", 1), ("explosive_outburst", 6)], 2.03, 2.06),
    (&[("another_one", 8), ("explosive_outburst", 1)], 2.24, 2.48),
    (&[("another_one", 8), ("explosive_outburst", 6)], 2.24, 2.48),
    (&[("another_one", 1), ("bolad_stasis", 1)], 2.03, 2.06),
    (&[("another_one", 1), ("bolad_stasis", 6)], 2.03, 2.06),
    (&[("another_one", 8), ("bolad_stasis", 1)], 2.24, 2.48),
    (&[("another_one", 8), ("bolad_stasis", 6)], 2.24, 2.48),
    (&[("multibolas", 7), ("fastbol", 1)], 8.0, 16.0),
    (&[("multibolas", 7), ("fastbol", 8)], 8.0, 16.0),
    (&[("multibolas", 1), ("loaded_charge", 1)], 5.8, 4.825),
    (&[("multibolas", 1), ("loaded_charge", 6)], 14.8, 8.95),
    (&[("multibolas", 7), ("loaded_charge", 1)], 11.6, 16.825),
    (&[("multibolas", 7), ("loaded_charge", 6)], 29.6, 20.95),
    (&[("multibolas", 1), ("longer_ropes", 1)], 4.4, 4.2),
    (&[("multibolas", 1), ("longer_ropes", 8)], 7.2, 5.6),
    (&[("multibolas", 7), ("longer_ropes", 1)], 8.8, 16.2),
    (&[("multibolas", 7), ("longer_ropes", 8)], 14.4, 17.6),
    (&[("multibolas", 1), ("clusterducks", 1)], 3.0, 2.0),
    (&[("multibolas", 1), ("clusterducks", 6)], 8.0, 7.0),
    (&[("multibolas", 7), ("clusterducks", 1)], 9.0, 2.0),
    (&[("multibolas", 7), ("clusterducks", 6)], 14.0, 7.0),
    (&[("multibolas", 7), ("explosive_outburst", 1)], 8.0, 16.0),
    (&[("multibolas", 7), ("explosive_outburst", 6)], 8.0, 16.0),
    (&[("multibolas", 7), ("bolad_stasis", 1)], 8.0, 16.0),
    (&[("multibolas", 7), ("bolad_stasis", 6)], 8.0, 16.0),
    (&[("fastbol", 1), ("loaded_charge", 1)], 2.9, 2.825),
    (&[("fastbol", 1), ("loaded_charge", 6)], 7.4, 6.95),
    (&[("fastbol", 8), ("loaded_charge", 1)], 2.9, 2.825),
    (&[("fastbol", 8), ("loaded_charge", 6)], 7.4, 6.95),
    (&[("fastbol", 8), ("clusterducks", 1)], 0.0, 2.0),
    (&[("fastbol", 8), ("clusterducks", 6)], 0.0, 7.0),
    (&[("loaded_charge", 1), ("longer_ropes", 1)], 3.28, 3.025),
    (&[("loaded_charge", 1), ("longer_ropes", 8)], 5.94, 4.425),
    (&[("loaded_charge", 6), ("longer_ropes", 1)], 8.68, 7.15),
    (&[("loaded_charge", 6), ("longer_ropes", 8)], 17.64, 8.55),
    (&[("loaded_charge", 1), ("clusterducks", 1)], 2.0, 2.825),
    (&[("loaded_charge", 1), ("clusterducks", 6)], 7.0, 7.825),
    (&[("loaded_charge", 6), ("clusterducks", 1)], 2.0, 6.95),
    (&[("loaded_charge", 6), ("clusterducks", 6)], 7.0, 11.95),
    (
        &[("loaded_charge", 1), ("explosive_outburst", 1)],
        2.9,
        2.825,
    ),
    (
        &[("loaded_charge", 1), ("explosive_outburst", 6)],
        2.9,
        2.825,
    ),
    (
        &[("loaded_charge", 6), ("explosive_outburst", 1)],
        7.4,
        6.95,
    ),
    (
        &[("loaded_charge", 6), ("explosive_outburst", 6)],
        7.4,
        6.95,
    ),
    (&[("loaded_charge", 1), ("bolad_stasis", 1)], 2.9, 2.825),
    (&[("loaded_charge", 1), ("bolad_stasis", 6)], 2.9, 2.825),
    (&[("loaded_charge", 6), ("bolad_stasis", 1)], 7.4, 6.95),
    (&[("loaded_charge", 6), ("bolad_stasis", 6)], 7.4, 6.95),
    (&[("longer_ropes", 1), ("clusterducks", 1)], 2.0, 2.2),
    (&[("longer_ropes", 1), ("clusterducks", 6)], 7.0, 7.2),
    (&[("longer_ropes", 8), ("clusterducks", 1)], 2.0, 3.6),
    (&[("longer_ropes", 8), ("clusterducks", 6)], 7.0, 8.6),
];

fn made(ranks: &[(&str, u32)], pulsing: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, pulsing)
    })
}

/// At the odds of Another One's roll a throw.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let learned: Vec<(&str, u32)> = ranks
        .iter()
        .filter(|(id, _)| *id == "another_one")
        .copied()
        .collect();
    let chance = parity::cast_odds(CLASS, SKILL, &learned);
    let at = |pulsing| parity::expected(SKILL, &made(ranks, pulsing));
    let miss = at(false);
    miss + chance * (at(true) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_bolas_and_its_explosion_hit() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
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
