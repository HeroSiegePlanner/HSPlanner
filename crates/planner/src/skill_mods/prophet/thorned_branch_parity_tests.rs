//! The engine's dummy hits held to the sim's as Thorned Branch's nodes play: the spinning
//! branches passing through the dummy, their splinters, falling branches and growths, averaged
//! over the casts the preview plays in turn.
use super::{CASTS, thrown};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "prophet";
const SKILL: &str = "thorned_branch";
const SPLINTERS: &str = "thorned_splinters";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 4] = [
    "branched_multitude",
    SPLINTERS,
    "growth_of_death",
    "falling_branches",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's Branched Multitude rows come from the card's table (n = 4/5/6 -> 6/5/6 hits, held
/// past rank 3); the sim's branches 15° and 30° off the aim pass beside the dummy oftener. Its
/// Falling Branches row takes the drop's hitbox for a 70 × 36 Hitbox_spr, where Step_0 L0x17 sets
/// the 290 × 82 tree-fall mask (sprite 18244, as Redneck_Tree_Trunk_Triumph_obj's) grown by the
/// node's 20r % area, and its Thorned Splinters and Falling Branches rows count one branch where
/// every branch of the cast splinters and drops. Its Growth of Death row rolls on the branch's own
/// hits only, where the splinters and the falling branches' hitboxes inherit the roll too.
const GAPS: [Gap; 33] = [
    (&[("branched_multitude", 2)], 4.0000, 5.0000),
    (&[("branched_multitude", 4)], 4.0000, 6.0000),
    (&[("branched_multitude", 6)], 4.0000, 6.0000),
    (&[("falling_branches", 1)], 3.8750, 3.3800),
    (&[("falling_branches", 2)], 4.7500, 3.8400),
    (&[("falling_branches", 3)], 5.7500, 4.3000),
    (&[("falling_branches", 4)], 7.2500, 4.7600),
    (&[("falling_branches", 5)], 8.1250, 5.2200),
    (&[("falling_branches", 6)], 9.5000, 5.6800),
    (
        &[("branched_multitude", 1), ("thorned_splinters", 1)],
        6.2080,
        6.0520,
    ),
    (
        &[("branched_multitude", 1), ("thorned_splinters", 8)],
        10.3520,
        7.0880,
    ),
    (
        &[("branched_multitude", 6), ("thorned_splinters", 1)],
        4.1560,
        6.0520,
    ),
    (
        &[("branched_multitude", 6), ("thorned_splinters", 8)],
        7.2640,
        7.0880,
    ),
    (
        &[("branched_multitude", 1), ("growth_of_death", 1)],
        7.1880,
        6.3960,
    ),
    (
        &[("branched_multitude", 1), ("growth_of_death", 6)],
        27.1680,
        13.0560,
    ),
    (
        &[("branched_multitude", 6), ("growth_of_death", 1)],
        4.7920,
        6.3960,
    ),
    (
        &[("branched_multitude", 6), ("growth_of_death", 6)],
        18.1120,
        13.0560,
    ),
    (
        &[("branched_multitude", 1), ("falling_branches", 1)],
        12.9375,
        7.3800,
    ),
    (
        &[("branched_multitude", 1), ("falling_branches", 6)],
        36.0000,
        9.6800,
    ),
    (
        &[("branched_multitude", 6), ("falling_branches", 1)],
        13.1875,
        7.3800,
    ),
    (
        &[("branched_multitude", 6), ("falling_branches", 6)],
        49.5000,
        9.6800,
    ),
    (
        &[("thorned_splinters", 1), ("growth_of_death", 1)],
        2.4583,
        2.4480,
    ),
    (
        &[("thorned_splinters", 1), ("growth_of_death", 6)],
        9.2915,
        9.1080,
    ),
    (
        &[("thorned_splinters", 8), ("growth_of_death", 1)],
        3.6994,
        3.4840,
    ),
    (
        &[("thorned_splinters", 8), ("growth_of_death", 6)],
        13.9825,
        10.1440,
    ),
    (
        &[("thorned_splinters", 1), ("falling_branches", 1)],
        3.9270,
        3.4320,
    ),
    (
        &[("thorned_splinters", 1), ("falling_branches", 6)],
        9.5520,
        5.7320,
    ),
    (
        &[("thorned_splinters", 8), ("falling_branches", 1)],
        4.9630,
        4.4680,
    ),
    (
        &[("thorned_splinters", 8), ("falling_branches", 6)],
        10.5880,
        6.7680,
    ),
    (
        &[("growth_of_death", 1), ("falling_branches", 1)],
        4.6423,
        3.7760,
    ),
    (
        &[("growth_of_death", 1), ("falling_branches", 6)],
        11.3810,
        6.0760,
    ),
    (
        &[("growth_of_death", 6), ("falling_branches", 1)],
        17.5460,
        10.4360,
    ),
    (
        &[("growth_of_death", 6), ("falling_branches", 6)],
        43.0160,
        12.7360,
    ),
];

fn tree(mods: &crate::skill_mods::Mods, cast: u64) -> Tree<'_> {
    Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast,
    }
}

