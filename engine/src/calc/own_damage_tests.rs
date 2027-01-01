// A node whose damage the game keeps to its own objects, or never reads, stays out of the skill's
// pools: the dummy hits carry it instead.
use std::collections::HashMap;

use super::BuildPerformance;
use crate::calc::commands::{calc_build_performance, BuildPerformanceInput};
use crate::calc::data;
use crate::calc::skills::{ExtraSource, SkillDamageBreakdown};

/// Nodes whose percent the game gives only to the node's own object, or never reads.
const OWN_OBJECT_NODES: &[(&str, &str, &[&str])] = &[
    (
        "bard",
        "progenies_of_the_great_cataclysm",
        &["stage_osha_violation", "electric_soundwaves"],
    ),
    (
        "bard",
        "crowd_dive",
        &["uppercuts_so_many_uppercuts", "get_out_the_way", "ifist"],
    ),
    (
        "bard",
        "pyro_technician",
        &["afterflame", "traveling_pyre", "circle_of_burning"],
    ),
    ("bard", "headbanger", &["slapping_around"]),
    (
        "demon_slayer",
        "possessed_bullet",
        &["haunting", "malignance"],
    ),
    (
        "demon_slayer",
        "fast_slices",
        &["detonation_slice", "high_strike"],
    ),
    (
        "demonspawn",
        "bone_fragments",
        &["exoskeletal", "bloodshed"],
    ),
    ("demonspawn", "bone_storm", &["devils_favourite"]),
    (
        "illusionist",
        "gravitation_slam",
        &["self_help", "antigravity_slam"],
    ),
    ("jotunn", "flash_freeze", &["recurving_stalactites"]),
    ("marauder", "bouncing_grenade", &["blazing_rebound"]),
    ("marauder", "heavy_ball", &["fire_frenzy"]),
    ("marauder", "the_big_boom", &["double_charges"]),
    (
        "marauder",
        "bombardment",
        &["spikeballrdment", "all_around_annihilation"],
    ),
    ("marauder", "retiarius_net", &["ricocheting_net"]),
    ("marauder", "chain_trap", &["c4_charged_trap", "betrayal"]),
    ("marauder", "annihilation", &["megadeath"]),
    ("marauder", "madness_control", &["surging_madness"]),
    ("marksman", "arrow_rain", &["split_fall", "arrow_splinter"]),
    ("marksman", "arrow_rampage", &["arrow_mayhem"]),
    ("marksman", "frag_grenade", &["flames_and_explosions"]),
    (
        "marksman",
        "gunner_drone",
        &["explosive_toolkit", "immolating_impact"],
    ),
    ("necromancer", "bone_shred", &["bonerang"]),
    ("necromancer", "poison_breath", &["acid_components"]),
    (
        "necromancer",
        "raise_skeleton",
        &["undead_berserker", "last_stand"],
    ),
    ("necromancer", "summon_damned_legion", &["vile_shock"]),
    (
        "necromancer",
        "summon_vengeful_spirit",
        &["retaliatory_transfusion"],
    ),
    ("nomad", "sand_vortex", &["cycloning_kraken"]),
    ("nomad", "phantom_blade", &["terrorized_mind"]),
    ("paladin", "holy_bolt", &["call_of_justice"]),
    ("pirate", "cannonball", &["slowmode"]),
    ("pirate", "freezing_chain_shot", &["freezing_whiplash"]),
    ("pirate", "parrot", &["pecking_order"]),
    (
        "plague_doctor",
        "surgical_blood_letting",
        &["cutting_storm"],
    ),
    (
        "plague_doctor",
        "crematus",
        &["trifurcate_blow", "bursting_pustules"],
    ),
    (
        "plague_doctor",
        "plague_master",
        &["raise_from_the_pestilence"],
    ),
    (
        "plague_doctor",
        "randy_the_rancid_rat",
        &["dragorat", "qa3_modified_specimen"],
    ),
    (
        "prophet",
        "summon_raven",
        &["battle_screech", "wounds_ripped_open"],
    ),
    ("prophet", "thorned_roots", &["hungering_hive_mind"]),
    (
        "prophet",
        "carrion_worm",
        &[
            "parasitic_aftershock",
            "linked_nervous_systems",
            "conjured_branches",
        ],
    ),
    (
        "prophet",
        "thorned_branch",
        &["thorned_splinters", "growth_of_death", "falling_branches"],
    ),
    (
        "prophet",
        "summon_ent_colossus",
        &[
            "loaded_branch",
            "scorched_branchsmash",
            "blood_hungry_roots",
            "trunk_crusher",
        ],
    ),
    (
        "prophet",
        "summon_ent",
        &["charging_forest", "link_of_nature", "flaming_branch"],
    ),
    ("prophet", "summon_spirit_of_the_forest", &["mystic_voodoo"]),
    ("prophet", "wounding_paw", &["brutalizing_decomposition"]),
    (
        "prophet",
        "leaping_charge",
        &[
            "skipping_claws",
            "trail_of_agony",
            "herald_of_bones",
            "shuriken_of_claws",
        ],
    ),
    (
        "prophet",
        "storm_hawk",
        &[
            "hawks_focus",
            "stormbolts",
            "thundering_bolt",
            "electric_screech",
        ],
    ),
    (
        "prophet",
        "spirit_of_the_ent",
        &[
            "ents_roots",
            "reflecting_branches",
            "dominos_of_trunks",
            "crushing_trunksmash",
        ],
    ),
    (
        "prophet",
        "maelstrom_of_frost",
        &["meteor_of_ice", "storm_of_frost"],
    ),
    ("prophet", "spirit_of_the_wendigo", &["clawarang"]),
    ("redneck", "moonshine_molotov", &["flaming_tar"]),
    ("redneck", "pipe_bombs", &["fiery_infusion"]),
    (
        "redneck",
        "tire_fire",
        &["bouncy_tire", "impact_angle", "loose_tire"],
    ),
    ("redneck", "pickup_raid", &["suicide_squad"]),
    ("redneck", "chainsaw_slash", &["chaining_uppercut"]),
    (
        "redneck",
        "chainsaw_massacre",
        &["final_stand", "optimal_working_hours"],
    ),
    ("redneck", "rogue_chainsaw", &["consumed_rupture"]),
    ("redneck", "tree_trunk_triumph", &["sticking_splinters"]),
    (
        "samurai",
        "battle_glance",
        &["shadow_from_within", "evasive_prodigy"],
    ),
    ("samurai", "blade_barrier", &["twin_barriers"]),
    ("samurai", "smoke_bomb", &["monster_cleansing"]),
    ("samurai", "explosive_kunai", &["doubleforking_kunai"]),
    ("samurai", "exploding_bolas", &["loaded_charge"]),
    ("samurai", "omnislash", &["nail_in_the_coffin"]),
    ("samurai", "shadow_step", &["vortex_step"]),
    ("shaman", "fissures", &["enlargening_earthquake"]),
    ("shaman", "twisters", &["windstruck", "upward_spiral"]),
    (
        "shaman",
        "rock_fragments",
        &["impaired_stone", "elemental_fragments"],
    ),
    (
        "shaman",
        "earth_bind",
        &["increased_pressure", "wildfire_growth"],
    ),
    ("shaman", "tornado", &["absolute_tempest"]),
    ("shaman", "earth_totem", &["entangling_roots"]),
    ("shaman", "spirit_wolves", &["lightning_fangs"]),
    ("shaman", "chaos_totem", &["chaos_pulse"]),
    (
        "shield_lancer",
        "glorious_strike",
        &["unstoppable_piker", "valiant_combo"],
    ),
    (
        "shield_lancer",
        "battle_charge",
        &[
            "rampaging_assault",
            "spear_dasher",
            "hyper_assault",
            "ground_slammer",
            "call_of_the_fallen_heroes",
        ],
    ),
    (
        "shield_lancer",
        "lance_thrust",
        &["heroic_arrival", "volatile_irontip"],
    ),
    (
        "shield_lancer",
        "shield_slam",
        &["rogue_shield", "thorned_aegis"],
    ),
    (
        "shield_lancer",
        "honed_defenses",
        &["sky_bulwark", "oppresive_countermeasure"],
    ),
    ("stormweaver", "charged_bolts", &["loaded_thunder"]),
    (
        "stormweaver",
        "lightning_surge",
        &["storm_summoner", "surging_comeback", "concurrent_current"],
    ),
    ("stormweaver", "static_shock", &["ultimate_static_current"]),
    (
        "stormweaver",
        "storm_cloud",
        &["heatcharged_lightning", "storm_front", "apocalyptic_event"],
    ),
    ("stormweaver", "apocalyptic_thunder", &["superstorm"]),
    (
        "viking",
        "charge",
        &["crashquake", "whirling_charge", "mountain_fall"],
    ),
    (
        "viking",
        "odins_fury",
        &["warcry", "pulsing_echo", "roaring_carnage"],
    ),
    (
        "viking",
        "seismic_slam",
        &[
            "earth_root",
            "defiling_carcass",
            "shattered_earth",
            "seismic_crack",
            "younger_dryas",
            "echoing_slam",
        ],
    ),
    (
        "viking",
        "throw",
        &[
            "flipper",
            "power_fall",
            "bouncing_around",
            "bulls_eye",
            "dimensional_pitch",
            "echoing_throw",
        ],
    ),
    ("viking", "zeal", &["axes_more_axes", "blood_ripple"]),
    (
        "viking",
        "ymirs_champion",
        &["frosted_blow", "collateral_damage", "shattering_axes"],
    ),
    (
        "viking",
        "whirlwind",
        &["second_wind", "airborne", "sharpened_blades"],
    ),
    ("viking", "shockwave", &["meteorology"]),
    ("viking", "berserk", &["brutalize", "bursting_madness"]),
    (
        "white_mage",
        "satans_mark",
        &["mark_of_the_beast", "soul_combustion"],
    ),
    (
        "white_mage",
        "heavenly_fire",
        &["lamb_of_god", "chain_of_fire"],
    ),
    ("white_mage", "burst_of_light", &["blinding_light"]),
    (
        "white_mage",
        "chain_of_holy_lightning",
        &["amplifying_prayer", "gods_grasp"],
    ),
    ("white_mage", "mana_orb", &["compacting_power"]),
];

