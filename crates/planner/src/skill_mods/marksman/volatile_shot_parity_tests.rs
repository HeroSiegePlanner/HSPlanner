//! The engine's dummy hits held to the sim's as Volatile Shot's nodes play: the shots, their
//! explosions, Fire in the Hole's arrows and Artillery's rain.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "volatile_shot";
const FAR_SIGHT: &str = "far_sight";
const MULTISHOT: &str = "volatile_multishot";
const HOLE: &str = "fire_in_the_hole";
const ARTILLERY: &str = "artillery";
/// The nodes that change what a use makes.
const SHAPING: [&str; 6] = [
    FAR_SIGHT,
    "explosive_tactics",
    "colossal_arrow",
    MULTISHOT,
    HOLE,
    ARTILLERY,
];
/// Artillery's rows: the game's table gives 5 a rank and the sim rains them all, so the rows at
/// 128 and 192 px hit from rank 1; the engine keeps one row a rank from the hit counts. Ranks,
/// the sim's hits and the engine's: known gaps.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 2] = [(&[(ARTILLERY, 1)], 6., 2.), (&[(ARTILLERY, 2)], 6., 4.)];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Whether the engine can't follow `ranks`: Artillery's first ranks, the fan's outer shot that
/// only grazes the dummy as Far Sight speeds it up, or the shots that fly past the dummy, whose
/// Fire in the Hole arrows and Artillery rows reach it too.
fn known_gap(ranks: &[(&str, u32)]) -> bool {
    let rank = |id: &str| {
        ranks
            .iter()
            .find(|(node, _)| *node == id)
            .map_or(0, |(_, r)| *r)
    };
    let fanned = rank(MULTISHOT) > 0 && [FAR_SIGHT, HOLE, ARTILLERY].iter().any(|n| rank(n) > 0);
    fanned || (1..=2).contains(&rank(ARTILLERY))
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_shot_stops_on_the_dummy_and_explodes_there() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [15, 22]);
    assert!((engine(&[]) - 2.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| {
        !["artillery r1:", "artillery r2:"]
            .iter()
            .any(|g| line.starts_with(g))
    });
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    pairs.retain(|ranks| !known_gap(ranks));
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn artillerys_first_ranks_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
