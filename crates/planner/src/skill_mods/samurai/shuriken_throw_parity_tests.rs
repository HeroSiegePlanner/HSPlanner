//! The engine's dummy hits held to the sim's as Shuriken Throw's nodes play: bursts of
//! 3 + Twin Shurikens' r shurikens, one fewer each 0.1 s, Starstruck's split, Ripping Flesh's
//! stuck shurikens, Cutting Field's shrapnel and Shadow Shuriken's throw and recast.
use super::{TO_DUMMY, apply};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "shuriken_throw";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "twin_shurikens",
    "quickthrow",
    "starstruck",
    "ripping_flesh",
    "cutting_field",
    "shadow_shuriken",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Cutting Field: the planner reads its 2r shrapnel as Creator shurikens, 5 hits each, while each
/// shuriken bursts 0.75 s on, past the dummy, where only the piece flying straight back meets it:
/// one more hit a shuriken. A stuck shuriken bursts on the dummy instead, its destroyTimer reset
/// to 1.5 s at the stop, unless Ripping Flesh's rank 1 rips it off first. Quickthrow's rank 10
/// cuts shurikenDestroy to 8 frames, and a shuriken dies just short of the dummy. Starstruck
/// splits every shuriken, Twin Shurikens' too, and spends its roll on the first hit, where the
/// engine adds its 0.04r² a hit to the base 6 only and to every stuck re-hit. Shadow Shuriken
/// replaces the Creator, so Twin Shurikens, Ripping Flesh and Cutting Field throw nothing; the
/// shadow carries no Starstruck (case 132 copies [1022], [1018], [1019], [51] and [490] onto it);
/// the recast's ring meets the dummy by the spinning mask, which hangs off the shuriken's origin:
/// at rank 3 one of the two shurikens 12° off the line back, at rank 4 only the one on it, and
/// Quickthrow throws the shadow farther, out of the ring's reach.
const GAPS: [Gap; 52] = [
    (&[("quickthrow", 10)], 0.0, 6.0),
    (&[("cutting_field", 1)], 12.0, 16.0),
    (&[("cutting_field", 2)], 12.0, 26.0),
    (&[("cutting_field", 3)], 12.0, 36.0),
    (&[("cutting_field", 4)], 12.0, 46.0),
    (&[("cutting_field", 5)], 12.0, 56.0),
    (&[("cutting_field", 6)], 12.0, 66.0),
    (&[("shadow_shuriken", 3)], 1.0, 1.5),
    (&[("shadow_shuriken", 4)], 1.0, 1.5),
    (&[("twin_shurikens", 1), ("quickthrow", 10)], 0.0, 10.0),
    (&[("twin_shurikens", 6), ("quickthrow", 10)], 0.0, 45.0),
    (&[("twin_shurikens", 1), ("starstruck", 1)], 10.4, 10.24),
    (&[("twin_shurikens", 1), ("starstruck", 8)], 35.6, 25.36),
    (&[("twin_shurikens", 6), ("starstruck", 1)], 46.8, 45.24),
    (&[("twin_shurikens", 6), ("starstruck", 8)], 160.2, 60.36),
    (&[("twin_shurikens", 1), ("cutting_field", 6)], 20.0, 70.0),
    (&[("twin_shurikens", 6), ("cutting_field", 1)], 90.0, 55.0),
    (&[("twin_shurikens", 6), ("cutting_field", 6)], 90.0, 105.0),
    (&[("twin_shurikens", 1), ("shadow_shuriken", 1)], 0.5, 4.5),
    (&[("twin_shurikens", 1), ("shadow_shuriken", 6)], 1.5, 5.5),
    (&[("twin_shurikens", 6), ("shadow_shuriken", 1)], 0.5, 39.5),
    (&[("twin_shurikens", 6), ("shadow_shuriken", 6)], 1.5, 40.5),
    (&[("quickthrow", 10), ("starstruck", 1)], 0.0, 6.24),
    (&[("quickthrow", 10), ("starstruck", 8)], 0.0, 21.36),
    (&[("quickthrow", 10), ("ripping_flesh", 1)], 0.0, 18.0),
    (&[("quickthrow", 10), ("ripping_flesh", 6)], 0.0, 78.0),
    (&[("quickthrow", 1), ("cutting_field", 1)], 12.0, 16.0),
    (&[("quickthrow", 1), ("cutting_field", 6)], 12.0, 66.0),
    (&[("quickthrow", 10), ("cutting_field", 1)], 6.0, 16.0),
    (&[("quickthrow", 10), ("cutting_field", 6)], 12.0, 66.0),
    (&[("quickthrow", 1), ("shadow_shuriken", 6)], 1.0, 1.5),
    (&[("quickthrow", 10), ("shadow_shuriken", 6)], 1.0, 1.5),
    (&[("starstruck", 1), ("ripping_flesh", 1)], 18.24, 18.72),
    (&[("starstruck", 1), ("ripping_flesh", 6)], 78.24, 81.12),
    (&[("starstruck", 8), ("ripping_flesh", 1)], 33.36, 64.08),
    (&[("starstruck", 8), ("ripping_flesh", 6)], 93.36, 277.68),
    (&[("starstruck", 1), ("cutting_field", 1)], 12.24, 16.432),
    (&[("starstruck", 1), ("cutting_field", 6)], 12.24, 68.432),
    (&[("starstruck", 8), ("cutting_field", 1)], 27.36, 46.992),
    (&[("starstruck", 8), ("cutting_field", 6)], 27.36, 224.992),
    (&[("starstruck", 1), ("shadow_shuriken", 1)], 0.5, 0.52),
    (&[("starstruck", 1), ("shadow_shuriken", 6)], 1.54, 1.56),
    (&[("starstruck", 8), ("shadow_shuriken", 1)], 0.5, 1.78),
    (&[("starstruck", 8), ("shadow_shuriken", 6)], 4.06, 5.34),
    (&[("ripping_flesh", 1), ("cutting_field", 1)], 18.0, 48.0),
    (&[("ripping_flesh", 1), ("cutting_field", 6)], 18.0, 198.0),
    (&[("ripping_flesh", 6), ("cutting_field", 1)], 36.0, 208.0),
    (&[("ripping_flesh", 6), ("cutting_field", 6)], 96.0, 858.0),
    (&[("ripping_flesh", 1), ("shadow_shuriken", 1)], 0.5, 1.5),
    (&[("ripping_flesh", 1), ("shadow_shuriken", 6)], 1.5, 4.5),
    (&[("ripping_flesh", 6), ("shadow_shuriken", 1)], 0.5, 6.5),
    (&[("ripping_flesh", 6), ("shadow_shuriken", 6)], 1.5, 19.5),
];