fn performance(class: &str, skill: &str, subskills: &[(&str, u32)]) -> BuildPerformance {
    calc_build_performance(BuildPerformanceInput {
        class_id: Some(class.into()),
        level: 100,
        skill_ranks: HashMap::from([(skill.into(), 20)]),
        subskill_ranks: subskills
            .iter()
            .map(|(id, rank)| (format!("{skill}:{id}"), *rank))
            .collect(),
        main_skill_id: Some(skill.into()),
        ..Default::default()
    })
}

fn damage(class: &str, skill: &str, subskills: &[(&str, u32)]) -> SkillDamageBreakdown {
    let perf = performance(class, skill, subskills);
    perf.damage.expect("elemental damage")
}

fn skill_pct(class: &str, skill: &str, subskills: &[(&str, u32)]) -> f64 {
    damage(class, skill, subskills).skill_damage_max_pct
}

fn of_total_pct(class: &str, skill: &str, subskills: &[(&str, u32)]) -> f64 {
    let sources = damage(class, skill, subskills).extra_damage_sources;
    sources
        .iter()
        .filter(|source| source.label == "Subtree")
        .map(|source| source.pct)
        .sum()
}

#[test]
fn too_hot_to_touch_leaves_the_volcanos_skill_damage() {
    let plain = skill_pct("pyromancer", "volcano", &[]);
    let hot = skill_pct("pyromancer", "volcano", &[("too_hot_to_touch", 5)]);
    assert_eq!(hot, plain);
}

