//! The engine's dummy hits held to the sim's as Landmine's nodes play, one node at a time: one
//! cast's mines, their explosions and Air Raid's bombs. Rolling Mine rolls the mine along the aim,
//! away from the dummy here, and Mine Field's ring meets the dummy as its pairs widen or move it,
//! so one of each stands for the rest as a known gap.
use super::apply;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "marksman";
const SKILL: &str = "landmine";
/// Ranks, the sim's hits and the engine's, for the user to decide: a rolling mine rolls past the
/// dummy and goes off 375 px away; homing mines all reach the dummy, bigger explosions reach more
/// of the ring, and Air Raid's bombs carry a field mine's 40r % and its small explosion.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 4] = [
    (&[("rolling_mine", 1)], 0., 1.),
    (&[("mine_field", 1), ("homing_landmine", 1)], 2.4, 1.2),
    (&[("mine_field", 1), ("air_raid", 1)], 2.8, 5.2),
    (&[("mine_field", 3), ("incendiary_mine", 3)], 10.8, 1.2),
];
/// The single-node lines those gaps leave in `misses_past`.
const GAP_LINES: [&str; 1] = ["rolling_mine r"];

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
fn the_mine_goes_off_on_the_dummy_after_its_fuse_and_the_bombs_fall_from_the_bottom_up() {
    let base = parity::play(SKILL, &made(&[]), 1);
    let raid = parity::play(SKILL, &made(&[("air_raid", 1)]), 1);
    assert_eq!(base.hits, [80]);
    assert_eq!(raid.hits, [80, 167, 168, 169, 171]);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !GAP_LINES.iter().any(|gap| line.starts_with(gap)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn rolling_mine_and_mine_fields_pairs_keep_their_engine_rows_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
