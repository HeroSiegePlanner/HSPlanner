//! The engine's dummy hits held to the sim's as Battle Glance's nodes play: the katana's
//! two swings, one more a rank of Quick Strike, Spinning Katanas' blade and Shadow From Within's
//! ball.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "battle_glance";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 3] = ["quick_strike", "spinning_katanas", "shadow_from_within"];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Shadow From Within's ball hits the dummy once, the engine's first row. Its second row is the
/// clone's one attack a proc (0.012r²): the clone swings with the struck enemy's attack sprites
/// (ProjectileCollision08Samurai L0x1f-L0x47), and the dummy has none.
const GAPS: [Gap; 14] = [
    (&[("shadow_from_within", 1)], 2.08, 2.092),
    (&[("shadow_from_within", 2)], 2.16, 2.208),
    (&[("shadow_from_within", 3)], 2.24, 2.348),
    (&[("shadow_from_within", 4)], 2.32, 2.512),
    (&[("shadow_from_within", 5)], 2.4, 2.7),
    (&[("shadow_from_within", 6)], 2.48, 2.912),
    (
        &[("quick_strike", 1), ("shadow_from_within", 1)],
        3.08,
        3.092,
    ),
    (
        &[("quick_strike", 1), ("shadow_from_within", 6)],
        3.48,
        3.912,
    ),
    (
        &[("quick_strike", 6), ("shadow_from_within", 1)],
        8.08,
        8.092,
    ),
    (
        &[("quick_strike", 6), ("shadow_from_within", 6)],
        8.48,
        8.912,
    ),
    (
        &[("spinning_katanas", 1), ("shadow_from_within", 1)],
        2.14,
        2.152,
    ),
    (
        &[("spinning_katanas", 1), ("shadow_from_within", 6)],
        2.54,
        2.972,
    ),
    (
        &[("spinning_katanas", 8), ("shadow_from_within", 1)],
        2.56,
        2.572,
    ),
    (
        &[("spinning_katanas", 8), ("shadow_from_within", 6)],
        2.96,
        3.392,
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

/// Each spawn's hits at its own odds: the blade, the ball and the swings never meet.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let alone = |spawn: &Spawn| parity::expected(SKILL, std::slice::from_ref(spawn));
    made(ranks).iter().map(alone).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn both_katana_swings_hit() {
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
