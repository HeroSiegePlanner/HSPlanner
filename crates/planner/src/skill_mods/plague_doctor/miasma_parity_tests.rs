//! The engine's dummy hits held to the sim's as Miasma's nodes play: the swing, the cloud it
//! leaves on the dummy, Epidemic Dissemination's fan and the clouds and meteors the procs make.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "miasma";
/// The nodes that shape the use's clouds.
const SHAPING: [&str; 4] = [
    "hasty_vapors",
    "tenacious_stench",
    "shoulder_fling",
    "dense_haze",
];
/// The nodes that add clouds and meteors.
const ADDING: [&str; 3] = ["hemoglobin_nova", "meteoric_haze", "epidemic_dissemination"];
/// Hemoglobin Nova's clouds roll meteors and the meteors' explosions roll clouds: past rank 4 of
/// both, a use with every roll coming up holds more objects than the sim keeps.
const CASCADE_TOP: u32 = 4;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Pairs the engine's rows cannot add up (sim, engine): a bigger cloud with a shorter tick stays
/// on the dummy longer, the procs roll on every hit of every cloud and on what each other makes,
/// and Epidemic Dissemination's clouds grow and tick as the use's cloud does.
const GAPS: &[Gap] = &[
    (&[("hasty_vapors", 8), ("dense_haze", 8)], 7.0, 6.0),
    (
        &[("hasty_vapors", 8), ("hemoglobin_nova", 1)],
        3.1200,
        3.0800,
    ),
    (
        &[("hasty_vapors", 8), ("hemoglobin_nova", 8)],
        10.6800,
        8.1200,
    ),
    (&[("hasty_vapors", 8), ("meteoric_haze", 1)], 3.0600, 3.0400),
    (
        &[("hasty_vapors", 8), ("meteoric_haze", 8)],
        20.2800,
        14.5200,
    ),
    (
        &[("hasty_vapors", 1), ("epidemic_dissemination", 6)],
        18.0000,
        16.0000,
    ),
    (
        &[("hasty_vapors", 8), ("epidemic_dissemination", 6)],
        30.0000,
        17.0000,
    ),
    (
        &[("tenacious_stench", 1), ("hemoglobin_nova", 1)],
        4.1600,
        4.0800,
    ),
    (
        &[("tenacious_stench", 1), ("hemoglobin_nova", 8)],
        14.2400,
        9.1200,
    ),
    (
        &[("tenacious_stench", 6), ("hemoglobin_nova", 1)],
        4.1600,
        4.0800,
    ),
    (
        &[("tenacious_stench", 6), ("hemoglobin_nova", 8)],
        14.2400,
        9.1200,
    ),
    (
        &[("tenacious_stench", 1), ("meteoric_haze", 1)],
        4.0800,
        4.0400,
    ),
    (
        &[("tenacious_stench", 1), ("meteoric_haze", 8)],
        27.0400,
        15.5200,
    ),
    (
        &[("tenacious_stench", 6), ("meteoric_haze", 1)],
        4.0800,
        4.0400,
    ),
    (
        &[("tenacious_stench", 6), ("meteoric_haze", 8)],
        27.0400,
        15.5200,
    ),
    (
        &[("tenacious_stench", 1), ("epidemic_dissemination", 6)],
        20.0000,
        18.0000,
    ),
    (
        &[("tenacious_stench", 6), ("epidemic_dissemination", 6)],
        34.0000,
        18.0000,
    ),
    (
        &[("shoulder_fling", 1), ("hemoglobin_nova", 1)],
        4.1600,
        4.0800,
    ),
    (
        &[("shoulder_fling", 1), ("hemoglobin_nova", 8)],
        14.2400,
        9.1200,
    ),
    (
        &[("shoulder_fling", 6), ("hemoglobin_nova", 1)],
        4.1600,
        4.0800,
    ),
    (
        &[("shoulder_fling", 6), ("hemoglobin_nova", 8)],
        14.2400,
        9.1200,
    ),
    (
        &[("shoulder_fling", 1), ("meteoric_haze", 1)],
        4.0800,
        4.0400,
    ),
    (
        &[("shoulder_fling", 1), ("meteoric_haze", 8)],
        27.0400,
        15.5200,
    ),
    (
        &[("shoulder_fling", 6), ("meteoric_haze", 1)],
        4.0800,
        4.0400,
    ),
    (
        &[("shoulder_fling", 6), ("meteoric_haze", 8)],
        27.0400,
        15.5200,
    ),
    (&[("dense_haze", 8), ("hemoglobin_nova", 1)], 5.2000, 5.0800),
    (
        &[("dense_haze", 8), ("hemoglobin_nova", 8)],
        17.8000,
        10.1200,
    ),
    (&[("dense_haze", 8), ("meteoric_haze", 1)], 5.1000, 5.0400),
    (&[("dense_haze", 8), ("meteoric_haze", 8)], 33.8000, 16.5200),
    (
        &[("dense_haze", 8), ("epidemic_dissemination", 1)],
        19.0000,
        11.0000,
    ),
    (
        &[("dense_haze", 8), ("epidemic_dissemination", 6)],
        38.0000,
        19.0000,
    ),
    (
        &[("hemoglobin_nova", 1), ("meteoric_haze", 4)],
        3.8080,
        3.6800,
    ),
    (
        &[("hemoglobin_nova", 4), ("meteoric_haze", 1)],
        3.3712,
        3.3200,
    ),
    (
        &[("hemoglobin_nova", 4), ("meteoric_haze", 4)],
        6.9280,
        4.8800,
    ),
    (
        &[("hemoglobin_nova", 1), ("epidemic_dissemination", 1)],
        8.3200,
        8.0800,
    ),
    (
        &[("hemoglobin_nova", 1), ("epidemic_dissemination", 6)],
        16.6400,
        16.0800,
    ),
    (
        &[("hemoglobin_nova", 8), ("epidemic_dissemination", 1)],
        28.4800,
        13.1200,
    ),
    (
        &[("hemoglobin_nova", 8), ("epidemic_dissemination", 6)],
        56.9600,
        21.1200,
    ),
    (
        &[("meteoric_haze", 1), ("epidemic_dissemination", 1)],
        8.1600,
        8.0400,
    ),
    (
        &[("meteoric_haze", 1), ("epidemic_dissemination", 6)],
        16.3200,
        16.0400,
    ),
    (
        &[("meteoric_haze", 8), ("epidemic_dissemination", 1)],
        54.0800,
        19.5200,
    ),
    (
        &[("meteoric_haze", 8), ("epidemic_dissemination", 6)],
        108.16,
        27.5200,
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
fn the_swing_and_its_cloud_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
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

/// The highest rank of `a` swept in a pair with `b`.
fn top_with(a: &str, b: &str) -> u32 {
    let cascade = [a, b].contains(&"hemoglobin_nova") && [a, b].contains(&"meteoric_haze");
    if cascade { CASCADE_TOP } else { top(a) }
}

#[test]
fn every_node_at_its_top_rank_keeps_the_preview() {
    for node in SHAPING.iter().chain(&ADDING) {
        let mods = parity::mods(SKILL, &[(node, top(node))]);
        assert!(crate::skill_sim::uses(SKILL, &mods).is_some(), "{node}");
    }
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_them() {
    let nodes: Vec<&str> = SHAPING.iter().chain(&ADDING).copied().collect();
    let mut pairs = Vec::new();
    for &a in &nodes {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in nodes.iter().enumerate() {
        for &b in &nodes[i + 1..] {
            for (ra, rb) in [1, top_with(a, b)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top_with(b, a))])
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
