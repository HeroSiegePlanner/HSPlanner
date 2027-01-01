//! The engine's dummy hits held to the sim's as Pipe Bombs' nodes play: the bombs blowing up on
//! the dummy, Splitting Explosive's and Eat This' bombs, Fiery Infusion's flames and the colossal
//! bomb's blasts.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "pipe_bombs";
const BLAST: &str = "Explosion_Item_obj";
const BOMB: &str = "Redneck_Pipe_Bomb_obj";
const FLAME: &str = "Redneck_Fire_obj:Redneck_Oil_Flame_Small_spr";
const DUMMY: [f32; 2] = [160., 0.];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "stacked_bag",
    "tnt_mass",
    "splitting_explosive",
    "fiery_infusion",
    "eat_this",
    "colossal_explosive",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the engine's rows do not follow the sim.
/// - Colossal Explosive at rank 3 follows the sim with the dummy 8 px further out: at 160 px its
///   blast misses the dummy by a few px.
/// - TNT Mass with Stacked Bag or Fiery Infusion keeps the single-node rows, since a pair row
///   there pulls sampled builds of three to five nodes further from the sim.
const GAPS: [Gap; 5] = [
    (&[("colossal_explosive", 3)], 0.9, 1.71),
    (&[("stacked_bag", 1), ("tnt_mass", 8)], 5.0, 4.5),
    (&[("stacked_bag", 5), ("tnt_mass", 8)], 13.0, 10.5),
    (&[("tnt_mass", 8), ("fiery_infusion", 1)], 20.4, 13.6),
    (&[("tnt_mass", 8), ("fiery_infusion", 6)], 47.4, 31.6),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

/// A use with every roll coming up `lucky`.
fn play(ranks: &[(&str, u32)], lucky: bool) -> Timeline {
    let chance = if lucky { 1. } else { 0. };
    let made: Vec<Spawn> = made(ranks)
        .iter()
        .map(|s| parity::rolled(s, chance))
        .collect();
    parity::play(SKILL, &made, 1)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Where each `object` is made, by the frame it is made on.
fn made_at(timeline: &Timeline, object: &str) -> Vec<(usize, [f32; 2])> {
    let frames = timeline.frames.iter().enumerate();
    let born = frames.flat_map(|(f, frame)| frame.iter().map(move |shape| (f, shape)));
    born.filter(|(_, shape)| shape.object.name == object && shape.age == 1)
        .map(|(f, shape)| (f, shape.pos))
        .collect()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn two_of_the_four_bombs_blow_up_on_the_dummy_6_px_under_the_aim() {
    let timeline = play(&[], false);
    assert_eq!(timeline.hits.len(), 2, "{:?}", timeline.hits);
    let blasts = made_at(&timeline, BLAST);
    assert_eq!(blasts.len(), 4, "{blasts:?}");
    let on_dummy = blasts.iter().filter(|(_, at)| distance(*at, DUMMY) < 30.);
    assert!(on_dummy.clone().count() == 2 && on_dummy.into_iter().all(|(_, at)| at[1] == 6.));
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn tnt_mass_r4_grows_the_bomb_turned_15_degrees_up_onto_the_dummy() {
    assert_eq!(play(&[("tnt_mass", 3)], false).hits.len(), 2);
    let timeline = play(&[("tnt_mass", 4)], false);
    assert_eq!(timeline.hits.len(), 3);
    let blasts = made_at(&timeline, BLAST);
    assert!(
        blasts
            .iter()
            .any(|(_, at)| at[1] < -20. && distance(*at, DUMMY) < 50.)
    );
}

#[test]
fn splitting_explosive_fans_r_bombs_12_degrees_apart_from_each_bomb_that_meets_the_dummy() {
    let timeline = play(&[("splitting_explosive", 3)], true);
    let blasts = made_at(&timeline, BLAST);
    let split: Vec<[f32; 2]> = (blasts.iter())
        .filter(|(frame, _)| *frame > 120)
        .map(|(_, at)| *at)
        .collect();
    assert_eq!(split.len(), 6, "{blasts:?}");
    assert!(
        split
            .iter()
            .all(|at| (60. ..75.).contains(&distance(*at, [133.5, 6.])))
    );
    assert_eq!(timeline.hits.len(), 6, "{:?}", timeline.hits);
    assert!((expected(&[("splitting_explosive", 3)]) - (2. + 0.12 * 4.)).abs() < 1e-3);
}

#[test]
fn fiery_infusion_leaves_a_flame_ticking_4_times_where_each_bomb_ends() {
    for rank in 1..=3 {
        let ranks = [("fiery_infusion", rank)];
        let timeline = play(&ranks, false);
        assert_eq!(made_at(&timeline, FLAME).len(), 4);
        assert_eq!(timeline.hits.len(), 10, "{:?}", timeline.hits);
        assert!((engine(&ranks) - expected(&ranks)).abs() < 1e-3);
    }
}

#[test]
fn eat_this_throws_one_bomb_whose_6r_bombs_land_out_of_reach() {
    for rank in 1..=3 {
        let ranks = [("eat_this", rank)];
        let timeline = play(&ranks, false);
        assert_eq!(made_at(&timeline, BOMB).len(), 1 + 6 * rank as usize);
        assert_eq!(timeline.hits.len(), 1, "{:?}", timeline.hits);
        assert!((engine(&ranks) - expected(&ranks)).abs() < 1e-3);
    }
}

#[test]
fn colossal_explosive_blows_up_at_each_landing_smaller_and_weaker_till_it_is_gone() {
    let timeline = play(&[("colossal_explosive", 1)], false);
    let blasts = made_at(&timeline, BLAST);
    assert_eq!(blasts.len(), 6, "{blasts:?}");
    assert!(distance(blasts[0].1, DUMMY) < 10. && blasts.windows(2).all(|w| w[1].1[0] > w[0].1[0]));
    assert!((parity::weighted(&timeline) - 0.9).abs() < 1e-3);
    assert!((engine(&[("colossal_explosive", 1)]) - 0.9).abs() < 1e-3);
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
