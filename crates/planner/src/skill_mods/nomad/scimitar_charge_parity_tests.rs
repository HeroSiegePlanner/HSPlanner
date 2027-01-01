//! The engine's dummy hits held to the sim's as Scimitar Charge's nodes play: Doubleslash's second
//! slash at its odds (flash_freeze::Odds), everything a slash makes weighted by its share.
use super::cast;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

const CLASS: &str = "nomad";
const SKILL: &str = "scimitar_charge";
const DOUBLESLASH: &str = "doubleslash";
const STORM: &str = "scimitar_storm";
const VORTEX: &str = "static_blade_vortex";
const PHANTOMS: &str = "phantom_charge";
const WHIRLING: &str = "whirling_radius";
const DEADLY_RUSH: &str = "deadly_rush";
/// The slash where the charge stops, the engine's base too.
const BASE: f32 = 1.;
/// The nodes whose objects come from a slash's hit.
const MADE: [&str; 3] = [STORM, VORTEX, PHANTOMS];
/// The nodes that change what a use lands or where it lands it.
const SHAPING: [&str; 6] = [DOUBLESLASH, STORM, VORTEX, PHANTOMS, WHIRLING, DEADLY_RUSH];
/// Ranks, the sim's hits over its base and the engine's over its own: Doubleslash's second slash
/// runs the learned cases again, so its row and theirs miss together.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[(DOUBLESLASH, 5), (STORM, 3)], 14.6, 12.2),
    (&[(DOUBLESLASH, 5), (VORTEX, 3)], 9.8, 8.2),
    (&[(DOUBLESLASH, 5), (PHANTOMS, 3)], 26.6, 22.2),
    (
        &[(DOUBLESLASH, 5), (STORM, 3), (VORTEX, 3), (PHANTOMS, 3)],
        50.6,
        42.2,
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
    cast(&tree, fx.dummy, &mut Odds)
}

/// Damage-weighted hits a use is expected to land, Doubleslash's second slash at its odds.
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

/// Whether a set holds Doubleslash with a node whose objects its second slash makes again.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let learned = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    learned(DOUBLESLASH) && MADE.iter().any(|&node| learned(node))
}

#[test]
fn a_use_lands_the_slash_where_the_charge_stops() {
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

#[test]
#[ignore = "prints the sim's hits per node rank"]
fn print_the_sims_hits() {
    for node in [DOUBLESLASH].iter().chain(&MADE) {
        let hits: Vec<String> = (1..=8)
            .map(|rank| format!("{:.4}", expected(&[(node, rank)]) - BASE))
            .collect();
        println!("{node}: {}", hits.join(", "));
    }
}
