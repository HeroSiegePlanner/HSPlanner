// The Prophet's shapeshift forms have no hit of their own: the game adds their values to the stats
// weapon attacks read.
use super::skill_data_tests::input;
use super::BuildPerformance;
use crate::calc::commands::{calc_build_performance, BuildPerformanceInput};

type FormValue = (&'static str, Option<(&'static str, u32)>, &'static str, f64);

const ENT: &str = "spirit_of_the_ent";
const HAWK: &str = "storm_hawk";
const WENDIGO: &str = "spirit_of_the_wendigo";

const ATTACK_DAMAGE: &str = "attack_damage";
const ATTACK_SPEED: &str = "increased_attack_speed";
const FLAT: &str = "additive_physical_damage";

/// Form at rank 20, a node and its rank, a stat and what the form gives of it. The game rounds the
/// flat damage down.
const VALUES: &[FormValue] = &[
    (WENDIGO, None, ATTACK_DAMAGE, 98.0),
    (WENDIGO, None, FLAT, 98.0),
    (WENDIGO, None, ATTACK_SPEED, 69.0),
    (ENT, None, ATTACK_DAMAGE, 0.0),
    (ENT, None, FLAT, 66.0),
    (HAWK, None, FLAT, 14.0),
    (HAWK, None, ATTACK_SPEED, 45.0),
    (WENDIGO, Some(("wendigos_rage", 5)), ATTACK_DAMAGE, 147.0),
    (WENDIGO, Some(("wendigos_rage", 5)), FLAT, 147.0),
    (
        WENDIGO,
        Some(("blood_thirsty_skinwalker", 3)),
        ATTACK_DAMAGE,
        186.2,
    ),
    (WENDIGO, Some(("wendigos_hunger", 5)), ATTACK_SPEED, 120.75),
    (ENT, Some(("ents_rage", 5)), FLAT, 93.0),
    (HAWK, Some(("hawks_surge", 5)), FLAT, 21.0),
    (HAWK, Some(("hawks_agility", 3)), ATTACK_SPEED, 58.5),
];
/// Form, the skill of its synergy at rank 10, a stat and what the form gives of it then.
const SYNERGIES: &[(&str, &str, &str, f64)] = &[
    (WENDIGO, "wounding_paw", ATTACK_DAMAGE, 128.0),
    (WENDIGO, "wounding_paw", FLAT, 128.0),
    (ENT, "swamps_essence", FLAT, 96.0),
    (HAWK, "manadwelling", FLAT, 14.0),
];

/// Leaping Charge with `form` at rank 20.
fn charge(form: &str, up: bool) -> BuildPerformanceInput {
    let mut build = input("prophet", "leaping_charge", &[], None);
    build.custom_stats.clear();
    build.skill_ranks.insert(form.into(), 20);
    build.active_buffs.insert(form.into(), up);
    build
}

/// What `form` adds to `stat` in `build`.
fn given(form: &str, stat: &str, build: BuildPerformanceInput) -> f64 {
    let mut without = build.clone();
    without.active_buffs.insert(form.into(), false);
    let read = |perf: &BuildPerformance| perf.stats.get(stat).map_or(0.0, |value| value.1);
    read(&calc_build_performance(build)) - read(&calc_build_performance(without))
}

#[test]
fn a_form_that_is_up_feeds_the_stats_of_weapon_attacks() {
    let mut wrong = Vec::new();
    for &(form, node, stat, expected) in VALUES {
        let mut build = charge(form, true);
        if let Some((node, rank)) = node {
            build.subskill_ranks.insert(format!("{form}:{node}"), rank);
        }
        let found = given(form, stat, build);
        if (found - expected).abs() > 1e-6 {
            wrong.push(format!("{form} {node:?} {stat}: {found}, not {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_synergy_adds_points_to_a_form() {
    for &(form, source, stat, expected) in SYNERGIES {
        let mut build = charge(form, true);
        build.skill_ranks.insert(source.into(), 10);
        let found = given(form, stat, build);
        assert!((found - expected).abs() < 1e-6, "{form} {stat}: {found}");
    }
}

#[test]
fn an_attack_in_a_form_is_a_hit_of_the_weapon() {
    let own = calc_build_performance(charge(WENDIGO, false)).stats[ATTACK_DAMAGE].1;
    for (form, node, raised) in [
        (WENDIGO, "wendigos_rage", 1.5 * (98.0 + 60.0)),
        (ENT, "ents_rage", 0.0),
        (HAWK, "hawks_surge", 0.0),
    ] {
        // The form is up without its toggle: the attack does not exist otherwise.
        let mut build = input("prophet", form, &[(node, 5)], None);
        build.skill_ranks.insert("wounding_paw".into(), 20);
        build
            .custom_stats
            .retain(|stat| stat.stat_key != "flat_skill_damage");
        let perf = calc_build_performance(build);
        assert!(perf.damage.is_none(), "{form} has a hit of its own");
        let attack = perf.attack_damage.as_ref().expect(form);
        assert_eq!(attack.weapon_multiplier_max, 1.0, "{form}");
        let found = perf.stats[ATTACK_DAMAGE].1 - own;
        assert!((found - raised).abs() < 1e-6, "{form}: {found}");
    }
}

#[test]
fn a_hawks_attack_lands_again_as_chain_lightning() {
    let hits = |form| calc_build_performance(input("prophet", form, &[], None)).hits_per_cast;
    assert_eq!(hits(HAWK), Some((2.0, 2.0)));
    assert_eq!(hits(WENDIGO), None);
}
