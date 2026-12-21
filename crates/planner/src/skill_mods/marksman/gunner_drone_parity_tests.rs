//! The engine's dummy hits held to the sim's as Gunner Drone's nodes play, one node at a time:
//! one drone's first volley, the hits per entity action the engine counts. The nodes that swap
//! the volley for another object, and the pairs whose bullets multiply each other, stand as
//! known gaps.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "gunner_drone";
/// Ranks, the sim's hits and the engine's, for the user to decide: the engine's base counts the
/// bullet's hit alone where the sim adds its 2-hit chain, then Nanodrones' explosion, Circuit
/// Breaker's chain lightning and the C.Y.C.L.O.P.S. laser's ticks over one volley; the fan holds
/// at 3 bullets on the dummy, and Burst Engine's volleys and Explosive Toolkit's carriers grow
/// with the bullets.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 7] = [
    (&[], 3., 1.),
    (&[("nanodrones", 1)], 2., 1.),
    (&[("circuit_breaker", 1)], 1., 0.59),
    (&[("c_y_c_l_o_p_s", 1)], 5., 5.4),
    (&[("splitting_shot", 2), ("m_e_c_h_a", 1)], 7., 9.),
    (&[("burst_engine", 1), ("splitting_shot", 2)], 7.12, 5.04),
    (
        &[("explosive_toolkit", 1), ("splitting_shot", 2)],
        7.147,
        5.0735,
    ),
];
/// The single-node lines those gaps leave in `misses_past`.
const GAP_LINES: [&str; 3] = ["nanodrones r", "circuit_breaker r", "c_y_c_l_o_p_s r"];
/// The volley and the nodes that swap it; the procs ride each one.
const VOLLEYS: [&[(&str, u32)]; 4] = [
    &[],
    &[("nanodrones", 1)],
    &[("circuit_breaker", 1)],
    &[("c_y_c_l_o_p_s", 1)],
];
/// The procs and what they need learned.
const PROCS: [(&str, &[(&str, u32)]); 3] = [
    ("explosive_toolkit", &[]),
    ("burst_engine", &[]),
    ("immolating_impact", &[("burning_shot", 1)]),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn top(id: &str) -> u32 {
    let node = parity::nodes(CLASS, SKILL)
        .iter()
        .find(|node| node.id == id);
    node.map_or(0, |node| node.max_rank) + parity::GRANTED
}

#[test]
fn the_bullet_and_its_chain_hit_the_dummy() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [16, 18, 21]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !GAP_LINES.iter().any(|gap| line.starts_with(gap)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_procs_follow_the_sim_on_every_volley() {
    let mut wrong = Vec::new();
    for volley in VOLLEYS {
        for (node, needs) in PROCS {
            let base: Vec<_> = volley.iter().chain(needs).copied().collect();
            for rank in 1..=top(node) {
                let ranks: Vec<_> = base.iter().copied().chain([(node, rank)]).collect();
                let sim = expected(&ranks) - expected(&base);
                let engine = engine(&ranks) - engine(&base);
                if (sim - engine).abs() >= 0.01 {
                    wrong.push(format!("{ranks:?}: sim {sim:.4}, engine {engine:.4}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_base_the_swapped_volleys_and_the_bullet_pairs_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
