//! The engine's dummy hits held to the sim's as Storm Totem's nodes play: one totem's
//! first shot and what its bolts' hits make.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "storm_totem";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "charged_totem",
    "lightning_rods",
    "surging_sentry",
    "stormclaw_totem",
    "storming_bolt",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds Lightning Rods' rod to each bolt, counts every Charged Totem bolt and
/// Stormclaw Totem's claws once a shot. In the game the rod, Surging Sentry's beam and the charged
/// bolt each take the bolt's place, the last learned winning (Alarm_1 L0x1d-L0x29), and each
/// bolt's hit sends its own claws; from the totem over the dummy the charged bolts past ±48° and
/// the outer claws fanned off a rod or a beam 26 px short of the dummy fly past it.
const GAPS: [Gap; 35] = [
    (&[("charged_totem", 4)], 7.0, 9.0),
    (&[("charged_totem", 5)], 7.0, 11.0),
    (&[("charged_totem", 6)], 7.0, 13.0),
    (&[("lightning_rods", 1)], 1.0, 2.0),
    (&[("lightning_rods", 2)], 1.0, 2.0),
    (&[("lightning_rods", 3)], 1.0, 2.0),
    (&[("lightning_rods", 4)], 1.0, 2.0),
    (&[("lightning_rods", 5)], 1.0, 2.0),
    (&[("lightning_rods", 6)], 1.0, 2.0),
    (&[("charged_totem", 1), ("lightning_rods", 1)], 3.0, 4.0),
    (&[("charged_totem", 1), ("lightning_rods", 6)], 3.0, 4.0),
    (&[("charged_totem", 6), ("lightning_rods", 1)], 7.0, 14.0),
    (&[("charged_totem", 6), ("lightning_rods", 6)], 7.0, 14.0),
    (&[("charged_totem", 6), ("surging_sentry", 1)], 8.75, 16.25),
    (&[("charged_totem", 6), ("surging_sentry", 6)], 8.75, 16.25),
    (&[("charged_totem", 1), ("stormclaw_totem", 1)], 8.0, 5.0),
    (&[("charged_totem", 1), ("stormclaw_totem", 6)], 20.0, 10.0),
    (&[("charged_totem", 6), ("stormclaw_totem", 1)], 16.0, 15.0),
    (&[("charged_totem", 6), ("stormclaw_totem", 6)], 40.0, 20.0),
    (&[("charged_totem", 6), ("storming_bolt", 1)], 7.28, 13.52),
    (&[("charged_totem", 6), ("storming_bolt", 8)], 9.24, 17.16),
    (&[("lightning_rods", 1), ("surging_sentry", 1)], 1.25, 2.25),
    (&[("lightning_rods", 1), ("surging_sentry", 6)], 1.25, 2.25),
    (&[("lightning_rods", 6), ("surging_sentry", 1)], 1.25, 2.25),
    (&[("lightning_rods", 6), ("surging_sentry", 6)], 1.25, 2.25),
    (&[("lightning_rods", 1), ("stormclaw_totem", 1)], 3.0, 4.0),
    (&[("lightning_rods", 1), ("stormclaw_totem", 6)], 6.0, 9.0),
    (&[("lightning_rods", 6), ("stormclaw_totem", 1)], 3.0, 4.0),
    (&[("lightning_rods", 6), ("stormclaw_totem", 6)], 6.0, 9.0),
    (&[("lightning_rods", 1), ("storming_bolt", 1)], 1.04, 2.04),
    (&[("lightning_rods", 1), ("storming_bolt", 8)], 1.32, 2.32),
    (&[("lightning_rods", 6), ("storming_bolt", 1)], 1.04, 2.04),
    (&[("lightning_rods", 6), ("storming_bolt", 8)], 1.32, 2.32),
    (&[("surging_sentry", 1), ("stormclaw_totem", 6)], 6.25, 8.25),
    (&[("surging_sentry", 6), ("stormclaw_totem", 6)], 6.25, 8.25),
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
fn the_totems_first_bolt_strikes_the_dummy_once() {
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
