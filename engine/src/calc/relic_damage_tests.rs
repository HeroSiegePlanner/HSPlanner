// Relics and augments: the game sends them through the damage formula of class skills.
use std::collections::HashMap;

use super::BuildPerformance;
use crate::calc::commands::{calc_build_performance, BuildPerformanceInput};
use crate::calc::data;
use crate::calc::types::{AugmentRef, CustomStat, EquippedItem};

type Stats<'a> = &'a [(&'a str, &'a str)];

/// The shortest time between two procs.
const INTERVAL: f64 = 1.5;
const RANK: f64 = 50.0;
/// Relic, stat, value and how much the stat grows a hit at `RANK`.
const RELIC_STATS: &[(&str, &str, &str, f64)] = &[
    ("the_eye", "arcane_skill_damage", "100", 2.0),
    ("the_eye", "fire_skill_damage", "100", 2.0),
    ("the_eye", "magic_skill_damage", "50", 1.5),
    ("the_eye", "flat_cold_skill_damage", "975", 2.0),
    ("the_eye", "damage", "50", 1.5),
    ("the_eye", "orbiting_relic_damage", "50", 1.5),
    ("the_eye", "skill_relic_damage", "50", 1.0),
    ("the_eye", "follower_relic_damage", "50", 1.0),
    ("the_eye", "orbital_skill_damage", "50", 1.0),
    ("demon_sheep", "orbital_skill_damage", "50", 1.5),
    ("karp_head", "lightning_skill_damage", "100", 2.0),
    ("burning_vision", "cold_skill_damage", "100", 2.0),
    ("burning_vision", "skill_relic_damage", "50", 1.5),
    ("burning_vision", "orbiting_relic_damage", "50", 1.0),
    ("aldo_s_rotten_brain", "skill_relic_damage", "50", 1.0),
];
/// Augments that hit with the weapon and the element the game writes their damage to.
const WEAPON_AUGMENTS: &[(&str, Option<&str>)] = &[
    ("artillery_aid", Some("arcane")),
    ("butchers_fury", None),
    ("doomcannon", None),
    ("double_swing", None),
    ("flurry", None),
    ("impetus", None),
    ("odins_wrath", None),
    ("powder_keg", Some("fire")),
    ("powershot", None),
    ("rupturing_strike", None),
    ("spreadshot", None),
    ("supershot", None),
    ("touch_down", None),
    ("vacuuming_strike", None),
    ("weapon_throw", None),
];

fn build(stats: Stats) -> BuildPerformanceInput {
    let calm = [("spell_crit_chance", "-100"), ("crit_chance", "-100")];
    BuildPerformanceInput {
        level: 1,
        custom_stats: (calm.iter().chain(stats))
            .map(|(key, value)| CustomStat {
                stat_key: key.to_string(),
                value: value.to_string(),
            })
            .collect(),
        ..Default::default()
    }
}

fn relic(id: &str, rank: f64, stats: Stats) -> BuildPerformanceInput {
    let name = &(data::item_granted_skills().iter())
        .find(|skill| skill.id == id)
        .expect("a granted skill")
        .name;
    BuildPerformanceInput {
        granted_skill_ranks: HashMap::from([(name.to_lowercase(), (rank, rank))]),
        proc_toggles: HashMap::from([(format!("granted:{id}"), true)]),
        ..build(stats)
    }
}

fn relic_hit(id: &str, rank: f64, stats: Stats) -> f64 {
    calc_build_performance(relic(id, rank, stats)).proc_dps_max * INTERVAL
}

/// `build` with this much Intelligence, one point of it the character's own.
fn with_intelligence(build: BuildPerformanceInput, points: u32) -> BuildPerformanceInput {
    BuildPerformanceInput {
        allocated_attrs: HashMap::from([("intelligence".into(), points - 1)]),
        ..build
    }
}

