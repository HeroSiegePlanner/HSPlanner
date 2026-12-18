//! The engine's dummy hits held to the sim's as Sand Tremors' nodes play: Amplified Frequency's
//! and Conjuring Winds' rolls at their odds, buff 31's stacks at each count a use can find alike.
//! The storm ticks per second, not per use, so the engine leaves it out: a known gap.
use super::{Rolls, STACKS, STORM, cast};
use crate::skill_effects::Proc;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "nomad";
const SKILL: &str = "sand_tremors";
const AMPLIFIED: &str = "amplified_frequency";
const WINDS: &str = "conjuring_winds";
const SHROUDING: &str = "shrouding_sand";
const PULSATING: &str = "pulsating_tremors";
const DUNE: &str = "dune_warrior";
/// The nodes that change what a use lands.
const SHAPING: [&str; 5] = [AMPLIFIED, WINDS, SHROUDING, PULSATING, DUNE];
/// Ranks, the sim's hits and the engine's: Amplified Frequency's waves send Conjuring Winds'
/// tornadoes too, which the engine's rows add up apart.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 1] = [(&[(AMPLIFIED, 5), (WINDS, 5)], 4.33, 3.73)];
/// The ticks a fresh storm lands on the dummy in a use.
const STORM_TICKS: f32 = 7.;

fn made(ranks: &[(&str, u32)], rolls: Rolls, from: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, rolls, from)
}

/// The use as the engine counts it: the storm's ticks left out.
fn per_use(spawns: Vec<Spawn>) -> Vec<Spawn> {
    let calm = |proc: Proc| {
        if proc.spawn.object != STORM {
            return proc;
        }
        let spawn = Spawn {
            share: Some(0.),
            ..proc.spawn
        };
        Proc { spawn, ..proc }
    };
    let wave = |spawn: Spawn| Spawn {
        procs: spawn.procs.into_iter().map(calm).collect(),
        ..spawn
    };
    spawns.into_iter().map(wave).collect()
}

/// The odds of `node`'s roll at its rank in `ranks`, none when it isn't learned.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, rank)| *id == node && *rank > 0);
    learned.map_or(0., |&(id, rank)| {
        parity::cast_odds(CLASS, SKILL, &[(id, rank)])
    })
}

/// Damage-weighted hits of one use with `rolls`, averaged over the stacks it can find.
fn landed(ranks: &[(&str, u32)], rolls: Rolls) -> f32 {
    let stacking = ranks.iter().any(|&(id, rank)| id == DUNE && rank > 0);
    let froms = if stacking { STACKS + 1 } else { 1 };
    let one = |from| {
        let spawns = per_use(made(ranks, rolls, from));
        parity::weighted(&parity::play(SKILL, &spawns, 1))
    };
    (0..froms).map(one).sum::<f32>() / froms as f32
}

/// Damage-weighted hits a use is expected to land, both rolls at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (more, winds) = (odds(ranks, AMPLIFIED), odds(ranks, WINDS));
    let odds = |up: bool, chance: f32| if up { chance } else { 1. - chance };
    let outcome = |(more_up, winds_up): (bool, bool)| {
        let p = odds(more_up, more) * odds(winds_up, winds);
        let rolls = Rolls {
            more: more_up,
            winds: winds_up,
        };
        if p > 0. { p * landed(ranks, rolls) } else { 0. }
    };
    [(false, false), (true, false), (false, true), (true, true)]
        .into_iter()
        .map(outcome)
        .sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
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

/// Whether a set holds Amplified Frequency with Conjuring Winds, the gap's nodes.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let has = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    has(AMPLIFIED) && has(WINDS)
}

#[test]
fn a_use_lands_the_strike_and_the_wave() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(sim, base), "sim {sim}, engine {base}");
}

#[test]
fn only_the_nodes_whose_objects_deal_their_own_damage_keep_it_off_the_hit() {
    assert_eq!(parity::owned(CLASS, SKILL), [WINDS, SHROUDING, DUNE]);
}

#[test]
fn a_fresh_storm_ticks_on_the_dummy_until_it_shrinks_away() {
    let spawns = made(&[(SHROUDING, 1)], Rolls::default(), 0);
    let all = parity::weighted(&parity::play(SKILL, &spawns, 1));
    let counted = parity::weighted(&parity::play(SKILL, &per_use(spawns), 1));
    assert!(near(all - counted, STORM_TICKS), "storm {}", all - counted);
}

#[test]
fn only_the_first_shockwave_lands_past_the_enemy() {
    let spawns = made(&[(PULSATING, 3)], Rolls::default(), 0);
    let timeline = parity::play(SKILL, &spawns, 1);
    assert_eq!(timeline.hits.len(), 3, "{:?}", timeline.hits);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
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
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let mut sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    sets.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_known_gaps_hold() {
    for (ranks, sim, base) in GAPS {
        let (now, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(now, sim) && near(engine, base),
            "{ranks:?}: sim {now}, engine {engine}"
        );
    }
}
