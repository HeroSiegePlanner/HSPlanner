//! The engine's dummy hits held to the sim's as Sand Carver's nodes play: Vortex Master's and
//! Desert's Blade's cast rolls at their odds, over the engine's base that waits on the user.
use super::{Rolls, cast};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

const CLASS: &str = "nomad";
const SKILL: &str = "sand_carver";
const DESERT_MIX: &str = "desert_mix";
const CONCENTRATED: &str = "concentrated_sand";
const VORTEX_MASTER: &str = "vortex_master";
const EVISCERATE: &str = "eviscerate";
const PARASITICAL: &str = "parasitical_sand";
const DESERTS_BLADE: &str = "deserts_blade";
/// The sim's base and the engine's: the swing and three fanned grains on the dummy 64 px out,
/// against grains thrown at fixed angles on a dummy 30-50 px out.
const BASE: (f32, f32) = (4., 1.86);
/// The nodes that change what a use lands.
const SHAPING: [&str; 6] = [
    DESERT_MIX,
    CONCENTRATED,
    VORTEX_MASTER,
    EVISCERATE,
    PARASITICAL,
    DESERTS_BLADE,
];
/// Nodes that change the grains that land or what each deals, so that the others' rows, counted
/// for three grains, miss together.
const GRAINED: [&str; 4] = [DESERT_MIX, CONCENTRATED, EVISCERATE, PARASITICAL];
/// Eviscerate's ranks whose two lost grains the engine takes from its own 0.86 grains, not the
/// sim's 3: two thirds of them, so the weapon strike stays.
const SHORT: [(&str, u32); 2] = [(EVISCERATE, 1), (EVISCERATE, 2)];
/// Ranks, the sim's hits over its base and the engine's over its own: Eviscerate's short ranks
/// and the grained pairs.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 8] = [
    (&[(EVISCERATE, 1)], -2., -0.5733),
    (&[(EVISCERATE, 2)], -2., -0.5733),
    (&[(DESERT_MIX, 4), (CONCENTRATED, 5)], 5.75, 4.25),
    (&[(DESERT_MIX, 4), (EVISCERATE, 3)], 0., 2.),
    (&[(DESERT_MIX, 4), (PARASITICAL, 3)], 52.4, 35.6),
    (&[(CONCENTRATED, 5), (EVISCERATE, 6)], 5.75, 4.25),
    (&[(CONCENTRATED, 5), (PARASITICAL, 3)], 54.75, 35.85),
    (&[(EVISCERATE, 6), (PARASITICAL, 3)], 52.4, 35.6),
];

fn made(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let fx = skill_sim::skill(SKILL).expect("skill motion");
    cast(&fx.spawn, &tree, rolls)
}

/// The odds of `node`'s roll at its rank in `ranks`, none when it isn't learned.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, rank)| *id == node && *rank > 0);
    learned.map_or(0., |&(id, rank)| {
        parity::cast_odds(CLASS, SKILL, &[(id, rank)])
    })
}

/// Damage-weighted hits a use is expected to land, both rolls at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (vortex, blade) = (odds(ranks, VORTEX_MASTER), odds(ranks, DESERTS_BLADE));
    let odds = |up: bool, chance: f32| if up { chance } else { 1. - chance };
    let outcome = |(raised, sent): (bool, bool)| {
        let p = odds(raised, vortex) * odds(sent, blade);
        let rolls = Rolls {
            vortex: raised,
            blade: sent,
        };
        let landed = || parity::weighted(&parity::play(SKILL, &made(ranks, rolls), 1));
        if p > 0. { p * landed() } else { 0. }
    };
    [(false, false), (true, false), (false, true), (true, true)]
        .into_iter()
        .map(outcome)
        .sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Hits over the base use, the sim's and the engine's bases being apart.
fn over(hits: impl Fn(&[(&str, u32)]) -> f32) -> impl Fn(&[(&str, u32)]) -> f32 {
    let base = hits(&[]);
    move |ranks| hits(ranks) - base
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`, unlearned included.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        learned.collect()
    };
    ranks.map(set).collect()
}

/// Whether a set holds two grained nodes, whose rows miss together, or a short Eviscerate rank.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let learned = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    let grained = GRAINED.iter().filter(|&&node| learned(node)).count();
    grained >= 2 || ranks.iter().any(|ranked| SHORT.contains(ranked))
}

#[test]
fn a_use_lands_the_swing_and_three_grains() {
    let (sim, engine) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE.0) && near(engine, BASE.1),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn every_hit_sticks_a_parasite_that_ticks_three_times_and_bursts() {
    let timeline = parity::play(SKILL, &made(&[(PARASITICAL, 1)], Rolls::default()), 1);
    assert_eq!(timeline.hits.len(), 4 + 4 * 4, "{:?}", timeline.hits);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| {
        !SHORT
            .iter()
            .any(|(id, rank)| line.starts_with(&format!("{id} r{rank}:")))
    });
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            pairs.extend(grid(a, b));
        }
    }
    pairs.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&pairs, over(expected), over(engine));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let mut sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    sets.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&sets, over(expected), over(engine));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_known_gaps_hold() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    let wrong: Vec<String> = GAPS
        .iter()
        .filter_map(|&(ranks, sim, base)| {
            let (now, engine) = (sim_over(ranks), engine_over(ranks));
            let held = near(now, sim) && near(engine, base);
            (!held).then(|| format!("{ranks:?}: sim {now:.4}, engine {engine:.4}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
