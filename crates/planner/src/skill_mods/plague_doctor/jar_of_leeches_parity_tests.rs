//! The engine's dummy hits held to the sim's as Jar of Leeches' nodes play: the jars landing
//! on the cursor, their leeches crawling to the dummy and bursting or holding on, and
//! Toxicophile Bloodsucker's sucker letting out its discs instead.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "jar_of_leeches";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "leech_swarm",
    "nimble_creepers",
    "bloody_surprise",
    "jug_juggler",
    "toxicophile_bloodsucker",
    "lasting_hunger",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sim then engine where the game parts from the engine's rows: Toxicophile Bloodsucker throws
/// no jar (case 287 L0x3db-L0x40c), so the jar's nodes do nothing beside it, its sucker bursts
/// once more as it goes (Destroy_0) and Jug Juggler's 25r % damage, read before (L0x3bb), cuts
/// its discs; every jar, Jug Juggler's and Bloody Surprise's too, carries all of Leech Swarm's
/// leeches (L0x3ff) and each holds on with Lasting Hunger, where the rows add each node's jars
/// or leeches apart; a holding leech's tick re-arms the Step after it clears
/// (StepDamageParentTickFrequency L0x153-L0x162), so it hits every 21 frames, not 20.
const GAPS: [Gap; 52] = [
    (&[("toxicophile_bloodsucker", 1)], 9.0000, 10.0000),
    (&[("toxicophile_bloodsucker", 2)], 9.0000, 10.0000),
    (&[("toxicophile_bloodsucker", 3)], 9.0000, 10.0000),
    (&[("toxicophile_bloodsucker", 4)], 9.0000, 10.0000),
    (&[("toxicophile_bloodsucker", 5)], 9.0000, 10.0000),
    (&[("toxicophile_bloodsucker", 6)], 9.0000, 10.0000),
    (&[("lasting_hunger", 3)], 7.0000, 8.0000),
    (&[("lasting_hunger", 4)], 8.0000, 9.0000),
    (
        &[("leech_swarm", 1), ("bloody_surprise", 1)],
        4.1200,
        4.0600,
    ),
    (
        &[("leech_swarm", 1), ("bloody_surprise", 8)],
        4.9600,
        4.4800,
    ),
    (
        &[("leech_swarm", 8), ("bloody_surprise", 1)],
        18.5400,
        18.0600,
    ),
    (
        &[("leech_swarm", 8), ("bloody_surprise", 8)],
        22.3200,
        18.4800,
    ),
    (&[("leech_swarm", 1), ("jug_juggler", 1)], 2.0000, 3.0000),
    (&[("leech_swarm", 1), ("jug_juggler", 6)], 42.0000, 23.0000),
    (&[("leech_swarm", 8), ("jug_juggler", 1)], 9.0000, 17.0000),
    (&[("leech_swarm", 8), ("jug_juggler", 6)], 189.0000, 37.0000),
    (
        &[("leech_swarm", 1), ("toxicophile_bloodsucker", 1)],
        9.0000,
        12.0000,
    ),
    (
        &[("leech_swarm", 1), ("toxicophile_bloodsucker", 6)],
        9.0000,
        12.0000,
    ),
    (
        &[("leech_swarm", 8), ("toxicophile_bloodsucker", 1)],
        9.0000,
        26.0000,
    ),
    (
        &[("leech_swarm", 8), ("toxicophile_bloodsucker", 6)],
        9.0000,
        26.0000,
    ),
    (
        &[("leech_swarm", 1), ("lasting_hunger", 1)],
        12.0000,
        8.0000,
    ),
    (
        &[("leech_swarm", 1), ("lasting_hunger", 6)],
        20.0000,
        12.0000,
    ),
    (
        &[("leech_swarm", 8), ("lasting_hunger", 1)],
        54.0000,
        22.0000,
    ),
    (
        &[("leech_swarm", 8), ("lasting_hunger", 6)],
        90.0000,
        26.0000,
    ),
    (
        &[("nimble_creepers", 1), ("toxicophile_bloodsucker", 1)],
        9.0000,
        10.0000,
    ),
    (
        &[("nimble_creepers", 1), ("toxicophile_bloodsucker", 6)],
        9.0000,
        10.0000,
    ),
    (
        &[("nimble_creepers", 8), ("toxicophile_bloodsucker", 1)],
        9.0000,
        10.0000,
    ),
    (
        &[("nimble_creepers", 8), ("toxicophile_bloodsucker", 6)],
        9.0000,
        10.0000,
    ),
    (
        &[("bloody_surprise", 1), ("jug_juggler", 1)],
        1.0300,
        1.0600,
    ),
    (
        &[("bloody_surprise", 1), ("jug_juggler", 6)],
        21.6300,
        21.0600,
    ),
    (
        &[("bloody_surprise", 8), ("jug_juggler", 1)],
        1.2400,
        1.4800,
    ),
    (
        &[("bloody_surprise", 8), ("jug_juggler", 6)],
        26.0400,
        21.4800,
    ),
    (
        &[("bloody_surprise", 1), ("toxicophile_bloodsucker", 1)],
        9.0000,
        10.0600,
    ),
    (
        &[("bloody_surprise", 1), ("toxicophile_bloodsucker", 6)],
        9.0000,
        10.0600,
    ),
    (
        &[("bloody_surprise", 8), ("toxicophile_bloodsucker", 1)],
        9.0000,
        10.4800,
    ),
    (
        &[("bloody_surprise", 8), ("toxicophile_bloodsucker", 6)],
        9.0000,
        10.4800,
    ),
    (
        &[("bloody_surprise", 1), ("lasting_hunger", 1)],
        6.1800,
        6.0600,
    ),
    (
        &[("bloody_surprise", 1), ("lasting_hunger", 6)],
        10.3000,
        10.0600,
    ),
    (
        &[("bloody_surprise", 8), ("lasting_hunger", 1)],
        7.4400,
        6.4800,
    ),
    (
        &[("bloody_surprise", 8), ("lasting_hunger", 6)],
        12.4000,
        10.4800,
    ),
    (
        &[("jug_juggler", 1), ("toxicophile_bloodsucker", 1)],
        2.2500,
        9.0000,
    ),
    (
        &[("jug_juggler", 1), ("toxicophile_bloodsucker", 6)],
        2.2500,
        9.0000,
    ),
    (
        &[("jug_juggler", 6), ("toxicophile_bloodsucker", 1)],
        13.5000,
        29.0000,
    ),
    (
        &[("jug_juggler", 6), ("toxicophile_bloodsucker", 6)],
        13.5000,
        29.0000,
    ),
    (&[("jug_juggler", 1), ("lasting_hunger", 1)], 3.0000, 5.0000),
    (&[("jug_juggler", 1), ("lasting_hunger", 6)], 5.0000, 9.0000),
    (
        &[("jug_juggler", 6), ("lasting_hunger", 1)],
        63.0000,
        25.0000,
    ),
    (
        &[("jug_juggler", 6), ("lasting_hunger", 6)],
        105.0000,
        29.0000,
    ),
    (
        &[("toxicophile_bloodsucker", 1), ("lasting_hunger", 1)],
        9.0000,
        14.0000,
    ),
    (
        &[("toxicophile_bloodsucker", 1), ("lasting_hunger", 6)],
        9.0000,
        18.0000,
    ),
    (
        &[("toxicophile_bloodsucker", 6), ("lasting_hunger", 1)],
        9.0000,
        14.0000,
    ),
    (
        &[("toxicophile_bloodsucker", 6), ("lasting_hunger", 6)],
        9.0000,
        18.0000,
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

fn hits(ranks: &[(&str, u32)]) -> Vec<u32> {
    let spawns: Vec<Spawn> = made(ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
    parity::play(SKILL, &spawns, 1).hits
}

#[test]
fn the_leech_and_its_burst_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn every_leech_of_the_ring_reaches_the_dummy_and_bursts() {
    assert_eq!(hits(&[("leech_swarm", 7)]).len(), 16);
}

#[test]
fn a_held_leech_hits_as_it_takes_hold_and_every_21_frames_then_bursts() {
    let hits = hits(&[("lasting_hunger", 1)]);
    assert_eq!(hits.len(), 6, "{hits:?}");
    let held: Vec<u32> = hits.windows(2).map(|w| w[1] - w[0]).collect();
    assert_eq!(held[1..4], [21; 3], "{hits:?}");
}

#[test]
fn the_sucker_lets_out_eight_discs_and_bursts_without_a_jar() {
    let hits = hits(&[("toxicophile_bloodsucker", 1)]);
    assert_eq!(hits.len(), 9, "{hits:?}");
}

#[test]
fn jug_juggler_fans_a_jar_more_a_rank_each_at_a_quarter_of_the_damage_a_rank() {
    let timeline = parity::play(SKILL, &made(&[("jug_juggler", 2)]), 1);
    assert_eq!(timeline.hits.len(), 6, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 3.).abs() < 1e-4);
}

#[test]
fn bloody_surprises_jar_lands_80_px_farther_and_its_leech_crawls_back() {
    let hits = hits(&[("bloody_surprise", 1)]);
    assert_eq!(hits.len(), 4, "{hits:?}");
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
