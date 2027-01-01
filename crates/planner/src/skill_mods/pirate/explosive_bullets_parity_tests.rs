//! The engine's dummy hits held to the sim's as Explosive Bullets' nodes play: the shot, its
//! charge's explosion and pulses, Shotwave's wave and the chance nodes at their odds.
use super::apply;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "explosive_bullets";
/// The nodes that change what a use lands.
const SHAPING: [&str; 4] = [
    "sudden_scatter",
    "multiplosion",
    "chain_reaction",
    "shotwave",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sudden Scatter's second charge explodes, pulses and sends its wave like the first; the engine
/// adds its 0.04r once.
const GAPS: [Gap; 9] = [
    (&[("sudden_scatter", 8), ("multiplosion", 8)], 2.6368, 2.56),
    (&[("sudden_scatter", 1), ("chain_reaction", 1)], 3.08, 3.04),
    (&[("sudden_scatter", 1), ("chain_reaction", 6)], 8.28, 8.04),
    (&[("sudden_scatter", 8), ("chain_reaction", 1)], 3.64, 3.32),
    (&[("sudden_scatter", 8), ("chain_reaction", 6)], 10.24, 8.32),
    (&[("sudden_scatter", 1), ("shotwave", 1)], 3.08, 3.04),
    (&[("sudden_scatter", 1), ("shotwave", 6)], 3.08, 3.04),
    (&[("sudden_scatter", 8), ("shotwave", 1)], 3.64, 3.32),
    (&[("sudden_scatter", 8), ("shotwave", 6)], 3.64, 3.32),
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

/// Hits a use lands, Sudden Scatter's and Multiplosion's rolls weighed at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let [shot] = &made(ranks)[..] else {
        panic!("one shot");
    };
    let scatter = shot.procs.get(1).map_or(0., |second| second.chance);
    let multiplosion = shot.procs[0]
        .spawn
        .on_end
        .iter()
        .find_map(|end| end.chance)
        .unwrap_or(0.);
    let mut sum = 0.;
    for (scattered, odds_a) in [(false, 1. - scatter), (true, scatter)] {
        for (doubled, odds_b) in [(false, 1. - multiplosion), (true, multiplosion)] {
            let odds = odds_a * odds_b;
            if odds > 0. {
                sum += odds
                    * parity::weighted(&parity::play(
                        SKILL,
                        &[rolled(shot, scattered, doubled)],
                        1,
                    ));
            }
        }
    }
    sum
}

/// `shot` with its second charge and its charges' second explosion made or left out.
fn rolled(shot: &Spawn, scattered: bool, doubled: bool) -> Spawn {
    let charge = |proc: &Proc| Proc {
        chance: 1.,
        spawn: Spawn {
            on_end: (proc.spawn.on_end.iter())
                .filter(|end| doubled || end.chance.is_none())
                .map(|end| Spawn {
                    chance: None,
                    ..end.clone()
                })
                .collect(),
            ..proc.spawn.clone()
        },
        ..proc.clone()
    };
    let procs = shot.procs.iter().take(if scattered { 2 } else { 1 });
    Spawn {
        procs: procs.map(charge).collect(),
        ..shot.clone()
    }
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
fn the_shot_and_its_charges_explosion_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - 2.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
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
