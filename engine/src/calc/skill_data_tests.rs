// Values of data/skills that the game's own tables and talent code fix.
use std::collections::HashMap;

use super::BuildPerformance;
use crate::calc::commands::{calc_build_performance, BuildPerformanceInput};
use crate::calc::data;
use crate::calc::types::{CustomStat, SkillSpec};

pub(super) const MAX_RANK: u32 = 5;
/// Damage per level of skills with no constant part (`PopulateTalentStructMap`).
const PER_LEVEL: &[(&str, &str, f64)] = &[
    ("demonspawn", "blood_demons", 16.0),
    ("demonspawn", "cartilage_build_up", 25.0),
    ("exo", "solar_burst", 18.0),
    ("exo", "solar_form", 10.0),
    ("nomad", "dissipating_tornado", 18.5),
    ("pirate", "parrot", 9.0),
    ("plague_doctor", "randy_the_rancid_rat", 15.75),
    ("prophet", "summon_ent_colossus", 30.0),
    ("prophet", "summon_spirit_of_the_forest", 7.0),
    ("pyromancer", "fire_enchant", 3.5),
    ("shaman", "spirit_wolves", 6.5),
    ("shield_lancer", "counter", 15.0),
    ("shield_lancer", "honed_defenses", 3.25),
    ("illusionist", "dissipation", 12.5),
    ("jotunn", "frozen_hide", 8.0),
    ("jotunn", "glacial_tremors", 28.0),
    ("jotunn", "icicles", 14.25),
    ("marauder", "unstable_bomb", 14.0),
    ("paladin", "holy_shock_aura", 7.25),
    ("paladin", "thunder_shield", 8.5),
    ("pyromancer", "fire_shield", 8.0),
    ("pyromancer", "ignite", 9.5),
    ("redneck", "spontaneous_combustion", 8.5),
    ("shield_lancer", "shield_wall", 12.5),
    ("white_mage", "dark_oath", 16.5),
    ("white_mage", "malediction", 25.0),
];
/// Synergies of the same table: percent per attribute point or skill level.
const SYNERGIES: &[(&str, &str, &str, f64)] = &[
    ("demonspawn", "blood_surge", "Intelligence", 9.5),
    ("nomad", "cloud_of_sand", "Sand Tremors", 15.0),
    ("pirate", "grenade_jump", "Intelligence", 9.0),
    ("shaman", "chaos_totem", "Intelligence", 9.5),
    ("shaman", "meteor_storm", "Intelligence", 9.5),
];
/// Attack Rating % per level (`tal_attack_rating`), nothing at level zero.
const ATTACK_RATING: &[(&str, &str, f64)] = &[
    ("demon_slayer", "absolute_mayhem", 5.0),
    ("demon_slayer", "bullet_hell", 3.75),
    ("demon_slayer", "fast_slices", 4.25),
    ("demon_slayer", "possessed_bullet", 3.75),
    ("demon_slayer", "shredder_trap", 5.0),
    ("demon_slayer", "slice_of_shadows", 5.0),
    ("demon_slayer", "trigger_finger", 5.0),
];
/// Marksman nodes that raise damage only against a target in the named state, at rank 5.
const STATE_NODES: &[(&str, &str, &str, f64)] = &[
    ("arrow_rain", "wound_salt", "bleeding", 60.0),
    ("arrow_turret", "hypothermic_impact", "frozen", 50.0),
    ("cannon_turret", "weakened_blast", "stunned", 50.0),
    ("frag_grenade", "smell_of_burning", "burning", 100.0),
    ("frag_grenade", "stunning_casualty", "stunned", 50.0),
    ("landmine", "crippling_impact", "stunned", 60.0),
    ("landmine", "napalm", "burning", 60.0),
    ("multishot", "wounded_target", "bleeding", 50.0),
    ("volatile_shot", "military_tactics", "stunned", 75.0),
];
/// Nodes whose percent the game adds to the whole skill once; their proc makes an object only.
const ALWAYS_ON_NODES: &[(&str, &str, &str)] = &[
    ("jotunn", "portal_of_ice", "crystallized_pinnacles"),
    ("jotunn", "portal_of_ice", "winter_aparition"),
    ("necromancer", "raise_skeleton", "weapons_beyond_grave"),
    ("nomad", "chainslice", "chainception"),
    ("pirate", "torrent", "pillar_of_water"),
    ("prophet", "thorned_branch", "forking_branches"),
    ("redneck", "chainsaw_massacre", "standstill_focus"),
    ("shaman", "fire_totem", "multiplying_fire"),
    ("shaman", "twisters", "winds_trajectory"),
    ("viking", "shockwave", "forking_crust"),
    ("white_mage", "burst_of_light", "burning_smite"),
];
/// Nodes the Season 11 notes changed: a node's highest rank, a stat and its value there.
const SEASON_11_NODES: &[(&str, &str, &str, u32, &str, f64)] = &[
    ("amazon", "envenom", "envenova", 3, "projectile_count", 12.0),
    (
        "jotunn",
        "orb_of_frost",
        "icy_winds",
        5,
        "projectile_speed_pct",
        62.5,
    ),
    (
        "marauder",
        "the_big_boom",
        "even_bigger_bo_om",
        5,
        "area_of_effect",
        40.0,
    ),
    ("marksman", "vault", "rapidshot", 3, "projectile_count", 3.0),
    (
        "pyromancer",
        "inferno_slash",
        "infernal_reach",
        3,
        "skill_range",
        105.0,
    ),
];
/// A damage node with its percent at rank 1, then a node whose damage counts only since Season 11
/// with its percent at rank 3.
const SEASON_11_DAMAGE: &[(&str, &str, &str, f64, &str, f64)] = &[
    (
        "exo",
        "lunar_orbit",
        "heavy_core",
        12.5,
        "lunar_architect",
        75.0,
    ),
    (
        "pyromancer",
        "armageddon",
        "doom_fire",
        8.0,
        "warm_shower",
        60.0,
    ),
    (
        "pyromancer",
        "armageddon",
        "doom_fire",
        8.0,
        "blistering_bolt",
        60.0,
    ),
    (
        "pyromancer",
        "armageddon",
        "doom_fire",
        8.0,
        "warped_doom",
        210.0,
    ),
];
/// Cooldown and cast range of the skills whose one or the other the Season 11 notes changed.
const SEASON_11_CASTS: &[(&str, &str, Option<f64>, Option<f64>)] = &[
    ("shaman", "chaos_totem", Some(8.0), None),
    ("shaman", "fissures", Some(2.0), Some(300.0)),
    ("shaman", "meteor_storm", None, Some(340.0)),
];
/// Viking nodes whose tag the Season 11 notes added or removed, a stat that needs the tag and
/// whether the skill takes it with the node.
const SEASON_11_TAGS: &[(&str, &str, &str, bool)] = &[
    ("charge", "mountain_fall", "area_skill_damage", false),
    ("seismic_slam", "polar_shift", "leap_damage", true),
    (
        "ymirs_champion",
        "scattering_battlegear",
        "melee_projectile_damage",
        true,
    ),
];

