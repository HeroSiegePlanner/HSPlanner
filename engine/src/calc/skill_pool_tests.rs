// Nodes that multiply a hit instead of joining the additive skill-damage pool.
use super::skill_data_tests::{hit, input, spec};
use super::BuildPerformance;
use crate::calc::commands::calc_build_performance;
use crate::calc::types::CustomStat;

/// Class, skill, learned nodes and the percent they add to the damage the skill's own tree scales.
type Raised = (
    &'static str,
    &'static str,
    &'static [(&'static str, u32)],
    f64,
);
/// Skill damage from elsewhere, which a multiplier does not share a pool with.
const ELSEWHERE: [&str; 2] = ["0", "300"];
const ELEMENTS: [&str; 6] = [
    "physical_skill_damage",
    "fire_skill_damage",
    "cold_skill_damage",
    "lightning_skill_damage",
    "poison_skill_damage",
    "arcane_skill_damage",
];

/// Nodes that raise every hit.
const EVERY_HIT: &[Raised] = &[
    ("butcher", "blender", &[("sharpened_cleavers", 5)], 40.0),
    ("butcher", "blender", &[("will_it_blend", 5)], 25.0),
    ("butcher", "blender", &[("blenderang", 3)], 150.0),
    ("butcher", "blender", &[("blending_blood_pact", 3)], 225.0),
    (
        "illusionist",
        "gravitation_slam",
        &[("earths_pull", 5), ("dimensional_slam", 3)],
        190.0,
    ),
    (
        "illusionist",
        "gravitation_slam",
        &[("gravitation_wave", 3)],
        30.0,
    ),
    (
        "necromancer",
        "corpse_explosion",
        &[("homunculus", 5)],
        75.0,
    ),
    ("prophet", "wounding_paw", &[("sharper_claws", 5)], 40.0),
    ("prophet", "leaping_charge", &[("elusive_leap", 1)], -40.0),
    ("samurai", "blade_barrier", &[("forgotten_arts", 3)], 45.0),
    ("samurai", "blade_barrier", &[("body_and_soul", 3)], 60.0),
    ("samurai", "blade_barrier", &[("spinning_armory", 3)], -30.0),
    (
        "shield_lancer",
        "counter",
        &[("sharp_vengeance", 5), ("give_no_quarter", 3)],
        175.0,
    ),
    (
        "shield_lancer",
        "honed_defenses",
        &[("fortified_bastion", 5)],
        40.0,
    ),
    (
        "shield_lancer",
        "honed_defenses",
        &[("hauling_surge", 3)],
        126.0,
    ),
    ("viking", "berserk", &[("giants_grasp", 3)], 450.0),
    ("viking", "charge", &[("forceful_grab", 3)], 90.0),
    (
        "viking",
        "ymirs_champion",
        &[("chainslicing_tomahawk", 3)],
        105.0,
    ),
    (
        "white_mage",
        "restless_spirits",
        &[("wraiths_fury", 5)],
        15.0,
    ),
];

/// Nodes that raise some hits: the percent they come to on the average one.
const SOME_HITS: &[Raised] = &[
    ("bard", "headbanger", &[("hair_clipping", 5)], 40.0),
    (
        "bard",
        "sacrilegious_symphony",
        &[("trembling_symphony", 5)],
        31.25,
    ),
    ("bard", "visceral_growl", &[("sound_weight", 5)], 25.0),
    ("demon_slayer", "absolute_mayhem", &[("bonehit", 5)], 11.25),
    ("demonspawn", "blood_bolts", &[("thrombus", 5)], 11.25),
    ("exo", "scorching_whip", &[("scorching_snap", 5)], 25.0),
    ("exo", "solar_flare", &[("burst_of_power", 5)], 11.25),
    ("jotunn", "blizzard", &[("crackling_ice", 5)], 40.0),
    (
        "jotunn",
        "frozen_boulder",
        &[("demolishing_frostone", 5)],
        22.5,
    ),
    (
        "marauder",
        "madness_control",
        &[("capture_and_punish", 5)],
        11.25,
    ),
    ("marksman", "arrow_turret", &[("stuttershot", 5)], 7.5),
    ("marksman", "arrow_turret", &[("freezing_shot", 5)], 7.5),
    ("marksman", "cannon_turret", &[("doom_ball", 2)], 13.75),
    ("marksman", "landmine", &[("stealth_mine", 5)], 20.0),
    ("marksman", "rocket_turret", &[("stun_blast", 5)], 11.25),
    ("necromancer", "bone_shred", &[("osteochondroma", 5)], 22.5),
    (
        "necromancer",
        "raise_skeleton",
        &[("winds_of_the_dead", 3)],
        17.55,
    ),
    (
        "prophet",
        "carrion_worm",
        &[("burrowing_monstrosity", 5)],
        35.0,
    ),
    (
        "prophet",
        "maelstrom_of_frost",
        &[("freezing_wind", 4)],
        20.0,
    ),
    (
        "prophet",
        "summon_ent",
        &[("poisoning_bark_smash", 5)],
        11.25,
    ),
    ("prophet", "thorned_branch", &[("bouncing_branch", 5)], 10.0),
    (
        "prophet",
        "wounding_paw",
        &[("disorienting_crush", 5)],
        20.0,
    ),
    ("prophet", "wounding_paw", &[("accelerated_slash", 3)], 37.5),
    ("pyromancer", "comet", &[("molten_aftershock", 5)], 26.25),
    ("redneck", "pipe_bombs", &[("upwards_pressure", 5)], 30.0),
    ("shaman", "rock_fragments", &[("fragment_growth", 5)], 11.25),
    ("shaman", "spirit_wolves", &[("pummeling_rage", 5)], 11.25),
    (
        "shield_lancer",
        "glorious_strike",
        &[("punisher", 3)],
        24.75,
    ),
    ("shield_lancer", "shield_slam", &[("violent_bash", 5)], 7.5),
    (
        "stormweaver",
        "apocalyptic_thunder",
        &[("immobilizing_thunderstrike", 5)],
        20.0,
    ),
    (
        "stormweaver",
        "apocalyptic_thunder",
        &[("lightning_rod", 3)],
        81.0,
    ),
    (
        "stormweaver",
        "static_shock",
        &[("charged_shock", 5)],
        11.25,
    ),
    (
        "stormweaver",
        "static_shock",
        &[("leeching_shock", 3)],
        31.5,
    ),
    ("viking", "shockwave", &[("ground_fissure", 5)], 22.5),
    ("viking", "zeal", &[("zealing_blow", 3)], 150.0),
    (
        "white_mage",
        "soul_spurn",
        &[("repeating_reaping", 5)],
        22.5,
    ),
];

