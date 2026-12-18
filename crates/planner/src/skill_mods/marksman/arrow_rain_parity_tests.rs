//! The engine's dummy hits held to the sim's as Arrow Rain's nodes play, one node at a time: a
//! use's three waves of landing arrows. The base and the layouts its edge decides stand as known
//! gaps; Contract Killer's rings and Kill Command's sweep carry rows of their own.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "arrow_rain";
/// Ranks, the sim's hits and the engine's, for the user to decide: the engine counts the ring-1
/// arrows landing 22.96 px out (2 a wave) where the masks miss them, so the base, Rain of Pain's
/// even ranks and its procs part; Kill Command's sweep steps 64 px along the aim after each wave,
/// so only its first two waves reach the dummy; Rain of Pain's and Coverage's spread change how
/// many of Split Fall's and Arrow Splinter's arrows reach it, where the engine adds their rows.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 8] = [
    (&[], 0., 6.),
    (&[("rain_of_pain", 2)], 3., 6.),
    (&[("rain_of_pain", 4)], 3., 9.),
    (&[("kill_command", 1)], 3., 15.),
    (&[("rain_of_pain", 2), ("split_fall", 5)], 11.1, 11.0625),
    (&[("rain_of_pain", 2), ("arrow_splinter", 3)], 33.294, 23.82),
    (&[("coverage", 5), ("split_fall", 5)], 6.75, 11.0625),
    (&[("coverage", 5), ("arrow_splinter", 3)], 23.166, 23.82),
];
/// The single-node lines those gaps leave in `misses_past`; the layouts they swap meet the
/// engine's totals in `AGREE` instead.
const GAP_LINES: [&str; 3] = ["rain_of_pain r", "contract_killer r", "kill_command r"];
/// Layouts whose totals the engine already lands.
const AGREE: [&[(&str, u32)]; 4] = [
    &[("rain_of_pain", 1)],
    &[("rain_of_pain", 3)],
    &[("rain_of_pain", 5)],
    &[("contract_killer", 1)],
];
/// The layouts that swap the rain's rings and the rows riding each: Contract Killer's carry
/// their own, Kill Command's sweep drops them.
type Layout = (&'static [(&'static str, u32)], &'static [&'static str]);
const LAYOUTS: [Layout; 2] = [
    (
        &[("contract_killer", 1)],
        &["rain_of_pain", "split_fall", "arrow_splinter"],
    ),
    (
        &[("kill_command", 1)],
        &[
            "rain_of_pain",
            "contract_killer",
            "split_fall",
            "arrow_splinter",
        ],
    ),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

/// Damage-weighted hits a use is expected to land, each arrow replayed on its own (a rain holds
/// more arrows at once than a replay keeps), its rolls counted at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let spawns = made(ranks);
    let at = |chance| {
        let rolled: Vec<_> = spawns.iter().map(|s| parity::rolled(s, chance)).collect();
        parity::weighted_apart(SKILL, &rolled)
    };
    match parity::odds(&spawns) {
        Some(chance) => at(0.) + chance * (at(1.) - at(0.)),
        None => parity::weighted_apart(SKILL, &spawns),
    }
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
fn the_rains_explosions_land_wide_of_the_dummy() {
    assert!(parity::play(SKILL, &made(&[]), 1).hits.is_empty());
}

#[test]
fn kill_commands_first_two_waves_reach_the_dummy() {
    let timeline = parity::play(SKILL, &made(&[("kill_command", 1)]), 1);
    assert_eq!(timeline.hits, [62, 63, 68]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !GAP_LINES.iter().any(|gap| line.starts_with(gap)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_swapped_layouts_carry_their_own_rows() {
    let mut wrong = Vec::new();
    for (layout, nodes) in LAYOUTS {
        for &node in nodes {
            for rank in 1..=top(node) {
                let ranks: Vec<_> = layout.iter().copied().chain([(node, rank)]).collect();
                let sim = expected(&ranks) - expected(layout);
                let engine = engine(&ranks) - engine(layout);
                if (sim - engine).abs() >= 0.01 {
                    wrong.push(format!("{ranks:?}: sim {sim:.4}, engine {engine:.4}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn contract_killer_and_rain_of_pains_odd_ranks_land_the_engines_totals() {
    for ranks in AGREE {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - engine).abs() < 0.01,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}

#[test]
fn the_base_its_edge_layouts_and_the_sweep_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