/// What a transformation leaves of the hit's bonus part, its other bonuses included
/// (`*= field × 0.01` in the talent code); Colossalshot and the like carry every shot of a volley.
const KEPT_SHARES: &[(&str, &str, Ranks, f64)] = &[
    ("bard", "headbanger", &[("hair_whipper", 3)], 2.4),
    ("demon_slayer", "trigger_finger", KILLSHOT, 12.0 * 1.6),
    (
        "demon_slayer",
        "trigger_finger",
        KILLSHOT_AND_SLAYER,
        24.0 * 1.6,
    ),
    ("bard", "headbanger", &[("smacking_whip", 5)], 1.25),
    ("marauder", "heavy_ball", &[("sharpened_spikes", 3)], 1.2),
    (
        "marauder",
        "heavy_ball",
        &[("warlord_lees_apprentice", 3)],
        1.05,
    ),
    ("marksman", "arrow_turret", &[("colossalshot", 3)], 0.75),
    (
        "marksman",
        "arrow_turret",
        &[("colossalshot", 3), ("multishot", 5)],
        4.5,
    ),
    ("marksman", "multishot", &[("concentration_volley", 3)], 0.9),
    ("marksman", "trickshot", &[("powershot", 3)], 1.05),
    ("necromancer", "poison_nova", &[("puppet_master", 3)], 1.95),
    (
        "pirate",
        "buckshot",
        &[("one_slug_to_end_them_all", 3)],
        2.55,
    ),
    (
        "pirate",
        "buckshot",
        &[("one_slug_to_end_them_all", 3), ("stack_of_slugs", 5)],
        15.3,
    ),
    ("pirate", "cannonball", &[("blast_the_horizon", 3)], 1.05),
    ("pirate", "land_ahoy", &[("moab", 5)], 1.075),
    (
        "plague_doctor",
        "miasma",
        &[("epidemic_dissemination", 3)],
        0.72,
    ),
    (
        "plague_doctor",
        "plague_master",
        &[("stacked_bacteria", 3)],
        0.9,
    ),
    ("samurai", "omnislash", &[("lucky_strikes", 3)], 0.6),
    ("samurai", "quickslash", &[("switch_it_up", 5)], 0.5),
    ("stormweaver", "charged_bolts", &[("world_ender", 3)], 4.5),
    (
        "stormweaver",
        "charged_bolts",
        &[("world_ender", 3), ("bigger_outlet", 1)],
        9.0,
    ),
];
const KILLSHOT: Ranks = &[("fingertapped_killshot", 3)];
const KILLSHOT_AND_SLAYER: Ranks = &[("fingertapped_killshot", 3), ("gunslinging_slayer", 2)];