/// The build with `more` percent of every element's skill damage from elsewhere.
fn build(class: &str, skill: &str, ranks: &[(&str, u32)], more: &str) -> BuildPerformance {
    let mut build = input(class, skill, ranks, None);
    build.custom_stats.extend(ELEMENTS.map(|key| CustomStat {
        stat_key: key.into(),
        value: more.into(),
    }));
    calc_build_performance(build)
}

/// The average hit of one projectile.
fn average(perf: &BuildPerformance) -> f64 {
    match (&perf.attack_damage, &perf.damage) {
        (Some(attack), _) => attack.combined_avg_max as f64 / f64::from(attack.projectile_count),
        (None, Some(damage)) => damage.avg_max as f64 / f64::from(damage.projectile_count),
        _ => panic!("no damage"),
    }
}

/// The share of the hit the skill's tree scales: an attack's bonus over the plain weapon hit,
/// unless its tree scales the full hit.
fn scaled(class: &str, skill: &str, perf: &BuildPerformance) -> f64 {
    let full = (spec(class, skill).attack_scaling.as_ref())
        .is_none_or(|scaling| scaling.weapon_subtree_scales_full_hit);
    match &perf.attack_damage {
        Some(attack) if !full => {
            let plain = attack.physical_hit_max as f64 / attack.weapon_multiplier_max;
            1.0 - plain / attack.combined_hit_max as f64
        }
        _ => 1.0,
    }
}

fn misses(cases: &[Raised], measure: fn(&BuildPerformance) -> f64) -> Vec<String> {
    let miss = |(class, skill, ranks, percent): &Raised| {
        ELSEWHERE.iter().find_map(|more| {
            let plain = build(class, skill, &[], more);
            let raised = build(class, skill, ranks, more);
            let got = (measure(&raised) / measure(&plain) - 1.0) * 100.0;
            let share = scaled(class, skill, &plain);
            ((got / share - percent).abs() > 0.2)
                .then(|| format!("{ranks:?} on +{more} %: {} for {percent}", got / share))
        })
    };
    cases.iter().filter_map(miss).collect()
}

#[test]
fn a_node_that_multiplies_the_hit_does_not_join_other_skill_damage() {
    assert_eq!(misses(EVERY_HIT, hit), Vec::<String>::new());
}

#[test]
fn a_node_that_raises_some_hits_multiplies_the_average_one() {
    assert_eq!(misses(SOME_HITS, average), Vec::<String>::new());
}

#[test]
fn zealing_blow_lands_once_in_a_series_however_long() {
    let learned = |nodes: &[(&str, u32)]| average(&build("viking", "zeal", nodes, "0"));
    let plain = build("viking", "zeal", &[("rapid_striking", 5)], "0");
    let ratio = learned(&[("rapid_striking", 5), ("zealing_blow", 3)]) / average(&plain);
    let percent = (ratio - 1.0) * 100.0 / scaled("viking", "zeal", &plain);
    assert!((percent - 300.0 / 7.0).abs() < 0.2, "{percent}");
}
