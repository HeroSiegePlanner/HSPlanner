// The gear's flat elemental damage: a weapon swing and a summon carry it beside their own hit.
use super::skill_data_tests::{hit, input};
use super::BuildPerformance;
use crate::calc::commands::calc_build_performance;
use crate::calc::data;
use crate::calc::types::CustomStat;

/// Attacks the game strikes with the weapon itself. The others spawn an object of their own.
const SWINGS: &[&str] = &[
    "astropes_gift",
    "battle_glance",
    "berserk",
    "blade_strike",
    "brutalizing_slash",
    "caustic_spearhead",
    "chainsaw_slash",
    "chainslice",
    "explosive_bullets",
    "eye_of_ra",
    "fast_slices",
    "flash_freeze",
    "frost_sunder",
    "furious_strike",
    "glorious_strike",
    "headbanger",
    "heavy_ball",
    "inferno_slash",
    "lightning_fury",
    "miasma",
    "multishot",
    "noxious_strike",
    "possessed_bullet",
    "rebound",
    "rupture",
    "sand_carver",
    "sand_tremors",
    "searing_chains",
    "serrated_chains",
    "shield_slam",
    "slice_of_shadows",
    "spirit_of_the_ent",
    "spirit_of_the_wendigo",
    "storm_hawk",
    "thunder_fury",
    "trickshot",
    "trigger_finger",
    "vengeance",
    "wounding_paw",
    "ymirs_champion",
    "zeal",
];
/// Summons whose attack adds the flat damage of every element. The wolves switch theirs off.
const SUMMONS: &[&str] = &[
    "moshpit_massacre",
    "parrot",
    "raise_skeleton",
    "raise_skeleton_mage",
    "randy_the_rancid_rat",
    "summon_damned_legion",
    "summon_ent",
    "summon_ent_colossus",
    "summon_raven",
    "summon_spirit_of_the_forest",
    "summon_vengeful_spirit",
];

fn dealt(class: &str, skill: &str, stats: &[(&str, &str)]) -> BuildPerformance {
    let mut build = input(class, skill, &[], None);
    build
        .custom_stats
        .extend(stats.iter().map(|(key, value)| CustomStat {
            stat_key: key.to_string(),
            value: value.to_string(),
        }));
    build.enemy_resistances = [("cold".to_string(), 40.0)].into();
    calc_build_performance(build)
}

/// What `flat` of a type adds to a hit that has `stats`.
fn added(class: &str, skill: &str, key: &str, stats: &[(&str, &str)]) -> f64 {
    let with = [stats, &[(key, "1000000")]].concat();
    (hit(&dealt(class, skill, &with)) - hit(&dealt(class, skill, stats))) / 1000000.0
}

#[test]
fn only_a_weapon_swing_and_a_summon_carry_the_gears_flat_elements() {
    let mut wrong = Vec::new();
    for (class, skills) in &data::data().skills_by_class {
        for skill in skills {
            let id = skill.id.as_str();
            let perf = dealt(class, id, &[]);
            if perf.attack_damage.is_none() && perf.damage.is_none() {
                continue;
            }
            let share = added(class, id, "additive_fire_damage", &[("damage", "30")]);
            let expected = match () {
                _ if SWINGS.contains(&id) => 1.3,
                _ if SUMMONS.contains(&id) => 1.0,
                _ => 0.0,
            };
            if (share - expected).abs() > 1e-4 {
                wrong.push(format!("{class} {id}: {share:.4}, not {expected}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn flat_elements_meet_the_targets_resistance_and_take_no_skill_damage() {
    let zeal = |key, stats: &[(&str, &str)]| added("viking", "zeal", key, stats);
    assert!((zeal("additive_cold_damage", &[]) - 0.6).abs() < 1e-4);
    let bonuses = [
        ("cold_skill_damage", "100"),
        ("magic_skill_damage", "100"),
        ("attack_damage", "100"),
        ("enhanced_damage", "100"),
    ];
    assert!((zeal("additive_cold_damage", &bonuses) - 0.6).abs() < 1e-4);
    let pierced = [("ignore_cold_res", "50")];
    assert!((zeal("additive_cold_damage", &pierced) - 0.8).abs() < 1e-4);
}

#[test]
fn an_attacks_flat_elements_never_crit_and_a_summons_do() {
    let average = |class, skill, stats: &[(&str, &str)]| {
        let perf = dealt(class, skill, stats);
        match (perf.attack_damage, perf.damage) {
            (Some(attack), _) => attack.combined_avg_max as f64,
            (None, Some(spell)) => spell.avg_max as f64,
            _ => panic!("no damage"),
        }
    };
    let crits = [
        ("crit_chance", "50"),
        ("crit_damage", "100"),
        ("spell_crit_chance", "50"),
        ("spell_crit_damage", "100"),
    ];
    let share = |class, skill| {
        let fire = [&crits[..], &[("additive_fire_damage", "1000000")]].concat();
        (average(class, skill, &fire) - average(class, skill, &crits)) / 1000000.0
    };
    assert!((share("viking", "zeal") - 1.0).abs() < 1e-3);
    let skeletons = dealt("necromancer", "raise_skeleton", &crits);
    let crit = skeletons.damage.unwrap().crit_multiplier_avg;
    assert!(crit > 1.4);
    assert!((share("necromancer", "raise_skeleton") - crit).abs() < 1e-3);
}

#[test]
fn a_summon_adds_no_flat_physical_damage_and_a_temporal_hero_arcane_alone() {
    let physical = |class, skill| added(class, skill, "additive_physical_damage", &[]);
    assert_eq!(physical("necromancer", "raise_skeleton"), 0.0);
    // Its fighters strike with the zone's weapon damage, 770% at rank 20, which already holds it.
    let zone = dealt("bard", "moshpit_massacre", &[]).stats["attack_damage"].1;
    let moshpit = physical("bard", "moshpit_massacre") / (1.0 + zone / 100.0);
    assert!((moshpit - 7.7).abs() < 1e-4, "{moshpit}");
    let hero = |key| added("illusionist", "temporal_heroes", key, &[]);
    assert!((hero("additive_arcane_damage") - 1.0).abs() < 1e-4);
    assert_eq!(hero("additive_fire_damage"), 0.0);
    assert_eq!(hero("additive_physical_damage"), 0.0);
}
