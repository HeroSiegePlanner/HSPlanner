//! The engine's dummy hits held to the sim's as Restless Spirits' nodes shape the use: Wraith's
//! Call's spirits, Spirit Circle's rings, Master of Spirits' masters and their bolts, Soul
//! Termination's explosions and Spiritual Expansion's bigger spirits and bolts.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "restless_spirits";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "wraiths_call",
    "spirit_circle",
    "master_of_spirits",
    "soul_termination",
    "spiritual_expansion",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part: the masters' bolts land 1 to
/// 3 hits each as their masters stand round the player, not the row's 2.6; Spirit Circle's longer
/// duration lengthens the masters' life too; the masters' bolts carry no Soul Termination;
/// Spiritual Expansion has no row, where its bigger spirits reach the dummy from Spirit Circle's
/// rings and its bigger bolts cross it for longer.
const GAPS: [Gap; 23] = [
    (&[("master_of_spirits", 1)], 21.0000, 23.4000),
    (&[("master_of_spirits", 2)], 56.0000, 62.4000),
    (&[("master_of_spirits", 3)], 85.0000, 117.0),
    (&[("master_of_spirits", 4)], 156.0, 187.2),
    (&[("master_of_spirits", 5)], 231.0, 273.0),
    (&[("master_of_spirits", 6)], 288.0, 374.4),
    (
        &[("wraiths_call", 1), ("master_of_spirits", 1)],
        21.0000,
        23.4000,
    ),
    (
        &[("wraiths_call", 1), ("master_of_spirits", 6)],
        288.0,
        374.4,
    ),
    (
        &[("wraiths_call", 8), ("master_of_spirits", 1)],
        21.0000,
        23.4000,
    ),
    (
        &[("wraiths_call", 8), ("master_of_spirits", 6)],
        288.0,
        374.4,
    ),
    (
        &[("spirit_circle", 1), ("master_of_spirits", 1)],
        28.0000,
        23.4000,
    ),
    (
        &[("spirit_circle", 1), ("master_of_spirits", 6)],
        288.0,
        374.4,
    ),
    (
        &[("spirit_circle", 6), ("master_of_spirits", 1)],
        49.0000,
        23.4000,
    ),
    (
        &[("spirit_circle", 6), ("master_of_spirits", 6)],
        396.0,
        374.4,
    ),
    (
        &[("spirit_circle", 6), ("spiritual_expansion", 8)],
        12.0000,
        0.0000,
    ),
    (
        &[("master_of_spirits", 1), ("soul_termination", 1)],
        21.0000,
        40.9500,
    ),
    (
        &[("master_of_spirits", 1), ("soul_termination", 6)],
        21.0000,
        128.7,
    ),
    (
        &[("master_of_spirits", 6), ("soul_termination", 1)],
        288.0,
        655.2,
    ),
    (
        &[("master_of_spirits", 6), ("soul_termination", 6)],
        288.0,
        2059.2,
    ),
    (
        &[("master_of_spirits", 1), ("spiritual_expansion", 1)],
        21.0000,
        23.4000,
    ),
    (
        &[("master_of_spirits", 1), ("spiritual_expansion", 8)],
        30.0000,
        23.4000,
    ),
    (
        &[("master_of_spirits", 6), ("spiritual_expansion", 1)],
        352.0,
        374.4,
    ),
    (
        &[("master_of_spirits", 6), ("spiritual_expansion", 8)],
        512.0,
        374.4,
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
fn each_of_the_three_spirits_hits_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn spirit_circle_keeps_its_spirits_off_a_dummy_at_160_px() {
    let spawns = made(&[("spirit_circle", 6)]);
    let rings: Vec<_> = (spawns.iter().filter_map(|spawn| spawn.orbit))
        .map(|orbit| (orbit.radius, orbit.at))
        .collect();
    assert_eq!(rings.len(), 21);
    assert_eq!(
        (rings[8], rings[9], rings[20]),
        ((64., 360.), (128., 45.), (128., 540.))
    );
    assert!(parity::play(SKILL, &spawns, 1).hits.is_empty());
}

#[test]
fn each_master_shoots_its_first_bolt_in_its_sixth_step() {
    let masters = &made(&[("master_of_spirits", 1)])[0];
    assert_eq!((masters.layout.len(), masters.life), (3, Some(225)));
    let timeline = parity::play(SKILL, &made(&[("master_of_spirits", 1)]), 1);
    let bolts = |frame: usize| {
        let shapes = timeline.frames[frame].iter();
        shapes
            .filter(|shape| shape.object.name == "White_Mage_Shadow_Bolt_obj")
            .count()
    };
    assert_eq!((bolts(6), bolts(7)), (0, 3));
}

#[test]
fn soul_termination_bursts_each_spirit_hit_into_an_explosion() {
    let timeline = parity::play(SKILL, &made(&[("soul_termination", 1)]), 1);
    assert_eq!(timeline.hits.len(), 6, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 5.25).abs() < 1e-4);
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
