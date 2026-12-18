//! Butcher subskill nodes whose stats the game keeps to the skill's own objects or rolls once a
//! cast (Sep 16 exe, TalentsButcher and ProjectileCollision21Butcher).
use std::collections::HashMap;

use hsplanner_engine::calc::commands::{
    calc_build_performance, calc_build_stats, subskill_aggregation, BuildPerformanceInput,
    SubskillAggregationInput,
};
use hsplanner_engine::calc::types::{CustomStat, EquippedItem};

const RANK: u32 = 20;

fn input(skill: &str, nodes: &[(&str, u32)]) -> BuildPerformanceInput {
    BuildPerformanceInput {
        class_id: Some("butcher".into()),
        level: 100,
        main_skill_id: Some(skill.into()),
        skill_ranks: [(skill.into(), RANK)].into_iter().collect(),
        subskill_ranks: nodes
            .iter()
            .map(|(node, rank)| (format!("{skill}:{node}"), *rank))
            .collect(),
        inventory: [(
            "weapon".into(),
            EquippedItem {
                base_id: "base_dagger_kris".into(),
                ..Default::default()
            },
        )]
        .into_iter()
        .collect(),
        ..Default::default()
    }
}

fn with_enemy(mut input: BuildPerformanceInput, condition: &str) -> BuildPerformanceInput {
    input.enemy_conditions = HashMap::from([(condition.to_string(), true)]);
    input
}

fn with_stat(mut input: BuildPerformanceInput, key: &str, value: &str) -> BuildPerformanceInput {
    input.custom_stats.push(CustomStat {
        stat_key: key.into(),
        value: value.into(),
    });
    input
}

/// The rows of the before/after report: a label and its build.
fn rows() -> Vec<(String, BuildPerformanceInput)> {
    let plain = |skill: &str, nodes: &[(&str, u32)]| {
        let label = nodes
            .iter()
            .map(|(node, rank)| format!("{node} {rank}"))
            .collect::<Vec<_>>()
            .join(", ");
        (format!("{skill}: {label}"), input(skill, nodes))
    };
    vec![
        plain("chain_rip", &[]),
        plain("chain_rip", &[("torture_the_skin", 5)]),
        plain("chain_rip", &[("break_the_flesh", 5)]),
        plain("chain_rip", &[("they_never_know_what_hit_them", 5)]),
        (
            "chain_rip: they_never_know_what_hit_them 5, stunned".into(),
            with_enemy(
                input("chain_rip", &[("they_never_know_what_hit_them", 5)]),
                "stunned",
            ),
        ),
        plain("chain_rip", &[("prey_on_the_weak", 3)]),
        (
            "chain_rip: 100 flat fire".into(),
            with_stat(input("chain_rip", &[]), "flat_fire_skill_damage", "100"),
        ),
        (
            "chain_rip: 50% physical to fire".into(),
            with_stat(input("chain_rip", &[]), "physical_to_fire", "50"),
        ),
        plain("chain_swing", &[]),
        plain("chain_swing", &[("physical_torture", 5)]),
        plain("chain_swing", &[("immobilizing_hit", 5)]),
        plain("chain_swing", &[("the_huntsman", 5)]),
        plain("chain_swing", &[("warm_welcome", 3)]),
        plain("butchers_hook", &[]),
        plain("butchers_hook", &[("pierce_the_torso", 5)]),
        plain("butchers_hook", &[("critical_velocity", 3)]),
        plain("butchers_hook", &[("welcome_to_hell", 3)]),
        plain("slicing_throw", &[]),
        plain("slicing_throw", &[("cuts_and_wounds", 5)]),
        plain("slicing_throw", &[("burn_the_corpses", 3)]),
        plain("slicing_throw", &[("daisys_regards", 3)]),
        plain("submerged_knives", &[]),
        plain("submerged_knives", &[("knifehoarder", 3)]),
        plain("brutalizing_slash", &[]),
        plain("brutalizing_slash", &[("bleeding_the_prey", 5)]),
        (
            "brutalizing_slash: bleeding_the_prey 5, bleeding".into(),
            with_enemy(
                input("brutalizing_slash", &[("bleeding_the_prey", 5)]),
                "bleeding",
            ),
        ),
        plain("brutalizing_slash", &[("pummeling_slashwave", 3)]),
        plain("brutalizing_slash", &[("gutting_frenzy", 3)]),
    ]
}

/// Shared stats the report watches: a node that leaks into them changes every skill.
const SHARED: [&str; 5] = [
    "armor_break",
    "projectile_speed_pct",
    "increased_bleeding_damage",
    "increased_burning_damage",
    "physical_skill_damage",
];

fn hit_dps(input: BuildPerformanceInput) -> f64 {
    calc_build_performance(input).avg_hit_dps_max.unwrap_or(0.0)
}