/// Percent of the weapon, its own 100 % included: base and per level.
const WEAPON_PERCENTS: &[(&str, &str, f64, f64)] = &[
    ("marauder", "titanium_chains", 3.0, 0.5),
    ("pirate", "explosive_barrel", 100.0, 15.0),
    ("samurai", "fan_of_knives", 130.0, 20.0),
    ("shield_lancer", "shield_wall", 100.0, 5.0),
];

/// The part of the weapon's damage one hit deals at skill rank 20, with these skills and nodes
/// learned. Sand Tremors reads Sand Carver's percent; Rupture's and Thunder Fury's hits are plain.
const WEAPON_HITS: &[Case] = &[
    ("amazon", "spearnage", &[], &[], 1.0),
    ("amazon", "spearnage", &[("rebound", 20)], &[], 1.0),
    ("amazon", "spearnage", &[], &[("boomerang_spears", 3)], 2.2),
    ("amazon", "thunder_fury", &[], &[], 1.0),
    ("marksman", "arrow_rampage", &[], &[], 4.4),
    ("marksman", "arrow_rampage", &[("multishot", 20)], &[], 6.0),
    ("marksman", "vault", &[], &[], 7.22),
    ("marksman", "vault", &[("trickshot", 20)], &[], 8.02),
    ("marksman", "vault", &[], &[("safespace", 3)], 7.22 * 3.25),
    ("nomad", "blade_strike", &[], &[], 1.0),
    (
        "nomad",
        "blade_strike",
        &[],
        &[("brutalizing_cleave", 3)],
        7.75,
    ),
    ("nomad", "cloud_of_sand", &[], &[], 7.27),
    ("nomad", "cloud_of_sand", &[("sand_carver", 20)], &[], 9.27),
    ("nomad", "rupture", &[], &[], 1.0),
    ("nomad", "rupture", &[("hemorrhage", 20)], &[], 1.0),
    ("nomad", "sand_tremors", &[], &[], 2.06),
    ("nomad", "sand_tremors", &[("sand_carver", 20)], &[], 8.46),
    (
        "nomad",
        "sand_tremors",
        &[("sand_carver", 20), ("dissipating_tornado", 20)],
        &[],
        8.46,
    ),
    ("prophet", "leaping_charge", &[], &[], 4.72),
];

