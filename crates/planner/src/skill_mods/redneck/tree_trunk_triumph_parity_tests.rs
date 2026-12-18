//! The engine's dummy hits held to the sim's as Tree Trunk Triumph's nodes play: Stack of Trunks'
//! fan, Sequoia's and Giant Red Tree's size, Heavy Fall's line, Splitting Fall's discs and their
//! chains, Falling Forest's trees and Sudden Treefall's second enemy.
use super::{CASTS, apply_rolled, landing};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "tree_trunk_triumph";
const HEAVY_FALL: &str = "heavy_fall";
const TRUNK: &str = "Redneck_Tree_Trunk_Triumph_obj";
const HITBOX: &str = "Hitbox_obj:Redneck_Tree_Fall_Mask_spr";
const HEAVY: &str = "Redneck_Tree_Trunk_Triumph_Heavy_Fall_obj";
const DISC: &str = "Redneck_Tree_Trunk_Triumph_Splitting_Fall_obj";
const CURSOR: [f32; 2] = [160., 0.];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "stack_of_trunks",
    "sequoia",
    "giant_red_tree",
    "heavy_fall",
    "splitting_fall",
    "falling_forest",
    "sudden_treefall",
];

fn made(ranks: &[(&str, u32)], cast: u64, lucky: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, cast, |spawns, tree| {
        apply_rolled(spawns, tree, lucky)
    })
}

fn play(ranks: &[(&str, u32)], cast: u64) -> Timeline {
    parity::play(SKILL, &made(ranks, cast, false), 1)
}

/// Hits a use is expected to land over a turn of casts, Heavy Fall's line at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let heavy: Vec<_> = ranks
        .iter()
        .copied()
        .filter(|(node, _)| *node == HEAVY_FALL)
        .collect();
    let odds = parity::cast_odds(CLASS, SKILL, &heavy);
    let one = |cast| {
        let at = |lucky| parity::expected(SKILL, &made(ranks, cast, lucky));
        let miss = at(false);
        miss + odds * (at(true) - miss)
    };
    (0..CASTS).map(one).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn of<'a>(spawns: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    spawns
        .iter()
        .filter(|spawn| spawn.object == object)
        .collect()
}

fn place(spawn: &Spawn) -> ([f32; 2], u32) {
    let place = &spawn.layout[0];
    (place.offset, place.frame)
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_fallen_tree_hits_once() {
    assert_eq!(play(&[], 0).hits.len(), 1);
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn stack_of_trunks_fans_the_trees_ten_degrees_apart_round_the_aim() {
    let spawns = made(&[("stack_of_trunks", 3)], 0, false);
    let ways: Vec<f32> = of(&spawns, HITBOX)
        .iter()
        .filter_map(|s| s.heading)
        .collect();
    assert_eq!(ways, [-15., -5., 5., 15.]);
    for hitbox in of(&spawns, HITBOX) {
        assert!((distance(place(hitbox).0, [0., 0.]) - 32.).abs() < 1e-3);
    }
    assert_eq!(play(&[("stack_of_trunks", 3)], 0).hits.len(), 4);
}

#[test]
fn sequoia_and_every_third_cast_of_giant_red_tree_grow_the_tree_and_its_hitbox() {
    let scale = |ranks: &[(&str, u32)], cast| {
        let spawns = made(ranks, cast, false);
        let scale = |object| of(&spawns, object)[0].scale.map(|[x, _]| x);
        (scale(TRUNK), scale(HITBOX))
    };
    assert_eq!(scale(&[("sequoia", 2)], 0), (Some(1.4), Some(1.4)));
    let giant: Vec<_> = (0..6)
        .map(|cast| scale(&[("giant_red_tree", 1)], cast).1)
        .collect();
    let [small, big] = [Some(1.), Some(2.5)];
    assert_eq!(giant, [small, small, big, small, small, big]);
}

#[test]
fn heavy_fall_lays_six_pieces_along_the_tree_as_each_reaches_its_fourth_image() {
    let spawns = made(&[(HEAVY_FALL, 1), ("sequoia", 5)], 0, true);
    let pieces = of(&spawns, HEAVY);
    let hit = place(of(&spawns, HITBOX)[0]).1;
    let reach: Vec<f32> = pieces.iter().map(|p| place(p).0[0].round()).collect();
    // 32 + 96, then 48 × the tree's 2 and 48 × Create's 1.25 a piece.
    assert_eq!(reach, [128., 224., 284., 344., 404., 464.]);
    let frames: Vec<u32> = pieces.iter().map(|p| place(p).1 - hit).collect();
    assert_eq!(frames, [0, 8, 16, 24, 32, 40]);
    assert_eq!(pieces[0].scale, Some([2.; 2]));
    assert_eq!(pieces[1].scale, Some([1.25; 2]));
    assert!(of(&made(&[(HEAVY_FALL, 1)], 0, false), HEAVY).is_empty());
}

#[test]
fn splitting_fall_throws_eight_discs_along_the_tree_that_chain_on_the_enemy_they_end_on() {
    let spawns = made(&[("splitting_fall", 2)], 0, false);
    let discs = of(&spawns, DISC);
    assert_eq!(discs.len(), 8);
    for (j, disc) in discs.iter().enumerate() {
        assert!((place(disc).0[0] - 32. - 40. * j as f32).abs() < 1e-3);
        assert!(disc.heading.is_some_and(|way| way.abs() <= 25.));
        assert!(disc.ends_on_contact);
        assert_eq!(disc.chain.as_ref().map(|chain| chain.bounces), Some(8));
    }
    assert!(play(&[("splitting_fall", 2)], 0).hits.len() > 1);
}

#[test]
fn falling_forest_spirals_the_trees_round_the_cursor_and_drops_them_from_the_sky() {
    let spawns = made(&[("falling_forest", 1)], 0, false);
    let trees = of(&spawns, TRUNK);
    assert_eq!(trees.len(), 9);
    assert!(distance(place(trees[0]).0, CURSOR) < 1e-3);
    // The i-th tree: floor((12 − 0.3i)·i) px out along the aim + 30i°.
    let out: Vec<f32> = trees
        .iter()
        .map(|t| distance(place(t).0, CURSOR).round())
        .collect();
    assert_eq!(out, [0., 11., 22., 33., 43., 52., 61., 69., 76.]);
    let heights: Vec<f32> = trees
        .iter()
        .filter_map(|t| t.fall.map(|f| f.height))
        .collect();
    assert_eq!(
        heights,
        [250., 290., 330., 370., 410., 450., 490., 530., 570.]
    );
    let hits: Vec<u32> = of(&spawns, HITBOX).iter().map(|h| place(h).1).collect();
    assert_eq!(hits[0], 45 + landing(250.));
    assert_eq!(landing(250.), 22);
}

#[test]
fn sudden_treefall_finds_no_second_enemy_round_a_lone_dummy() {
    let spawns = made(&[("sudden_treefall", 5)], 0, false);
    assert_eq!(spawns.len(), made(&[], 0, false).len());
}

fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Each shaping node at every rank, and every pair of them at their lowest and highest ranks.
fn sets() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for ra in [1, top(a)] {
                sets.extend([1, top(b)].map(|rb| vec![(a, ra), (b, rb)]));
            }
        }
    }
    sets
}

#[test]
#[ignore]
fn print_sweep() {
    for ranks in sets() {
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        println!("(&{ranks:?}, {sim:.4}, {engine:.4}),");
    }
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut wrong = Vec::new();
    for ranks in &sets() {
        let (sim, engine) = (expected(ranks), engine(ranks));
        if (sim - engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
