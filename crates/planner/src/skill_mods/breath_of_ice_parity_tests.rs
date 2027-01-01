//! The engine's dummy hits held to the game's as Breath of Ice's procs roll: Ice Skating and each
//! breath's cascade at their odds and Frost Charged's stacks at every count a cast may find.
//! Frostbite stays out: the engine deals it as its ailment, not as hits.
use super::{cast, rolls};
use crate::skill_mods::parity_tests as parity;
use crate::skill_motion::Trail;
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "breath_of_ice";
const SKATING: &str = "ice_skating";
const CASCADING: &str = "cascading_exhale";
const CHARGED: &str = "frost_charged_breath";
const LUNGS: &str = "frostbitten_lungs";
const IRONFROST: &str = "ironfrost_lungs";
const THROAT: &str = "frosted_throat";
const GASP: &str = "expansive_gasp";
/// The nodes whose objects or extra hits pile Frost Charged stacks or add their own hits.
const PROCS: [&str; 4] = [CASCADING, CHARGED, LUNGS, SKATING];
/// Learned ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
/// Frostbitten Lungs with a growth node or the fan: the sim's hits and the engine's (known gap).
const GAPS: [Gap; 3] = [
    (&[(GASP, 5), (LUNGS, 2)], 4., 3.),
    (&[(THROAT, 3), (LUNGS, 3)], 10., 8.),
    (&[(THROAT, 3), (LUNGS, 5)], 15., 12.),
];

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

/// Frost Charged's maxStacks at `rank`.
fn max_stacks(rank: u32) -> u32 {
    let nodes = parity::nodes(CLASS, SKILL).iter();
    let node = nodes.clone().find(|node| node.id == CHARGED);
    node.map_or(0., |node| node.planner_stat("max_skill_stacks", rank))
        .round() as u32
}

/// Damage-weighted hits of one cast: Ice Skating's plates when `skating`, every breath's cascade
/// when `cascades`, and `from` Frost Charged stacks before it.
pub(super) fn sure_cast(ranks: &[(&str, u32)], skating: bool, cascades: bool, from: u32) -> f32 {
    let made = parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        let rolled = rolls(tree, |node, _| node == SKATING && skating);
        cast(spawns, tree, &rolled, from)
    });
    let chance = if cascades { 1. } else { 0. };
    let sure: Vec<Spawn> = made
        .iter()
        .map(|s| bare(&parity::rolled(s, chance)))
        .collect();
    parity::weighted(&parity::play(SKILL, &sure, 1))
}

/// Damage-weighted hits a cast is expected to land: Ice Skating and each breath's cascade at their
/// odds (the hits they add are additive), and the Frost Charged stacks it finds any count from none
/// to maxStacks alike, as a long run of casts leaves them.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let odds = |node: &str| {
        rank(ranks, node).map_or(0., |r| parity::cast_odds(CLASS, SKILL, &[(node, r)]))
    };
    let (skating, cascade) = (odds(SKATING), odds(CASCADING));
    let counts = rank(ranks, CHARGED).map_or(1, |r| max_stacks(r) + 1);
    let found = |plates: bool, cascades: bool| {
        let all = (0..counts).map(|from| sure_cast(ranks, plates, cascades, from));
        all.sum::<f32>() / counts as f32
    };
    let rolled = |plates: bool| {
        let miss = found(plates, false);
        if cascade > 0. {
            miss + cascade * (found(plates, true) - miss)
        } else {
            miss
        }
    };
    let miss = rolled(false);
    if skating > 0. {
        miss + skating * (rolled(true) - miss)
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

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Each of `together` whose hits differ between the sim and the engine.
fn misses(together: &[Vec<(&str, u32)>]) -> Vec<String> {
    parity::set_misses(together, expected, engine)
}

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let max = |id: &str| {
        let node = parity::nodes(CLASS, SKILL).iter().find(|n| n.id == id);
        node.map_or(0, |n| n.max_rank + parity::GRANTED)
    };
    let ranks = (1..=max(a)).flat_map(|ra| (1..=max(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

#[test]
fn the_engine_follows_the_procs_that_pile_and_roll_each_other() {
    let mut together = pairs(IRONFROST, LUNGS);
    for (i, a) in PROCS.iter().enumerate() {
        for b in &PROCS[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_chains_three_and_more_procs_as_the_sim_does() {
    let sets = parity::proc_sets(CLASS, SKILL, &PROCS);
    let wrong = misses(&sets);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_procs_on_every_breath_of_the_fan() {
    let mut together = Vec::new();
    for node in [CASCADING, CHARGED, SKATING] {
        together.extend(pairs(node, THROAT));
    }
    together.push(vec![(CASCADING, 5), (CHARGED, 3), (THROAT, 2)]);
    together.push(vec![(SKATING, 5), (CHARGED, 2), (THROAT, 3)]);
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_extra_breaths_follow_the_sims_fan() {
    let made = parity::rewritten(CLASS, SKILL, &[], 0, |spawns, tree| {
        cast(spawns, tree, &rolls(tree, |_, _| false), 0)
    });
    for count in 1..=9 {
        let sim = parity::weighted(&parity::play(SKILL, &made, count));
        let engine = parity::engine_volley_hits(CLASS, SKILL, &[], Some(count));
        assert!(
            near(sim, engine),
            "{count} breaths: sim {sim}, engine {engine}"
        );
    }
}

/// Frostbitten Lungs' tick lands its hits on rule 20's 3-frame checks, so a growth node that moves
/// the first contact, or the longer life that brings the fan's outer breaths onto the dummy late,
/// shifts them a hit or more; the engine has no tick model to follow that (known gap).
#[test]
fn frostbitten_lungs_ticks_shift_with_the_growth_and_the_fan_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            near(got, sim) && near(engine, engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