/// The Incarnation node after which only sentries and summons deal damage.
const MECHANICAL_ENGINEERING: u32 = 328;
/// The share of the raw hit an ailment ticks for each second, with other skills and nodes
/// learned; every one of these is applied by each contact.
const AILMENT_SHARES: &[Case] = &[
    ("butcher", "brutalizing_slash", &[], &[], 0.96),
    ("necromancer", "poison_nova", &[], &[], 0.25),
    (
        "necromancer",
        "poison_nova",
        &[],
        &[("embrace_the_venom", 3)],
        1.15,
    ),
    ("nomad", "rupture", &[], &[], 5.275),
    ("nomad", "rupture", &[("blade_strike", 20)], &[], 6.425),
    ("prophet", "thorned_branch", &[], &[], 0.5),
    ("prophet", "thorned_roots", &[], &[], 0.5),
    ("plague_doctor", "plague_master", &[], &[], 1.0),
    ("plague_doctor", "surgical_blood_letting", &[], &[], 0.0),
    (
        "plague_doctor",
        "surgical_blood_letting",
        &[("malpractice", 20)],
        &[("cutting_edge", 5)],
        1.26 * 1.75,
    ),
    ("shaman", "earth_bind", &[], &[("poisonous_ivy", 5)], 1.75),
    (
        "prophet",
        "thorned_branch",
        &[],
        &[("amplified_venoms", 5)],
        0.875,
    ),
    (
        "butcher",
        "brutalizing_slash",
        &[],
        &[("pummeling_slashwave", 3)],
        0.96 * 1.9,
    ),
    ("nomad", "sand_vortex", &[], &[("slow_burn", 3)], 0.0),
    ("bard", "visceral_growl", &[], &[("tinnitus", 3)], 0.0),
    (
        "butcher",
        "slicing_throw",
        &[],
        &[("daisys_regards", 3)],
        7.125,
    ),
    (
        "prophet",
        "spirit_of_the_wendigo",
        &[],
        &[("wendigos_claws", 3)],
        0.0,
    ),
    ("pyromancer", "breath_of_fire", &[], &[], 0.35),
    ("viking", "odins_fury", &[], &[("flaming_fury", 5)], 1.75),
    (
        "viking",
        "odins_fury",
        &[],
        &[("emotional_damage", 1)],
        0.35,
    ),
];

pub(super) type Ranks = &'static [(&'static str, u32)];
/// Class, skill, other learned skills, learned nodes and the expected ratio.
pub(super) type Case = (&'static str, &'static str, Ranks, Ranks, f64);

pub(super) fn spec(class: &str, skill: &str) -> &'static SkillSpec {
    (data::get_skills_by_class(class).iter())
        .find(|spec| spec.id == skill)
        .expect("a class skill")
}

pub(super) fn input(
    class: &str,
    skill: &str,
    ranks: &[(&str, u32)],
    state: Option<&str>,
) -> BuildPerformanceInput {
    // Large flat damage keeps whole-number rounding out of the ratios.
    let flat = [
        "additive_physical_damage",
        "flat_skill_damage",
        "skill_restrictions_removed",
    ]
    .map(|key| CustomStat {
        stat_key: key.into(),
        value: "1000000".into(),
    });
    BuildPerformanceInput {
        class_id: Some(class.into()),
        level: 100,
        skill_ranks: HashMap::from([(skill.into(), 20)]),
        subskill_ranks: (ranks.iter())
            .map(|(node, rank)| (format!("{skill}:{node}"), *rank))
            .collect(),
        enemy_conditions: state.iter().map(|key| (key.to_string(), true)).collect(),
        custom_stats: flat.into(),
        main_skill_id: Some(skill.into()),
        ..Default::default()
    }
}

