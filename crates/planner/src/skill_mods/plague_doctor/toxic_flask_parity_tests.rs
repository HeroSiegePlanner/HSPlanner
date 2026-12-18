//! The engine's dummy hits held to the sim's as Toxic Flask's nodes play: the flask landing on
//! the dummy, exploding, ringing out clouds and shards and bouncing on past it, with Apothecary's
//! farther flasks and Fake Throw's at the player.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "toxic_flask";
/// The nodes that change the hits.
const SHAPING: [&str; 8] = [
    "toxin_vials",
    "resistant_crystal",
    "one_with_the_poison",
    "flask_flip",
    "apothecary",
    "plague_radiator",
    "glassblowing_technician",
    "fake_throw",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Toxin Vials', Apothecary's and Glassblowing Technician's rows average the aim (the shards' with
/// the cursor 24 px above the dummy); the sim aims through it. The bounce's explosion, 93 px past
/// the dummy, reaches it once One with the Poison and Flask Flip add up to 9 ranks, and Apothecary's
/// flask, 88 px past, with them at 8; the engine reads neither. Plague Radiator's row counts 3 hits
/// a cloud sitting on the dummy, one landing's: the clouds (projType 0) stop homing 16 px off and
/// drift through it, the bounce's home back, and every flask, Apothecary's too, makes its own;
/// Resistant Crystal's higher bounce lands too far for its clouds. Every landing rings out shards,
/// three of each ring hitting where the flask lands. Fake Throw's flask, none on the dummy in the
/// engine, sends a shard along the aim through it, and its explosion, 0.2r bigger, reaches it with
/// One with the Poison or Flask Flip at 8.
const GAPS: &[Gap] = &[
    (&[("toxin_vials", 3)], 4.0000, 3.1000),
    (&[("toxin_vials", 4)], 3.0000, 3.7000),
    (&[("toxin_vials", 5)], 4.0000, 3.3000),
    (&[("toxin_vials", 6)], 3.0000, 3.3000),
    (&[("apothecary", 2)], 1.0000, 1.0162),
    (&[("apothecary", 3)], 1.0000, 1.0243),
    (&[("apothecary", 4)], 1.0000, 1.0324),
    (&[("apothecary", 5)], 1.0000, 1.0405),
    (&[("apothecary", 6)], 1.0000, 1.0486),
    (&[("apothecary", 7)], 1.0000, 1.0567),
    (&[("apothecary", 8)], 1.0000, 1.0648),
    (&[("plague_radiator", 1)], 5.0000, 7.0000),
    (&[("plague_radiator", 2)], 11.0000, 13.0000),
    (&[("plague_radiator", 3)], 17.0000, 19.0000),
    (&[("plague_radiator", 4)], 21.0000, 25.0000),
    (&[("plague_radiator", 5)], 27.0000, 31.0000),
    (&[("plague_radiator", 6)], 33.0000, 37.0000),
    (&[("glassblowing_technician", 1)], 5.0000, 2.7000),
    (&[("glassblowing_technician", 2)], 7.0000, 4.4000),
    (&[("glassblowing_technician", 3)], 9.0000, 6.0000),
    (&[("glassblowing_technician", 4)], 11.0000, 7.8000),
    (&[("glassblowing_technician", 5)], 13.0000, 9.6000),
    (&[("glassblowing_technician", 6)], 15.0000, 9.6000),
    (
        &[("toxin_vials", 6), ("resistant_crystal", 1)],
        3.0000,
        3.3000,
    ),
    (
        &[("toxin_vials", 6), ("resistant_crystal", 8)],
        3.0000,
        3.3000,
    ),
    (
        &[("toxin_vials", 6), ("one_with_the_poison", 1)],
        3.0000,
        3.3000,
    ),
    (
        &[("toxin_vials", 6), ("one_with_the_poison", 8)],
        5.0000,
        3.3000,
    ),
    (&[("toxin_vials", 6), ("flask_flip", 1)], 3.0000, 3.3000),
    (&[("toxin_vials", 6), ("flask_flip", 8)], 5.0000, 3.3000),
    (&[("toxin_vials", 1), ("apothecary", 8)], 2.0000, 2.0648),
    (&[("toxin_vials", 6), ("apothecary", 1)], 3.0000, 3.3081),
    (&[("toxin_vials", 6), ("apothecary", 8)], 3.0000, 3.3648),
    (
        &[("toxin_vials", 1), ("plague_radiator", 1)],
        14.0000,
        8.0000,
    ),
    (
        &[("toxin_vials", 1), ("plague_radiator", 6)],
        82.0000,
        38.0000,
    ),
    (
        &[("toxin_vials", 6), ("plague_radiator", 1)],
        39.0000,
        9.3000,
    ),
    (
        &[("toxin_vials", 6), ("plague_radiator", 6)],
        231.0000,
        39.3000,
    ),
    (
        &[("toxin_vials", 1), ("glassblowing_technician", 1)],
        8.0000,
        3.7000,
    ),
    (
        &[("toxin_vials", 1), ("glassblowing_technician", 6)],
        24.0000,
        10.6000,
    ),
    (
        &[("toxin_vials", 6), ("glassblowing_technician", 1)],
        9.0000,
        5.0000,
    ),
    (
        &[("toxin_vials", 6), ("glassblowing_technician", 6)],
        41.0000,
        11.9000,
    ),
    (&[("toxin_vials", 6), ("fake_throw", 1)], 3.0000, 3.3000),
    (&[("toxin_vials", 6), ("fake_throw", 8)], 3.0000, 3.3000),
    (
        &[("resistant_crystal", 1), ("apothecary", 8)],
        1.0000,
        1.0648,
    ),
    (
        &[("resistant_crystal", 8), ("apothecary", 8)],
        1.0000,
        1.0648,
    ),
    (
        &[("resistant_crystal", 1), ("plague_radiator", 1)],
        3.0000,
        7.0000,
    ),
    (
        &[("resistant_crystal", 1), ("plague_radiator", 6)],
        13.0000,
        37.0000,
    ),
    (
        &[("resistant_crystal", 8), ("plague_radiator", 1)],
        3.0000,
        7.0000,
    ),
    (
        &[("resistant_crystal", 8), ("plague_radiator", 6)],
        13.0000,
        37.0000,
    ),
    (
        &[("resistant_crystal", 1), ("glassblowing_technician", 1)],
        6.0000,
        2.7000,
    ),
    (
        &[("resistant_crystal", 1), ("glassblowing_technician", 6)],
        16.0000,
        9.6000,
    ),
    (
        &[("resistant_crystal", 8), ("glassblowing_technician", 1)],
        5.0000,
        2.7000,
    ),
    (
        &[("resistant_crystal", 8), ("glassblowing_technician", 6)],
        15.0000,
        9.6000,
    ),
    (
        &[("one_with_the_poison", 1), ("flask_flip", 8)],
        2.0000,
        1.0000,
    ),
    (
        &[("one_with_the_poison", 8), ("flask_flip", 1)],
        2.0000,
        1.0000,
    ),
    (
        &[("one_with_the_poison", 8), ("flask_flip", 8)],
        2.0000,
        1.0000,
    ),
    (
        &[("one_with_the_poison", 1), ("apothecary", 8)],
        1.0000,
        1.0648,
    ),
    (
        &[("one_with_the_poison", 8), ("apothecary", 1)],
        1.0300,
        1.0081,
    ),
    (
        &[("one_with_the_poison", 8), ("apothecary", 8)],
        1.2400,
        1.0648,
    ),
    (
        &[("one_with_the_poison", 1), ("plague_radiator", 1)],
        5.0000,
        7.0000,
    ),
    (
        &[("one_with_the_poison", 1), ("plague_radiator", 6)],
        33.0000,
        37.0000,
    ),
    (
        &[("one_with_the_poison", 8), ("plague_radiator", 1)],
        5.0000,
        7.0000,
    ),
    (
        &[("one_with_the_poison", 8), ("plague_radiator", 6)],
        33.0000,
        37.0000,
    ),
    (
        &[("one_with_the_poison", 1), ("glassblowing_technician", 1)],
        5.0000,
        2.7000,
    ),
    (
        &[("one_with_the_poison", 1), ("glassblowing_technician", 6)],
        15.0000,
        9.6000,
    ),
    (
        &[("one_with_the_poison", 8), ("glassblowing_technician", 1)],
        5.0000,
        2.7000,
    ),
    (
        &[("one_with_the_poison", 8), ("glassblowing_technician", 6)],
        15.0000,
        9.6000,
    ),
    (
        &[("one_with_the_poison", 8), ("fake_throw", 8)],
        1.2400,
        1.0000,
    ),
    (&[("flask_flip", 1), ("apothecary", 8)], 1.0000, 1.0648),
    (&[("flask_flip", 8), ("apothecary", 1)], 1.0300, 1.0081),
    (&[("flask_flip", 8), ("apothecary", 8)], 1.2400, 1.0648),
    (&[("flask_flip", 1), ("plague_radiator", 1)], 5.0000, 7.0000),
    (
        &[("flask_flip", 1), ("plague_radiator", 6)],
        33.0000,
        37.0000,
    ),
    (&[("flask_flip", 8), ("plague_radiator", 1)], 5.0000, 7.0000),
    (
        &[("flask_flip", 8), ("plague_radiator", 6)],
        33.0000,
        37.0000,
    ),
    (
        &[("flask_flip", 1), ("glassblowing_technician", 1)],
        5.0000,
        2.7000,
    ),
    (
        &[("flask_flip", 1), ("glassblowing_technician", 6)],
        15.0000,
        9.6000,
    ),
    (
        &[("flask_flip", 8), ("glassblowing_technician", 1)],
        5.0000,
        2.7000,
    ),
    (
        &[("flask_flip", 8), ("glassblowing_technician", 6)],
        15.0000,
        9.6000,
    ),
    (&[("flask_flip", 8), ("fake_throw", 8)], 1.2400, 1.0000),
    (&[("apothecary", 1), ("plague_radiator", 1)], 5.0600, 7.0081),
    (
        &[("apothecary", 1), ("plague_radiator", 6)],
        33.6000,
        37.0081,
    ),
    (&[("apothecary", 8), ("plague_radiator", 1)], 5.4800, 7.0648),
    (
        &[("apothecary", 8), ("plague_radiator", 6)],
        37.8000,
        37.0648,
    ),
    (
        &[("apothecary", 1), ("glassblowing_technician", 1)],
        5.0600,
        2.7081,
    ),
    (
        &[("apothecary", 1), ("glassblowing_technician", 6)],
        15.0600,
        9.6081,
    ),
    (
        &[("apothecary", 8), ("glassblowing_technician", 1)],
        5.4800,
        2.7648,
    ),
    (
        &[("apothecary", 8), ("glassblowing_technician", 6)],
        15.4800,
        9.6648,
    ),
    (&[("apothecary", 8), ("fake_throw", 1)], 1.0000, 1.0648),
    (&[("apothecary", 8), ("fake_throw", 8)], 1.0000, 1.0648),
    (
        &[("plague_radiator", 1), ("glassblowing_technician", 1)],
        9.0000,
        8.7000,
    ),
    (
        &[("plague_radiator", 1), ("glassblowing_technician", 6)],
        19.0000,
        15.6000,
    ),
    (
        &[("plague_radiator", 6), ("glassblowing_technician", 1)],
        37.0000,
        38.7000,
    ),
    (
        &[("plague_radiator", 6), ("glassblowing_technician", 6)],
        47.0000,
        45.6000,
    ),
    (&[("plague_radiator", 1), ("fake_throw", 1)], 5.0000, 7.0000),
    (&[("plague_radiator", 1), ("fake_throw", 8)], 5.0000, 7.0000),
    (
        &[("plague_radiator", 6), ("fake_throw", 1)],
        33.0000,
        37.0000,
    ),
    (
        &[("plague_radiator", 6), ("fake_throw", 8)],
        33.0000,
        37.0000,
    ),
    (
        &[("glassblowing_technician", 1), ("fake_throw", 1)],
        5.0300,
        2.7000,
    ),
    (
        &[("glassblowing_technician", 1), ("fake_throw", 8)],
        5.2400,
        2.7000,
    ),
    (
        &[("glassblowing_technician", 6), ("fake_throw", 1)],
        15.0300,
        9.6000,
    ),
    (
        &[("glassblowing_technician", 6), ("fake_throw", 8)],
        15.2400,
        9.6000,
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
fn the_first_landing_explodes_on_the_dummy() {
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
fn every_node_at_its_top_rank_keeps_the_preview() {
    for node in SHAPING {
        let mods = parity::mods(SKILL, &[(node, top(node))]);
        assert!(crate::skill_sim::uses(SKILL, &mods).is_some(), "{node}");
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
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
