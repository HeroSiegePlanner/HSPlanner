//! The engine's dummy hits held to the sim's as Ball Lightning's nodes play: Pulsating
//! Thunderball's bounces, Hovering Bolt's chains, Charged Bolts' sparks, Charging Ball's beams and
//! Phantom Ball's lobbed explosions.
use super::{FURY, cast};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

type Gap = (&'static [(&'static str, u32)], f32, f32);

const CLASS: &str = "paladin";
const SKILL: &str = "ball_lightning";
const PULSATING: &str = "pulsating_thunderball";
const HOVERING: &str = "hovering_bolt";
const CHARGED: &str = "charged_bolts";
const CHARGING: &str = "charging_ball";
const PHANTOM: &str = "phantom_ball";
/// Hovering Bolt's chains a use at Pulsating Thunderball r0-r6.
const CHAINS: [usize; 7] = [3, 5, 6, 7, 7, 6, 6];
/// Charged Bolts' sparks from explosions the player bounces on from: the engine counts the
/// landing explosion's alone (raw sim and engine hits).
const SPARK_GAPS: [Gap; 3] = [
    (&[(PULSATING, 1), (CHARGED, 5)], 5.75, 4.5),
    (&[(PULSATING, 3), (CHARGED, 5)], 5.75, 4.5),
    (
        &[
            (PULSATING, 3),
            (HOVERING, 1),
            (CHARGING, 3),
            (CHARGED, 5),
            (PHANTOM, 3),
        ],
        146.75,
        145.5,
    ),
];

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn made(ranks: &[(&str, u32)], phantoms: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, phantoms)
}

/// The frames and shares of one use's hits with `phantoms` phantom balls.
fn hits(ranks: &[(&str, u32)], phantoms: u32) -> Vec<(u32, f32)> {
    let timeline = parity::play(SKILL, &made(ranks, phantoms), 1);
    let damage = timeline.effects.damage.iter();
    damage.map(|d| (d.frame, d.share)).collect()
}

fn total(hits: &[(u32, f32)]) -> f32 {
    hits.iter().map(|(_, share)| share).sum()
}

/// Damage-weighted hits a use is expected to land, Phantom Ball's roll at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let phantom = ranks.iter().find(|(id, rank)| *id == PHANTOM && *rank > 0);
    let Some(&(_, count)) = phantom else {
        return total(&hits(ranks, 0));
    };
    let odds = parity::cast_odds(CLASS, SKILL, &[(PHANTOM, count)]).min(1.);
    (1. - odds) * total(&hits(ranks, 0)) + odds * total(&hits(ranks, count))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("ball lightning")
        .spawn;
    let cast = made(&[], 0);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.life, data.ability),
            (&made.object, made.life, made.ability)
        );
        let (want, got) = (&data.layout[0], &made.layout[0]);
        assert_eq!(want.frame, got.frame);
        assert!(near(want.offset[0], got.offset[0]) && near(want.offset[1], got.offset[1]));
    }
}

#[test]
fn the_bounces_move_off_the_dummy_and_hovering_bolt_chains_while_it_is_near() {
    let landed: Vec<u32> = hits(&[(PULSATING, 3)], 0).iter().map(|h| h.0).collect();
    assert_eq!(landed, [31, 64]);
    let chains = |pt: u32| {
        let cast = made(&[(PULSATING, pt), (HOVERING, 1)], 0);
        cast.iter().filter(|s| s.object == FURY).count()
    };
    assert_eq!((0..=6).map(chains).collect::<Vec<_>>(), CHAINS);
}

#[test]
fn every_chains_sparks_hit_where_the_landings_fly_past() {
    let landed = hits(&[(HOVERING, 1), (CHARGED, 2)], 0);
    let count = |share: f32| landed.iter().filter(|h| near(h.1, share)).count();
    assert_eq!((count(1.), count(0.5)), (4, 3 * 4 + 1), "{landed:?}");
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [CHARGED]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_nodes_together_land_the_engines_totals() {
    let sets = [
        vec![(HOVERING, 1), (CHARGED, 5)],
        vec![(PHANTOM, 3), (CHARGED, 5)],
        vec![(PULSATING, 3), (CHARGING, 3)],
        vec![(PULSATING, 3), (HOVERING, 1), (CHARGING, 1)],
        vec![(PULSATING, 2), (HOVERING, 3), (CHARGING, 2), (PHANTOM, 3)],
        vec![(HOVERING, 3), (CHARGED, 5), (PHANTOM, 3), (CHARGING, 3)],
    ];
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_bounces_sparks_stay_the_pinned_gaps() {
    for (ranks, sim, engine_hits) in SPARK_GAPS {
        let (got_sim, got_engine) = (expected(ranks), engine(ranks));
        let pinned = near(got_sim, sim) && near(got_engine, engine_hits);
        assert!(pinned, "{ranks:?}: sim {got_sim}, engine {got_engine}");
    }
}