pub(super) fn performance(
    class: &str,
    skill: &str,
    ranks: &[(&str, u32)],
    state: Option<&str>,
) -> BuildPerformance {
    calc_build_performance(input(class, skill, ranks, state))
}

pub(super) fn hit(perf: &BuildPerformance) -> f64 {
    match (&perf.attack_damage, &perf.damage) {
        (Some(attack), _) => attack.combined_hit_max as f64,
        (None, Some(damage)) => damage.hit_max as f64,
        _ => panic!("no damage"),
    }
}

#[test]
fn skills_grow_by_the_games_damage_per_level_with_no_constant_part() {
    for (class, skill, per_level) in PER_LEVEL {
        let formula = spec(class, skill)
            .damage_formula
            .as_ref()
            .expect("a formula");
        assert_eq!(
            (formula.base, formula.per_level),
            (0.0, *per_level),
            "{skill}"
        );
    }
}

#[test]
fn synergies_give_the_games_percent() {
    for (class, skill, source, percent) in SYNERGIES {
        let sources = spec(class, skill).bonus_sources.iter().flatten();
        let value = (sources.filter(|bonus| bonus.source == *source))
            .map(|bonus| bonus.value)
            .next();
        assert_eq!(value, Some(*percent), "{skill} from {source}");
    }
}

#[test]
fn attack_rating_starts_at_nothing_and_grows_with_the_level() {
    for (class, skill, per_level) in ATTACK_RATING {
        let scaling = spec(class, skill)
            .attack_scaling
            .as_ref()
            .expect("an attack");
        let rating = scaling.attack_rating_pct.as_ref().expect("a rating");
        assert_eq!(
            (rating.base, rating.per_level),
            (0.0, *per_level),
            "{skill}"
        );
    }
}

#[test]
fn a_bonus_against_a_state_waits_for_the_target_to_be_in_it() {
    for (skill, node, state, percent) in STATE_NODES {
        let hit = |ranks: &[_], state| hit(&performance("marksman", skill, ranks, state));
        let learned = [(*node, MAX_RANK)];
        assert_eq!(
            hit(&learned, None),
            hit(&[], None),
            "{node} without {state}"
        );
        let ratio = hit(&learned, Some(*state)) / hit(&[], Some(*state));
        assert!(
            (ratio - 1.0 - percent / 100.0).abs() < 1e-3,
            "{node}: {ratio}"
        );
    }
}

#[test]
fn nodes_follow_the_season_11_notes() {
    for (class, skill, node, max_rank, stat, value) in SEASON_11_NODES {
        let nodes = spec(class, skill).subskills.as_ref().unwrap();
        let node = nodes.iter().find(|n| n.id == *node).unwrap();
        let effects = node.effects.as_ref().unwrap();
        let per_rank = effects.per_rank.as_ref().unwrap()[*stat];
        let found = (node.max_rank, per_rank * f64::from(node.max_rank));
        assert_eq!(found, (*max_rank, *value), "{}", node.id);
    }
}

#[test]
fn casts_follow_the_season_11_notes() {
    for (class, skill, cooldown, range) in SEASON_11_CASTS {
        let spec = spec(class, skill);
        assert_eq!(
            (spec.base_cooldown, spec.range),
            (*cooldown, *range),
            "{skill}"
        );
    }
}