/// A swing of Zeal with a 12-16 mace, `augment` on the armor.
fn augmented(augment: &str, level: u32, zeal: u32, stats: Stats) -> BuildPerformanceInput {
    let equipped = |base_id: &str, augment| EquippedItem {
        base_id: base_id.into(),
        augment,
        ..Default::default()
    };
    let id = augment.to_string();
    BuildPerformanceInput {
        class_id: Some("viking".into()),
        skill_ranks: HashMap::from([("zeal".into(), zeal)]),
        main_skill_id: Some("zeal".into()),
        inventory: HashMap::from([
            ("weapon".into(), equipped("base_mace_cudgel", None)),
            (
                "armor".into(),
                equipped("armors_normal_steel_armor", Some(AugmentRef { id, level })),
            ),
        ]),
        proc_toggles: HashMap::from([(format!("augment:{augment}"), true)]),
        ..build(stats)
    }
}

/// One proc's best average damage, as the breakdown gives it: "… × [low … high] damage per proc".
fn proc_hit(perf: &BuildPerformance) -> f64 {
    let mut steps = perf.calculation.iter();
    let step = steps.find(|step| step.label().starts_with("Augment proc ·"));
    let text = step.expect("the augment's proc").expression();
    let hit = text.strip_suffix(" damage per proc").expect("its damage");
    let high = hit.trim_end_matches(']').rsplit(' ').next();
    high.and_then(|high| high.parse().ok()).expect("a number")
}

fn near(found: f64, expected: f64) -> bool {
    (found - expected).abs() <= 1.0 + expected.abs() * 1e-3
}

/// The bare weapon hit of `augmented`: its best roll with the build's own bonuses.
fn weapon_hit(perf: &BuildPerformance) -> f64 {
    let stat = |key: &str| perf.stats.get(key).map_or(0.0, |value| value.1) / 100.0;
    16.0 * (1.0 + stat("enhanced_damage")) * (1.0 + stat("attack_damage")) * (1.0 + stat("damage"))
}

#[test]
fn a_relic_gains_from_its_own_level_and_intelligence() {
    let hit = |id, rank, points| {
        let build = with_intelligence(relic(id, rank, &[]), points);
        calc_build_performance(build).proc_dps_max * INTERVAL
    };
    // 19.5 × 40 × (1 + 62 % × 40 + 8.75 % × intelligence)
    assert!(near(hit("the_eye", 40.0, 100), 26949.0));
    assert!(near(hit("the_eye", 40.0, 300), 40599.0));
    // The constant stays outside: 500 + 1250 × 3 × (1 + 200 % × 3 + 8.75 % × intelligence).
    assert!(near(hit("shadowflames", 3.0, 100), 59562.5));
}

