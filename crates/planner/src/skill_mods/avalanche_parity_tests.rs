//! The engine's dummy hits held to the game's as Avalanche's nodes play: Further Collapse's echo
//! at its odds, the stigma on every avalanche hit, the clone's drops, the winter's flakes and the
//! slab at every size the nodes give it. Frostbite stays out: the engine deals it as its
//! ailment, not as hits.
use super::{cast, rolls};
use crate::skill_mods::parity_tests as parity;
use crate::skill_motion::Trail;
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "avalanche";
const SNOWPOUR: &str = "devouring_snowpour";
const COLLAPSE: &str = "further_collapse";
const WINTER: &str = "neverending_winter";
const RADIANCE: &str = "glacial_radiance";
const BAIT: &str = "snowshade_bait";
const STIGMA: &str = "nordic_stigma";
/// The nodes that change what a cast makes or how often its avalanches hit.
const PROCS: [&str; 5] = [COLLAPSE, STIGMA, BAIT, WINTER, RADIANCE];

/// `spawn` without frostbite.
fn bare(spawn: &Spawn) -> Spawn {
    let all = |spawns: &[Spawn]| spawns.iter().map(bare).collect();
    let procs = spawn.procs.iter().map(|proc| crate::skill_effects::Proc {
        spawn: bare(&proc.spawn),
        ..proc.clone()
    });
    Spawn {
        frostbite: None,
        on_end: all(&spawn.on_end),
        on_low: all(&spawn.on_low),
        trail: (spawn.trail.as_deref()).map(|trail| {
            Box::new(Trail {
                spawn: bare(&trail.spawn),
                ..trail.clone()
            })
        }),
        procs: procs.collect(),
        ..spawn.clone()
    }
}

/// The rank of `node` among `ranks`.
fn rank(ranks: &[(&str, u32)], node: &str) -> Option<u32> {
    ranks.iter().find(|(id, _)| *id == node).map(|&(_, r)| r)
}

/// Damage-weighted hits of one cast with `ranks`, Further Collapse's echo coming up `echo`.
pub(super) fn sure_cast(ranks: &[(&str, u32)], echo: bool) -> f32 {
    let made = parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, &rolls(tree, |_, _| echo))
    });
    let sure: Vec<Spawn> = made.iter().map(bare).collect();
    parity::weighted(&parity::play(SKILL, &sure, 1))
}

/// Damage-weighted hits a cast is expected to land, the echo at its odds.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let odds =
        rank(ranks, COLLAPSE).map_or(0., |r| parity::cast_odds(CLASS, SKILL, &[(COLLAPSE, r)]));
    let miss = sure_cast(ranks, false);
    if odds > 0. {
        miss + odds * (sure_cast(ranks, true) - miss)
    } else {
        miss
    }
}

pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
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

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

/// Each of `together` whose hits differ between the sim and the engine.
fn misses(together: &[Vec<(&str, u32)>]) -> Vec<String> {
    parity::set_misses(together, expected, engine)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_nodes_that_change_the_cast_together() {
    let mut together = Vec::new();
    for (i, a) in PROCS.iter().enumerate() {
        for b in &PROCS[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    together.extend(parity::proc_sets(CLASS, SKILL, &PROCS));
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_counts_the_flakes_and_the_slab_at_every_size_devouring_snowpour_gives_them() {
    let mut together = pairs(WINTER, SNOWPOUR);
    together.extend(pairs(RADIANCE, SNOWPOUR));
    for winter in 1..=top(WINTER) {
        for pour in 1..=top(SNOWPOUR) {
            let sized = (1..=top(RADIANCE))
                .map(|r| vec![(RADIANCE, r), (WINTER, winter), (SNOWPOUR, pour)]);
            together.extend(sized);
        }
    }
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_echo_and_the_stigma_on_every_avalanche_of_the_clone() {
    let mut together = Vec::new();
    for bait in 1..=top(BAIT) {
        for (collapse, stigma) in [(1, 1), (5, 3), (8, 6)] {
            together.push(vec![(BAIT, bait), (COLLAPSE, collapse), (STIGMA, stigma)]);
        }
    }
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