#[test]
fn a_node_that_changes_a_tag_changes_what_the_skill_takes() {
    let mut missed = Vec::new();
    for (skill, node, stat, with_node) in SEASON_11_TAGS {
        let takes = |ranks: &[_]| {
            let hit = |more: &str| {
                let mut build = input("viking", skill, ranks, None);
                build.custom_stats.push(CustomStat {
                    stat_key: stat.to_string(),
                    value: more.into(),
                });
                hit(&calc_build_performance(build))
            };
            hit("100") > hit("0")
        };
        let found = (takes(&[]), takes(&[(*node, 1)]));
        if found != (!with_node, *with_node) {
            missed.push(format!("{node} {stat}: {found:?}"));
        }
    }
    assert_eq!(missed, Vec::<String>::new());
}

#[test]
fn a_bonus_the_skill_always_has_does_not_repeat_on_the_nodes_proc() {
    for (class, skill, node) in ALWAYS_ON_NODES {
        let element = spec(class, skill).damage_type.as_deref().unwrap();
        let pool = |ranks: &[_]| {
            let stats = performance(class, skill, ranks, None).stats;
            stats.get(&format!("{element}_skill_damage")).copied()
        };
        assert_eq!(pool(&[(*node, MAX_RANK)]), pool(&[]), "{node}");
    }
}

/// A hit's part that the skill's own percent makes: an attack's past the plain weapon hit, all of
/// it where the tree scales the full hit.
pub(super) fn weapon_part(class: &str, skill: &str, perf: &BuildPerformance) -> Option<f64> {
    let full_hit = (spec(class, skill).attack_scaling.as_ref())
        .is_some_and(|scaling| scaling.weapon_subtree_scales_full_hit);
    let attack = perf.attack_damage.as_ref()?;
    Some(attack.weapon_multiplier_max - if full_hit { 0.0 } else { 1.0 })
}

