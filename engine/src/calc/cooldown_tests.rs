// The wait between two uses of a skill as the game's GetTalentCooldown sets it from its nodes.
use std::collections::HashMap;

use crate::calc::commands::{subskill_aggregation, SubskillAggregationInput};
use crate::calc::data;
use crate::calc::skill_cost::{effective_cooldown, game_use_rate};
use crate::calc::subskill::{learned_use_period, subskill_key};
use crate::calc::types::SkillSpec;

/// Skill, its learned nodes (rank 1 unless given) and the seconds between two uses; `None` where
/// only the use animation counts.
const COOLDOWNS: &[(&str, &str, Option<f64>)] = &[
    ("arrow_rain", "kill_command", Some(4.0)),
    ("arrow_rampage", "marked_for_destruction", Some(13.0)),
    ("volatile_shot", "colossal_arrow", Some(3.0)),
    ("volatile_shot", "artillery", Some(3.0)),
    ("landmine", "air_raid", Some(2.0)),
    ("arrow_turret", "this_is_my_design", Some(6.4)),
    ("arrow_turret", "this_is_my_design=3", Some(3.2)),
    ("comet", "molten_starfall", Some(3.0)),
    ("fire_nova", "searing_tornado", Some(2.5)),
    ("armageddon", "blistering_bolt", None),
    ("bone_spirit", "spirit_festival", Some(4.0)),
    ("poison_nova", "puppet_master", Some(8.0)),
    ("corpse_explosion", "devouring_aura", Some(10.0)),
    ("solar_flare", "solar_orbs", Some(6.5)),
    ("lunar_orbit", "", None),
    ("lunar_orbit", "crescent_moon", None),
    ("lunar_orbit", "lunar_architect", Some(10.0)),
    ("lunar_orbit", "crescent_moon lunar_architect", Some(10.0)),
    ("the_big_boom", "scattering_boom", Some(1.0)),
    ("bombardment", "casual_bombing", None),
    ("bombardment", "massive_strike=5", Some(4.8)),
    ("gravitation_slam", "void_slam", Some(3.0)),
    ("circle_of_guardians", "", Some(10.0)),
    ("circle_of_guardians", "rapid_deployment=5", Some(6.0)),
    ("summon_raven", "summon_the_flock", Some(20.0)),
    ("summon_raven", "tempest_of_ravens", Some(10.0)),
    ("counter", "give_no_quarter", None),
    ("earth_totem", "", None),
    ("storm_totem", "", None),
    ("fire_totem", "", None),
    ("spirit_wolves", "", None),
];
/// Two nodes that each add a cooldown: the game assigns the seconds, so the later one counts.
const COOLDOWN_PAIRS: &[(&str, &str, Option<f64>)] = &[
    ("anchor_swing", "colossal_anchor trembling_smash", Some(4.0)),
    (
        "asteroid",
        "galactic_cataclysm planetary_collapse",
        Some(12.0),
    ),
    ("bombardment", "casual_bombing big_bo_ombing", Some(3.5)),
    ("bone_storm", "bone_tornado bone_devils", None),
    (
        "death_from_above",
        "ancient_device storm_of_spears",
        Some(4.0),
    ),
    ("divine_storm", "eye_of_the_storm bad_omens", Some(5.0)),
    (
        "empires_slash",
        "bloodcovered_edge muda_muda_muda_muda_muda",
        Some(7.25),
    ),
    ("meteor_storm", "storm_of_comets back_into_orbit", Some(5.0)),
    ("plague_of_rats", "rat_den ratpocalypse", Some(3.0)),
    (
        "shield_slam",
        "groundquake_bulwark captain_tarethiel",
        Some(1.5),
    ),
    ("shredder_trap", "woodshop circular_cutting", Some(5.0)),
    ("shredder_trap", "woodshop gigashredder", Some(3.0)),
    ("shredder_trap", "circular_cutting gigashredder", Some(5.0)),
    ("smoke_bomb", "stealth_zone smoke_trail", Some(5.0)),
    ("solar_flare", "grand_flare solar_orbs", Some(6.5)),
    (
        "summon_raven",
        "summon_the_flock tempest_of_ravens",
        Some(10.0),
    ),
    ("torrent", "chaotic_wave whirlpool", Some(5.0)),
    ("volatile_shot", "colossal_arrow artillery", Some(3.0)),
];
/// Seconds a summoned thing stays; none of these is a wait between two uses.
const LIVES: &[(&str, f64)] = &[
    ("circle_of_guardians", 7.0),
    ("earth_totem", 15.0),
    ("fire_totem", 15.0),
    ("spirit_wolves", 120.0),
    ("storm_totem", 15.0),
];
/// Seconds the Prophet waits to change into a form again, which its attacks do not wait for.
const FORMS: &[(&str, f64)] = &[
    ("spirit_of_the_ent", 2.0),
    ("spirit_of_the_wendigo", 2.0),
    ("storm_hawk", 2.0),
];

