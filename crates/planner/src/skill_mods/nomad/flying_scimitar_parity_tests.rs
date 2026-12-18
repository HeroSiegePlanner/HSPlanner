//! The engine's dummy hits held to the sim's as Flying Scimitar's nodes play: Afterslice's second
//! volley at its odds (flash_freeze::Odds), each blade's hits weighted by its share.
use super::cast;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

const CLASS: &str = "nomad";
const SKILL: &str = "flying_scimitar";
const AFTERSLICE: &str = "afterslice";
const FLIGHT: &str = "slice_and_flight";
const WIDENED: &str = "widened_blade";
const SWARM: &str = "flying_swarm";
const STICKING: &str = "sticking_blade";
const ORBITAL: &str = "orbital_blade_strike";
/// The blade out to its turn and back through the dummy 160 px out, the engine's base too.
const BASE: f32 = 2.;
/// The nodes that change what a use lands.
const SHAPING: [&str; 6] = [AFTERSLICE, FLIGHT, WIDENED, SWARM, STICKING, ORBITAL];
/// Nodes that change which blades land and how long they stay, so that rows counted for the plain
/// blade miss together.
const BLADED: [&str; 5] = [FLIGHT, WIDENED, SWARM, STICKING, ORBITAL];
/// Nodes whose blades Afterslice's second volley, woken 108 px out with its spin restarted, lands
/// otherwise than the first does.
const REVOLLEYED: [&str; 2] = [STICKING, ORBITAL];
/// Ranks, the sim's hits over its base and the engine's over its own.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 12] = [
    (&[(AFTERSLICE, 5), (STICKING, 3)], 6.4, 5.8),
    (&[(AFTERSLICE, 1), (ORBITAL, 5)], 10.95, 11.25),
    (&[(FLIGHT, 1), (SWARM, 2)], 6.4, 5.),
    (&[(FLIGHT, 5), (STICKING, 3)], 3., 4.),
    (&[(FLIGHT, 5), (ORBITAL, 4)], 4., 2.),
    (&[(WIDENED, 5), (SWARM, 3)], 7., 5.2),
    (&[(WIDENED, 6), (STICKING, 3)], 5., 4.),
    (&[(WIDENED, 5), (ORBITAL, 3)], 5.5, 1.),
    (&[(SWARM, 3), (STICKING, 3)], 16., 19.6),
    (&[(SWARM, 3), (ORBITAL, 3)], 3.4, 6.2),
    (&[(STICKING, 3), (ORBITAL, 3)], 5.5, 7.),
    (
        &[
            (AFTERSLICE, 5),
            (FLIGHT, 5),
            (WIDENED, 5),
            (SWARM, 3),
            (STICKING, 3),
        ],
        32.56,
        26.08,
    ),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let fx = skill_sim::skill(SKILL).expect("skill motion");
    cast(&tree, [fx.dummy, 0.], &mut Odds)
}

/// Damage-weighted hits a use is expected to land, Afterslice's volley at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks), 1))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Hits over the base use.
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

/// Whether a set holds two blade-shaping nodes, or Afterslice with a node its volley lands
/// otherwise.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let learned = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    let bladed = BLADED.iter().filter(|&&node| learned(node)).count();
    bladed >= 2 || learned(AFTERSLICE) && REVOLLEYED.iter().any(|&node| learned(node))
}

#[test]
fn a_use_lands_the_blade_out_and_back() {
    let (sim, engine) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE) && near(engine, BASE),
        "sim {sim}, engine {engine}"
    );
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
    let wrong = parity::set_misses(&pairs, over(expected), over(engine));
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