fn shared(input: BuildPerformanceInput, key: &str) -> f64 {
    calc_build_stats(input).stats.get(key).map_or(0.0, |v| v.1)
}

fn scoped(input: BuildPerformanceInput, skill: &str, key: &str) -> f64 {
    let stats = calc_build_stats(input);
    stats
        .skill_scoped
        .get(skill)
        .and_then(|s| s.get(key))
        .map_or(0.0, |v| v.1)
}

/// The expression of the performance step labelled `label`.
fn step(input: BuildPerformanceInput, label: &str) -> String {
    let perf = calc_build_performance(input);
    let found = perf.calculation().iter().find(|s| s.label() == label);
    found
        .map(|s| s.expression().to_string())
        .unwrap_or_default()
}

fn near(actual: f64, expected: f64) -> bool {
    (actual / expected - 1.0).abs() < 0.01
}

#[test]
fn armor_breaks_rolled_once_a_use_hold_at_their_uptime_never_as_a_standing_stat() {
    // (skill, node, the hit at rank 5 over the plain one): 5 s of break from each use it reaches,
    // 1 − (1 − p)^ceil(5 s × uses/s); the Hook's 6.75 s period leaves its own use only.
    let cases = [
        (
            "chain_rip",
            "break_the_flesh",
            1.0 + 2.0 * (1.0 - 0.85_f64.powi(4)),
        ),
        (
            "chain_swing",
            "physical_torture",
            1.0 + 0.75 * (1.0 - 0.85_f64.powi(5)),
        ),
        (
            "slicing_throw",
            "cuts_and_wounds",
            1.0 + 1.25 * (1.0 - 0.8_f64.powi(5)),
        ),
        ("butchers_hook", "pierce_the_torso", 1.0 + 1.5 * 0.2),
    ];
    for (skill, node, ratio) in cases {
        let plain = hit_dps(input(skill, &[]));
        let rolled = hit_dps(input(skill, &[(node, 5)]));
        assert!(near(rolled / plain, ratio), "{node}: {rolled} / {plain}");
        assert_eq!(
            shared(input(skill, &[(node, 5)]), "armor_break"),
            0.0,
            "{node}"
        );
    }
}

#[test]
fn they_never_know_raises_only_chain_rips_own_hits_on_stunned_targets() {
    let node = [("they_never_know_what_hit_them", 5)];
    let plain = hit_dps(with_enemy(input("chain_rip", &[]), "stunned"));
    let stunned = hit_dps(with_enemy(input("chain_rip", &node), "stunned"));
    assert!(near(stunned / plain, 2.75), "{stunned} / {plain}");
    assert_eq!(
        hit_dps(input("chain_rip", &node)),
        hit_dps(input("chain_rip", &[]))
    );
    // Learned beside another main skill, it leaves that skill alone.
    let mut other = with_enemy(input("slicing_throw", &[]), "stunned");
    let before = hit_dps(other.clone());
    other.skill_ranks.insert("chain_rip".into(), RANK);
    other
        .subskill_ranks
        .insert("chain_rip:they_never_know_what_hit_them".into(), 5);
    assert_eq!(hit_dps(other), before);
}

#[test]
fn prey_on_the_weak_gives_chain_rip_its_season_11_critical_damage_without_the_buff() {
    let node = [("prey_on_the_weak", 3)];
    assert!(hit_dps(input("chain_rip", &node)) > hit_dps(input("chain_rip", &[])));
    assert_eq!(
        scoped(input("chain_rip", &node), "chain_rip", "skill_crit_damage"),
        300.0
    );
    assert_eq!(shared(input("chain_rip", &node), "skill_crit_damage"), 0.0);
    assert_eq!(
        shared(input("chain_rip", &node), "crit_damage"),
        shared(input("chain_rip", &[]), "crit_damage")
    );
}

#[test]
fn flat_elemental_gear_never_reaches_chain_rips_hit() {
    let fire = with_stat(input("chain_rip", &[]), "flat_fire_skill_damage", "100");
    assert_eq!(hit_dps(fire), hit_dps(input("chain_rip", &[])));
}

#[test]
fn stuns_roll_once_a_use_at_the_odds_the_game_reads() {
    // (skill, node, rank, trigger, chance): They Never Know rolls its 35% a rank line.
    let cases = [
        (
            "chain_rip",
            "they_never_know_what_hit_them",
            5,
            "on_attack",
            175.0,
        ),
        ("chain_swing", "immobilizing_hit", 5, "on_cast", 15.0),
    ];
    for (skill, node, rank, trigger, chance) in cases {
        let out = subskill_aggregation(SubskillAggregationInput {
            class_id: "butcher".into(),
            skill_id: skill.into(),
            subskill_ranks: HashMap::from([(format!("{skill}:{node}"), rank)]),
            enemy_conditions: HashMap::new(),
        });
        let stun = out.applied_states.iter().find(|s| s.state == "stun");
        let stun = stun.unwrap_or_else(|| panic!("{node} stuns"));
        assert_eq!(
            (stun.trigger.as_str(), stun.chance),
            (trigger, chance),
            "{node}"
        );
    }
}