fn spec(skill: &str) -> &'static SkillSpec {
    (data::data().skills_by_class.values().flatten())
        .find(|spec| spec.id == skill)
        .expect("a skill")
}

fn ranks(spec: &SkillSpec, nodes: &str) -> HashMap<String, u32> {
    let rank = |node: &str| {
        let (id, rank) = node.split_once('=').unwrap_or((node, "1"));
        let known = spec.subskills.iter().flatten().any(|node| node.id == id);
        assert!(known, "{} has no node {id}", spec.id);
        (subskill_key(&spec.id, id), rank.parse().expect("a rank"))
    };
    nodes.split_whitespace().map(rank).collect()
}

/// What the skill's own nodes give it, with those of `nodes` learned.
fn learned(spec: &SkillSpec, nodes: &str) -> HashMap<String, (f64, f64)> {
    let stats = subskill_aggregation(SubskillAggregationInput {
        class_id: spec.class_id.clone(),
        skill_id: spec.id.clone(),
        subskill_ranks: ranks(spec, nodes),
        enemy_conditions: HashMap::new(),
    })
    .stats;
    let range = |(key, value)| (key, (value, value));
    stats.into_iter().map(range).collect()
}

/// Uses a second at the skill's own cast speed.
fn uses(skill: &str, nodes: &str) -> f64 {
    let spec = spec(skill);
    let ranks = ranks(spec, nodes);
    let used = learned_use_period(spec, &ranks);
    let rate = game_use_rate(&used, &HashMap::new(), &learned(spec, nodes));
    rate.expect("a use rate").1
}

fn wrong(cases: &[(&str, &str, Option<f64>)]) -> Vec<String> {
    let miss = |(skill, nodes, seconds): &(&str, &str, Option<f64>)| {
        let spec = spec(skill);
        let found = effective_cooldown(spec, &learned(spec, nodes));
        let matches = match (found, seconds) {
            (Some(found), Some(seconds)) => (found - seconds).abs() < 1e-9,
            (found, seconds) => found == *seconds,
        };
        (!matches).then(|| format!("{skill} [{nodes}]: {found:?}, game {seconds:?}"))
    };
    cases.iter().filter_map(miss).collect()
}

#[test]
fn a_skill_waits_as_long_as_in_the_game() {
    assert_eq!(wrong(COOLDOWNS), Vec::<String>::new());
}

#[test]
fn of_two_nodes_that_add_a_cooldown_the_later_one_counts() {
    assert_eq!(wrong(COOLDOWN_PAIRS), Vec::<String>::new());
}

#[test]
fn a_node_that_takes_seconds_off_a_cooldown_takes_all_of_it() {
    let mut left = Vec::new();
    for spec in data::data().skills_by_class.values().flatten() {
        for node in spec.subskills.iter().flatten() {
            let added = node.planner_stat("cooldown_added", node.max_rank);
            // Alone and beside a node that shortens the cooldown.
            for reduction in [0.0, 35.0] {
                let stats = HashMap::from([
                    ("cooldown_added".to_string(), (added, added)),
                    ("cooldown_reduction_pct".to_string(), (reduction, reduction)),
                ]);
                let cooldown = effective_cooldown(spec, &stats);
                if added < 0.0 && cooldown.is_some() {
                    left.push(format!("{} {}: {cooldown:?}", spec.id, node.id));
                }
            }
        }
    }
    assert_eq!(left, Vec::<String>::new());
}

#[test]
fn every_cast_of_lunar_orbit_adds_a_moon() {
    // The use animation alone sets the pace: ceil(72 / 1.75) + 1 frames.
    assert_eq!(uses("lunar_orbit", ""), 60.0 / 43.0);
}

#[test]
fn a_toggle_keeps_summoning_whatever_the_cooldown() {
    // A use is the 20 moons Crescent Moon summons in one moon's 5 s, a moon every 0.25 s.
    for nodes in ["crescent_moon=3", "crescent_moon=3 lunar_architect"] {
        assert_eq!(uses("lunar_orbit", nodes), 60.0 / 300.0, "{nodes}");
    }
}

#[test]
fn a_summons_life_is_not_its_cooldown() {
    for (skill, seconds) in LIVES {
        assert_eq!(spec(skill).effect_duration, Some(*seconds), "{skill}");
    }
}

#[test]
fn the_wait_to_change_form_does_not_slow_the_forms_attacks() {
    for (skill, seconds) in FORMS {
        let spec = spec(skill);
        assert_eq!(spec.form_cooldown, Some(*seconds), "{skill}");
        assert_eq!(effective_cooldown(spec, &HashMap::new()), None, "{skill}");
    }
}
