//! The engine's dummy hits held to the sim's as Quickslash's nodes play: the rings where the
//! charge stops, Switch It Up's kunai and Now You See Me's smoke in their place or beside them,
//! Mechanical Advantage's kunai behind the charge, the doubles, and Plan Ahead's shadow.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "quickslash";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 10] = [
    "dual_hit",
    "lightspeed",
    "greater_slash",
    "spirit_double",
    "origin_point",
    "switch_it_up",
    "plan_ahead",
    "multiplicative_duality",
    "mechanical_advantage",
    "now_you_see_me",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Spirit Double: each double meets the dummy with its body and again with the hollow Shadowstep
/// ring its first 30-frame animation loop ends in, 153 px out, where the engine counts the body
/// alone; with Multiplicative Duality the doubles fan 8° apart and the outer ones pass beside it.
/// Origin Point's double stands where the charge starts, 160 px from the dummy, so it never meets
/// it; the engine's 2.5 a rank is an enemy standing beside it. Switch It Up: each kunai hits the
/// dummy where the charge stops and so does its burst, two hits a kunai and a fan a ring, where the
/// engine counts one hit a kunai beside the ring the fan replaces. Plan Ahead's shadow flies 0.4 s
/// at the charge's speed, about 500 px, so neither its rings nor the player's at its end come near
/// the dummy, where the engine doubles the hits. Multiplicative Duality's count is the number of
/// doubles, none without Spirit Double, where the engine adds it as hits of the skill. Now You See
/// Me leaves a smoke bomb each ring, 4 hits each, where the engine counts one bomb. Mechanical
/// Advantage's kunai thrown back near the end of the charge reach the dummy only by their bursts at
/// Now You See Me's 180 % area.
const GAPS: [Gap; 173] = [
    (&[("spirit_double", 1)], 1.4, 1.2),
    (&[("spirit_double", 2)], 1.8, 1.4),
    (&[("spirit_double", 3)], 2.2, 1.6),
    (&[("spirit_double", 4)], 2.6, 1.8),
    (&[("spirit_double", 5)], 3.0, 2.0),
    (&[("spirit_double", 6)], 3.4, 2.2),
    (&[("spirit_double", 7)], 3.8, 2.4),
    (&[("spirit_double", 8)], 4.2, 2.6),
    (&[("origin_point", 1)], 1.0, 3.5),
    (&[("origin_point", 2)], 1.0, 6.0),
    (&[("origin_point", 3)], 1.0, 8.5),
    (&[("origin_point", 4)], 1.0, 11.0),
    (&[("origin_point", 5)], 1.0, 13.5),
    (&[("origin_point", 6)], 1.0, 16.0),
    (&[("origin_point", 7)], 1.0, 18.5),
    (&[("origin_point", 8)], 1.0, 21.0),
    (&[("switch_it_up", 2)], 4.0, 3.0),
    (&[("switch_it_up", 3)], 6.0, 4.0),
    (&[("switch_it_up", 4)], 8.0, 5.0),
    (&[("switch_it_up", 5)], 10.0, 6.0),
    (&[("switch_it_up", 6)], 12.0, 7.0),
    (&[("switch_it_up", 7)], 14.0, 8.0),
    (&[("switch_it_up", 8)], 16.0, 9.0),
    (&[("plan_ahead", 1)], 0.0, 2.0),
    (&[("plan_ahead", 2)], 0.0, 2.0),
    (&[("plan_ahead", 3)], 0.0, 2.0),
    (&[("plan_ahead", 4)], 0.0, 2.0),
    (&[("plan_ahead", 5)], 0.0, 2.0),
    (&[("plan_ahead", 6)], 0.0, 2.0),
    (&[("multiplicative_duality", 1)], 1.0, 2.0),
    (&[("multiplicative_duality", 2)], 1.0, 3.0),
    (&[("multiplicative_duality", 3)], 1.0, 4.0),
    (&[("multiplicative_duality", 4)], 1.0, 5.0),
    (&[("multiplicative_duality", 5)], 1.0, 6.0),
    (&[("multiplicative_duality", 6)], 1.0, 7.0),
    (&[("dual_hit", 1), ("spirit_double", 1)], 2.4, 2.2),
    (&[("dual_hit", 1), ("spirit_double", 8)], 5.2, 3.6),
    (&[("dual_hit", 6), ("spirit_double", 1)], 7.4, 7.2),
    (&[("dual_hit", 6), ("spirit_double", 8)], 10.2, 8.6),
    (&[("dual_hit", 1), ("origin_point", 1)], 2.0, 4.5),
    (&[("dual_hit", 1), ("origin_point", 8)], 2.0, 22.0),
    (&[("dual_hit", 6), ("origin_point", 1)], 7.0, 9.5),
    (&[("dual_hit", 6), ("origin_point", 8)], 7.0, 27.0),
    (&[("dual_hit", 1), ("switch_it_up", 1)], 4.0, 3.0),
    (&[("dual_hit", 1), ("switch_it_up", 8)], 32.0, 10.0),
    (&[("dual_hit", 6), ("switch_it_up", 1)], 14.0, 8.0),
    (&[("dual_hit", 6), ("switch_it_up", 8)], 112.0, 15.0),
    (&[("dual_hit", 1), ("plan_ahead", 1)], 0.0, 4.0),
    (&[("dual_hit", 1), ("plan_ahead", 6)], 0.0, 4.0),
    (&[("dual_hit", 6), ("plan_ahead", 1)], 0.0, 14.0),
    (&[("dual_hit", 6), ("plan_ahead", 6)], 0.0, 14.0),
    (&[("dual_hit", 1), ("multiplicative_duality", 1)], 2.0, 3.0),
    (&[("dual_hit", 1), ("multiplicative_duality", 6)], 2.0, 8.0),
    (&[("dual_hit", 6), ("multiplicative_duality", 1)], 7.0, 8.0),
    (&[("dual_hit", 6), ("multiplicative_duality", 6)], 7.0, 13.0),
    (&[("dual_hit", 1), ("now_you_see_me", 1)], 10.0, 6.0),
    (&[("dual_hit", 1), ("now_you_see_me", 6)], 10.0, 6.0),
    (&[("dual_hit", 6), ("now_you_see_me", 1)], 35.0, 11.0),
    (&[("dual_hit", 6), ("now_you_see_me", 6)], 35.0, 11.0),
    (&[("lightspeed", 1), ("spirit_double", 1)], 1.4, 1.2),
    (&[("lightspeed", 1), ("spirit_double", 8)], 4.2, 2.6),
    (&[("lightspeed", 8), ("spirit_double", 1)], 1.4, 1.2),
    (&[("lightspeed", 8), ("spirit_double", 8)], 4.2, 2.6),
    (&[("lightspeed", 1), ("origin_point", 1)], 1.0, 3.5),
    (&[("lightspeed", 1), ("origin_point", 8)], 1.0, 21.0),
    (&[("lightspeed", 8), ("origin_point", 1)], 1.0, 3.5),
    (&[("lightspeed", 8), ("origin_point", 8)], 1.0, 21.0),
    (&[("lightspeed", 1), ("switch_it_up", 8)], 16.0, 9.0),
    (&[("lightspeed", 8), ("switch_it_up", 8)], 16.0, 9.0),
    (&[("lightspeed", 1), ("plan_ahead", 1)], 0.0, 2.0),
    (&[("lightspeed", 1), ("plan_ahead", 6)], 0.0, 2.0),
    (&[("lightspeed", 8), ("plan_ahead", 1)], 0.0, 2.0),
    (&[("lightspeed", 8), ("plan_ahead", 6)], 0.0, 2.0),
    (
        &[("lightspeed", 1), ("multiplicative_duality", 1)],
        1.0,
        2.0,
    ),
    (
        &[("lightspeed", 1), ("multiplicative_duality", 6)],
        1.0,
        7.0,
    ),
    (
        &[("lightspeed", 8), ("multiplicative_duality", 1)],
        1.0,
        2.0,
    ),
    (
        &[("lightspeed", 8), ("multiplicative_duality", 6)],
        1.0,
        7.0,
    ),
    (&[("greater_slash", 1), ("spirit_double", 1)], 1.4, 1.2),
    (&[("greater_slash", 1), ("spirit_double", 8)], 4.2, 2.6),
    (&[("greater_slash", 8), ("spirit_double", 1)], 1.4, 1.2),
    (&[("greater_slash", 8), ("spirit_double", 8)], 4.2, 2.6),
    (&[("greater_slash", 1), ("origin_point", 1)], 1.0, 3.5),
    (&[("greater_slash", 1), ("origin_point", 8)], 1.0, 21.0),
    (&[("greater_slash", 8), ("origin_point", 1)], 1.0, 3.5),
    (&[("greater_slash", 8), ("origin_point", 8)], 1.0, 21.0),
    (&[("greater_slash", 1), ("switch_it_up", 8)], 16.0, 9.0),
    (&[("greater_slash", 8), ("switch_it_up", 8)], 16.0, 9.0),
    (&[("greater_slash", 1), ("plan_ahead", 1)], 0.0, 2.0),
    (&[("greater_slash", 1), ("plan_ahead", 6)], 0.0, 2.0),
    (&[("greater_slash", 8), ("plan_ahead", 1)], 0.0, 2.0),
    (&[("greater_slash", 8), ("plan_ahead", 6)], 0.0, 2.0),
    (
        &[("greater_slash", 1), ("multiplicative_duality", 1)],
        1.0,
        2.0,
    ),
    (
        &[("greater_slash", 1), ("multiplicative_duality", 6)],
        1.0,
        7.0,
    ),
    (
        &[("greater_slash", 8), ("multiplicative_duality", 1)],
        1.0,
        2.0,
    ),
    (
        &[("greater_slash", 8), ("multiplicative_duality", 6)],
        1.0,
        7.0,
    ),
    (&[("spirit_double", 1), ("origin_point", 1)], 1.4, 3.7),
    (&[("spirit_double", 1), ("origin_point", 8)], 1.4, 21.2),
    (&[("spirit_double", 8), ("origin_point", 1)], 4.2, 5.1),
    (&[("spirit_double", 8), ("origin_point", 8)], 4.2, 22.6),
    (&[("spirit_double", 1), ("switch_it_up", 1)], 2.4, 2.2),
    (&[("spirit_double", 1), ("switch_it_up", 8)], 16.4, 9.2),
    (&[("spirit_double", 8), ("switch_it_up", 1)], 5.2, 3.6),
    (&[("spirit_double", 8), ("switch_it_up", 8)], 19.2, 10.6),
    (&[("spirit_double", 1), ("plan_ahead", 1)], 0.4, 2.4),
    (&[("spirit_double", 1), ("plan_ahead", 6)], 0.4, 2.4),
    (&[("spirit_double", 8), ("plan_ahead", 1)], 3.2, 5.2),
    (&[("spirit_double", 8), ("plan_ahead", 6)], 3.2, 5.2),
    (
        &[("spirit_double", 1), ("multiplicative_duality", 1)],
        1.4,
        2.2,
    ),
    (
        &[("spirit_double", 1), ("multiplicative_duality", 6)],
        3.0,
        7.2,
    ),
    (
        &[("spirit_double", 8), ("multiplicative_duality", 1)],
        4.2,
        3.6,
    ),
    (
        &[("spirit_double", 8), ("multiplicative_duality", 6)],
        17.0,
        8.6,
    ),
    (
        &[("spirit_double", 1), ("mechanical_advantage", 1)],
        1.4,
        1.2,
    ),
    (
        &[("spirit_double", 1), ("mechanical_advantage", 6)],
        1.4,
        1.2,
    ),
    (
        &[("spirit_double", 8), ("mechanical_advantage", 1)],
        4.2,
        2.6,
    ),
    (
        &[("spirit_double", 8), ("mechanical_advantage", 6)],
        4.2,
        2.6,
    ),
    (&[("spirit_double", 1), ("now_you_see_me", 1)], 5.4, 5.2),
    (&[("spirit_double", 1), ("now_you_see_me", 6)], 5.4, 5.2),
    (&[("spirit_double", 8), ("now_you_see_me", 1)], 8.2, 6.6),
    (&[("spirit_double", 8), ("now_you_see_me", 6)], 8.2, 6.6),
    (&[("origin_point", 1), ("switch_it_up", 1)], 2.0, 4.5),
    (&[("origin_point", 1), ("switch_it_up", 8)], 16.0, 11.5),
    (&[("origin_point", 8), ("switch_it_up", 1)], 2.0, 22.0),
    (&[("origin_point", 8), ("switch_it_up", 8)], 16.0, 29.0),
    (&[("origin_point", 1), ("plan_ahead", 1)], 0.0, 7.0),
    (&[("origin_point", 1), ("plan_ahead", 6)], 0.0, 7.0),
    (&[("origin_point", 8), ("plan_ahead", 1)], 0.0, 42.0),
    (&[("origin_point", 8), ("plan_ahead", 6)], 0.0, 42.0),
    (
        &[("origin_point", 1), ("multiplicative_duality", 1)],
        1.0,
        4.5,
    ),
    (
        &[("origin_point", 1), ("multiplicative_duality", 6)],
        1.0,
        9.5,
    ),
    (
        &[("origin_point", 8), ("multiplicative_duality", 1)],
        1.0,
        22.0,
    ),
    (
        &[("origin_point", 8), ("multiplicative_duality", 6)],
        1.0,
        27.0,
    ),
    (
        &[("origin_point", 1), ("mechanical_advantage", 1)],
        1.0,
        3.5,
    ),
    (
        &[("origin_point", 1), ("mechanical_advantage", 6)],
        1.0,
        3.5,
    ),
    (
        &[("origin_point", 8), ("mechanical_advantage", 1)],
        1.0,
        21.0,
    ),
    (
        &[("origin_point", 8), ("mechanical_advantage", 6)],
        1.0,
        21.0,
    ),
    (&[("origin_point", 1), ("now_you_see_me", 1)], 5.0, 7.5),
    (&[("origin_point", 1), ("now_you_see_me", 6)], 5.0, 7.5),
    (&[("origin_point", 8), ("now_you_see_me", 1)], 5.0, 25.0),
    (&[("origin_point", 8), ("now_you_see_me", 6)], 5.0, 25.0),
    (&[("switch_it_up", 1), ("plan_ahead", 1)], 0.0, 4.0),
    (&[("switch_it_up", 1), ("plan_ahead", 6)], 0.0, 4.0),
    (&[("switch_it_up", 8), ("plan_ahead", 1)], 0.0, 18.0),
    (&[("switch_it_up", 8), ("plan_ahead", 6)], 0.0, 18.0),
    (
        &[("switch_it_up", 1), ("multiplicative_duality", 1)],
        2.0,
        3.0,
    ),
    (
        &[("switch_it_up", 1), ("multiplicative_duality", 6)],
        2.0,
        8.0,
    ),
    (
        &[("switch_it_up", 8), ("multiplicative_duality", 1)],
        16.0,
        10.0,
    ),
    (
        &[("switch_it_up", 8), ("multiplicative_duality", 6)],
        16.0,
        15.0,
    ),
    (
        &[("switch_it_up", 8), ("mechanical_advantage", 1)],
        16.0,
        9.0,
    ),
    (
        &[("switch_it_up", 8), ("mechanical_advantage", 6)],
        16.0,
        9.0,
    ),
    (&[("switch_it_up", 8), ("now_you_see_me", 1)], 20.0, 13.0),
    (&[("switch_it_up", 8), ("now_you_see_me", 6)], 20.0, 13.0),
    (
        &[("plan_ahead", 1), ("multiplicative_duality", 1)],
        0.0,
        4.0,
    ),
    (
        &[("plan_ahead", 1), ("multiplicative_duality", 6)],
        0.0,
        14.0,
    ),
    (
        &[("plan_ahead", 6), ("multiplicative_duality", 1)],
        0.0,
        4.0,
    ),
    (
        &[("plan_ahead", 6), ("multiplicative_duality", 6)],
        0.0,
        14.0,
    ),
    (&[("plan_ahead", 1), ("mechanical_advantage", 1)], 0.0, 2.0),
    (&[("plan_ahead", 1), ("mechanical_advantage", 6)], 0.0, 2.0),
    (&[("plan_ahead", 6), ("mechanical_advantage", 1)], 0.0, 2.0),
    (&[("plan_ahead", 6), ("mechanical_advantage", 6)], 0.0, 2.0),
    (&[("plan_ahead", 1), ("now_you_see_me", 1)], 0.0, 10.0),
    (&[("plan_ahead", 1), ("now_you_see_me", 6)], 0.0, 10.0),
    (&[("plan_ahead", 6), ("now_you_see_me", 1)], 0.0, 10.0),
    (&[("plan_ahead", 6), ("now_you_see_me", 6)], 0.0, 10.0),
    (
        &[("multiplicative_duality", 1), ("mechanical_advantage", 1)],
        1.0,
        2.0,
    ),
    (
        &[("multiplicative_duality", 1), ("mechanical_advantage", 6)],
        1.0,
        2.0,
    ),
    (
        &[("multiplicative_duality", 6), ("mechanical_advantage", 1)],
        1.0,
        7.0,
    ),
    (
        &[("multiplicative_duality", 6), ("mechanical_advantage", 6)],
        1.0,
        7.0,
    ),
    (
        &[("multiplicative_duality", 1), ("now_you_see_me", 1)],
        5.0,
        6.0,
    ),
    (
        &[("multiplicative_duality", 1), ("now_you_see_me", 6)],
        5.0,
        6.0,
    ),
    (
        &[("multiplicative_duality", 6), ("now_you_see_me", 1)],
        5.0,
        11.0,
    ),
    (
        &[("multiplicative_duality", 6), ("now_you_see_me", 6)],
        5.0,
        11.0,
    ),
    (
        &[("mechanical_advantage", 1), ("now_you_see_me", 6)],
        7.0,
        5.0,
    ),
    (
        &[("mechanical_advantage", 6), ("now_you_see_me", 6)],
        7.0,
        5.0,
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

/// Each object the charge leaves on its own: they never meet, and one at a time Switch It Up's
/// fans, each kunai throwing eight more, stay under the sim's object cap.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let apart = |spawn: &Spawn| -> Vec<Spawn> {
        if spawn.on_end.len() < 2 {
            return vec![spawn.clone()];
        }
        let alone = |end: &Spawn| Spawn {
            on_end: vec![end.clone()],
            ..spawn.clone()
        };
        spawn.on_end.iter().map(alone).collect()
    };
    let pieces = made(ranks).iter().flat_map(apart).collect::<Vec<_>>();
    pieces
        .iter()
        .map(|piece| parity::expected(SKILL, std::slice::from_ref(piece)))
        .sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_ring_where_the_charge_stops_hits() {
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
