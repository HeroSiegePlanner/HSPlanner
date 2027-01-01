//! The engine's dummy hits held to the sim's as Cannon Turret's nodes play, one node at a time:
//! one turret's first volley, the hits per entity action the engine counts. Its pairs with
//! Mid-Air Crisis don't add up, so one of each stands for the rest as a known gap.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "cannon_turret";
/// Ranks, the sim's hits and the engine's, for the user to decide: the engine's base counts
/// three of the ring's four shards where the sim first checks a shard once it has flown past the
/// dummy, and Burst Artillery lands that base again for every ball; Mid-Air Crisis's fan takes
/// Multishred's shards too, and Cannonballs' spare balls fly out from where the ball went off.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[], 2., 4.),
    (&[("burst_artillery", 1)], 6., 12.),
    (&[("multishred", 1), ("mid_air_crisis", 1)], 7., 10.),
    (&[("mid_air_crisis", 1), ("cannonballs", 5)], 8.5, 10.35),
];
/// The single-node lines those gaps leave in `misses_past`.
const GAP_LINES: [&str; 1] = ["burst_artillery r"];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_ball_lands_on_the_dummy_and_one_shard_hits_it() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(timeline.hits, [50, 52]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !GAP_LINES.iter().any(|gap| line.starts_with(gap)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_base_burst_artillery_and_mid_air_crisis_pairs_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
