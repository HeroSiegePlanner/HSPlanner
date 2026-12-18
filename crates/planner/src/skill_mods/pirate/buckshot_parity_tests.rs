//! The engine's dummy hits held to the sim's as Buckshot's nodes play: Stack of Slugs' fan,
//! Longshot's and Big Slugs' speed, the size nodes, One Slug to End Them All's single pellet,
//! Circle of Slugs' ring and Slick Slugs' chain and explosion. Each pellet is replayed on its own
//! (they never meet), so Circle's 403 pellets stay under MAX_LIVE.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "buckshot";
const ONE: &str = "one_slug_to_end_them_all";
const STACK: &str = "stack_of_slugs";
/// The nodes that change what a use lands, One Slug left to its own test.
const SHAPING: [&str; 6] = [
    STACK,
    "longshot",
    "colossus_slugs",
    "big_slugs",
    "circle_of_slugs",
    "slick_slugs",
];
/// One Slug's pellet deals 0.85r × n0; the engine multiplies the whole hit by 0.85r.
const ONE_PART: f32 = 0.85;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Pairs the engine's rows, each fit alone, can't add up: the fan and the ring land other
/// pellets once another node widens, speeds or grows them; Stack of Slugs' second pellet makes its
/// own chain, which the engine's use-wide extra hit doesn't.
const GAPS: [Gap; 11] = [
    (&[("stack_of_slugs", 8), ("big_slugs", 6)], 2., 1.),
    (&[("stack_of_slugs", 1), ("circle_of_slugs", 1)], 2., 1.),
    (&[("stack_of_slugs", 1), ("circle_of_slugs", 6)], 13., 14.),
    (&[("stack_of_slugs", 8), ("circle_of_slugs", 1)], 2., 0.),
    (&[("stack_of_slugs", 8), ("circle_of_slugs", 6)], 16., 13.),
    (&[("stack_of_slugs", 1), ("slick_slugs", 1)], 6.6, 4.3),
    (&[("stack_of_slugs", 1), ("slick_slugs", 6)], 58.6, 30.3),
    (&[("longshot", 8), ("circle_of_slugs", 6)], 11., 13.),
    (&[("colossus_slugs", 8), ("circle_of_slugs", 6)], 16., 13.),
    (&[("big_slugs", 1), ("circle_of_slugs", 6)], 15., 13.),
    (&[("big_slugs", 6), ("circle_of_slugs", 6)], 24., 13.),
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
    parity::weighted_apart(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_pellet_hits_once_and_its_explosion_falls_short() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert!(parity::owned(CLASS, SKILL).is_empty());
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !line.starts_with(ONE));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Stack of Slugs' extra pellets go once One Slug fires one; that pellet's share grows with
/// them (n0 = 1 + Stack's rank), which the engine's of_total_damage doesn't (known gap).
#[test]
fn one_slugs_pellet_deals_its_part_of_one_hit() {
    let stacks = (0..=top(STACK)).map(|r| (r > 0).then_some((STACK, r)));
    for (stack, rank) in stacks.flat_map(|s| (1..=top(ONE)).map(move |r| (s, r))) {
        let ranks: Vec<_> = stack.into_iter().chain([(ONE, rank)]).collect();
        let n0 = 1 + stack.map_or(0, |(_, r)| r);
        let part = ONE_PART * (rank * n0) as f32;
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(
            (sim - part).abs() < 1e-3 && (engine - 1.).abs() < 1e-3,
            "{ranks:?}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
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
