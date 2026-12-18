//! The engine's dummy hits held to the sim's as Sand Vortex's nodes play.
use super::apply;
use crate::skill_mods::parity_tests as parity;

const CLASS: &str = "nomad";
const SKILL: &str = "sand_vortex";
const DESERT_MASS: &str = "desert_mass";
const LASTING: &str = "lasting_whirlpool";
const SUNKEN: &str = "sunken_field";
const ACCELERATED: &str = "accelerated_sand";
const KRAKEN: &str = "cycloning_kraken";
/// The vortex on the cursor, hitting through its fade: the engine's base too.
const BASE: f32 = 13.;
/// The nodes that change how long a vortex lasts, how often it hits or what it makes.
const SHAPING: [&str; 5] = [DESERT_MASS, LASTING, SUNKEN, ACCELERATED, KRAKEN];
/// The nodes whose rows the engine stretches with Lasting Whirlpool's duration, while the sim's
/// tornado sends and fade hits round on the longer timer.
const STRETCHED: [&str; 3] = [SUNKEN, ACCELERATED, KRAKEN];
/// Ranks, the sim's hits over its base and the engine's over its own.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 3] = [
    (&[(LASTING, 5), (SUNKEN, 3)], 44., 42.3846),
    (&[(LASTING, 5), (ACCELERATED, 3)], 8., 8.5385),
    (&[(LASTING, 5), (KRAKEN, 3)], 47.8, 48.8462),
];

/// Damage-weighted hits a use lands.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let made = parity::rewritten(CLASS, SKILL, ranks, 0, apply);
    parity::weighted(&parity::play(SKILL, &made, 1))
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

/// Whether a set holds Lasting Whirlpool with a node whose hits the engine stretches with it.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let learned = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    learned(LASTING) && STRETCHED.iter().any(|&node| learned(node))
}

#[test]
fn a_use_lands_its_vortex_on_the_cursor() {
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
    for node in SHAPING {
        let hits: Vec<String> = (1..=top(node))
            .map(|rank| {
                let ranks = [(node, rank)];
                format!(
                    "{:.2}/{:.2}",
                    expected(&ranks) - BASE,
                    engine(&ranks) - BASE
                )
            })
            .collect();
        println!("{node}: {}", hits.join(", "));
    }
}