#[test]
fn a_relic_takes_the_bonuses_of_every_element_and_of_its_own_kind() {
    let mut wrong = Vec::new();
    for &(id, stat, value, expected) in RELIC_STATS {
        let growth = relic_hit(id, RANK, &[(stat, value)]) / relic_hit(id, RANK, &[]);
        if (growth - expected).abs() > 1e-2 {
            wrong.push(format!("{id} with {stat}: ×{growth:.3}, not ×{expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_relic_crits_and_meets_resistance_like_a_spell() {
    let plain = relic_hit("the_eye", RANK, &[]);
    let crits = [("spell_crit_chance", "140"), ("spell_crit_damage", "100")];
    assert!(relic_hit("the_eye", RANK, &crits) > plain * 1.3);
    let resisted = |stats: Stats| {
        let mut build = relic("the_eye", RANK, stats);
        build.enemy_resistances = HashMap::from([("arcane".into(), 40.0)]);
        calc_build_performance(build).proc_dps_max * INTERVAL / plain
    };
    assert!((resisted(&[]) - 0.6).abs() < 1e-2);
    assert!((resisted(&[("ignore_arcane_res", "50")]) - 0.8).abs() < 1e-2);
}

#[test]
fn a_class_skill_from_an_item_keeps_its_own_formula() {
    // 5.5 + 14.5 × 20 × (1 + 7.5 % × 100 intelligence)
    let build = with_intelligence(relic("gravitation_slam", 20.0, &[]), 100);
    let hit = calc_build_performance(build).proc_dps_max * INTERVAL;
    assert!(near(hit, 2470.5), "{hit}");
    // Shield Wall strikes with the weapon too.
    let wall = |stats: Stats| relic_hit("shield_wall", 20.0, stats);
    assert!(wall(&[("additive_physical_damage", "1000")]) > wall(&[]) + 900.0);
}

#[test]
fn an_elemental_augment_gains_from_its_level_and_intelligence_past_its_constant() {
    let hit = |stats: Stats, points| {
        let mut build = with_intelligence(augmented("staticshot", 3, 1, stats), points);
        build.class_id = None;
        proc_hit(&calc_build_performance(build))
    };
    // 1250 + 750 × 3 × (1 + 100 % × 3 + 8.75 % × 100 intelligence)
    assert!(near(hit(&[], 100), 29937.5), "{}", hit(&[], 100));
    let cold = hit(&[("cold_skill_damage", "100")], 100);
    assert!(near(cold, 1250.0 + 28687.5 * 2.0), "{cold}");
}

#[test]
fn a_weapon_augment_hits_with_the_weapon_whatever_the_skill_adds() {
    let mut wrong = Vec::new();
    let stats = [("enhanced_damage", "900"), ("attack_damage", "200")];
    for &(id, element) in WEAPON_AUGMENTS {
        let percent = data::get_augment(id).unwrap().levels[0].stats["enhanced_damage"];
        for zeal in [1, 20] {
            let perf = calc_build_performance(augmented(id, 1, zeal, &stats));
            let expected = weapon_hit(&perf) * (1.0 + percent / 100.0);
            let hit = proc_hit(&perf);
            // The breakdown gives the weapon's best roll.
            if !near(hit, expected) {
                wrong.push(format!("{id} at Zeal {zeal}: {hit}, not {expected}"));
            }
        }
        let mut resisted = augmented(id, 1, 1, &stats);
        resisted.enemy_resistances = ["arcane", "fire"]
            .map(|element| (element.to_string(), 50.0))
            .into();
        let share = proc_hit(&calc_build_performance(resisted))
            / proc_hit(&calc_build_performance(augmented(id, 1, 1, &stats)));
        let expected = if element.is_some() { 0.5 } else { 1.0 };
        if (share - expected).abs() > 1e-2 {
            wrong.push(format!("{id} against 50 % resistance: ×{share:.3}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_weapon_augment_deals_double_damage_with_any_element() {
    for (id, _) in WEAPON_AUGMENTS {
        let hit = |chance| {
            let stats = [("enhanced_damage", "900"), ("double_damage_chance", chance)];
            proc_hit(&calc_build_performance(augmented(id, 1, 1, &stats)))
        };
        let ratio = hit("50") / hit("0");
        assert!((ratio - 1.5).abs() < 1e-2, "{id}: {ratio}");
    }
}

#[test]
fn homing_missiles_fire_more_half_strength_missiles_with_levels() {
    let stats = [("enhanced_damage", "900")];
    for (level, missiles, percent) in [(1, 1.0, 180.0), (3, 2.0, 540.0), (7, 4.0, 1260.0)] {
        let perf = calc_build_performance(augmented("homing_missiles", level, 1, &stats));
        let expected = weapon_hit(&perf) * (1.0 + percent / 100.0) * 0.5 * missiles;
        let hit = proc_hit(&perf);
        assert!(near(hit, expected), "level {level}: {hit}, not {expected}");
    }
}

#[test]
fn spikeballs_strike_on_every_lap() {
    // A ball circles for 8 s at 5 degrees a frame, so a lap takes 1.2 s.
    for (level, balls, percent) in [(1, 1.0, 160.0), (3, 1.0, 320.0), (4, 2.0, 400.0)] {
        let stats = [("enhanced_damage", "9000")];
        let perf = calc_build_performance(augmented("gut_rippers_spikeball", level, 1, &stats));
        let expected = weapon_hit(&perf) * (1.0 + percent / 100.0) * balls * 8.0 / 1.2;
        let hit = proc_hit(&perf);
        assert!(near(hit, expected), "level {level}: {hit}, not {expected}");
    }
}

#[test]
fn touch_of_death_deals_arcane_damage() {
    let against = |element: &str| {
        let mut build = augmented("touch_of_death", 1, 1, &[]);
        build.enemy_resistances = HashMap::from([(element.to_string(), 50.0)]);
        proc_hit(&calc_build_performance(build))
    };
    assert!(near(against("poison"), against("physical")));
    assert!(near(against("arcane"), against("physical") / 2.0));
}