fn made(ranks: &[(&str, u32)], cast: u64, splinters: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    thrown(base, &tree(&mods, cast), splinters)
}

/// Damage-weighted hits a use is expected to land over a turn of casts, the splinters rolled once
/// a cast.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let chance = tree(&mods, 0).proc(SPLINTERS, "").map_or(0., |(c, _)| c);
    let one = |cast, splinters| proc_odds::expected(SKILL, &made(ranks, cast, splinters));
    let cast = |cast| (1. - chance) * one(cast, false) + chance * one(cast, true);
    (0..CASTS).map(cast).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The hit frames of the `cast`-th use with every roll made.
fn hits(ranks: &[(&str, u32)], cast: u64, splinters: bool) -> Vec<u32> {
    let made: Vec<Spawn> = (made(ranks, cast, splinters).iter())
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect();
    parity::play(SKILL, &made, 1).hits
}

#[test]
fn the_spinning_branch_hits_twice() {
    assert_eq!(hits(&[], 0, false).len(), 2);
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_cast_that_rolls_splinters_lands_one_hit_of_them_per_branch() {
    let ranks = [(SPLINTERS, 1)];
    assert_eq!(hits(&ranks, 0, true).len(), 3);
    let fan = [(SPLINTERS, 1), ("branched_multitude", 1)];
    let (with, without) = (hits(&fan, 0, true).len(), hits(&fan, 0, false).len());
    assert!(with > without && with - without <= 4, "{with} {without}");
}

#[test]
fn every_hit_of_the_branch_grows_a_hit_on_the_enemy() {
    let hits = hits(&[("growth_of_death", 1)], 0, false);
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert_eq!(hits[1] - hits[0], hits[3] - hits[2], "{hits:?}");
}

#[test]
fn a_branch_drops_a_falling_branch_at_79_5_and_147_px() {
    let made = made(&[("falling_branches", 1)], 0, false);
    let timeline = parity::play(SKILL, &made, 1);
    let dropped: Vec<f32> = (timeline.frames.iter().flatten())
        .filter(|s| s.object.name == "Prophet_Thorned_Branch_Falling_Branch_obj" && s.age == 1)
        .map(|s| s.pos[0])
        .collect();
    assert_eq!(dropped, [79.5, 147.]);
}

#[test]
fn the_drop_past_the_dummy_always_hits_and_the_one_before_it_when_turned_to_it() {
    let ranks = [("falling_branches", 1)];
    let mut near = 0;
    for cast in 0..CASTS {
        let hits = hits(&ranks, cast, false).len();
        assert!((3..=4).contains(&hits), "cast {cast}: {hits}");
        near += hits - 3;
    }
    assert!((1..=3).contains(&near), "{near}");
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
