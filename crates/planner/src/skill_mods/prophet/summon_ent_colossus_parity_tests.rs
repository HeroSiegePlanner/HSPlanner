//! The engine's dummy hits held to the sim's as Summon Ent Colossus' nodes play: one colossus
//! attack on the dummy, with what its rolls make along the attack, its branches' share of a turn
//! and its root impulses' share of the attack.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "prophet";
const SKILL: &str = "summon_ent_colossus";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 5] = [
    "loaded_branch",
    "unleash_the_roots",
    "scorched_branchsmash",
    "center_of_the_forest",
    "blood_hungry_roots",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Loaded Branch's shockwave doubles into 256 segments, C(8, 1) + C(8, 2) = 36 of them on the
/// dummy, where the engine counts one hit. Of Unleash the Roots' cast only the first root, 6 px
/// past the dummy, reaches it; the engine takes 1.5. Scorched Branchsmash bursts twice at 25r %
/// where the engine counts once at (1 + 25r %). An attack takes 67 frames to the engine's 66 for
/// Center of the Forest's turns and Blood Hungry Roots' impulses, which come every ceil(P) frames
/// to the engine's P; each impulse's three roots reach the dummy with their first two steps, 1 + 15
/// segments each, where the engine counts one root. From four branches on, where the colossus
/// stands decides how many land, and at six where the ring starts too: 0, 3 and 2 of 6, 7 and 8
/// here, where the engine counts each.
const GAPS: [Gap; 68] = [
    (&[("loaded_branch", 1)], 2.8, 1.05),
    (&[("loaded_branch", 2)], 5.32, 1.12),
    (&[("loaded_branch", 3)], 8.56, 1.21),
    (&[("loaded_branch", 4)], 12.52, 1.32),
    (&[("loaded_branch", 5)], 17.2, 1.45),
    (&[("loaded_branch", 6)], 22.6, 1.6),
    (&[("loaded_branch", 7)], 28.72, 1.77),
    (&[("loaded_branch", 8)], 35.56, 1.96),
    (&[("unleash_the_roots", 6)], 1.024, 1.036),
    (&[("unleash_the_roots", 7)], 1.028, 1.042),
    (&[("unleash_the_roots", 8)], 1.032, 1.048),
    (&[("scorched_branchsmash", 1)], 1.06, 1.15),
    (&[("scorched_branchsmash", 2)], 1.24, 1.36),
    (&[("scorched_branchsmash", 3)], 1.54, 1.63),
    (&[("scorched_branchsmash", 5)], 2.5, 2.35),
    (&[("scorched_branchsmash", 6)], 3.16, 2.8),
    (&[("center_of_the_forest", 1)], 1.7444, 1.733),
    (&[("center_of_the_forest", 2)], 2.4889, 2.467),
    (&[("center_of_the_forest", 3)], 3.2333, 3.2),
    (&[("center_of_the_forest", 4)], 3.9778, 3.933),
    (&[("center_of_the_forest", 5)], 4.7222, 4.667),
    (&[("center_of_the_forest", 6)], 1.0, 5.4),
    (&[("center_of_the_forest", 7)], 3.2333, 6.134),
    (&[("center_of_the_forest", 8)], 2.4889, 6.867),
    (&[("blood_hungry_roots", 1)], 20.4909, 1.4),
    (&[("blood_hungry_roots", 2)], 46.1368, 1.94),
    (&[("blood_hungry_roots", 3)], 83.1106, 2.69),
    (&[("blood_hungry_roots", 4)], 136.4105, 3.82),
    (&[("blood_hungry_roots", 5)], 222.7931, 5.69),
    (&[("blood_hungry_roots", 6)], 407.2316, 9.45),
    (
        &[("loaded_branch", 1), ("unleash_the_roots", 1)],
        2.804,
        1.056,
    ),
    (
        &[("loaded_branch", 1), ("unleash_the_roots", 8)],
        2.832,
        1.098,
    ),
    (
        &[("loaded_branch", 8), ("unleash_the_roots", 1)],
        35.564,
        1.966,
    ),
    (
        &[("loaded_branch", 8), ("unleash_the_roots", 8)],
        35.592,
        2.008,
    ),
    (
        &[("loaded_branch", 1), ("scorched_branchsmash", 1)],
        2.86,
        1.2,
    ),
    (
        &[("loaded_branch", 1), ("scorched_branchsmash", 6)],
        4.96,
        2.85,
    ),
    (
        &[("loaded_branch", 8), ("scorched_branchsmash", 1)],
        35.62,
        2.11,
    ),
    (
        &[("loaded_branch", 8), ("scorched_branchsmash", 6)],
        37.72,
        3.76,
    ),
    (
        &[("loaded_branch", 1), ("center_of_the_forest", 1)],
        3.5444,
        1.783,
    ),
    (
        &[("loaded_branch", 1), ("center_of_the_forest", 8)],
        4.2889,
        6.917,
    ),
    (
        &[("loaded_branch", 8), ("center_of_the_forest", 1)],
        36.3044,
        2.693,
    ),
    (
        &[("loaded_branch", 8), ("center_of_the_forest", 8)],
        37.0489,
        7.827,
    ),
    (
        &[("loaded_branch", 1), ("blood_hungry_roots", 1)],
        22.2909,
        1.45,
    ),
    (
        &[("loaded_branch", 1), ("blood_hungry_roots", 6)],
        409.0316,
        9.5,
    ),
    (
        &[("loaded_branch", 8), ("blood_hungry_roots", 1)],
        55.0509,
        2.36,
    ),
    (
        &[("loaded_branch", 8), ("blood_hungry_roots", 6)],
        441.7916,
        10.41,
    ),
    (
        &[("unleash_the_roots", 1), ("scorched_branchsmash", 1)],
        1.064,
        1.156,
    ),
    (
        &[("unleash_the_roots", 1), ("scorched_branchsmash", 6)],
        3.164,
        2.806,
    ),
    (
        &[("unleash_the_roots", 8), ("scorched_branchsmash", 1)],
        1.092,
        1.198,
    ),
    (
        &[("unleash_the_roots", 8), ("scorched_branchsmash", 6)],
        3.192,
        2.848,
    ),
    (
        &[("unleash_the_roots", 1), ("center_of_the_forest", 8)],
        2.4929,
        6.873,
    ),
    (
        &[("unleash_the_roots", 8), ("center_of_the_forest", 8)],
        2.5209,
        6.915,
    ),
    (
        &[("unleash_the_roots", 1), ("blood_hungry_roots", 1)],
        20.4949,
        1.406,
    ),
    (
        &[("unleash_the_roots", 1), ("blood_hungry_roots", 6)],
        407.2356,
        9.456,
    ),
    (
        &[("unleash_the_roots", 8), ("blood_hungry_roots", 1)],
        20.5229,
        1.448,
    ),
    (
        &[("unleash_the_roots", 8), ("blood_hungry_roots", 6)],
        407.2636,
        9.498,
    ),
    (
        &[("scorched_branchsmash", 1), ("center_of_the_forest", 1)],
        1.8044,
        1.883,
    ),
    (
        &[("scorched_branchsmash", 1), ("center_of_the_forest", 8)],
        2.5489,
        7.017,
    ),
    (
        &[("scorched_branchsmash", 6), ("center_of_the_forest", 1)],
        3.9044,
        3.533,
    ),
    (
        &[("scorched_branchsmash", 6), ("center_of_the_forest", 8)],
        4.6489,
        8.667,
    ),
    (
        &[("scorched_branchsmash", 1), ("blood_hungry_roots", 1)],
        20.5509,
        1.55,
    ),
    (
        &[("scorched_branchsmash", 1), ("blood_hungry_roots", 6)],
        407.2916,
        9.6,
    ),
    (
        &[("scorched_branchsmash", 6), ("blood_hungry_roots", 1)],
        22.6509,
        3.2,
    ),
    (
        &[("scorched_branchsmash", 6), ("blood_hungry_roots", 6)],
        409.3916,
        11.25,
    ),
    (
        &[("center_of_the_forest", 1), ("blood_hungry_roots", 1)],
        21.2354,
        2.133,
    ),
    (
        &[("center_of_the_forest", 1), ("blood_hungry_roots", 6)],
        407.976,
        10.183,
    ),
    (
        &[("center_of_the_forest", 8), ("blood_hungry_roots", 1)],
        21.9798,
        7.267,
    ),
    (
        &[("center_of_the_forest", 8), ("blood_hungry_roots", 6)],
        408.7205,
        15.317,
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

fn rolled(ranks: &[(&str, u32)]) -> crate::skill_sim::Timeline {
    let spawns: Vec<Spawn> = made(ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
    parity::play(SKILL, &spawns, 1)
}

#[test]
fn the_colossus_attack_hits() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn loaded_branchs_shockwave_reaches_the_dummy_with_36_of_its_256_segments() {
    let hits = rolled(&[("loaded_branch", 1)]).hits;
    assert_eq!(hits.len(), 37, "{hits:?}");
}

#[test]
fn only_the_first_unleashed_root_reaches_the_dummy() {
    let hits = rolled(&[("unleash_the_roots", 1)]).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
}

#[test]
fn scorched_branchsmash_hits_once_a_play_and_plays_twice() {
    let hits = rolled(&[("scorched_branchsmash", 1)]).hits;
    assert_eq!(hits.len(), 3, "{hits:?}");
}

#[test]
fn up_to_five_branches_each_hit_the_dummy_once_a_turn() {
    for rank in 1..=5 {
        let hits = rolled(&[("center_of_the_forest", rank)]).hits;
        assert_eq!(hits.len(), 1 + rank as usize, "rank {rank}: {hits:?}");
    }
}

#[test]
fn blood_roots_reach_the_dummy_where_they_rise_and_one_step_on() {
    let timeline = rolled(&[("blood_hungry_roots", 1)]);
    assert_eq!(timeline.hits.len(), 3, "{:?}", timeline.hits);
    let impulses = 3. * 0.4 * 67. / 66.;
    let weight = 1. + impulses * (1. + 15.);
    assert!((parity::weighted(&timeline) - weight).abs() < 1e-3);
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