#[test]
fn ailments_rolled_or_sized_by_a_node_are_its_skills_own_shares() {
    // (skill, node, rank, state, its per-second share of the hit)
    let cases = [
        (
            "chain_rip",
            "torture_the_skin",
            5,
            "bleeding",
            "2 conversion",
        ),
        (
            "slicing_throw",
            "burn_the_corpses",
            3,
            "burning",
            "0.45 conversion",
        ),
        (
            "slicing_throw",
            "daisys_regards",
            3,
            "burning",
            "7.125 conversion",
        ),
        (
            "chain_swing",
            "warm_welcome",
            3,
            "burning",
            "1.5 conversion",
        ),
        (
            "submerged_knives",
            "knifehoarder",
            3,
            "bleeding",
            "2.25 conversion",
        ),
    ];
    for (skill, node, rank, state, share) in cases {
        let build = || input(skill, &[(node, rank)]);
        assert!(
            step(build(), &format!("Maximum · {state} DPS")).contains(share),
            "{node}"
        );
        for key in ["increased_bleeding_damage", "increased_burning_damage"] {
            assert_eq!(shared(build(), key), 0.0, "{node} {key}");
        }
    }
}

#[test]
fn a_roll_made_once_a_use_lands_on_one_use_in_its_odds_not_on_each_hit() {
    // Burn the Corpses rank 3 rolls 24% a throw; the throw's two hits share that roll.
    let uptime = step(
        input("slicing_throw", &[("burn_the_corpses", 3)]),
        "Maximum · burning uptime",
    );
    let per_hit = format!("{:.6}", (1.0 - 0.76_f64.powf(0.5)) * 100.0);
    let shown = format!("{}% subtree", per_hit.trim_end_matches('0'));
    assert!(uptime.contains(&shown), "{uptime} vs {shown}");
}

#[test]
fn nodes_the_game_keeps_local_never_reach_the_shared_stats() {
    let huntsman = input("chain_swing", &[("the_huntsman", 5)]);
    assert_eq!(shared(huntsman.clone(), "projectile_speed_pct"), 0.0);
    assert_eq!(
        scoped(huntsman, "chain_swing", "projectile_speed_pct"),
        50.0
    );
    let wave = input("brutalizing_slash", &[("pummeling_slashwave", 3)]);
    assert_eq!(shared(wave.clone(), "increased_bleeding_damage"), 0.0);
    assert_eq!(
        scoped(wave, "brutalizing_slash", "increased_bleeding_damage"),
        90.0
    );
    let prey = input("brutalizing_slash", &[("bleeding_the_prey", 5)]);
    assert_eq!(shared(prey.clone(), "skill_extra_damage_bleeding"), 0.0);
    let plain = hit_dps(with_enemy(input("brutalizing_slash", &[]), "bleeding"));
    assert!(near(hit_dps(with_enemy(prey, "bleeding")) / plain, 1.75));
}

#[test]
fn dead_node_lines_change_nothing() {
    let velocity = input("butchers_hook", &[("critical_velocity", 3)]);
    assert_eq!(shared(velocity.clone(), "projectile_speed_pct"), 0.0);
    assert_eq!(scoped(velocity, "butchers_hook", "skill_duration"), 45.0);
    let hell = input("butchers_hook", &[("welcome_to_hell", 3)]);
    assert_eq!(scoped(hell, "butchers_hook", "skill_range"), 0.0);
    let stun = [("immobilizing_hit", 5)];
    assert_eq!(
        hit_dps(input("chain_swing", &stun)),
        hit_dps(input("chain_swing", &[]))
    );
}

#[test]
#[ignore]
fn dump_the_dps_table() {
    for (label, build) in rows() {
        let stats = calc_build_stats(build.clone()).stats;
        let perf = calc_build_performance(build);
        let shared: Vec<String> = SHARED
            .iter()
            .filter_map(|key| {
                let value = stats.get(*key)?.1;
                (value != 0.0).then(|| format!("{key} {value}"))
            })
            .collect();
        println!(
            "DPS {label}: combined {:.0}, hit {:.0}, ailment {:.0}, proc {:.0} | {}",
            perf.combined_dps_max.unwrap_or(0.0),
            perf.avg_hit_dps_max.unwrap_or(0.0),
            perf.ailment_dps_max.unwrap_or(0.0),
            perf.proc_dps_max,
            shared.join(", ")
        );
    }
}