fn made(ranks: &[(&str, u32)], cast: u64) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, cast, apply)
}

/// Each shuriken's hits on its own at its rolls' odds, over a turn of casts: the shurikens never
/// meet, and one at a time a big volley stays under the sim's object cap.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let turn = crate::skill_mods::casts(SKILL, &parity::mods(SKILL, ranks), 1);
    let cast = |n: u64| -> f32 {
        let made = made(ranks, n);
        let alone = made.iter().flat_map(|spawn| {
            let one = |at: &crate::skill_sim::Placement| Spawn {
                layout: vec![*at],
                ..spawn.clone()
            };
            spawn.layout.iter().map(one)
        });
        alone
            .map(|spawn| parity::expected(SKILL, std::slice::from_ref(&spawn)))
            .sum()
    };
    (0..turn).map(cast).sum::<f32>() / turn as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn every_shuriken_of_the_three_bursts_hits() {
    let hits = parity::play(SKILL, &made(&[], 0), 1).hits;
    assert_eq!(hits.len(), 6, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_shuriken_meets_the_dummy_on_the_frame_the_module_counts_on_unless_its_timer_ends_first() {
    for rank in 0..=top("quickthrow") {
        let ranks = [("quickthrow", rank)];
        let first = made(&ranks, 0).remove(0);
        let speed = first.speed;
        let one = Spawn {
            layout: vec![first.layout[0]],
            ..first
        };
        let life = one.life.expect("a shuriken's life");
        let hits = parity::play(SKILL, &[one], 1).hits;
        let contact = (TO_DUMMY / speed).ceil() as u32;
        let first = (contact < life).then_some(contact);
        assert_eq!(hits.first().copied(), first, "rank {rank}");
    }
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
