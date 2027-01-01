// What a learned passive reaches: one skill, a weapon, a timed state or the whole character.
use std::collections::HashMap;

use super::skill_data_tests::{hit, input, spec};
use super::skill_node_tests::{growth, near};
use super::BuildPerformance;
use crate::calc::commands::{calc_build_performance, BuildPerformanceInput};
use crate::calc::data;
use crate::calc::types::{CustomStat, EquippedItem, Inventory, SkillKind, SkillSpec};

type WeaponPassive = (
    &'static str,
    &'static str,
    [&'static str; 2],
    [&'static str; 2],
    f64,
);

const POINTS: u32 = 20;
/// Passives whose percent works in their own proc or a sidekick's, never in a skill's hit.
const OF_A_PROC: &[(&str, &str)] = &[
    ("amazon", "envenom"),
    ("bard", "crowd_pummeler"),
    ("bard", "high_db"),
    ("demon_slayer", "shadow_anomalies"),
    ("illusionist", "cheapshot"),
    ("illusionist", "combat_order"),
    ("nomad", "sand_entombment"),
    ("stormweaver", "aftershock"),
    ("viking", "demolishing_winds"),
    ("viking", "devastating_charge"),
];
/// Passives and buffs of some skills only: what those skills' hit grows by at 20 points, synergies
/// aside. Insane Riff empowers every fifth use; Master Mechanic is up 25 s of its 40 s cooldown.
const OF_SKILLS: &[(&str, &str, &[&str], f64)] = &[
    (
        "bard",
        "insane_riff",
        &[
            "slaying_riffs",
            "visceral_growl",
            "sacrilegious_symphony",
            "progenies_of_the_great_cataclysm",
        ],
        1.212,
    ),
    ("exo", "blood_moon", &["lunar_orbit"], 1.5),
    (
        "illusionist",
        "circle_of_guardians",
        &["sand_guardians"],
        1.29,
    ),
    ("illusionist", "link_of_sand", &["sand_guardians"], 1.5),
    ("marauder", "master_trap_maker", &["chain_trap"], 1.4),
    ("marauder", "wrecking_ball", &["heavy_ball"], 1.81),
    (
        "marksman",
        "master_mechanic",
        &[
            "arrow_turret",
            "cannon_turret",
            "gunner_drone",
            "rocket_turret",
        ],
        1.0 + 0.385 * 25.0 / 40.0,
    ),
    (
        "marksman",
        "turret_mastery",
        &[
            "arrow_turret",
            "cannon_turret",
            "gunner_drone",
            "rocket_turret",
        ],
        1.24,
    ),
    (
        "necromancer",
        "summon_mastery",
        &[
            "raise_skeleton",
            "raise_skeleton_mage",
            "summon_damned_legion",
        ],
        1.4,
    ),
    ("pirate", "remiges", &["parrot"], 1.4),
    ("shaman", "scent_of_the_wolf", &["spirit_wolves"], 1.8),
];
/// The rate of fire or swing one skill takes from a passive at 20 points.
const OF_SKILLS_RATE: &[(&str, &str, &str, &str, f64)] = &[
    (
        "marksman",
        "turret_mastery",
        "arrow_turret",
        "sentry_attack_speed",
        19.25,
    ),
    (
        "marksman",
        "turret_mastery",
        "gunner_drone",
        "sentry_attack_speed",
        19.25,
    ),
    ("pirate", "remiges", "parrot", "summon_attack_speed", 19.25),
    (
        "viking",
        "berserk",
        "berserk",
        "increased_attack_speed",
        13.8,
    ),
];
/// Weapon passives, a weapon and off hand they work with, one they do not, and what they give.
const OF_A_WEAPON: &[WeaponPassive] = &[
    (
        "demon_slayer",
        "eagle_eye",
        ["Bow", ""],
        ["Sword", ""],
        20.0,
    ),
    (
        "demon_slayer",
        "sword_handler",
        ["Sword", ""],
        ["Axe", ""],
        60.0,
    ),
    (
        "demon_slayer",
        "sword_handler",
        ["Axe", "Sword"],
        ["Bow", ""],
        60.0,
    ),
    (
        "marauder",
        "flail_mastery",
        ["Mace", ""],
        ["Axe", "Shield"],
        25.0,
    ),
    (
        "redneck",
        "chainsaw_mastery",
        ["Chainsaw", ""],
        ["Axe", ""],
        120.0,
    ),
    (
        "viking",
        "weapon_master",
        ["Sword", ""],
        ["Sword", "Shield"],
        160.0,
    ),
];
/// Bonuses of a state the character enters: nothing until the state is switched on in Config.
/// Amping Up and Adrenaline Momentum hold all five and eight of their stacks.
const OF_A_STATE: &[(&str, &str, &str, f64)] = &[
    (
        "bard",
        "adrenaline_momentum",
        "increased_attack_speed",
        116.0,
    ),
    ("bard", "amping_up", "faster_cast_rate", 72.5),
    ("illusionist", "spirit_link", "arcane_skill_damage", 60.0),
    ("stormweaver", "hyper_charged", "faster_cast_rate", 24.0),
    ("white_mage", "digest_souls", "arcane_skill_damage", 100.0),
    ("white_mage", "martyr", "arcane_skill_damage", 40.0),
];
/// Passives that turn a share of one stat into another: the stat they read, the one they raise
/// and what 20 points give for 5000 of life, mana, Intelligence or Enhanced Damage more.
const CONVERSIONS: &[(&str, &str, &str, &str, f64)] = &[
    (
        "bard",
        "craving_for_attention",
        "enhanced_damage",
        "fire_skill_damage",
        0.145,
    ),
    (
        "bard",
        "sounds_of_silence",
        "intelligence",
        "lightning_skill_damage",
        0.145,
    ),
    (
        "jotunn",
        "power_of_the_ancients",
        "mana",
        "cold_skill_damage",
        4.8 / 195.0,
    ),
    (
        "plague_doctor",
        "devout_doctor",
        "life",
        "additive_physical_damage",
        20.0 / 1440.0,
    ),
    (
        "prophet",
        "manadwelling",
        "mana",
        "additive_physical_damage",
        4.8 / 220.0,
    ),
    (
        "prophet",
        "skinwalker",
        "life",
        "additive_physical_damage",
        4.8 / 220.0,
    ),
];
/// Passive stats at 20 points under the stat the game raises.
const VALUES: &[(&str, &str, &str, f64)] = &[
    ("nomad", "mystic_sand", "faster_cast_rate", 14.5),
    ("paladin", "lights_embrace", "faster_cast_rate", 14.5),
    ("redneck", "moonshine_madness", "faster_cast_rate", 14.5),
    ("samurai", "warriors_spirit", "spell_crit_damage", 19.5),
    ("samurai", "warriors_spirit", "crit_damage", 0.0),
    ("shaman", "astral_intellect", "totem_attack_range", 70.0),
    ("shield_lancer", "damage_reflect", "damage_return", 140.0),
    (
        "shield_lancer",
        "damage_reflect",
        "damage_return_more",
        60.0,
    ),
];

fn build(class: &str, skill: &str, learned: &[&str], up: bool) -> BuildPerformanceInput {
    let mut build = input(class, skill, &[], None);
    for id in learned {
        build.skill_ranks.insert((*id).into(), POINTS);
        build.active_buffs.insert((*id).into(), up);
    }
    build
}

fn learned(class: &str, skill: &str, learned: &[&str]) -> BuildPerformance {
    calc_build_performance(build(class, skill, learned, true))
}

fn stat(perf: &BuildPerformance, key: &str) -> f64 {
    perf.stats.get(key).map_or(0.0, |value| value.1)
}

fn hits(spec: &SkillSpec) -> bool {
    spec.kind == SkillKind::Active
        && (spec.damage_formula.is_some() || spec.attack_scaling.is_some())
}

/// Whether the passive is among the synergies of the skill, or of the one it takes its percent from.
fn feeds(passive: &SkillSpec, skill: &SkillSpec) -> bool {
    let lent = (skill.attack_scaling.as_ref()).and_then(|scaling| scaling.percents_of.as_ref());
    let sources = |skill: &SkillSpec| {
        (skill.bonus_sources.iter().flatten()).any(|bonus| bonus.source == passive.name)
    };
    sources(skill)
        || (data::get_skills_by_class(&skill.class_id).iter())
            .any(|other| Some(&other.name) == lent && sources(other))
}

#[test]
fn a_passive_of_one_skill_or_proc_leaves_the_others_alone() {
    let scoped = (OF_A_PROC
        .iter()
        .map(|(class, passive)| (*class, *passive, &[][..])))
    .chain((OF_SKILLS.iter()).map(|(class, passive, skills, _)| (*class, *passive, *skills)));
    let mut changed = Vec::new();
    for (class, passive, targets) in scoped {
        let others = (data::get_skills_by_class(class).iter()).filter(|skill| {
            hits(skill)
                && skill.id != passive
                && !targets.contains(&skill.id.as_str())
                && !feeds(spec(class, passive), skill)
        });
        for skill in others {
            let dps = |ids: &[&str]| learned(class, &skill.id, ids).avg_hit_dps_max;
            let (before, after) = (dps(&[]), dps(&[passive]));
            if before != after {
                changed.push(format!(
                    "{passive} on {}: {before:?} to {after:?}",
                    skill.id
                ));
            }
        }
    }
    assert_eq!(changed, Vec::<String>::new());
}

#[test]
fn a_passive_of_one_skill_raises_it_by_the_games_percent() {
    let mut missed = Vec::new();
    for (class, passive, targets, percent) in OF_SKILLS {
        for skill in *targets {
            let (before, after) = (
                learned(class, skill, &[]),
                learned(class, skill, &[passive]),
            );
            let synergy = |perf: &BuildPerformance| {
                (perf.damage.as_ref()).map_or(1.0, |damage| 1.0 + damage.synergy_max_pct / 100.0)
            };
            let [weapon, elemental] = growth(class, skill, &before, &after);
            let expected = percent * synergy(&after) / synergy(&before);
            let what = format!("{passive} on {skill}");
            missed.extend(near(&what, "weapon", weapon, *percent));
            missed.extend(near(&what, "elemental", elemental, expected));
            assert!(weapon.is_some() || elemental.is_some(), "{what}");
        }
    }
    assert_eq!(missed, Vec::<String>::new());
}

#[test]
fn master_trap_maker_sharpens_the_chain_traps_criticals() {
    let crit = |ids: &[&str]| {
        learned("marauder", "chain_trap", ids)
            .damage
            .unwrap()
            .crit_chance
    };
    assert!((crit(&["master_trap_maker"]) - crit(&[]) - 15.0).abs() < 1e-9);
}

#[test]
fn a_passive_of_one_skill_quickens_only_it() {
    for (class, passive, skill, key, percent) in OF_SKILLS_RATE {
        let own = calc_build_performance(build(class, skill, &[passive], true));
        assert!(
            (stat(&own, key) - percent).abs() < 0.01,
            "{skill} {}",
            stat(&own, key)
        );
        assert_eq!(stat(&learned(class, "", &[passive]), key), 0.0, "{passive}");
    }
}

#[test]
fn a_weapon_passive_needs_its_weapon() {
    let holding = |class: &str, passive: &str, [weapon, offhand]: [&str; 2]| {
        let mut build = build(class, "", &[passive], true);
        build.custom_stats = Vec::new();
        build.inventory = [("weapon", weapon), ("offhand", offhand)]
            .into_iter()
            .filter(|(_, kind)| !kind.is_empty())
            .map(|(slot, kind)| (slot.to_string(), common(kind)))
            .collect::<Inventory>();
        let bare = BuildPerformanceInput {
            skill_ranks: HashMap::new(),
            ..build.clone()
        };
        let [with, without] =
            [build, bare].map(|build| stat(&calc_build_performance(build), "attack_damage"));
        with - without
    };
    for (class, passive, fits, other, percent) in OF_A_WEAPON {
        assert_eq!(
            holding(class, passive, *fits),
            *percent,
            "{passive} {fits:?}"
        );
        assert_eq!(holding(class, passive, *other), 0.0, "{passive} {other:?}");
    }
}

fn common(kind: &str) -> EquippedItem {
    let base = (data::data().items.values())
        .filter(|base| base.base_type == kind && base.rarity == "common")
        .min_by_key(|base| &base.id)
        .expect("a common item");
    EquippedItem {
        base_id: base.id.clone(),
        ..Default::default()
    }
}

#[test]
fn eagle_eye_and_heart_attack_never_work_together() {
    let crit_damage = |weapon: &str| {
        let mut build = build("demon_slayer", "", &["eagle_eye", "heart_attack"], true);
        build.custom_stats = Vec::new();
        build.inventory = HashMap::from([("weapon".into(), common(weapon))]);
        let perf = calc_build_performance(build);
        (stat(&perf, "crit_damage"), stat(&perf, "crit_chance"))
    };
    let [bow, sword] = ["Bow", "Sword"].map(crit_damage);
    assert_eq!(bow.0, sword.0);
    assert!((sword.1 - bow.1 - 10.5).abs() < 1e-9, "{bow:?} {sword:?}");
}

#[test]
fn a_passive_that_starts_a_state_waits_for_it() {
    for (class, passive, key, percent) in OF_A_STATE {
        let given = |up| {
            stat(
                &calc_build_performance(build(class, "", &[passive], up)),
                key,
            )
        };
        assert_eq!((given(false), given(true)), (0.0, *percent), "{passive}");
    }
}

#[test]
fn blinding_light_casts_faster_only_in_solar_form() {
    let rate = |up| {
        let ids = ["blinding_light", "solar_form"];
        stat(
            &calc_build_performance(build("exo", "", &ids, up)),
            "faster_cast_rate",
        )
    };
    assert_eq!((rate(false), rate(true)), (0.0, 20.0));
}

#[test]
fn spirit_link_lifts_the_character_and_the_guardians_apart() {
    let hit = |ids: &[&str]| {
        learned("illusionist", "sand_guardians", ids)
            .damage
            .unwrap()
            .hit_max
    };
    let ratio = hit(&["spirit_link"]) as f64 / hit(&[]) as f64;
    assert!((ratio / (1.6 * 1.6) - 1.0).abs() < 2e-3, "{ratio}");
}

#[test]
fn a_converting_passive_reads_the_stat_it_names() {
    for (class, passive, from, to, share) in CONVERSIONS {
        let given = |ids: &[&str], more: &str| {
            let mut build = build(class, "", ids, true);
            build.custom_stats = vec![CustomStat {
                stat_key: match *from {
                    "intelligence" => "to_intelligence".into(),
                    key => key.into(),
                },
                value: more.into(),
            }];
            stat(&calc_build_performance(build), to)
        };
        let gained = |more| given(&[passive], more) - given(&[], more);
        let grown = gained("6000") - gained("1000");
        // Prophet's two count whole steps, so a step more or less may fall in between.
        assert!(
            (grown / (5000.0 * share) - 1.0).abs() < 0.05,
            "{passive}: {grown}"
        );
        assert!(
            given(&[passive], "0") < 6000.0 * share,
            "{passive} reads it"
        );
    }
}

#[test]
fn passives_raise_the_stat_the_game_raises() {
    for (class, passive, key, value) in VALUES {
        let given =
            stat(&learned(class, "", &[passive]), key) - stat(&learned(class, "", &[]), key);
        assert!((given - value).abs() < 1e-9, "{passive} {key}: {given}");
    }
}

#[test]
fn a_learned_passive_takes_an_items_ranks_once() {
    let attack_damage = |learned: &[&str]| {
        let mut build = build("redneck", "", learned, true);
        build.custom_stats = Vec::new();
        let chainsaw = EquippedItem {
            base_id: "chainsaw_satanic_lumberjack_s_chainsaw".into(),
            ..Default::default()
        };
        build.inventory.insert("weapon".into(), chainsaw);
        stat(&calc_build_performance(build), "attack_damage")
    };
    // Up to 4 ranks: 6 % for each past the first alone, 6 % each on top of 20 points.
    let (alone, learned) = (attack_damage(&[]), attack_damage(&["chainsaw_mastery"]));
    assert!(
        (learned - alone - (24.0 * 6.0 - 3.0 * 6.0)).abs() < 1e-9,
        "{alone} {learned}"
    );
}

#[test]
fn an_items_execute_waits_for_low_life() {
    let mut build = build("viking", "", &[], true);
    build.custom_stats = Vec::new();
    let bare = calc_build_performance(build.clone());
    let amulet = EquippedItem {
        base_id: "amulet_heroic_gryphon_s_claw".into(),
        ..Default::default()
    };
    build.inventory.insert("amulet".into(), amulet);
    let worn = calc_build_performance(build);
    assert_eq!(stat(&worn, "extra_damage_low_life"), 17.0 * 6.0);
    // Strength from the amulet's attributes is all that is left in attack damage.
    assert!(stat(&worn, "attack_damage") - stat(&bare, "attack_damage") < 17.0 * 6.0);
}

#[test]
fn all_skills_of_a_class_raise_its_passives_like_plain_all_skills() {
    let with = |key: &str| {
        let mut build = build("viking", "zeal", &["battle_agility"], true);
        build.custom_stats.push(CustomStat {
            stat_key: key.into(),
            value: "5".into(),
        });
        calc_build_performance(build).stats
    };
    let (plain, scoped) = (with("all_skills"), with("all_skills_viking"));
    assert_eq!(scoped["movement_speed"], plain["movement_speed"]);
    assert_ne!(
        scoped["movement_speed"],
        with("all_skills_bard")["movement_speed"]
    );
}

#[test]
fn a_multiplier_of_the_whole_hit_raises_its_ailments_too() {
    let share = |passives: &[&str]| {
        let mut build = build("illusionist", "sand_guardians", passives, true);
        build.custom_stats.push(CustomStat {
            stat_key: "chance_inflict_poisoned".into(),
            value: "100".into(),
        });
        let perf = calc_build_performance(build);
        perf.ailment_dps_max.unwrap() / hit(&perf)
    };
    let (plain, raised) = (share(&[]), share(&["link_of_sand"]));
    assert!((raised / plain - 1.0).abs() < 1e-3, "{plain} {raised}");
}