#[test]
fn damage_fixed_in_season_11_adds_to_the_skills_other_nodes() {
    let wrong: Vec<String> = (SEASON_11_DAMAGE.iter())
        .filter_map(|(class, skill, other, before, node, added)| {
            let hit = |ranks: &[_]| hit(&performance(class, skill, ranks, None));
            let ratio = hit(&[(other, 1), (node, 3)]) / hit(&[(other, 1)]);
            let expected = (100.0 + before + added) / (100.0 + before);
            ((ratio / expected - 1.0).abs() > 1e-3)
                .then(|| format!("{node}: {ratio} for {expected}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_transformation_leaves_the_games_share_of_the_hit() {
    for (class, skill, ranks, share) in KEPT_SHARES {
        let plain = performance(class, skill, &[], None);
        let changed = performance(class, skill, ranks, None);
        let near = |part: &str, ratio: f64| {
            assert!(
                (ratio / share - 1.0).abs() < 1e-3,
                "{ranks:?} {part}: {ratio}"
            );
        };
        let part = |perf| weapon_part(class, skill, perf);
        if let (Some(before), Some(after)) = (part(&plain), part(&changed)) {
            near("weapon", after / before);
        }
        if let (Some(before), Some(after)) = (&plain.damage, &changed.damage) {
            near("elemental", after.hit_max as f64 / before.hit_max as f64);
        }
    }
}

#[test]
fn a_volley_folded_into_one_projectile_lands_once() {
    let dps = |ranks| performance("marksman", "arrow_turret", ranks, None).avg_hit_dps_max;
    let ratio = dps(&[("colossalshot", 3), ("multishot", 5)]).unwrap() / dps(&[]).unwrap();
    assert!((ratio - 4.5).abs() < 1e-3, "{ratio}");
}

#[test]
fn two_transformations_multiply_their_shares() {
    let share = |ranks: &[_]| {
        let perf = performance("marauder", "heavy_ball", ranks, None);
        weapon_part("marauder", "heavy_ball", &perf).unwrap()
    };
    let both = [("sharpened_spikes", 3), ("warlord_lees_apprentice", 3)];
    let ratio = share(&both) / share(&[]);
    assert!((ratio - 1.2 * 1.05).abs() < 1e-3, "{ratio}");
}

fn with_learned(class: &str, skill: &str, learned: Ranks, ranks: Ranks) -> BuildPerformance {
    let mut build = input(class, skill, ranks, None);
    let learned = learned.iter().map(|(id, rank)| (id.to_string(), *rank));
    build.skill_ranks.extend(learned);
    calc_build_performance(build)
}

fn misses(cases: &[Case], dealt: impl Fn(&BuildPerformance) -> f64) -> Vec<String> {
    let miss = |(class, skill, learned, ranks, expected): &Case| {
        let dealt = dealt(&with_learned(class, skill, learned, ranks));
        ((dealt / expected - 1.0).abs() > 1e-3)
            .then(|| format!("{skill} {learned:?} {ranks:?}: {dealt} for {expected}"))
    };
    cases.iter().filter_map(miss).collect()
}

#[test]
fn an_attack_deals_the_games_part_of_the_weapon() {
    let part = |perf: &BuildPerformance| {
        (perf.attack_damage.as_ref()).map_or(0.0, |hit| hit.weapon_multiplier_max)
    };
    assert_eq!(misses(WEAPON_HITS, part), Vec::<String>::new());
}

#[test]
fn an_ailment_ticks_for_the_games_share_of_the_raw_hit() {
    let share = |perf: &BuildPerformance| perf.ailment_dps_max.unwrap_or(0.0) / hit(perf);
    assert_eq!(misses(AILMENT_SHARES, share), Vec::<String>::new());
}

fn with_stats(class: &str, skill: &str, stats: &[(&str, &str)]) -> BuildPerformanceInput {
    let mut build = input(class, skill, &[], None);
    (build.custom_stats).extend(stats.iter().map(|(key, value)| CustomStat {
        stat_key: key.to_string(),
        value: value.to_string(),
    }));
    build
}

#[test]
fn an_ailments_lowest_damage_takes_the_lowest_rank() {
    let perf = calc_build_performance(with_stats("nomad", "rupture", &[("all_skills", "1-5")]));
    // 77.5% + 22.5% a rank of the same hit, at rank 21 and 25.
    let ratio = perf.ailment_dps_min.unwrap() / perf.ailment_dps_max.unwrap();
    assert!((ratio - 550.0 / 640.0).abs() < 1e-3, "{ratio}");
}

#[test]
fn a_character_that_deals_no_damage_inflicts_no_ailment() {
    let burning = [("chance_inflict_burning", "100")];
    for (class, skill) in [("pyromancer", "fireball"), ("demonspawn", "spinal_tap")] {
        let mut build = with_stats(class, skill, &burning);
        assert!(calc_build_performance(build.clone()).ailment_dps_max > Some(0.0));
        build.allocated_tree_nodes = [MECHANICAL_ENGINEERING].into();
        let perf = calc_build_performance(build);
        assert_eq!(perf.combined_dps_max, Some(0.0), "{skill}");
    }
}

#[test]
fn resistance_past_100_stops_damage_and_never_turns_it_around() {
    let mut rupture = with_stats("nomad", "rupture", &[]);
    rupture.enemy_resistances = [("physical".into(), 150.0)].into();
    let perf = calc_build_performance(rupture);
    assert_eq!(perf.combined_dps_max, perf.avg_hit_dps_max);
    let mut fireball = with_stats("pyromancer", "fireball", &[]);
    fireball.enemy_resistances = [("fire".into(), 150.0)].into();
    assert_eq!(hit(&calc_build_performance(fireball)), 0.0);
}

#[test]
fn passive_attacks_store_the_games_part_of_the_weapon() {
    for (class, skill, base, per_level) in WEAPON_PERCENTS {
        let scaling = spec(class, skill).attack_scaling.as_ref();
        let percent = scaling.and_then(|scaling| scaling.weapon_damage_pct);
        let percent = percent.expect("a weapon percent");
        assert_eq!(
            (percent.base, percent.per_level),
            (*base, *per_level),
            "{skill}"
        );
    }
}