#[test]
fn the_calculation_says_where_too_hot_to_touch_went() {
    let perf = performance("pyromancer", "volcano", &[("too_hot_to_touch", 5)]);
    let step = (perf.calculation().iter())
        .find(|step| step.label() == "Subskill damage on its own objects")
        .map(|step| step.value());
    assert_eq!(step, Some((200.0, 200.0)));
}

#[test]
fn celestial_collapse_leaves_the_moons_of_total_damage() {
    let collapse = of_total_pct("exo", "lunar_orbit", &[("celestial_collapse", 5)]);
    assert_eq!(collapse, 0.0);
}

#[test]
fn stacked_burn_still_raises_the_whole_slash() {
    let plain = skill_pct("pyromancer", "inferno_slash", &[]);
    let stacked = skill_pct("pyromancer", "inferno_slash", &[("stacked_burn", 5)]);
    assert!(stacked > plain, "{plain} -> {stacked}");
}

#[test]
fn vengeances_nested_objects_leave_the_hits_lightning_skill_damage() {
    let plain = skill_pct("paladin", "vengeance", &[]);
    let nested = [
        ("alternative_current", 5),
        ("charge_release", 3),
        ("thunderbolt", 3),
        ("electric_pillars", 3),
    ];
    assert_eq!(skill_pct("paladin", "vengeance", &nested), plain);
}

#[test]
fn concentrated_furys_more_lightning_stays_on_its_sphere() {
    let plain = skill_pct("paladin", "lightning_fury", &[]);
    let sphere = skill_pct("paladin", "lightning_fury", &[("concentrated_fury", 3)]);
    assert_eq!(sphere, plain);
}

/// The percent the skill's hits take from `node` alone: its element's skill damage and the
/// subtree's `of_total_damage`.
fn percent_on_the_hits(class: &str, skill: &str, node: &str) -> (f64, f64) {
    let spec = (data::get_skills_by_class(class).iter())
        .find(|spec| spec.id == skill)
        .expect("a class skill");
    let max_rank = (spec.subskills.iter().flatten())
        .find(|sub| sub.id == node)
        .expect("a node of the skill")
        .max_rank;
    let key = format!("{}_skill_damage", spec.damage_type.as_deref().unwrap());
    let read = |subskills: &[(&str, u32)]| {
        let perf = performance(class, skill, subskills);
        let sources: Vec<ExtraSource> = match (perf.damage, perf.attack_damage) {
            (Some(damage), _) => damage.extra_damage_sources,
            (_, Some(damage)) => damage.extra_damage_sources,
            _ => Vec::new(),
        };
        let subtree = sources.iter().filter(|source| source.label == "Subtree");
        (
            perf.stats.get(&key).map_or(0.0, |value| value.1),
            subtree.map(|source| source.pct).sum::<f64>(),
        )
    };
    let (plain, learned) = (read(&[]), read(&[(node, max_rank)]));
    (learned.0 - plain.0, learned.1 - plain.1)
}

#[test]
fn a_node_that_only_strengthens_its_own_object_leaves_the_skills_hits() {
    let wrong: Vec<String> = (OWN_OBJECT_NODES.iter())
        .flat_map(|(class, skill, nodes)| nodes.iter().map(move |node| (class, skill, node)))
        .filter_map(|(class, skill, node)| {
            let percent = percent_on_the_hits(class, skill, node);
            (percent != (0.0, 0.0)).then(|| format!("{class} {skill} {node}: {percent:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}\n{}", wrong.len(), wrong.join("\n"));
}
