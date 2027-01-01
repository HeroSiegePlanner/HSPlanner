use super::skill_data_tests::input;
use super::*;
use crate::calc::commands::calc_build_performance;
use crate::calc::types::EquippedItem;

static NO_STACKS: std::sync::LazyLock<HashMap<String, u32>> =
    std::sync::LazyLock::new(HashMap::new);

static DEFAULT_RATES: std::sync::LazyLock<HashMap<String, f64>> =
    std::sync::LazyLock::new(|| entity_rates(1.0));

#[allow(clippy::too_many_arguments)]
fn empty_deps<'a>(
    allocated: &'a HashMap<String, u32>,
    inventory: &'a Inventory,
    skill_ranks: &'a HashMap<String, u32>,
    subskill_ranks: &'a HashMap<String, u32>,
    active_buffs: &'a HashMap<String, bool>,
    custom_stats: &'a [CustomStat],
    alloc_tree: &'a HashSet<u32>,
    tree_socketed: &'a HashMap<u32, TreeSocketContent>,
    enemy_conditions: &'a HashMap<String, bool>,
    player_conditions: &'a HashMap<String, bool>,
    skill_projectiles: &'a HashMap<String, u32>,
    enemy_resistances: &'a HashMap<String, f64>,
    proc_toggles: &'a HashMap<String, bool>,
) -> BuildPerformanceDeps<'a> {
    BuildPerformanceDeps {
        class_id: None,
        level: 1,
        allocated_attrs: allocated,
        inventory,
        skill_ranks,
        subskill_ranks,
        active_aura_id: None,
        active_buffs,
        custom_stats,
        allocated_tree_nodes: alloc_tree,
        tree_socketed,
        main_skill_id: None,
        enemy_conditions,
        player_conditions,
        skill_projectiles,
        enemy_resistances,
        proc_toggles,
        kills_per_sec: 0.0,
        entity_rates: &DEFAULT_RATES,
        stack_counts: &NO_STACKS,
        granted_skill_ranks: None,
        difficulty: None,
    }
}

fn entity_rates(rate: f64) -> HashMap<String, f64> {
    ["sentry", "summon", "guardian"]
        .iter()
        .map(|k| (k.to_string(), rate))
        .collect()
}

fn perf(
    class_id: &str,
    skill_id: &str,
    rank: u32,
    subskills: &[(&str, u32)],
    enemy: &[(&str, bool)],
) -> BuildPerformance {
    perf_with_tree(class_id, skill_id, rank, subskills, enemy, &[])
}

fn perf_with_tree(
    class_id: &str,
    skill_id: &str,
    rank: u32,
    subskills: &[(&str, u32)],
    enemy: &[(&str, bool)],
    nodes: &[u32],
) -> BuildPerformance {
    perf_with_tree_conditions(class_id, skill_id, rank, subskills, enemy, nodes, &[])
}

fn perf_with_tree_conditions(
    class_id: &str,
    skill_id: &str,
    rank: u32,
    subskills: &[(&str, u32)],
    enemy: &[(&str, bool)],
    nodes: &[u32],
    player: &[(&str, bool)],
) -> BuildPerformance {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let mut skill_ranks = HashMap::new();
    skill_ranks.insert(skill_id.to_string(), rank);
    let subskill_ranks: HashMap<String, u32> = subskills
        .iter()
        .map(|(id, r)| (subskill_key(skill_id, id), *r))
        .collect();
    let active_buffs = HashMap::new();
    // Formula fixtures intentionally have no equipment. Weapon eligibility is
    // exercised separately with real inventory in the Wargod regressions.
    let custom_stats = vec![CustomStat {
        stat_key: "skill_restrictions_removed".into(),
        value: "100".into(),
    }];
    let alloc_tree = nodes.iter().copied().collect();
    let tree_socketed = HashMap::new();
    let enemy_conditions: HashMap<String, bool> =
        enemy.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    let player_conditions = player
        .iter()
        .map(|(key, value)| (key.to_string(), *value))
        .collect();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();

    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some(class_id);
    deps.level = 50;
    deps.main_skill_id = Some(skill_id);
    compute_build_performance(&deps)
}

#[test]
fn wizards_wrath_changes_real_spell_damage_and_cast_cadence() {
    let dps = |nodes: &[u32], overheated: bool| {
        let mut build = input("pyromancer", "fireball", &[], None);
        build.custom_stats.push(CustomStat {
            stat_key: "faster_cast_rate".into(),
            value: "100".into(),
        });
        build.allocated_tree_nodes = nodes.iter().copied().collect();
        (build.player_conditions).insert("overheated".into(), overheated);
        calc_build_performance(build).avg_hit_dps_max.unwrap()
    };
    // The tree's Total Cast Rate raises the 100% there is by half; casts per second
    // follow the use animation, 60 / (ceil(72 / S) + 1) (METODA 37).
    let lock = crate::calc::skills::animation_lock_rate;
    for (overheated, expected_ratio) in [
        (false, lock(3.25) / lock(2.75)),
        (true, lock(2.25) / lock(2.75) * 1.5),
    ] {
        let ratio = dps(&[992], overheated) / dps(&[], overheated);
        assert!(
            (ratio - expected_ratio).abs() < 0.01,
            "overheated={overheated}: {ratio}"
        );
    }
}

// marksman:gunner_drone "Multitude" grants sentry_max_amount 2/rank. Drone
// count multiplies DPS; the note's projectile_count must be gone from data.
#[test]
fn sentry_amount_multiplies_drone_dps() {
    let base = perf("marksman", "gunner_drone", 10, &[], &[]);
    let with_count = perf("marksman", "gunner_drone", 10, &[("multitude", 1)], &[]);
    let (Some(one), Some(three)) = (base.avg_hit_dps_max, with_count.avg_hit_dps_max) else {
        panic!("expected dps for gunner_drone");
    };
    assert!(
        (three / one - 3.0).abs() < 1e-9,
        "1 + 2 drones should triple dps, got x{}",
        three / one
    );
    // Maxed subtree: +16 drones, so 17x the DPS and 17 in the exported count.
    let maxed = perf("marksman", "gunner_drone", 10, &[("multitude", 8)], &[]);
    assert_eq!(maxed.entity_count, Some((17.0, 17.0)));
    let Some(all) = maxed.avg_hit_dps_max else {
        panic!("expected dps for gunner_drone");
    };
    assert!(
        (all / one - 17.0).abs() < 1e-9,
        "1 + 16 drones should be 17x dps, got x{}",
        all / one
    );
}

// Sentry, Summon and Guardian each own their rate knob; a summon knob must
// leave a sentry skill alone.
#[test]
fn each_entity_kind_reads_its_own_rate() {
    let base = perf_with_stats("marksman", "gunner_drone", 10, &[], &[], 1.0);
    let Some(one) = base.avg_hit_dps_max else {
        panic!("expected dps for gunner_drone");
    };

    let per_kind = |sentry: f64, summon: f64| {
        let mut rates = entity_rates(1.0);
        rates.insert("sentry".into(), sentry);
        rates.insert("summon".into(), summon);
        rates
    };
    let mut skill_ranks = HashMap::new();
    skill_ranks.insert("gunner_drone".to_string(), 10u32);
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some("marksman");
    deps.level = 50;
    deps.main_skill_id = Some("gunner_drone");

    let summon_only = per_kind(1.0, 5.0);
    deps.entity_rates = &summon_only;
    assert_eq!(
        compute_build_performance(&deps).avg_hit_dps_max,
        Some(one),
        "a summon rate must not touch a Sentry skill"
    );

    let sentry_only = per_kind(3.0, 1.0);
    deps.entity_rates = &sentry_only;
    let Some(tripled) = compute_build_performance(&deps).avg_hit_dps_max else {
        panic!("expected dps for gunner_drone");
    };
    assert!(
        (tripled / one - 3.0).abs() < 1e-9,
        "sentry rate 3/s should triple drone dps, got x{}",
        tripled / one
    );
}

#[test]
fn spirit_wolves_attack_at_the_summon_rate_not_the_cast_cooldown() {
    let dps = |rate: f64| {
        perf_with_stats("shaman", "spirit_wolves", 10, &[], &[], rate)
            .avg_hit_dps_max
            .expect("expected dps for spirit_wolves")
    };
    let ratio = dps(3.0) / dps(1.0);
    assert!(
        (ratio - 3.0).abs() < 1e-9,
        "summon rate 3/s should triple wolf dps, got x{ratio}"
    );
}

#[test]
fn shaman_spells_and_viking_melee_skills_take_the_bonuses_of_their_game_tags() {
    for (class_id, skill_id, stat) in [
        ("shaman", "tectonic_boulder", "spell_projectile_damage"),
        ("viking", "zeal", "melee_damage"),
    ] {
        let dps = |custom: &[(&str, &str)]| {
            perf_with_stats(class_id, skill_id, 10, &[], custom, 1.0)
                .avg_hit_dps_max
                .unwrap_or(0.0)
        };
        let (plain, boosted) = (dps(&[]), dps(&[(stat, "100")]));
        assert!(
            plain > 0.0 && boosted > plain,
            "{skill_id} should take {stat}: {plain} -> {boosted}"
        );
    }
}

fn berserk_swing(subskills: &[(&str, u32)], zeal: u32) -> f64 {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let skill_ranks = [("berserk".to_string(), 20), ("zeal".to_string(), zeal)].into();
    let subskill_ranks = subskills
        .iter()
        .map(|(id, r)| (subskill_key("berserk", id), *r))
        .collect();
    let active_buffs = HashMap::new();
    let custom_stats = vec![CustomStat {
        stat_key: "skill_restrictions_removed".into(),
        value: "100".into(),
    }];
    let (alloc_tree, tree_socketed) = (HashSet::new(), HashMap::new());
    let (enemy, player, projectiles) = (HashMap::new(), HashMap::new(), HashMap::new());
    let (resistances, procs) = (HashMap::new(), HashMap::new());
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy,
        &player,
        &projectiles,
        &resistances,
        &procs,
    );
    deps.class_id = Some("viking");
    deps.level = 50;
    deps.main_skill_id = Some("berserk");
    compute_build_performance(&deps)
        .attack_damage
        .expect("berserk swing")
        .weapon_multiplier_max
}

#[test]
fn berserk_multiplies_its_per_stack_bonus_by_eight_stacks() {
    let per_stack = 3.5 * 20.0;
    let close = |actual: f64, expected: f64| {
        assert!((actual - expected).abs() < 1e-9, "{actual} != {expected}");
    };
    close(berserk_swing(&[], 0), 1.0 + 8.0 * per_stack / 100.0);
    // Zeal r10 adds 10 to every stack's value.
    close(
        berserk_swing(&[], 10),
        1.0 + 8.0 * (per_stack + 10.0) / 100.0,
    );
    // Berserker's Insanity r3: nine more stacks and 30 % on the stack share.
    close(
        berserk_swing(&[("berserkers_insanity", 3)], 0),
        1.0 + 17.0 * per_stack * 1.3 / 100.0,
    );
    // Insanity and Deadly Advantage both add to the stack share's skill damage.
    close(
        berserk_swing(&[("insanity", 5), ("deadly_advantage", 3)], 0),
        1.0 + 8.0 * per_stack * (1.0 + 0.4 + 1.35) / 100.0,
    );
}

// Case 204 L0x178: the storm's damage × p13.s9 (30 a rank) × 0.01, before the subtree damage.
#[test]
fn everlasting_storm_hits_for_thirty_percent_of_bone_storm_a_rank() {
    let hit = |subskills: &[(&str, u32)]| {
        perf("demonspawn", "bone_storm", 20, subskills, &[])
            .damage
            .expect("bone storm hit")
            .hit_max
    };
    let full = hit(&[]);
    assert!(full > 0, "Bone Storm hits for {full}");
    for rank in 1..=3 {
        let held = hit(&[("everlasting_storm", rank)]);
        let share = full * i64::from(30 * rank) / 100;
        assert!(
            (held - share).abs() <= 1,
            "rank {rank}: {held}, expected {share} of {full}"
        );
    }
    let devils = hit(&[("bone_devils", 3)]);
    let held = hit(&[("bone_devils", 3), ("everlasting_storm", 1)]);
    assert!(
        (held - devils * 30 / 100).abs() <= 1,
        "with Bone Devils: {held} of {devils}"
    );
}

#[test]
fn static_shock_curse_ticks_once_a_second_while_recasts_only_refresh_it() {
    let run = |subskills: &[(&str, u32)], custom: &[(&str, &str)]| {
        let perf = perf_with_stats("stormweaver", "static_shock", 20, subskills, custom, 1.0);
        let tick = perf.damage.expect("curse tick").avg_max as f64;
        let dot = perf.ailment_dps_max.unwrap_or(0.0);
        (tick, dot, perf.avg_hit_dps_max.unwrap_or(0.0))
    };
    let (tick, dot, hits) = run(&[], &[]);
    assert!(
        tick > 0.0 && (dot - tick).abs() < 1e-9,
        "{dot} vs tick {tick}"
    );
    assert_eq!(hits, 0.0, "the curse is the whole base damage");
    let (_, shorter_cooldown, _) = run(&[("uprising_charge", 5)], &[]);
    assert!((shorter_cooldown - dot).abs() < 1e-9, "{shorter_cooldown}");
    let (doubled, multicast, _) = run(&[], &[("multicast_chance", "100")]);
    // The averages are rounded, so a halved doubled average lands within a rounding step.
    assert!(
        doubled > tick && (multicast / dot - 1.0).abs() < 0.01,
        "{multicast}"
    );
    let faster = run(&[("storm_infused_vains", 5)], &[]).1 / dot;
    assert!(
        (faster - 1.0 / 0.6).abs() < 1e-9,
        "Storm Infused Vains r5: x{faster}"
    );
    let (zap_tick, zap_dot, zap) = run(&[("initial_zap", 5)], &[]);
    let zap_cdr = run(&[("initial_zap", 5), ("uprising_charge", 5)], &[]).2;
    assert_eq!(zap_tick, tick, "Initial Zap must not raise the curse");
    assert!((zap_dot - dot).abs() < 1e-9 && zap > 0.0 && zap_cdr > zap);
    // Multishock's second set adds only a zap, which deals nothing without Initial Zap.
    assert_eq!(run(&[("multishock", 5)], &[]).2, 0.0);
    assert!(run(&[("multishock", 5), ("initial_zap", 5)], &[]).2 > zap);
    let immune = perf(
        "stormweaver",
        "static_shock",
        20,
        &[],
        &[("dot_immune", true)],
    );
    assert_eq!(immune.ailment_dps_max.unwrap_or(0.0), 0.0);
}

fn dummy_hits(class_id: &str, skill_id: &str, subskills: &[(&str, u32)]) -> f64 {
    let perf = perf(class_id, skill_id, 20, subskills, &[]);
    perf.hits_per_cast.map_or(0.0, |hits| hits.1)
}

#[test]
fn a_node_that_reshapes_the_use_keeps_its_hits_with_the_partner_it_replaces() {
    type Pair<'a> = (&'a str, &'a str, &'a [(&'a str, u32)], (&'a str, u32));
    let pairs: [Pair; 6] = [
        (
            "white_mage",
            "shadow_bolt",
            &[("warlocks_might", 5)],
            ("shadow_flame", 3),
        ),
        (
            "white_mage",
            "shadow_bolt",
            &[("warlocks_might", 5)],
            ("shadows_grasp", 3),
        ),
        (
            "shaman",
            "tectonic_boulder",
            &[("boulder_momentum", 5)],
            ("stone_slinger", 3),
        ),
        (
            "marauder",
            "the_big_boom",
            &[("double_charges", 1)],
            ("crashboom", 1),
        ),
        (
            "marksman",
            "frag_grenade",
            &[("cluster_bomb", 1)],
            ("grenadier", 1),
        ),
        (
            "redneck",
            "chainsaw_slash",
            &[("sawing_momentum", 1)],
            ("gas_to_the_chainsaws", 1),
        ),
    ];
    for (class_id, skill_id, dropped, kept) in pairs {
        let alone = dummy_hits(class_id, skill_id, &[kept]);
        let both = dummy_hits(class_id, skill_id, &[dropped, &[kept]].concat());
        assert!(
            alone > 0.0 && (both - alone).abs() < 1e-9,
            "{skill_id} {dropped:?} + {kept:?}: {both}, alone {alone}"
        );
    }
    let mined = |rank| {
        let ranks = [("expanded_flames", rank), ("detonation_field", 3)];
        dummy_hits("pyromancer", "blazing_trail", &ranks)
    };
    assert_eq!([1, 2, 4, 6].map(mined), [6.0, 5.0, 4.0, 3.0]);
    let carved = dummy_hits("nomad", "sand_carver", &[("eviscerate", 1)]);
    assert!(
        carved > 1.0,
        "Eviscerate r1 keeps the weapon strike: {carved}"
    );
}

#[test]
fn entity_rate_config_scales_dps_and_player_fcr_does_not() {
    let base = perf("marksman", "gunner_drone", 10, &[], &[]);

    let mut skill_ranks = HashMap::new();
    skill_ranks.insert("gunner_drone".to_string(), 10);
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let fcr_stats = vec![CustomStat {
        stat_key: "faster_cast_rate".to_string(),
        value: "100".to_string(),
    }];
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &fcr_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some("marksman");
    deps.level = 50;
    deps.main_skill_id = Some("gunner_drone");

    let with_fcr = compute_build_performance(&deps);
    assert_eq!(
        with_fcr.avg_hit_dps_max, base.avg_hit_dps_max,
        "player FCR must not speed up the drone"
    );

    let sentry_as = vec![CustomStat {
        stat_key: "sentry_attack_speed".to_string(),
        value: "100".to_string(),
    }];
    deps.custom_stats = &sentry_as;
    let faster = compute_build_performance(&deps);
    let (Some(b), Some(f)) = (base.avg_hit_dps_max, faster.avg_hit_dps_max) else {
        panic!("expected dps");
    };
    assert!(
        (f / b - 2.0).abs() < 1e-9,
        "sentry AS +100% should double dps"
    );

    deps.custom_stats = &[];
    let doubled = entity_rates(2.0);
    deps.entity_rates = &doubled;
    let two_per_sec = compute_build_performance(&deps);
    let Some(t) = two_per_sec.avg_hit_dps_max else {
        panic!("expected dps");
    };
    assert!(
        (t / b - 2.0).abs() < 1e-9,
        "2/s base rate should double dps"
    );

    // Config rate is the flat base; "increased sentry attack speed" multiplies
    // it rather than adding to it: 2/s at +100% swings four times as often.
    deps.custom_stats = &sentry_as;
    let Some(both) = compute_build_performance(&deps).avg_hit_dps_max else {
        panic!("expected dps");
    };
    assert!(
        (both / b - 4.0).abs() < 1e-9,
        "flat 2/s x (1 + 100%) should quadruple dps, got x{}",
        both / b
    );
}

// A pinned entity rate (C.Y.C.L.O.P.S. lasers) ignores both the config knob and
// sentry attack speed, so a maxed Rapidfire buys the laser build nothing.
#[test]
fn pinned_entity_rate_ignores_config_knob_and_sentry_speed() {
    let pin: &[(&str, &str)] = &[("sentry_attack_rate_fixed", "4")];
    let plain = perf_with_stats("marksman", "gunner_drone", 10, &[], &[], 1.0);
    let pinned = perf_with_stats("marksman", "gunner_drone", 10, &[], pin, 1.0);
    let pinned_fast_knob = perf_with_stats("marksman", "gunner_drone", 10, &[], pin, 3.0);
    let pinned_hasted = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[],
        &[
            ("sentry_attack_rate_fixed", "4"),
            ("sentry_attack_speed", "100"),
        ],
        1.0,
    );

    let (Some(base), Some(p), Some(knob), Some(hasted)) = (
        plain.avg_hit_dps_max,
        pinned.avg_hit_dps_max,
        pinned_fast_knob.avg_hit_dps_max,
        pinned_hasted.avg_hit_dps_max,
    ) else {
        panic!("expected dps");
    };
    assert!(
        (p / base - 4.0).abs() < 1e-9,
        "a 4/s pin should quadruple 1/s dps, got x{}",
        p / base
    );
    assert!(
        (knob - p).abs() < 1e-9,
        "config knob must not move a pinned rate"
    );
    assert!(
        (hasted - p).abs() < 1e-9,
        "sentry attack speed must not move a pinned rate"
    );
}

// The S10 node carries the pin; without it the drone stays on the config knob.
#[test]
fn cyclops_pins_the_drone_to_four_ticks_a_second() {
    let laser: &[(&str, u32)] = &[("c_y_c_l_o_p_s", 1)];
    let at_one = perf_with_stats("marksman", "gunner_drone", 10, laser, &[], 1.0);
    let at_three = perf_with_stats("marksman", "gunner_drone", 10, laser, &[], 3.0);
    let (Some(one), Some(three)) = (at_one.avg_hit_dps_max, at_three.avg_hit_dps_max) else {
        panic!("expected dps");
    };
    assert!(
        (one - three).abs() < 1e-9,
        "C.Y.C.L.O.P.S. must pin the rate, got {one} vs {three}"
    );
}

#[allow(clippy::too_many_arguments)]
fn perf_with_stats(
    class_id: &str,
    skill_id: &str,
    rank: u32,
    subskills: &[(&str, u32)],
    custom: &[(&str, &str)],
    entity_rate: f64,
) -> BuildPerformance {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let mut skill_ranks = HashMap::new();
    skill_ranks.insert(skill_id.to_string(), rank);
    let subskill_ranks: HashMap<String, u32> = subskills
        .iter()
        .map(|(id, r)| (subskill_key(skill_id, id), *r))
        .collect();
    let active_buffs = HashMap::new();
    let mut custom_stats: Vec<CustomStat> = custom
        .iter()
        .map(|(k, v)| CustomStat {
            stat_key: k.to_string(),
            value: v.to_string(),
        })
        .collect();
    // Isolate numerical formulas from the equipment needed to cast a skill.
    custom_stats.push(CustomStat {
        stat_key: "skill_restrictions_removed".into(),
        value: "100".into(),
    });
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some(class_id);
    deps.level = 50;
    deps.main_skill_id = Some(skill_id);
    let rates = entity_rates(entity_rate);
    deps.entity_rates = &rates;
    compute_build_performance(&deps)
}

#[test]
fn crushing_blow_stacks_follow_the_main_skill_contacts_and_skip_elemental_hits() {
    let chance = [("crushing_blow_chance", "100")];
    let plain = perf_with_stats("viking", "zeal", 10, &[], &[], 1.0);
    let crushed = perf_with_stats("viking", "zeal", 10, &[], &chance, 1.0);
    let contacts = crushed
        .calculation()
        .iter()
        .find(|step| step.label() == "Proc trigger contacts per second")
        .unwrap()
        .value();
    let stacks = crushed.stats["crushing_blow_stacks"];
    let expected = super::super::stats::crushing_blow_expected_stacks(contacts.1, 100.0, 5.0);
    assert!(stacks.1 > 0.0 && (stacks.1 - expected).abs() < 1e-9);
    assert!((crushed.stats["crushing_blow_armor_break"].1 - stacks.1 * 10.0).abs() < 1e-9);
    assert!(crushed.avg_hit_dps_max.unwrap() > plain.avg_hit_dps_max.unwrap());

    let fire = perf_with_stats("pyromancer", "fireball", 10, &[], &[], 1.0);
    let fire_crushed = perf_with_stats("pyromancer", "fireball", 10, &[], &chance, 1.0);
    assert!(fire_crushed.stats["crushing_blow_armor_break"].1 > 0.0);
    assert_eq!(fire_crushed.avg_hit_dps_max, fire.avg_hit_dps_max);
}

// Multicast re-casts a spell; sentries, summons and guardians are spawned, not
// multicast, so the stat must not reach their damage.
#[test]
fn multicast_skips_entity_skills() {
    let drone = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[],
        &[("multicast_chance", "50")],
        1.0,
    );
    let d = drone.damage.as_ref().expect("drone damage");
    assert_eq!(
        d.multicast_chance_pct, 0.0,
        "a Sentry skill must not multicast"
    );

    let spell = perf_with_stats(
        "pyromancer",
        "fireball",
        10,
        &[],
        &[("multicast_chance", "50")],
        1.0,
    );
    assert_eq!(
        spell
            .damage
            .as_ref()
            .expect("fireball damage")
            .multicast_chance_pct,
        50.0,
        "a plain Spell still multicasts"
    );
}

// Burning Shot is a 4%/rank on-hit proc. A lone caster burns the target 4% of
// the time; a swarm of drones lands enough hits to keep it burning.
#[test]
fn ailment_uptime_grows_with_the_number_of_entities() {
    let lone = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[("burning_shot", 1)],
        &[],
        1.0,
    );
    let swarm = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[("burning_shot", 1), ("multitude", 8)],
        &[],
        1.0,
    );
    let (Some(one), Some(many)) = (lone.ailment_dps_max, swarm.ailment_dps_max) else {
        panic!("expected burning dps");
    };
    assert!(
        many / one > 5.0,
        "17 drones should keep the burn up far longer than one, got x{}",
        many / one
    );
}

// "+X to Sentry Skills" must show up in the displayed rank too, not just
// silently in the damage math.
#[test]
fn sentry_skills_bonus_lands_in_rank_bonuses() {
    let plus = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[],
        &[("sentry_skills", "5")],
        1.0,
    );
    assert_eq!(
        plus.rank_bonuses.get("gunner drone").copied(),
        Some((5.0, 5.0)),
        "sentry_skills should appear in the skill's rank bonus"
    );
}

// "+X to Explosion Skills" was dead before affix-tags.json: explosion is a tag,
// never a damage type, so the element path could not see it.
#[test]
fn explosion_skills_bonus_reaches_an_explosion_tagged_skill() {
    let plus = perf_with_stats(
        "pyromancer",
        "volcano",
        10,
        &[],
        &[("explosion_skills", "4")],
        1.0,
    );
    assert_eq!(
        plus.rank_bonuses.get("volcano").copied(),
        Some((4.0, 4.0)),
        "explosion_skills should raise an Explosion-tagged skill"
    );
    assert_eq!(
        plus.rank_bonuses.get("fire enchant").copied(),
        Some((0.0, 0.0)),
        "a skill without the Explosion tag must not pick it up"
    );
}

// Orange Grayon (satanic charm): implicit sentry AS / damage / skills /
// amount. The whole chain item -> stats -> entity branch must move the DPS.
#[test]
fn sentry_charm_implicits_raise_drone_dps() {
    let base = perf_with_stats("marksman", "gunner_drone", 10, &[], &[], 1.0);

    let allocated = HashMap::new();
    let mut inventory: Inventory = HashMap::new();
    inventory.insert(
        "charm_1".to_string(),
        EquippedItem {
            base_id: "charm_satanic_orange_grayon".to_string(),
            ..Default::default()
        },
    );
    let mut skill_ranks = HashMap::new();
    skill_ranks.insert("gunner_drone".to_string(), 10);
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some("marksman");
    deps.level = 100;
    deps.main_skill_id = Some("gunner_drone");
    let with_charm = compute_build_performance(&deps);

    let (Some(b), Some(f)) = (base.avg_hit_dps_max, with_charm.avg_hit_dps_max) else {
        panic!("expected dps");
    };
    // AS +25%, damage +45% additive, +8 sentry skills (rank 18), +2% amount:
    // every one of them must push the number up.
    assert!(
        f / b > 1.5,
        "sentry charm implicits should visibly raise dps, got x{}",
        f / b
    );
}

// "+X to Sentry Skills" raises the rank of Sentry-tagged skills, exactly
// like projectile_skills does for Projectile.
#[test]
fn sentry_skills_rank_bonus_raises_drone_damage() {
    let base = perf_with_stats("marksman", "gunner_drone", 10, &[], &[], 1.0);
    let plus = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[],
        &[("sentry_skills", "5")],
        1.0,
    );
    let rank15 = perf_with_stats("marksman", "gunner_drone", 15, &[], &[], 1.0);
    assert!(
        plus.avg_hit_dps_max > base.avg_hit_dps_max,
        "+5 sentry skills must raise dps"
    );
    assert_eq!(
        plus.avg_hit_dps_max, rank15.avg_hit_dps_max,
        "rank 10 with +5 sentry skills should hit like allocated rank 15"
    );
}

// Tree/gear "+Maximum Summon Amount" is a summon stat; sentries count only
// their own sentry_max_amount.
#[test]
fn gear_summon_amount_does_not_multiply_sentry_dps() {
    let base = perf_with_stats("marksman", "gunner_drone", 10, &[], &[], 1.0);
    let with_gear = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[],
        &[("summon_max_amount", "5")],
        1.0,
    );
    assert_eq!(
        base.avg_hit_dps_max, with_gear.avg_hit_dps_max,
        "summon amount must not scale a sentry"
    );
}

// data/subskill-tags.json: Nanodrones adds the Explosion tag to Gunner Drone,
// so explosion_damage starts counting only once the node is taken.
#[test]
fn subskill_tag_change_enables_archetype_damage() {
    let plain = perf_with_stats("marksman", "gunner_drone", 10, &[], &[], 1.0);
    let plain_stat = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[],
        &[("explosion_damage", "40")],
        1.0,
    );
    assert_eq!(
        plain.avg_hit_dps_max, plain_stat.avg_hit_dps_max,
        "without Nanodrones the drone is not an Explosion skill"
    );

    let node = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[("nanodrones", 1)],
        &[],
        1.0,
    );
    let node_stat = perf_with_stats(
        "marksman",
        "gunner_drone",
        10,
        &[("nanodrones", 1)],
        &[("explosion_damage", "40")],
        1.0,
    );
    let (Some(b), Some(f)) = (node.avg_hit_dps_max, node_stat.avg_hit_dps_max) else {
        panic!("expected dps");
    };
    // Nanodrones' own +15 % is the skill's LSSD, a separate x(1 + LSSD)
    // factor (dps_cards), so explosion_damage alone fills the additive pool:
    // (100+40)/100, up to the integer floors of the small rank-10 drone hit.
    assert!(
        (f / b - 140.0 / 100.0).abs() < 0.01,
        "with Nanodrones explosion_damage 40% should join the additive pool, got x{}",
        f / b
    );
}

// data/subskill-tags.json: Ancient Device turns Death from Above into a
// Sentry, so its DPS switches to the entity rate.
#[test]
fn subskill_tag_change_switches_skill_to_entity_rate() {
    let no_node_1 = perf_with_stats("amazon", "death_from_above", 10, &[], &[], 1.0);
    let no_node_3 = perf_with_stats("amazon", "death_from_above", 10, &[], &[], 3.0);
    assert_eq!(
        no_node_1.avg_hit_dps_max, no_node_3.avg_hit_dps_max,
        "without Ancient Device the entity rate must not matter"
    );

    let node_1 = perf_with_stats(
        "amazon",
        "death_from_above",
        10,
        &[("ancient_device", 1)],
        &[],
        1.0,
    );
    let node_3 = perf_with_stats(
        "amazon",
        "death_from_above",
        10,
        &[("ancient_device", 1)],
        &[],
        3.0,
    );
    let (Some(b), Some(f)) = (node_1.avg_hit_dps_max, node_3.avg_hit_dps_max) else {
        panic!("expected dps");
    };
    assert!(
        (f / b - 3.0).abs() < 1e-9,
        "as a Sentry the skill should scale with entity rate, got x{}",
        f / b
    );
}

// marksman:gunner_drone "Rapidfire" is the drone's own rate of fire
// (sentry_attack_speed 20/rank), not player FCR.
#[test]
fn rapidfire_scales_the_drone_rate() {
    let base = perf("marksman", "gunner_drone", 10, &[], &[]);
    let fast = perf("marksman", "gunner_drone", 10, &[("rapidfire", 4)], &[]);
    let (Some(b), Some(f)) = (base.avg_hit_dps_max, fast.avg_hit_dps_max) else {
        panic!("expected dps for gunner_drone");
    };
    assert!(
        (f / b - 1.8).abs() < 1e-9,
        "rank 4 rapidfire = +80% drone rate, got x{}",
        f / b
    );
}

// demonspawn:spinal_tap#11 "Blood and Gore" grants execute_below 2.5/rank.
#[test]
fn execute_below_from_the_subtree_raises_combined_dps() {
    let with_exec = perf(
        "demonspawn",
        "spinal_tap",
        10,
        &[("blood_and_gore", 4)],
        &[],
    );
    let on_boss = perf(
        "demonspawn",
        "spinal_tap",
        10,
        &[("blood_and_gore", 4)],
        &[("is_boss", true)],
    );
    let (Some(normal), Some(boss)) = (with_exec.combined_dps_max, on_boss.combined_dps_max) else {
        panic!("expected combined dps for spinal_tap");
    };
    // rank 4 -> execute_below 10% -> 1 / (1 - 0.10)
    assert!(
        (normal / boss - 1.0 / 0.9).abs() < 1e-9,
        "execute multiplier missing: {normal} vs {boss}"
    );
}

// samurai:explosive_kunai is thrown at weapon attack speed, not cast rate.
#[test]
fn attack_speed_skill_rates_off_attacks_per_second() {
    let p = perf("samurai", "explosive_kunai", 20, &[], &[]);
    let damage = p.damage.as_ref().expect("kunai damage");
    let dps = p.hit_dps_max.expect("kunai hit dps");
    // 1.5 base attack speed from game-config, no IAS on a bare build; the use
    // animation allows 60 / (ceil(72 / 1.5) + 1) = 60/49 throws/s (METODA 37),
    // and a kunai aimed through the dummy lands 2 hits (dps_cards).
    assert!(
        (dps - damage.final_max as f64 * 60.0 / 49.0 * 2.0).abs() < 1e-6,
        "expected hit dps at 60/49 throws/s × 2 hits, got {dps}"
    );
}

#[test]
fn scorching_whip_deals_spell_damage_at_every_learned_rank() {
    for rank in 1..=20 {
        let p = perf("exo", "scorching_whip", rank, &[], &[]);
        let damage = p.damage.as_ref().expect("Scorching Whip damage");
        assert!(damage.final_min > 0, "rank {rank}");
        // LoadTalentDamage V1 = 5 + 10·L (game natives).
        assert!((damage.base_min - (5.0 + 10.0 * rank as f64)).abs() < 1e-9);
        assert!(
            p.attack_damage.is_none(),
            "the whip has no weapon damage component"
        );
        assert!(p.hit_dps_min.is_some_and(|dps| dps > 0.0), "rank {rank}");
        assert_eq!(
            p.skill_costs["scorching_whip"].cast_rate_min,
            Some(60.0 / 49.0)
        );
    }
    let unlearned = perf("exo", "scorching_whip", 0, &[], &[]);
    assert!(unlearned.damage.is_none());
    assert!(unlearned.hit_dps_min.is_none());
}

#[test]
fn scorching_whip_rate_and_dps_scale_with_attack_speed_not_cast_rate() {
    let base = perf("exo", "scorching_whip", 20, &[], &[]);
    let base_dps = base.hit_dps_max.expect("Scorching Whip DPS");
    let base_mana = base.skill_costs["scorching_whip"].mana_per_sec_max.unwrap();
    // 1.5 APS + 0.75 × 100% IAS = 2.25; the use animation turns speeds 1.5 and
    // 2.25 into 60/49 and 60/33 uses/s (×49/33). FCR does not touch attack skills.
    for (stat, multiplier) in [
        ("increased_attack_speed", 49.0 / 33.0),
        ("faster_cast_rate", 1.0),
    ] {
        let fast = perf_with_stats("exo", "scorching_whip", 20, &[], &[(stat, "100")], 1.0);
        assert_eq!(
            fast.damage.as_ref().unwrap().final_max,
            base.damage.as_ref().unwrap().final_max
        );
        assert!(
            (fast.hit_dps_max.unwrap() - base_dps * multiplier).abs() < 1e-9,
            "{stat}"
        );
        let cost = &fast.skill_costs["scorching_whip"];
        assert!(
            (cost.cast_rate_max.unwrap() - 60.0 / 49.0 * multiplier).abs() < 1e-9,
            "{stat}"
        );
        assert!(
            (cost.mana_per_sec_max.unwrap() - base_mana * multiplier).abs() < 1e-9,
            "{stat}"
        );
    }
}

#[test]
fn scorching_whip_uses_equipped_weapon_speed_and_its_subtree_bonus() {
    use crate::calc::commands::{calc_build_performance, BuildPerformanceInput};

    for (weapon, base_rate) in [
        ("base_spell_gnarled_staff", 1.25),
        ("base_sword_scimitar", 1.8),
    ] {
        for (chosen_rank, multiplier) in [(0, 1.0), (5, 1.5)] {
            let input = BuildPerformanceInput {
                class_id: Some("exo".into()),
                level: 100,
                main_skill_id: Some("scorching_whip".into()),
                skill_ranks: HashMap::from([("scorching_whip".into(), 20)]),
                subskill_ranks: HashMap::from([(
                    "scorching_whip:sun_gods_chosen".into(),
                    chosen_rank,
                )]),
                inventory: Inventory::from([(
                    "weapon".into(),
                    EquippedItem {
                        base_id: weapon.into(),
                        ..Default::default()
                    },
                )]),
                ..Default::default()
            };
            let p = calc_build_performance(input);
            let rate = crate::calc::skills::animation_lock_rate(base_rate * multiplier);
            let dps = p.hit_dps_max.expect("Scorching Whip DPS");
            assert!(
                (dps - p.damage.as_ref().unwrap().final_max as f64 * rate).abs() < 1e-9,
                "{weapon}, chosen {chosen_rank}"
            );
            assert_eq!(p.skill_costs["scorching_whip"].cast_rate_max, Some(rate));
        }
    }
}

// demon_slayer:demons_calling#6 inflicts burning and boosts its damage.
#[test]
fn ailment_dps_adds_on_top_of_hit_dps() {
    let plain = perf("demon_slayer", "demons_calling", 10, &[], &[]);
    let burning = perf(
        "demon_slayer",
        "demons_calling",
        10,
        &[("the_fiery_layer_of_hell", 5)],
        &[],
    );
    assert_eq!(plain.ailment_dps_max, None);
    let Some(ailment) = burning.ailment_dps_max else {
        panic!("expected burning dps once the subtree applies burning");
    };
    assert!(ailment > 0.0);
    let combined = burning.combined_dps_max.expect("combined dps");
    let hit = burning.avg_hit_dps_max.expect("hit dps");
    assert!(
        (combined - (hit + burning.proc_dps_max + ailment)).abs() < 1e-6,
        "combined dps must carry the ailment term",
    );
}

#[test]
fn asphyxiating_touch_keeps_ailments_but_suppresses_direct_damage() {
    let baseline = perf(
        "demon_slayer",
        "demons_calling",
        10,
        &[("the_fiery_layer_of_hell", 5)],
        &[],
    );
    let baseline_ailment = baseline.ailment_dps_max.expect("baseline burning");
    for node_id in [312, 1736] {
        let allocated = HashMap::new();
        let inventory = HashMap::new();
        let skill_ranks = HashMap::from([("demons_calling".to_string(), 10)]);
        let subskill_ranks =
            HashMap::from([(subskill_key("demons_calling", "the_fiery_layer_of_hell"), 5)]);
        let active_buffs = HashMap::new();
        let custom_stats = Vec::new();
        let tree_nodes = HashSet::from([node_id]);
        let tree_socketed = HashMap::new();
        let enemy_conditions = HashMap::new();
        let player_conditions = HashMap::new();
        let skill_projectiles = HashMap::new();
        let enemy_resistances = HashMap::new();
        let proc_toggles = HashMap::new();
        let mut deps = empty_deps(
            &allocated,
            &inventory,
            &skill_ranks,
            &subskill_ranks,
            &active_buffs,
            &custom_stats,
            &tree_nodes,
            &tree_socketed,
            &enemy_conditions,
            &player_conditions,
            &skill_projectiles,
            &enemy_resistances,
            &proc_toggles,
        );
        deps.class_id = Some("demon_slayer");
        deps.level = 50;
        deps.main_skill_id = Some("demons_calling");
        let result = compute_build_performance(&deps);
        assert_eq!(result.avg_hit_dps_max, Some(0.0), "node {node_id}");
        assert_eq!(result.hit_dps_max, Some(0.0), "node {node_id}");
        assert_eq!(result.proc_dps_max, 0.0, "node {node_id}");
        assert!(result.damage.is_some() || result.attack_damage.is_some());
        if let Some(damage) = &result.damage {
            assert_eq!(damage.final_max, 0, "node {node_id}");
            assert_eq!(damage.avg_max, 0, "node {node_id}");
        }
        if let Some(damage) = &result.attack_damage {
            assert_eq!(damage.combined_hit_max, 0, "node {node_id}");
            assert_eq!(damage.combined_avg_max, 0, "node {node_id}");
        }
        let ailment = result.ailment_dps_max.expect("burning still deals damage");
        assert!(ailment > baseline_ailment, "node {node_id}");
        assert_eq!(result.combined_dps_max, Some(ailment), "node {node_id}");
    }
}

// LoadAuraScorching L0x37-L0x38 + PC00Skills case 18: each pulse burns for its hit x 10 %/rank a second.
#[test]
fn burn_them_all_burns_for_its_share_of_the_pulse() {
    for rank in 1..=5 {
        let p = perf(
            "pyromancer",
            "scorching_aura",
            20,
            &[("burn_them_all", rank)],
            &[],
        );
        let hit = p.damage.as_ref().expect("Scorching Aura damage").raw_hit.1;
        let burning = p.ailment_dps_max.expect("Burn Them All inflicts burning");
        let expected = hit * 0.1 * rank as f64;
        assert!(
            (burning - expected).abs() < 1e-6,
            "rank {rank}: {burning} vs {expected}"
        );
    }
}

// "Heat Combustion" has no share of the hit of its own: Breath of Fire's burn is what ticks.
#[test]
fn a_state_without_an_amount_adds_no_damage_over_time() {
    let plain = perf("pyromancer", "breath_of_fire", 10, &[], &[]);
    let burning = perf(
        "pyromancer",
        "breath_of_fire",
        10,
        &[("heat_combustion", 5)],
        &[],
    );
    assert!(plain.ailment_dps_max.is_some());
    assert_eq!(plain.ailment_dps_max, burning.ailment_dps_max);
}

// Subtree multicast must work regardless of the Spell tag: multicast_chance is
// not skillScoped, so odins_fury's 15/rank lands shared and dies at the gate.
#[test]
fn verify_subtree_multicast_reaches_non_spell_odins_fury() {
    let p = perf("viking", "odins_fury", 10, &[("echo_of_duality", 2)], &[]);
    let d = p.damage.expect("odins_fury breakdown");
    assert_eq!(
        d.multicast_chance_pct, 30.0,
        "echo_of_duality rank 2 (2 x 15%) must multicast a non-Spell skill"
    );
}

// On a Spell skill the shared routing works, but the value must count exactly
// once, not shared+scoped twice. fireball:multicast 10/rank -> 50% at rank 5.
#[test]
fn verify_spell_subtree_multicast_counted_once_on_fireball() {
    let p = perf("pyromancer", "fireball", 10, &[("multicast", 5)], &[]);
    let d = p.damage.expect("fireball breakdown");
    assert_eq!(d.multicast_chance_pct, 50.0);
}

// lightning_break is skillScoped, so a subtree value once never reached the hit.
// weakening_charge 30/rank -> 150% at rank 5, only when the enemy toggle is on.
#[test]
fn verify_subtree_lightning_break_reaches_build_hit() {
    let off = perf(
        "stormweaver",
        "charged_bolts",
        10,
        &[("weakening_charge", 5)],
        &[],
    );
    let on = perf(
        "stormweaver",
        "charged_bolts",
        10,
        &[("weakening_charge", 5)],
        &[("lightning_break", true)],
    );
    let h_off = off.damage.expect("breakdown off").hit_max as f64;
    let h_on = on.damage.expect("breakdown on").hit_max as f64;
    assert!(
        (h_on / h_off - 2.5).abs() < 0.02,
        "150% lightning break should scale the hit 2.5x: {h_off} -> {h_on}"
    );
}

#[test]
fn critical_break_node_reaches_real_skill_dps_only_with_matching_break() {
    let calculate = |nodes: &[u32], active: bool| {
        perf_with_tree(
            "stormweaver",
            "charged_bolts",
            20,
            &[("weakening_charge", 5)],
            &[("lightning_break", active)],
            nodes,
        )
    };
    let base = calculate(&[], true);
    let critical = calculate(&[1824], true);
    let plain = base.damage.as_ref().unwrap();
    let changed = critical.damage.as_ref().unwrap();
    assert_eq!(plain.hit_max, changed.hit_max);
    // 150% Break: (1 + 1.5 × (1 + .15 × .25)) / (1 + 1.5).
    let expected_ratio = 1.0225;
    assert!((changed.avg_max as f64 - plain.avg_max as f64 * expected_ratio).abs() < 2.0);
    assert!(critical.avg_hit_dps_max.unwrap() > base.avg_hit_dps_max.unwrap());
    assert_eq!(
        calculate(&[1824], false).avg_hit_dps_max,
        calculate(&[], false).avg_hit_dps_max
    );
    assert_eq!(
        calculate(&[1782], true).avg_hit_dps_max,
        base.avg_hit_dps_max
    );
    for node in [704, 705, 706, 707, 708, 709, 1972, 1973, 2090] {
        let combined = calculate(&[node, 1824], true);
        let damage = combined.damage.as_ref().unwrap();
        assert_eq!(damage.elemental_break_pct, 5.0);
        // (1 + .05 universal + 1.5 typed × (1 + .15 × .25)) / 2.5 baseline.
        assert!((damage.avg_max as f64 - plain.avg_max as f64 * 1.0425).abs() < 2.0);
        assert!((damage.hit_max as f64 - plain.hit_max as f64 * 1.02).abs() < 2.0);
        assert_eq!(combined.hits_per_cast, base.hits_per_cast);
        assert!(combined.avg_hit_dps_max.unwrap() > critical.avg_hit_dps_max.unwrap());
    }
}

#[test]
fn elemental_break_uses_the_owning_skills_damage_types_even_for_hybrid_spells() {
    let base = perf_with_tree("samurai", "blade_barrier", 20, &[], &[], &[]);
    let plain = base.damage.as_ref().unwrap();
    for node in [522, 550] {
        let on_hit = perf_with_tree("samurai", "blade_barrier", 20, &[], &[], &[node]);
        let changed = on_hit.damage.as_ref().unwrap();
        assert_eq!(changed.elemental_break_pct, 20.0);
        assert!((changed.hit_max as f64 - plain.hit_max as f64 * 1.2).abs() < 2.0);
        assert_eq!(
            on_hit.attack_damage.as_ref().unwrap().physical_hit_max,
            base.attack_damage.as_ref().unwrap().physical_hit_max,
        );
        let fireball = perf_with_tree("pyromancer", "fireball", 20, &[], &[], &[node]);
        assert_eq!(fireball.damage.unwrap().elemental_break_pct, 0.0);
    }
    let spell_node = perf_with_tree("samurai", "blade_barrier", 20, &[], &[], &[704]);
    assert_eq!(spell_node.damage.unwrap().elemental_break_pct, 0.0);
    let fireball = perf_with_tree("pyromancer", "fireball", 20, &[], &[], &[704]);
    assert_eq!(fireball.damage.unwrap().elemental_break_pct, 5.0);
}

#[test]
fn incarnation_leap_nodes_reach_confirmed_skills_without_affecting_other_movement() {
    let recipients = [
        ("amazon", "leaping_ambush"),
        ("amazon", "storm_dash"),
        ("demon_slayer", "fast_slices"),
        ("illusionist", "link_of_sand"),
        ("jotunn", "freezing_leap"),
        ("marauder", "crazy_grapple"),
        ("marksman", "vault"),
        ("paladin", "ball_lightning"),
        ("pirate", "grenade_jump"),
        ("prophet", "leaping_charge"),
    ];
    for (class, id) in recipients {
        let skill = data::get_skills_by_class(class)
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        assert!(
            skill
                .tags
                .as_deref()
                .unwrap_or_default()
                .iter()
                .any(|tag| tag == "Leap"),
            "{class}/{id}"
        );
    }

    // The direct elemental spells exercise both flat and percentage nodes.
    // Link of Sand has no direct damage; its tag must not manufacture a hit.
    // Grenade Jump lands no hit on a dummy 160 px away (dps_cards), so it has
    // no DPS for the nodes to raise.
    for (class, id) in [
        ("amazon", "leaping_ambush"),
        ("amazon", "storm_dash"),
        ("jotunn", "freezing_leap"),
        ("marauder", "crazy_grapple"),
        ("paladin", "ball_lightning"),
    ] {
        let base = perf(class, id, 20, &[], &[]);
        for node in [1887, 1888, 1889, 1891, 1966, 1967, 1968, 1969, 1890, 1970] {
            let changed = perf_with_tree(class, id, 20, &[], &[], &[node]);
            assert!(
                changed.damage.as_ref().unwrap().hit_max > base.damage.as_ref().unwrap().hit_max,
                "{id}, node {node}: hit"
            );
            assert!(
                changed.avg_hit_dps_max.unwrap() > base.avg_hit_dps_max.unwrap(),
                "{id}, node {node}: DPS"
            );
            assert_eq!(changed.hits_per_cast, base.hits_per_cast);
        }
    }
    for (class, id) in [
        ("pyromancer", "fireball"),
        ("pyromancer", "phoenix_flight"),
        ("illusionist", "link_of_sand"),
        ("illusionist", "dimensional_displacement"),
    ] {
        let base = perf(class, id, 20, &[], &[]);
        let changed = perf_with_tree(class, id, 20, &[], &[], &[1887, 1890]);
        assert_eq!(changed.avg_hit_dps_max, base.avg_hit_dps_max, "{id}");
    }
    // Arena Master changes Crazy Grapple's movement, but the game calculates
    // its damage from the same Leap-tagged talent before applying the variant.
    let arena_ranks = HashMap::from([(subskill_key("crazy_grapple", "arena_master"), 3)]);
    let grapple = data::get_skills_by_class("marauder")
        .iter()
        .find(|skill| skill.id == "crazy_grapple")
        .unwrap();
    let tags = super::super::subskill::effective_skill_tags(
        "crazy_grapple",
        grapple.tags.as_deref().unwrap(),
        &arena_ranks,
    );
    assert!(!tags.iter().any(|tag| tag == "Movement"));
    assert!(tags.iter().any(|tag| tag == "Leap"));
    let arena = perf("marauder", "crazy_grapple", 20, &[("arena_master", 3)], &[]);
    for node in [1887, 1890] {
        let changed = perf_with_tree(
            "marauder",
            "crazy_grapple",
            20,
            &[("arena_master", 3)],
            &[],
            &[node],
        );
        assert!(
            changed.damage.as_ref().unwrap().hit_max > arena.damage.as_ref().unwrap().hit_max,
            "Arena Master, Leap node {node}"
        );
        assert_eq!(changed.hits_per_cast, arena.hits_per_cast);
    }

    // The physical weapon-coefficient branch does not consume the flat pool.
    for (class, id) in [
        ("demon_slayer", "fast_slices"),
        ("marksman", "vault"),
        ("prophet", "leaping_charge"),
    ] {
        let base = perf(class, id, 20, &[], &[]);
        let changed = perf_with_tree(class, id, 20, &[], &[], &[1887]);
        assert_eq!(
            changed.attack_damage.as_ref().unwrap().physical_hit_max,
            base.attack_damage.as_ref().unwrap().physical_hit_max,
            "{id}"
        );
        assert_eq!(changed.avg_hit_dps_max, base.avg_hit_dps_max, "{id}");
        let percent = perf_with_tree(class, id, 20, &[], &[], &[1890]);
        assert!(
            percent.attack_damage.as_ref().unwrap().physical_hit_max
                > base.attack_damage.as_ref().unwrap().physical_hit_max,
            "{id}: percentage bonus"
        );
    }
}

// Gutting Frenzy's Strength term is critical damage on its own ripple (PC21 case 837),
// never damage on the swing.
#[test]
fn gutting_frenzy_leaves_the_swing_alone() {
    let swing = |subskills: &[(&str, u32)]| {
        perf("butcher", "brutalizing_slash", 10, subskills, &[])
            .attack_damage
            .expect("attack breakdown")
            .combined_avg_max
    };
    assert_eq!(swing(&[("gutting_frenzy", 3)]), swing(&[]));
}

#[test]
fn empty_build_produces_no_damage_no_proc() {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let skill_ranks = HashMap::new();
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();
    let deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    let perf = compute_build_performance(&deps);
    assert!(perf.damage.is_none());
    assert_eq!(perf.proc_dps_min, 0.0);
    assert_eq!(perf.proc_dps_max, 0.0);
    assert_eq!(perf.hit_dps_min, None);
    assert_eq!(perf.combined_dps_min, None);
    assert_eq!(perf.active_skill_name, None);
    assert!(!perf.stats.is_empty(), "default base stats should populate");
}

#[test]
fn class_with_active_skill_produces_damage() {
    // This empty-inventory smoke test needs a skill without a weapon requirement.
    // HashMap order could previously choose Buckshot and correctly reject its cast.
    let class_id = "pyromancer";
    let skill_id = "fireball";

    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let mut skill_ranks = HashMap::new();
    skill_ranks.insert(skill_id.to_string(), 10_u32);
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();

    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some(class_id);
    deps.level = 50;
    deps.main_skill_id = Some(skill_id);

    let perf = compute_build_performance(&deps);
    assert!(
        perf.damage.is_some(),
        "expected damage breakdown for active skill '{skill_id}'"
    );
    assert!(perf.active_skill_name.is_some());
}

#[test]
fn active_skill_without_rank_yields_no_damage() {
    let pick = data::data()
        .skills_by_class
        .iter()
        .find_map(|(cid, skills)| {
            skills.iter().find_map(|s| {
                if s.kind != SkillKind::Active {
                    return None;
                }
                if s.damage_formula.is_none() && s.damage_per_rank.is_none() {
                    return None;
                }
                Some((cid.clone(), s.id.clone()))
            })
        });
    let Some((class_id, skill_id)) = pick else {
        eprintln!("no active skill; skipping");
        return;
    };

    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let skill_ranks: HashMap<String, u32> = HashMap::new();
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles = HashMap::new();

    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some(&class_id);
    deps.main_skill_id = Some(&skill_id);

    let perf = compute_build_performance(&deps);
    assert!(perf.damage.is_none());
    assert!(perf.hit_dps_min.is_none());
}

// Item-granted procs (charms like The Eye): flat typed damage per rank on
// an internal cooldown, gated by a `granted:{id}` proc toggle.
#[test]
fn item_granted_proc_damage_adds_proc_dps() {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let skill_ranks = HashMap::new();
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let proc_toggles: HashMap<String, bool> = [("granted:the_eye".to_string(), true)]
        .into_iter()
        .collect();
    let granted_ranks: HashMap<String, Ranged> = [("the eye".to_string(), (10.0, 20.0))]
        .into_iter()
        .collect();

    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.granted_skill_ranks = Some(&granted_ranks);

    let perf = compute_build_performance(&deps);
    // The Eye: 19.5 a rank × (1 + 62% a rank + 8.75% for the one point of intelligence),
    // rounded up, every max(procCooldown 0.25, ICD 1.5) = 1.5s.
    let hit = |rank: f64| (19.5 * rank * (1.0 + 0.62 * rank + 0.0875)).ceil();
    let expected_min = hit(10.0) / 1.5;
    let expected_max = hit(20.0) / 1.5;
    assert!(
        (perf.proc_dps_min - expected_min).abs() < 1e-6,
        "proc_dps_min = {}, expected {expected_min}",
        perf.proc_dps_min
    );
    assert!(
        (perf.proc_dps_max - expected_max).abs() < 1e-6,
        "proc_dps_max = {}, expected {expected_max}",
        perf.proc_dps_max
    );

    let toggles_off: HashMap<String, bool> = HashMap::new();
    deps.proc_toggles = &toggles_off;
    let perf_off = compute_build_performance(&deps);
    assert_eq!(perf_off.proc_dps_min, 0.0);
    assert_eq!(perf_off.proc_dps_max, 0.0);

    let asphyxiating = HashSet::from([312]);
    deps.allocated_tree_nodes = &asphyxiating;
    deps.proc_toggles = &proc_toggles;
    let ailments_only = compute_build_performance(&deps);
    assert_eq!(ailments_only.proc_dps_min, 0.0);
    assert_eq!(ailments_only.proc_dps_max, 0.0);
    assert_eq!(ailments_only.combined_dps_min, None);
    assert_eq!(ailments_only.combined_dps_max, None);
}

#[test]
fn amplified_magic_speeds_mana_orb_pulses_not_cast_speed() {
    let base = perf_with_stats("white_mage", "mana_orb", 10, &[], &[], 1.0);
    let amplified = perf_with_stats(
        "white_mage",
        "mana_orb",
        10,
        &[("amplified_magic", 5)],
        &[],
        1.0,
    );
    let fcr = |p: &BuildPerformance| p.stats.get("faster_cast_rate").copied();
    assert_eq!(
        fcr(&amplified),
        fcr(&base),
        "Amplified Magic is not cast speed"
    );
    // Pulse every 1 s × (1 - 50%), 31 Steps apart: 9 pulses per orb instead of 5.
    let hits = |p: &BuildPerformance| p.hits_per_cast.map(|h| h.1);
    assert_eq!(hits(&amplified), hits(&base).map(|h| h * 9.0 / 5.0));
}

#[test]
fn orb_of_frost_rate_follows_cooldown_and_skill_haste() {
    let base = perf_with_stats("jotunn", "orb_of_frost", 10, &[], &[], 1.0);
    let with_fcr = perf_with_stats(
        "jotunn",
        "orb_of_frost",
        10,
        &[],
        &[("faster_cast_rate", "100")],
        1.0,
    );
    let with_haste = perf_with_stats(
        "jotunn",
        "orb_of_frost",
        10,
        &[],
        &[("skill_haste", "75")],
        1.0,
    );

    let (Some(base_dps), Some(fcr_dps), Some(haste_dps), Some(hit)) = (
        base.avg_hit_dps_max,
        with_fcr.avg_hit_dps_max,
        with_haste.avg_hit_dps_max,
        base.damage.as_ref().map(|d| d.avg_max as f64),
    ) else {
        panic!("expected dps for orb_of_frost");
    };

    // DPS = hit × hits on the dummy per cast (dps_cards hit model) × casts/s.
    let hits = base.hits_per_cast.map_or(1.0, |h| h.1);
    assert!(
        (base_dps / (hit * hits) - 1.0 / 1.75).abs() < 1e-9,
        "base rate should be one cast per 1.75 s cooldown, got {}",
        base_dps / (hit * hits)
    );
    assert_eq!(fcr_dps, base_dps, "faster cast rate must not touch the orb");
    assert!(
        (haste_dps / base_dps - 1.375).abs() < 1e-9,
        "75 skill haste gives 1 + 75 × 0.005 = 1.375x, got x{}",
        haste_dps / base_dps
    );

    let tundra = perf_with_stats(
        "jotunn",
        "orb_of_frost",
        10,
        &[("timeless_tundra", 5)],
        &[],
        1.0,
    );
    let Some(tundra_dps) = tundra.avg_hit_dps_max else {
        panic!("expected dps for orb_of_frost");
    };
    assert!(
        (tundra_dps / base_dps - 2.0).abs() < 1e-9,
        "Timeless Tundra's 50% cooldown reduction halves the cooldown (2x), got x{}",
        tundra_dps / base_dps
    );
}

// Black Hole lives 4.5 s plus a 20-frame fade that still hits and re-arms every 0.4 s;
// the dummy hit model (rule 20 tick_hits) gives 12 hits per cast, DPS = hit × 12 × uses/s.
#[test]
fn hit_model_multiplies_dps_by_hits_per_cast() {
    let hole = perf("exo", "black_hole", 10, &[], &[]);
    assert_eq!(hole.hits_per_cast, Some((12.0, 12.0)));
    let (Some(dps), Some(damage)) = (hole.avg_hit_dps_max, hole.damage.as_ref()) else {
        panic!("expected dps for black_hole");
    };
    let rate = hole
        .calculation()
        .iter()
        .find(|s| s.label() == "Game use rate")
        .expect("game use rate step")
        .value()
        .1;
    assert!(
        (dps / damage.avg_max as f64 - 12.0 * rate).abs() < 1e-9,
        "12 hits per cast at {rate} casts/s, got x{}",
        dps / damage.avg_max as f64
    );

    let fireball = perf("pyromancer", "fireball", 10, &[], &[]);
    assert_eq!(
        fireball.hits_per_cast,
        Some((1.0, 1.0)),
        "the dummy model gives Fireball one hit per cast"
    );
}

// The skill preview recasts Black Hole at the game use rate: Time Bender's 9% a rank shortens
// the 6 s cooldown and Empowered Singularity drops it to the 0.5 s floor.
#[test]
fn black_hole_cooldown_nodes_quicken_its_use_rate() {
    let rate = |subskills: &[(&str, u32)]| {
        perf("exo", "black_hole", 10, subskills, &[])
            .calculation()
            .iter()
            .find(|s| s.label() == "Game use rate")
            .expect("game use rate step")
            .value()
            .1
    };
    let base = rate(&[]);
    let bent = rate(&[("time_bender", 5)]);
    let empowered = rate(&[("empowered_singularity", 1)]);
    assert!((bent / base - 1. / 0.55).abs() < 0.05, "{base} -> {bent}");
    assert!(empowered > bent, "{bent} -> {empowered}");
}

#[test]
fn a_toggles_calculation_does_not_speak_of_a_cooldown() {
    let nodes = [("crescent_moon", 3), ("lunar_architect", 3)];
    let toggle = perf("exo", "lunar_orbit", 10, &nodes, &[]);
    for label in ["Game use rate", "Actions per second"] {
        let step = toggle.calculation().iter().find(|s| s.label() == label);
        let text = step.expect(label).expression();
        assert!(
            text.starts_with("60 / 300 frames of the toggle"),
            "{label}: {text}"
        );
    }
}

// Time != Space shortens Black Hole's 0.4 s tick by 15% a rank, down to 0.1 s; rule 20 over its
// 290 deadly frames gives 14, 17, 20, 27 and 42 hits, as the preview's skill_sim does.
#[test]
fn time_space_ticks_follow_rule_20() {
    let hits: Vec<_> = (1..=5)
        .map(|rank| perf("exo", "black_hole", 10, &[("time_space", rank)], &[]).hits_per_cast)
        .collect();
    assert_eq!(hits, [14., 17., 20., 27., 42.].map(|h| Some((h, h))));
}

// +50% Skill Duration stretches Black Hole from 4.5 s to 6.75 s (the fade stays 20
// frames): rule 20 gives 17 hits instead of 12, and the dummy model scales with it.
#[test]
fn skill_duration_buys_extra_ticks() {
    let base = perf("exo", "black_hole", 10, &[], &[]);
    let longer = perf_with_stats(
        "exo",
        "black_hole",
        10,
        &[],
        &[("skill_duration", "50")],
        1.0,
    );
    assert_eq!(longer.hits_per_cast, Some((17.0, 17.0)));
    let (Some(base_dps), Some(long_dps)) = (base.avg_hit_dps_max, longer.avg_hit_dps_max) else {
        panic!("expected dps for black_hole");
    };
    assert!(
        (long_dps / base_dps - 17.0 / 12.0).abs() < 1e-9,
        "17 hits over 12, got x{}",
        long_dps / base_dps
    );
}

// "Increased Damage when wielding an Axe" (node 683) multiplies the whole
// physical hit, so its worth must not decay as flat physical is stacked.
#[test]
fn axe_damage_node_is_independent_of_flat_physical() {
    let dps = |nodes: &HashSet<u32>, add_phys: f64| -> f64 {
        let allocated = HashMap::new();
        let mut inventory: Inventory = HashMap::new();
        inventory.insert(
            "weapon".to_string(),
            EquippedItem {
                base_id: "base_melee_hand_axe".to_string(),
                ..Default::default()
            },
        );
        let mut skill_ranks = HashMap::new();
        skill_ranks.insert("furious_strike".to_string(), 20u32);
        let subskill_ranks = HashMap::new();
        let active_buffs = HashMap::new();
        let custom_stats: Vec<CustomStat> = vec![CustomStat {
            stat_key: "additive_physical_damage".to_string(),
            value: format!("{add_phys}"),
        }];
        let tree_socketed = HashMap::new();
        let enemy_conditions = HashMap::new();
        let player_conditions = HashMap::new();
        let skill_projectiles = HashMap::new();
        let enemy_resistances = HashMap::new();
        let proc_toggles = HashMap::new();
        let mut deps = empty_deps(
            &allocated,
            &inventory,
            &skill_ranks,
            &subskill_ranks,
            &active_buffs,
            &custom_stats,
            nodes,
            &tree_socketed,
            &enemy_conditions,
            &player_conditions,
            &skill_projectiles,
            &enemy_resistances,
            &proc_toggles,
        );
        deps.class_id = Some("butcher");
        deps.level = 50;
        deps.main_skill_id = Some("furious_strike");
        compute_build_performance(&deps)
            .combined_dps_max
            .unwrap_or(0.0)
    };

    let node: HashSet<u32> = [683].into_iter().collect();
    let none: HashSet<u32> = HashSet::new();
    let gain = |add_phys: f64| dps(&node, add_phys) / dps(&none, add_phys) - 1.0;

    let bare = gain(0.0);
    let geared = gain(5000.0);
    assert!(
        bare > 0.10,
        "node 683 should be worth well over 10% on a bare build, got {:.3}%",
        bare * 100.0
    );
    assert!(
        (bare - geared).abs() < 0.01,
        "node 683 must not decay with flat physical: {:.3}% bare vs {:.3}% with +5000 flat",
        bare * 100.0,
        geared * 100.0
    );
}

// Frost Sunder throws a fan of 4 icicles before any subskill adds more.
#[test]
fn frost_sunder_starts_at_four_projectiles() {
    let p = perf("jotunn", "frost_sunder", 20, &[], &[]);
    let attack = p
        .attack_damage
        .as_ref()
        .expect("frost sunder attack breakdown");
    assert_eq!(attack.projectile_count, 4);
    // Frost Shrapnel adds 2 per rank on top of the base.
    let boosted = perf("jotunn", "frost_sunder", 20, &[("frost_shrapnel", 3)], &[]);
    let boosted_attack = boosted.attack_damage.as_ref().expect("boosted breakdown");
    assert_eq!(boosted_attack.projectile_count, 4 + 6);
}

// Frost Sunder Onslaught is an explosion layered on the icicle, not a bigger
// icicle: its damage sits on top instead of joining the cold skill damage pool,
// so a build already stacking cold damage gets the same multiplier out of it.
#[test]
fn frost_sunder_onslaught_lands_on_top_of_the_cold_pool() {
    let cold_avg = |rank: u32, cold_pool: f64| -> f64 {
        let allocated = HashMap::new();
        let inventory = HashMap::new();
        let mut skill_ranks = HashMap::new();
        skill_ranks.insert("frost_sunder".to_string(), 20u32);
        let mut subskill_ranks = HashMap::new();
        if rank > 0 {
            subskill_ranks.insert(subskill_key("frost_sunder", "frost_sunder_onslaught"), rank);
        }
        let active_buffs = HashMap::new();
        let custom_stats: Vec<CustomStat> = vec![CustomStat {
            stat_key: "cold_skill_damage".to_string(),
            value: format!("{cold_pool}"),
        }];
        let alloc_tree = HashSet::new();
        let tree_socketed = HashMap::new();
        let enemy_conditions = HashMap::new();
        let player_conditions = HashMap::new();
        let skill_projectiles = HashMap::new();
        let enemy_resistances = HashMap::new();
        let proc_toggles = HashMap::new();
        let mut deps = empty_deps(
            &allocated,
            &inventory,
            &skill_ranks,
            &subskill_ranks,
            &active_buffs,
            &custom_stats,
            &alloc_tree,
            &tree_socketed,
            &enemy_conditions,
            &player_conditions,
            &skill_projectiles,
            &enemy_resistances,
            &proc_toggles,
        );
        deps.class_id = Some("jotunn");
        deps.level = 50;
        deps.main_skill_id = Some("frost_sunder");
        compute_build_performance(&deps)
            .avg_hit_dps_max
            .unwrap_or(0.0)
    };

    // dps_cards p11: each of the 4 in-zone icicle hits spawns an explosion of
    // 75r % of the hit, i.e. +3r main hits on the 5-hit base: (5 + 9) / 5 at
    // rank 3, independent of the cold pool.
    for pool in [0.0, 500.0] {
        let ratio = cold_avg(3, pool) / cold_avg(0, pool);
        assert!(
            (ratio - 2.8).abs() < 0.02,
            "onslaught must be worth 2.8x with a {pool}% cold pool, got {ratio:.3}"
        );
    }
}

fn winters_bite_perf(toggled: bool, subskills: &[(&str, u32)]) -> BuildPerformance {
    let allocated = HashMap::new();
    let mut inventory: Inventory = HashMap::new();
    inventory.insert(
        "weapon".to_string(),
        EquippedItem {
            base_id: "axe_heroic_winter_s_bite".to_string(),
            ..Default::default()
        },
    );
    let mut skill_ranks = HashMap::new();
    skill_ranks.insert("frost_sunder".to_string(), 10);
    let subskill_ranks: HashMap<String, u32> = subskills
        .iter()
        .map(|(id, r)| (subskill_key("breath_of_ice", id), *r))
        .collect();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let mut proc_toggles = HashMap::new();
    if toggled {
        proc_toggles.insert(
            "cast:axe_heroic_winter_s_bite:breath of ice".to_string(),
            true,
        );
    }

    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        &proc_toggles,
    );
    deps.class_id = Some("jotunn");
    deps.level = 50;
    deps.main_skill_id = Some("frost_sunder");
    compute_build_performance(&deps)
}

// Winter's Bite: "18% Chance on Hit to cast Breath of Ice Level 60". The build
// never learned Breath of Ice; the item casts it at its own level.
#[test]
fn item_proc_casts_a_class_skill_and_its_subtree_counts() {
    let off = winters_bite_perf(false, &[]);
    assert_eq!(off.proc_dps_max, 0.0, "an untoggled item proc pays nothing");

    let on = winters_bite_perf(true, &[]);
    assert!(
        on.proc_dps_max > 0.0,
        "the cast must reach proc dps even at rank 0 of Breath of Ice"
    );

    let with_subtree = winters_bite_perf(true, &[("fresh_mint", 5)]);
    assert!(
        with_subtree.proc_dps_max > on.proc_dps_max,
        "points spent in Breath of Ice's subtree lift the skill the item casts"
    );
}

#[test]
fn effective_projectile_count_caps_then_repeats_volleys() {
    let stats = |cap: f64, volleys: f64| {
        move |k: &str| match k {
            "projectile_count" => 6.0,
            "single_target_hit_cap" => cap,
            "extra_volleys_pct" => volleys,
            _ => 0.0,
        }
    };
    assert_eq!(effective_projectile_count(4, &stats(0.0, 0.0), None), 10);
    assert_eq!(effective_projectile_count(4, &stats(2.0, 0.0), None), 2);
    // 10 projectiles, 45% chance of 3 extra waves: 10 * 2.35 = 23.5 -> 24.
    assert_eq!(effective_projectile_count(4, &stats(0.0, 135.0), None), 24);
    assert_eq!(effective_projectile_count(4, &stats(2.0, 135.0), None), 5);
}

// jotunn:frozen_boulder "Boulder Barrage": 5 boulders in an arc, but only 2
// reach one target (single_target_hit_cap), on top of +105% cold damage.
#[test]
fn arc_hit_cap_limits_projectiles_on_one_target() {
    let base = perf("jotunn", "frozen_boulder", 10, &[], &[]);
    let barrage = perf(
        "jotunn",
        "frozen_boulder",
        10,
        &[("boulder_barrage", 3)],
        &[],
    );
    let (Some(one), Some(arc)) = (base.damage, barrage.damage) else {
        panic!("expected a breakdown for frozen_boulder");
    };
    assert_eq!(one.projectile_count, 1);
    assert_eq!(
        arc.projectile_count, 2,
        "5 boulders in an arc, 2 reach one target"
    );
    assert!(
        arc.avg_max > 2 * one.avg_max,
        "+105% cold damage rides on top of the 2 hits"
    );
}

// jotunn:frost_sunder "Gelid Riptide": 45% chance of 3 extra waves repeats the
// whole 10-icicle volley, so hits go x2.35 (rounded to 24 of 10), not +1.
#[test]
fn wave_proc_repeats_the_whole_volley() {
    let volley = perf("jotunn", "frost_sunder", 10, &[("frost_shrapnel", 3)], &[]);
    let waves = perf(
        "jotunn",
        "frost_sunder",
        10,
        &[("frost_shrapnel", 3), ("gelid_riptide", 3)],
        &[],
    );
    let (Some(one), Some(rip)) = (volley.attack_damage, waves.attack_damage) else {
        panic!("expected an attack breakdown for frost_sunder");
    };
    assert_eq!(one.projectile_count, 10);
    assert_eq!(rip.projectile_count, 24, "10 icicles x 2.35 waves, rounded");
}

// pyromancer:hydra "Scorching Kraken": one massive hydra instead of a pack,
// +45% damage per hydra the build could have fielded.
#[test]
fn single_entity_note_pins_the_count_and_scales_with_max_amount() {
    let pack = perf(
        "pyromancer",
        "hydra",
        10,
        &[("more_heads_more_fire", 5)],
        &[],
    );
    assert_eq!(pack.entity_count, Some((11.0, 11.0)));

    let kraken = perf("pyromancer", "hydra", 10, &[("scorching_kraken", 3)], &[]);
    let big_kraken = perf(
        "pyromancer",
        "hydra",
        10,
        &[("more_heads_more_fire", 5), ("scorching_kraken", 3)],
        &[],
    );
    assert_eq!(kraken.entity_count, Some((1.0, 1.0)));
    assert_eq!(big_kraken.entity_count, Some((1.0, 1.0)));
    let (Some(one), Some(eleven)) = (kraken.avg_hit_dps_max, big_kraken.avg_hit_dps_max) else {
        panic!("expected dps for hydra");
    };
    assert!(
        eleven > one,
        "max hydra amount must feed the kraken's damage"
    );
}

// jotunn:avalanche has a 3 s cooldown; Ephemeral Flurry's 35% reduction is
// GetTalentCooldown's base·(1 − 0.35), which only the cooldown-gated path sees.
#[test]
fn avalanche_is_cooldown_gated_and_scales_with_skill_haste() {
    let base = perf("jotunn", "avalanche", 10, &[], &[]);
    let hasted = perf("jotunn", "avalanche", 10, &[("ephemeral_flurry", 5)], &[]);
    let (Some(slow), Some(fast)) = (base.avg_hit_dps_max, hasted.avg_hit_dps_max) else {
        panic!("expected dps for avalanche");
    };
    assert!(
        (fast / slow - 1.0 / 0.65).abs() < 1e-9,
        "35% cooldown reduction gives 1 / 0.65 = 1.538x, got x{}",
        fast / slow
    );
}

#[test]
fn native_calculation_steps_reconcile_real_spell_attack_and_entity_dps() {
    for (class, skill) in [
        ("stormweaver", "charged_bolts"),
        ("jotunn", "frost_sunder"),
        ("marksman", "gunner_drone"),
    ] {
        let result = perf(class, skill, 20, &[], &[]);
        let combined = result
            .calculation()
            .iter()
            .find(|step| step.label() == "Combined DPS")
            .expect(skill);
        assert_eq!(
            combined.value(),
            (
                result.combined_dps_min.unwrap(),
                result.combined_dps_max.unwrap()
            )
        );
        let hit = result
            .calculation()
            .iter()
            .find(|step| step.label() == "Average hit DPS")
            .unwrap();
        assert_eq!(
            hit.value(),
            (
                result.avg_hit_dps_min.unwrap(),
                result.avg_hit_dps_max.unwrap()
            )
        );
        assert!(!result.calculation_sources().is_empty());
        let json = serde_json::to_value(result).unwrap();
        assert!(json.get("calculation").is_none());
        assert!(json.get("calculationSources").is_none());
    }
}

#[test]
fn blender_uses_game_weapon_coefficient_without_invented_flat_damage() {
    for rank in [1, 20] {
        let result = perf("butcher", "blender", rank, &[], &[]);
        let attack = result.attack_damage.as_ref().unwrap();
        // TalentsButcher: projDamage * (1 + (75 + 15 * rank) / 100).
        assert_eq!(attack.weapon_damage_pct_min, 175.0 + 15.0 * rank as f64);
        assert_eq!(attack.weapon_damage_pct_max, attack.weapon_damage_pct_min);
    }
}

#[test]
fn nanoblenders_carry_the_blades_in_each_group_and_take_their_hits_from_the_dummy_rows() {
    let base = perf(
        "butcher",
        "blender",
        20,
        &[("a_i_empowered_nanoblenders", 1)],
        &[],
    );
    let attack = base.attack_damage.as_ref().unwrap();
    assert_eq!(
        attack.projectile_count, 6,
        "3 nanoblenders with 2 blades each"
    );
    // Their blades circle 160 px out, over the dummy.
    assert_eq!(base.hits_per_cast, Some((21.0, 21.0)));
    let extra = perf(
        "butcher",
        "blender",
        20,
        &[
            ("a_i_empowered_nanoblenders", 3),
            ("extra_cleaver_addon", 2),
        ],
        &[],
    );
    assert_eq!(extra.attack_damage.as_ref().unwrap().projectile_count, 30);
    // Extra Cleaver Addon's blades multiply every group's hits.
    assert_eq!(extra.hits_per_cast, Some((99.0, 99.0)));
    assert!(base
        .calculation()
        .iter()
        .any(|s| s.label() == "Nanoblender blades"));
}

#[test]
fn blender_uses_take_haste_and_skill_duration_but_not_weapon_cast_speed() {
    let base = perf_with_stats("butcher", "blender", 20, &[], &[], 1.0);
    for key in [
        "increased_attack_speed",
        "faster_cast_rate",
        "orbital_skill_duration",
        "orbital_skill_speed",
    ] {
        let boosted = perf_with_stats("butcher", "blender", 20, &[], &[(key, "100")], 1.0);
        assert_eq!(base.avg_hit_dps_max, boosted.avg_hit_dps_max, "{key}");
    }
    // The hit model's tick ratio: 18 passes of 0.55 s in 10 s against 9 in 5 s.
    let longer = perf_with_stats(
        "butcher",
        "blender",
        20,
        &[],
        &[("skill_duration", "100")],
        1.0,
    );
    assert!((longer.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap() - 2.0).abs() < 1e-9);
    let hasted = perf_with_stats(
        "butcher",
        "blender",
        20,
        &[],
        &[("skill_haste", "100")],
        1.0,
    );
    assert!((hasted.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap() - 1.5).abs() < 1e-9);
    let unlearned = perf("butcher", "blender", 0, &[], &[]);
    assert!(unlearned.avg_hit_dps_max.is_none());
}

#[test]
fn blender_every_node_has_an_explicit_calculation_effect() {
    let base = perf("butcher", "blender", 20, &[], &[]);
    assert_eq!(base.attack_damage.as_ref().unwrap().projectile_count, 2);
    for (node, label) in [
        ("sharpened_cleavers", "Sharpened Cleavers"),
        ("industrial_sized", "Industrial Sized"),
        ("no_bits_nor_pieces", "No Bits Nor Pieces"),
        ("ragefueled_energy", "Ragefueled Energy"),
        ("extra_cleaver_addon", "Extra Cleaver Addon"),
        ("obsidian_blades", "Obsidian Blades"),
        ("attachment_malfunction", "Attachment Malfunction"),
        ("it_will_blend", "It Will Blend"),
        (
            "blood_thirsting_killing_machine",
            "Blood Thirsting Killing Machine",
        ),
        ("will_it_blend", "Will it Blend?"),
        ("a_i_empowered_nanoblenders", "A.I. Empowered Nanoblenders"),
        ("blenderang", "Blenderang"),
        ("attachable_microblades", "Attachable Microblades"),
        ("blending_blood_pact", "Blending Blood Pact"),
    ] {
        let changed = perf("butcher", "blender", 20, &[(node, 1)], &[]);
        assert!(
            changed
                .calculation()
                .iter()
                .any(|s| s.label().starts_with("Blender · ") && s.label().contains(label)),
            "missing node {node}: {:?}",
            changed.calculation()
        );
        match node {
            "blood_thirsting_killing_machine"
            | "no_bits_nor_pieces"
            | "it_will_blend"
            | "industrial_sized"
            | "attachment_malfunction" => {
                assert_eq!(base.avg_hit_dps_max, changed.avg_hit_dps_max, "{node}")
            }
            "blenderang" | "obsidian_blades" => {}
            _ => {
                assert!(changed.avg_hit_dps_max > base.avg_hit_dps_max, "{node}");
                assert_eq!(changed.proc_dps_max, 0.0, "{node}");
            }
        }
    }
    let accuracy = perf("butcher", "blender", 20, &[("no_bits_nor_pieces", 5)], &[]);
    assert_eq!(
        accuracy.attack_damage.unwrap().attack_rating_pct_max
            - base.attack_damage.unwrap().attack_rating_pct_max,
        50.0
    );
}

#[test]
fn blender_conditional_critical_and_additive_damage_bonuses() {
    let base = perf("butcher", "blender", 20, &[], &[("bleeding", true)]);
    let bleeding = perf(
        "butcher",
        "blender",
        20,
        &[("it_will_blend", 5)],
        &[("bleeding", true)],
    );
    assert!(bleeding.avg_hit_dps_max > base.avg_hit_dps_max);
    let crit = perf_with_stats(
        "butcher",
        "blender",
        20,
        &[],
        &[("crit_chance", "100")],
        1.0,
    );
    let obsidian = perf_with_stats(
        "butcher",
        "blender",
        20,
        &[("obsidian_blades", 5)],
        &[("crit_chance", "100")],
        1.0,
    );
    assert!(obsidian.avg_hit_dps_max > crit.avg_hit_dps_max);
    let stacked = perf(
        "butcher",
        "blender",
        20,
        &[
            ("sharpened_cleavers", 5),
            ("will_it_blend", 5),
            ("blending_blood_pact", 3),
        ],
        &[],
    );
    let plain = perf("butcher", "blender", 20, &[], &[]);
    let multiplier = |perf: &BuildPerformance| {
        perf.attack_damage
            .as_ref()
            .expect("an attack")
            .weapon_multiplier_max
    };
    // 40 + 25 + 225 %, one bracket over the whole cut.
    assert!((multiplier(&stacked) / multiplier(&plain) - 3.9).abs() < 1e-9);
}

// Area reaches Blender's hits only through its dummy rows (Industrial Sized); the Season 11 share
// of other area bonuses (40 %) sizes the blades in the planner's preview and hit area.
#[test]
fn blender_takes_area_only_through_its_dummy_rows() {
    let dps = |nodes: &[(&str, u32)], custom: &[(&str, &str)]| {
        perf_with_stats("butcher", "blender", 20, nodes, custom, 1.0)
            .avg_hit_dps_max
            .unwrap()
    };
    let base = dps(&[], &[]);
    for custom in [
        &[("area_of_effect", "30")][..],
        &[("area_of_effect_more", "50")][..],
    ] {
        assert_eq!(dps(&[], custom), base, "{custom:?}");
    }
    // Industrial Sized alone moves no pass at 160 px; with six blades it lands one more.
    assert_eq!(dps(&[("industrial_sized", 8)], &[]), base);
    let blades = dps(&[("extra_cleaver_addon", 2)], &[]);
    let bigger = dps(&[("industrial_sized", 5), ("extra_cleaver_addon", 2)], &[]);
    assert!(
        (bigger / blades - 28.0 / 27.0).abs() < 1e-4,
        "{}",
        bigger / blades
    );
}

#[test]
fn blender_microblades_multiply_every_hit_and_add_no_proc_dps() {
    let hits = |nodes: &[(&str, u32)]| {
        perf("butcher", "blender", 20, nodes, &[])
            .hits_per_cast
            .unwrap()
            .1
    };
    let micro = ("attachable_microblades", 3);
    // Each blade hit makes a group of 3 blades (7 hits at 1 + 0.25r) at 3r %.
    let factor = 1.0 + 0.09 * 1.75 * 7.0;
    assert!((hits(&[micro]) - 9.0 * factor).abs() < 1e-6);
    assert!((hits(&[micro, ("extra_cleaver_addon", 1)]) - 18.0 * factor).abs() < 1e-6);
    assert!((hits(&[micro, ("a_i_empowered_nanoblenders", 1)]) - 21.0 * factor).abs() < 1e-6);
    let result = perf("butcher", "blender", 20, &[micro], &[]);
    assert_eq!(result.proc_dps_max, 0.0);
    let unlearned = perf("butcher", "blender", 0, &[micro], &[]);
    assert_eq!(unlearned.proc_dps_max, 0.0);
}

#[test]
fn projectile_damage_affix_follows_blender_transformation_tags() {
    for (nodes, expected_multiplier) in [
        (vec![], 4.75),
        (vec![("blenderang", 1)], 12.75),
        (vec![("a_i_empowered_nanoblenders", 1)], 4.75),
        (
            vec![("blenderang", 1), ("a_i_empowered_nanoblenders", 1)],
            7.125,
        ),
    ] {
        let result = perf_with_stats(
            "butcher",
            "blender",
            20,
            &nodes,
            &[("projectile_damage_increase", "100")],
            1.0,
        );
        let step = result
            .attack_damage
            .as_ref()
            .unwrap()
            .calculation()
            .iter()
            .find(|step| step.label() == "Skill weapon multiplier")
            .unwrap();
        // Generic projectile damage boosts the 375% bonus only when Projectile
        // is present, and Blenderang's own 50 % the whole cut. Nano's earlier
        // replacement tags take precedence.
        assert_eq!(step.value(), (expected_multiplier, expected_multiplier));
    }
}

#[test]
fn nanoblender_tags_take_precedence_over_blenderang() {
    for (nodes, projectile_bonus) in [
        (vec![("blenderang", 1)], 10.0),
        (vec![("a_i_empowered_nanoblenders", 1)], 0.0),
        (
            vec![("blenderang", 1), ("a_i_empowered_nanoblenders", 1)],
            0.0,
        ),
    ] {
        let result = perf_with_stats(
            "butcher",
            "blender",
            20,
            &nodes,
            &[("projectile_skills", "10")],
            1.0,
        );
        assert_eq!(
            result.attack_damage.unwrap().effective_rank_max,
            20.0 + projectile_bonus,
            "{nodes:?}"
        );
    }
}

#[test]
fn blenderang_haste_and_hybrid_orbit_are_accounted_for() {
    let returning = perf("butcher", "blender", 20, &[("blenderang", 3)], &[]);
    // Out and back through the dummy on the aim: each blade hits it once each way.
    assert_eq!(returning.hits_per_cast, Some((4.0, 4.0)));
    assert_eq!(
        returning
            .attack_damage
            .as_ref()
            .unwrap()
            .attacks_per_second_max,
        0.5 // Blenderang rank 3: 8 s − 8 × 75% = 2 s.
    );
    let hybrid = perf(
        "butcher",
        "blender",
        20,
        &[("blenderang", 3), ("a_i_empowered_nanoblenders", 1)],
        &[],
    );
    // The nanoblenders keep their circle: their blades are not thrown.
    assert_eq!(hybrid.hits_per_cast, Some((21.0, 21.0)));
    assert_eq!(hybrid.attack_damage.as_ref().unwrap().projectile_count, 6);
    let plain = perf("butcher", "blender", 20, &[], &[]);
    let fast = perf_with_stats(
        "butcher",
        "blender",
        20,
        &[],
        &[("increased_attack_speed", "100")],
        1.0,
    );
    assert_eq!(plain.avg_hit_dps_max, fast.avg_hit_dps_max);
}

#[test]
fn unholy_form_stats_and_damage_follow_rank_and_activation() {
    let run = |form_rank: u32, enabled: bool, main: &str| {
        let allocated = HashMap::new();
        let inventory = HashMap::new();
        let skill_ranks =
            HashMap::from([(main.to_string(), 20), ("unholy_form".into(), form_rank)]);
        let subskills = HashMap::new();
        let buffs = HashMap::from([("unholy_form".into(), enabled)]);
        let custom = vec![CustomStat {
            stat_key: "life_steal".into(),
            value: "10".into(),
        }];
        let tree = HashSet::new();
        let sockets = HashMap::new();
        let enemy = HashMap::new();
        let player = HashMap::new();
        let projectiles = HashMap::new();
        let resistances = HashMap::new();
        let procs = HashMap::from([("granted:the_eye".into(), true)]);
        let granted_ranks = HashMap::from([("the eye".into(), (10.0, 20.0))]);
        let mut deps = empty_deps(
            &allocated,
            &inventory,
            &skill_ranks,
            &subskills,
            &buffs,
            &custom,
            &tree,
            &sockets,
            &enemy,
            &player,
            &projectiles,
            &resistances,
            &procs,
        );
        deps.class_id = Some("butcher");
        deps.level = 50;
        deps.main_skill_id = Some(main);
        deps.granted_skill_ranks = Some(&granted_ranks);
        compute_build_performance(&deps)
    };
    for skill in ["blender", "brutalizing_slash"] {
        let off = run(1, false, skill);
        let on = run(1, true, skill);
        let high = run(20, true, skill);
        let unlearned = run(0, true, skill);
        assert_eq!(on.stats.get("damage"), Some(&(19.5, 19.5)));
        assert_eq!(high.stats.get("damage"), Some(&(38.5, 38.5)));
        for key in ["life_replenish", "life_steal"] {
            let factor = on.stats.get(key).unwrap().0 / off.stats.get(key).unwrap().0;
            assert!((factor - 0.05).abs() < 1e-9, "{key}: {factor}");
            assert_eq!(on.stats.get(&format!("{key}_more")), Some(&(-95.0, -95.0)));
            assert_eq!(on.stats.get(key), high.stats.get(key));
        }
        let ratio = on.avg_hit_dps_max.unwrap() / off.avg_hit_dps_max.unwrap();
        // Floored hits near 30 move the ratio by up to 1/30.
        assert!((ratio - 1.195).abs() < 0.04, "{skill}: {ratio}");
        assert!(high.avg_hit_dps_max > on.avg_hit_dps_max);
        assert_eq!(off.avg_hit_dps_max, unlearned.avg_hit_dps_max);
        // The game rounds every relic hit to a whole number.
        assert!((on.proc_dps_min / off.proc_dps_min - 1.195).abs() < 1e-3);
        assert!((on.proc_dps_max / off.proc_dps_max - 1.195).abs() < 1e-3);
        assert_eq!(off.proc_dps_max, unlearned.proc_dps_max);
    }
}

#[test]
fn all_attack_skills_scale_physical_hits_and_projectile_ranks() {
    let mut checked = 0;
    for (class, skills) in &data::data().skills_by_class {
        for skill in skills.iter().filter(|s| {
            matches!(s.kind, crate::calc::types::SkillKind::Active)
                && matches!(
                    s.attack_kind,
                    Some(crate::calc::types::AttackKindSpec::Attack)
                )
        }) {
            let base = perf(class, &skill.id, 20, &[], &[]);
            let boosted = perf_with_stats(
                class,
                &skill.id,
                20,
                &[],
                &[("physical_skill_damage", "100")],
                1.0,
            );
            let original = base.attack_damage.as_ref().expect(&skill.id);
            let changed = boosted.attack_damage.as_ref().expect(&skill.id);
            // Integer rounding may leave one point below twice the rounded hit.
            assert!(
                (changed.physical_hit_max - 2 * original.physical_hit_max).abs() <= 1,
                "{class}/{}",
                skill.id
            );
            assert_eq!(
                changed.poison_hit_max, original.poison_hit_max,
                "Physical bonus must not raise elemental damage: {class}/{}",
                skill.id
            );
            if skill
                .tags
                .as_ref()
                .is_some_and(|t| t.iter().any(|t| t == "Projectile"))
            {
                let ranked = perf_with_stats(
                    class,
                    &skill.id,
                    20,
                    &[],
                    &[("projectile_skills", "3")],
                    1.0,
                );
                assert_eq!(
                    ranked.attack_damage.unwrap().effective_rank_max,
                    original.effective_rank_max + 3.0,
                    "{class}/{}",
                    skill.id
                );
            }
            checked += 1;
        }
    }
    assert!(
        checked > 50,
        "cross-class attack coverage unexpectedly missing"
    );
}

#[test]
fn blood_demons_proc_resolves_its_own_damage_skill() {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let ranks = HashMap::from([("blood_surge".into(), 20), ("blood_demons".into(), 10)]);
    let subskills = HashMap::new();
    let buffs = HashMap::new();
    let custom = Vec::new();
    let tree = HashSet::new();
    let sockets = HashMap::new();
    let enemy = HashMap::new();
    let player = HashMap::new();
    let projectiles = HashMap::new();
    let resistances = HashMap::new();
    let procs = HashMap::from([("blood_demons".into(), true)]);
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &ranks,
        &subskills,
        &buffs,
        &custom,
        &tree,
        &sockets,
        &enemy,
        &player,
        &projectiles,
        &resistances,
        &procs,
    );
    deps.class_id = Some("demonspawn");
    deps.level = 50;
    deps.main_skill_id = Some("blood_surge");
    let result = compute_build_performance(&deps);
    assert!(result.proc_dps_min > 0.0);
    assert!(result
        .calculation()
        .iter()
        .any(|s| s.label() == "Proc · Blood Demons"));
}

#[test]
fn noncritical_dps_counts_every_projectile_contact() {
    let result = perf("butcher", "blender", 20, &[("extra_cleaver_addon", 1)], &[]);
    let attack = result.attack_damage.as_ref().unwrap();
    // 4 blades land 18 hits a use, one use every 8 s.
    let expected = attack.combined_hit_max as f64 * 18.0 / 8.0;
    assert!((result.hit_dps_max.unwrap() - expected).abs() < 1e-9);
}

#[test]
fn projectile_count_changes_ailment_application_rate_not_single_contact_damage() {
    let stats = [("chance_inflict_bleeding", "100")];
    let single = perf_with_stats("butcher", "blender", 20, &[], &stats, 1.0);
    let double = perf_with_stats(
        "butcher",
        "blender",
        20,
        &[("extra_cleaver_addon", 1)],
        &stats,
        1.0,
    );
    // Both already guarantee application. More blades cannot double an
    // individual bleed merely by being included in a volley average.
    assert!((double.ailment_dps_max.unwrap() / single.ailment_dps_max.unwrap() - 1.0).abs() < 0.01);
}

#[test]
fn frost_sunder_ailment_magnitude_uses_one_icicle() {
    let result = perf_with_stats(
        "jotunn",
        "frost_sunder",
        20,
        &[],
        &[("chance_inflict_bleeding", "100")],
        1.0,
    );
    let attack = result.attack_damage.as_ref().unwrap();
    assert_eq!(attack.projectile_count, 4);
    // The hit shown is one icicle's, rounded down part by part.
    let icicle = attack.combined_hit_max as f64;
    assert!((result.ailment_dps_max.unwrap() - icicle).abs() < 2.0);
}

#[test]
fn hybrid_multicast_does_not_repeat_the_physical_component() {
    let result = perf_with_stats(
        "samurai",
        "blade_barrier",
        20,
        &[],
        &[("multicast_chance", "100")],
        1.0,
    );
    let attack = result.attack_damage.as_ref().unwrap();
    let damage = result.damage.as_ref().unwrap();
    assert_eq!(damage.multicast_multiplier, 2.0);
    let expected = (attack.physical_hit_max as f64 + attack.poison_hit_max as f64 * 2.0)
        * attack.projectile_count as f64
        * attack.attacks_per_second_max
        * result.hits_per_cast.unwrap_or((1.0, 1.0)).1;
    assert!((result.hit_dps_max.unwrap() - expected).abs() < 1e-9);
}

#[test]
fn fireball_critical_burn_is_independent_expected_double_damage() {
    let base = perf("pyromancer", "fireball", 20, &[], &[]);
    let doubled = perf("pyromancer", "fireball", 20, &[("critical_burn", 5)], &[]);
    let plain = base.damage.as_ref().unwrap();
    let changed = doubled.damage.as_ref().unwrap();
    assert_eq!(plain.hit_max, changed.hit_max);
    assert_eq!(plain.projectile_count, changed.projectile_count);
    assert!(
        (changed.avg_max as f64 - 1.3 * plain.avg_max as f64).abs() < 1.3,
        "separate rounding of base and boosted expectations"
    );
    assert_eq!(base.hits_per_cast, doubled.hits_per_cast);
    let step = changed
        .calculation()
        .iter()
        .find(|s| s.label() == "Double damage expectation")
        .unwrap();
    assert_eq!(step.value(), (1.3, 1.3));
}

#[path = "amazon_tests.rs"]
mod amazon;

#[path = "bard_tests.rs"]
mod bard;

#[test]
fn cull_the_weak_requires_bleeding_and_never_executes_bosses() {
    for (bleeding, boss, expected) in [
        (false, false, 1.0),
        (true, false, 1.0 / 0.9),
        (true, true, 1.0),
    ] {
        let p = perf_with_tree(
            "demonspawn",
            "spinal_tap",
            10,
            &[],
            &[("bleeding", bleeding), ("is_boss", boss)],
            &[2130],
        );
        assert!((p.execute_mult - expected).abs() < 1e-9);
    }
}

#[test]
fn mechanical_engineering_blocks_player_hits_but_preserves_sentries() {
    for (class, skill) in [("pyromancer", "fireball"), ("demonspawn", "spinal_tap")] {
        let base = perf(class, skill, 10, &[], &[]);
        let blocked = perf_with_tree(class, skill, 10, &[], &[], &[328]);
        assert!(base.combined_dps_max.unwrap() > 0.0, "{skill}");
        assert_eq!(blocked.combined_dps_max, Some(0.0), "{skill}");
        assert_eq!(blocked.avg_hit_dps_max, Some(0.0), "{skill}");
        assert_eq!(blocked.ailment_dps_max.unwrap_or(0.0), 0.0, "{skill}");
    }
    let base = perf("marksman", "gunner_drone", 10, &[], &[]);
    let sentry = perf_with_tree("marksman", "gunner_drone", 10, &[], &[], &[328]);
    let ratio = sentry.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
    assert!((ratio - 1.5).abs() < 0.02, "sentry ratio {ratio}");
}

#[test]
fn incarnation_impacts_convert_part_of_the_physical_hit_to_one_element() {
    let base = perf("viking", "zeal", 10, &[], &[]);
    // Fire Impact and Cold Impact tie at 50%: cold wins and fire does nothing.
    let converted = perf_with_tree("viking", "zeal", 10, &[], &[], &[1097, 1091]);
    let physical = base.attack_damage.as_ref().unwrap();
    let mixed = converted.attack_damage.as_ref().unwrap();
    assert_eq!(mixed.converted_elements.len(), 1);
    let cold = &mixed.converted_elements[0];
    assert_eq!(
        (cold.element.as_str(), cold.conversion_pct),
        ("cold", (50.0, 50.0))
    );
    let half = physical.physical_hit_max as f64 / 2.0;
    assert!((mixed.physical_hit_max as f64 - half).abs() <= 1.0);
    let cold_bonus = 1.0
        + converted
            .stats
            .get("cold_skill_damage")
            .map_or(0.0, |v| v.1)
            / 100.0;
    assert!((cold.hit_max as f64 - half * cold_bonus).abs() <= 1.0);
    let spell = perf_with_tree("pyromancer", "fireball", 10, &[], &[], &[1097, 1091]);
    assert_eq!(
        spell.avg_hit_dps_max,
        perf("pyromancer", "fireball", 10, &[], &[]).avg_hit_dps_max
    );
    let hybrid_base = perf("pyromancer", "inferno_slash", 10, &[], &[]);
    let hybrid = perf_with_tree("pyromancer", "inferno_slash", 10, &[], &[], &[1097]);
    assert_eq!(
        hybrid.damage.as_ref().unwrap().hit_max,
        hybrid_base.damage.as_ref().unwrap().hit_max
    );
    assert_eq!(
        hybrid.attack_damage.as_ref().unwrap().poison_hit_max,
        hybrid_base.attack_damage.as_ref().unwrap().poison_hit_max
    );
    let blocked = perf_with_tree("viking", "zeal", 10, &[], &[], &[1097, 328]);
    assert_eq!(blocked.avg_hit_dps_max, Some(0.0));
    assert!(blocked
        .attack_damage
        .unwrap()
        .converted_elements
        .iter()
        .all(|c| c.hit_max == 0 && c.avg_max == 0));
}

#[test]
fn incarnation_area_and_charge_bonuses_reach_real_skills() {
    let area_base = perf("pyromancer", "fire_nova", 10, &[], &[]);
    let area = perf_with_tree("pyromancer", "fire_nova", 10, &[], &[], &[1161]);
    assert!(area.avg_hit_dps_max.unwrap() > area_base.avg_hit_dps_max.unwrap());
    let charge_base = perf("pyromancer", "phoenix_flight", 10, &[], &[]);
    let charge = perf_with_tree("pyromancer", "phoenix_flight", 10, &[], &[], &[2046]);
    assert!(charge.avg_hit_dps_max.unwrap() > charge_base.avg_hit_dps_max.unwrap());
    let unrelated = perf_with_tree("pyromancer", "fireball", 10, &[], &[], &[2046]);
    assert_eq!(
        unrelated.avg_hit_dps_max,
        perf("pyromancer", "fireball", 10, &[], &[]).avg_hit_dps_max
    );
}

#[test]
fn crowd_control_immunity_damage_requires_an_immune_target() {
    for (class, skill) in [("pyromancer", "fireball"), ("demonspawn", "spinal_tap")] {
        let off = perf_with_tree(class, skill, 10, &[], &[], &[1044]);
        let on = perf_with_tree(class, skill, 10, &[], &[("cc_immune", true)], &[1044]);
        assert_eq!(
            off.avg_hit_dps_max,
            perf(class, skill, 10, &[], &[]).avg_hit_dps_max
        );
        let ratio = on.avg_hit_dps_max.unwrap() / off.avg_hit_dps_max.unwrap();
        assert!((ratio - 1.25).abs() < 0.01, "{skill}: {ratio}");
    }
}

#[test]
fn immunity_shatter_notes_raise_dot_against_nonimmune_targets() {
    let base = perf_with_tree("pyromancer", "fireball", 10, &[], &[], &[472]);
    for (nodes, multiplier) in [(&[472, 813][..], 1.25), (&[472, 813, 825][..], 1.5)] {
        let result = perf_with_tree("pyromancer", "fireball", 10, &[], &[], nodes);
        assert_eq!(result.avg_hit_dps_max, base.avg_hit_dps_max);
        assert!(
            (result.ailment_dps_max.unwrap() / base.ailment_dps_max.unwrap() - multiplier).abs()
                < 1e-9
        );
    }
}

#[test]
fn immunity_shatter_nodes_restore_dot_against_full_immunity() {
    let baseline = perf_with_tree("pyromancer", "fireball", 10, &[], &[], &[472]);
    let base_dot = baseline.ailment_dps_max.unwrap();
    assert!(base_dot > 0.0);
    for (nodes, restored) in [
        (&[472][..], 0.0),
        (&[472, 813][..], 0.5),
        (&[472, 825][..], 0.5),
        (&[472, 813, 825][..], 1.0),
    ] {
        let immune = perf_with_tree(
            "pyromancer",
            "fireball",
            10,
            &[],
            &[("dot_immune", true)],
            nodes,
        );
        assert_eq!(immune.avg_hit_dps_max, baseline.avg_hit_dps_max);
        assert!((immune.ailment_dps_max.unwrap_or(0.0) - base_dot * restored).abs() < 1e-9);
        assert!(
            (immune.combined_dps_max.unwrap()
                - immune.avg_hit_dps_max.unwrap()
                - base_dot * restored)
                .abs()
                < 1e-9
        );
        let disabled = perf_with_tree(
            "pyromancer",
            "fireball",
            10,
            &[],
            &[("dot_immune", false)],
            nodes,
        );
        let absent = perf_with_tree("pyromancer", "fireball", 10, &[], &[], nodes);
        assert_eq!(disabled.ailment_dps_max, absent.ailment_dps_max);
    }
}

#[test]
fn wargod_total_damage_penalty_reaches_spell_and_weapon_hits() {
    for (class, skill) in [("pyromancer", "fireball"), ("viking", "zeal")] {
        for nodes in [&[][..], &[638, 643][..]] {
            let baseline = perf_with_tree(class, skill, 20, &[], &[], nodes);
            let mut with_wargod = nodes.to_vec();
            with_wargod.push(737);
            let wargod = perf_with_tree(class, skill, 20, &[], &[], &with_wargod);
            let hit = |p: &BuildPerformance| {
                p.attack_damage
                    .as_ref()
                    .map(|a| a.combined_hit_max)
                    .or_else(|| p.damage.as_ref().map(|d| d.hit_max))
                    .unwrap() as f64
            };
            // Each floored hit component rounds separately (two for a combined
            // attack); the penalty multiplies the whole hit even with existing bonuses.
            assert!(
                (hit(&wargod) - hit(&baseline) * 0.85).abs() <= 2.0,
                "{skill}"
            );
        }
    }
}

#[test]
fn raging_titan_damage_affects_spells_and_complete_weapon_hits() {
    for (class, skill) in [("pyromancer", "fireball"), ("viking", "zeal")] {
        let base = perf_with_tree(class, skill, 10, &[], &[], &[149, 150]);
        let boosted = perf_with_tree(class, skill, 10, &[], &[], &[149, 150, 155]);
        // Compare hits: node 155 independently grants Total Attack Speed.
        let hit = |p: &BuildPerformance| {
            p.attack_damage
                .as_ref()
                .map(|a| a.combined_hit_max)
                .or_else(|| p.damage.as_ref().map(|d| d.hit_max))
                .unwrap()
        };
        assert!(hit(&boosted) > hit(&base), "{skill}");
        let delta = boosted.stats.get("damage").copied().unwrap_or_default().0
            - base.stats.get("damage").copied().unwrap_or_default().0;
        assert_eq!(delta, 2.0);
        assert_eq!(
            boosted.stats.get("enhanced_damage"),
            base.stats.get("enhanced_damage")
        );
    }
}

#[test]
fn power_of_weakness_increases_spell_and_weapon_damage() {
    for (class, skill) in [("pyromancer", "fireball"), ("viking", "zeal")] {
        // Lost Resistances supplies -7 to each of the five elements.
        let base = perf_with_tree(class, skill, 20, &[], &[], &[638]);
        let boosted = perf_with_tree(class, skill, 20, &[], &[], &[638, 643]);
        assert!(
            boosted.avg_hit_dps_max.unwrap() > base.avg_hit_dps_max.unwrap(),
            "{skill}"
        );
        assert_eq!(
            boosted.stats.get("enhanced_damage"),
            base.stats.get("enhanced_damage")
        );
        let extra = boosted.stats.get("damage").copied().unwrap_or_default().0
            - base.stats.get("damage").copied().unwrap_or_default().0;
        assert!((extra - 35.0 * 0.04).abs() < 1e-9);
    }
}

#[test]
fn colossus_total_damage_reaches_spells_and_weapon_hits() {
    for (class, skill) in [("pyromancer", "fireball"), ("viking", "zeal")] {
        let base = perf(class, skill, 20, &[], &[]);
        let boosted = perf_with_tree(class, skill, 20, &[], &[], &[579, 580, 581, 582]);
        // Four 0.5% per-stack nodes, five stacks including the base capacity.
        assert_eq!(boosted.stats["damage"], (10.0, 10.0));
        let ratio = boosted.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        assert!((ratio - 1.1).abs() < 0.02, "{skill}: {ratio}");
        assert_eq!(
            boosted.stats.get("enhanced_damage"),
            base.stats.get("enhanced_damage")
        );
    }
}

// ReturnExtraSpellProjectiles: floor(n × (1 + pct/100)) only when pct > 0, then + flat.
#[test]
fn extra_spell_projectiles_floor_the_percentage_then_add_flat() {
    let stats = |pct: f64, flat: f64| -> StatMap {
        HashMap::from([
            ("extra_spell_projectiles_pct".to_string(), (pct, pct)),
            ("additional_spell_projectile".to_string(), (flat, flat)),
        ])
    };
    assert_eq!(super::extra_spell_projectiles(3, &stats(0.0, 0.0)), 3);
    assert_eq!(super::extra_spell_projectiles(3, &stats(50.0, 0.0)), 4);
    assert_eq!(super::extra_spell_projectiles(3, &stats(50.0, 2.0)), 6);
    let no_subtree = |_: &str| 0.0;
    assert_eq!(
        super::effective_projectile_count(3, &no_subtree, Some(&stats(50.0, 1.0))),
        5
    );
    assert_eq!(super::effective_projectile_count(3, &no_subtree, None), 3);
}

// #163: fire synergies land in Pyro Technician's elemental part, Headbanger in its swing.
#[test]
fn pyro_technician_splits_fire_and_attack_synergies() {
    let allocated = HashMap::new();
    let inventory = HashMap::new();
    let skill_ranks: HashMap<String, u32> = [
        ("pyro_technician", 10),
        ("crowd_dive", 5),
        ("headbanger", 5),
        ("craving_for_another_killing", 5),
    ]
    .into_iter()
    .map(|(id, rank)| (id.to_string(), rank))
    .collect();
    let (subskills, buffs, alloc_tree, sockets) = (
        HashMap::new(),
        HashMap::new(),
        HashSet::new(),
        HashMap::new(),
    );
    let (enemy, player, projectiles, resistances, procs) = (
        HashMap::new(),
        HashMap::new(),
        HashMap::new(),
        HashMap::new(),
        HashMap::new(),
    );
    let custom_stats = vec![CustomStat {
        stat_key: "skill_restrictions_removed".into(),
        value: "100".into(),
    }];
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskills,
        &buffs,
        &custom_stats,
        &alloc_tree,
        &sockets,
        &enemy,
        &player,
        &projectiles,
        &resistances,
        &procs,
    );
    deps.class_id = Some("bard");
    deps.level = 50;
    deps.main_skill_id = Some("pyro_technician");
    let result = compute_build_performance(&deps);
    let labels = |steps: &[CalculationStep]| -> Vec<String> {
        steps
            .iter()
            .map(|step| step.label().to_string())
            .filter(|label| label.starts_with("Synergy · "))
            .collect()
    };
    let elemental = labels(result.damage.as_ref().unwrap().calculation());
    let swing = labels(result.attack_damage.as_ref().unwrap().calculation());
    for source in ["crowd dive", "craving for another killing", "intelligence"] {
        assert!(
            elemental.contains(&format!("Synergy · {source}")),
            "{elemental:?}"
        );
    }
    assert_eq!(swing, ["Synergy · headbanger"]);
}

fn augment_perf(
    id: &str,
    level: u32,
    player_conditions: &HashMap<String, bool>,
    proc_toggles: &HashMap<String, bool>,
) -> BuildPerformance {
    let allocated = HashMap::new();
    let inventory: Inventory = HashMap::from([(
        "armor".to_string(),
        EquippedItem {
            base_id: "armors_normal_steel_armor".into(),
            augment: Some(crate::calc::types::AugmentRef {
                id: id.into(),
                level,
            }),
            ..Default::default()
        },
    )]);
    let skill_ranks = HashMap::new();
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    compute_build_performance(&empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        proc_toggles,
    ))
}

#[test]
fn augments_add_stats_by_how_the_game_applies_them() {
    let none = HashMap::new();
    let stat =
        |perf: &BuildPerformance, key: &str| perf.stats.get(key).copied().unwrap_or((0., 0.)).1;
    // Passive: always on.
    assert_eq!(
        stat(
            &augment_perf("precision", 3, &none, &none),
            "defense_ignored"
        ),
        30.
    );
    // Damage proc: its hit numbers never become character stats.
    let magefury = augment_perf("magefury", 7, &none, &none);
    assert_eq!(stat(&magefury, "flat_arcane_skill_damage"), 0.);
    // Timed buff: only while its Config toggle is on.
    let base = stat(
        &augment_perf("missing_augment", 1, &none, &none),
        "crit_damage",
    );
    assert_eq!(
        stat(
            &augment_perf("lethal_tempo", 2, &none, &none),
            "crit_damage"
        ),
        base
    );
    let on = HashMap::from([("augment:lethal_tempo".to_string(), true)]);
    let gained = stat(&augment_perf("lethal_tempo", 2, &on, &none), "crit_damage") - base;
    assert!(gained > 0. && gained <= 16., "{gained}");
    // Not modelled: summon-only attack speed stays off the player.
    let speed = |id: &str| stat(&augment_perf(id, 7, &none, &none), "increased_attack_speed");
    assert_eq!(speed("minion_mastery"), speed("missing_augment"));
}

#[test]
fn damage_augments_add_proc_dps_only_when_toggled() {
    let none = HashMap::new();
    assert_eq!(augment_perf("staticshot", 3, &none, &none).proc_dps_max, 0.);
    let on = HashMap::from([("augment:staticshot".to_string(), true)]);
    let perf = augment_perf("staticshot", 3, &none, &on);
    assert!(perf.proc_dps_max > 0., "{}", perf.proc_dps_max);
    // 1250 + 750 × 3 × (1 + 100% × 3 levels + 8.75% for the one point of intelligence), at most
    // once per 1.5 s.
    let cap = 10447. / 1.5;
    assert!(perf.proc_dps_max <= cap + 1e-6, "{}", perf.proc_dps_max);
    let step = perf
        .calculation
        .iter()
        .find(|step| step.label() == "Augment proc · Staticshot")
        .expect("staticshot step");
    assert!(step.expression().contains("10447"), "{}", step.expression());
}

#[test]
fn elementalist_scales_with_full_hundreds_of_mana() {
    let none = HashMap::new();
    let perf = augment_perf("elementalist", 7, &none, &none);
    let mana = perf.stats.get("mana").copied().unwrap_or((0., 0.)).1;
    let expected = 0.7 * (mana / 100.).floor();
    let got = perf
        .stats
        .get("magic_skill_damage")
        .copied()
        .unwrap_or((0., 0.))
        .1;
    assert!(
        (got - expected).abs() < 1e-6,
        "mana {mana}: {got} vs {expected}"
    );
}

#[test]
fn stacking_augments_pay_out_per_combat_stack() {
    let none = HashMap::new();
    let stat = |id: &str, key: &str| {
        augment_perf(id, 7, &none, &none)
            .stats
            .get(key)
            .copied()
            .unwrap_or((0., 0.))
            .1
    };
    let base = |key: &str| stat("missing_augment", key);
    // Unconfigured stacks read as full: 250 × 0.14%.
    assert!(
        (stat("tempest_strikes", "movement_speed") - base("movement_speed") - 35.).abs() < 1e-6
    );
    // 1000 Manastream stacks × 0.14% magic skill damage.
    assert!(
        (stat("monstrosity", "magic_skill_damage") - base("magic_skill_damage") - 140.).abs()
            < 1e-6
    );
    assert!((stat("avariciousness", "magic_find") - base("magic_find") - 140.).abs() < 1e-6);
}

#[test]
fn scaled_augments_follow_their_source() {
    let none = HashMap::new();
    let perf = augment_perf("magistriker", 7, &none, &none);
    let aps = crate::calc::skills::attacks_per_second(&perf.stats).1;
    let base = augment_perf("missing_augment", 7, &none, &none);
    let magic = |p: &BuildPerformance| {
        p.stats
            .get("magic_skill_damage")
            .copied()
            .unwrap_or((0., 0.))
            .1
    };
    assert!(
        (magic(&perf) - magic(&base) - 7. * aps).abs() < 1e-6,
        "aps {aps}"
    );

    let buffs = HashMap::from([
        ("hyper_activity_buff".to_string(), true),
        ("augment:other".to_string(), true),
    ]);
    let reduced = |p: &BuildPerformance| {
        p.stats
            .get("all_damage_taken_reduced_pct")
            .copied()
            .unwrap_or((0., 0.))
            .1
    };
    let drunk = augment_perf("drunkard_mayhem", 7, &buffs, &none);
    let sober = augment_perf("missing_augment", 7, &buffs, &none);
    assert!((reduced(&drunk) - reduced(&sober) - 2. * 2.25).abs() < 1e-6);

    let summons = augment_perf("minion_mastery", 7, &none, &none);
    assert_eq!(
        summons
            .stats
            .get("summon_attack_speed")
            .copied()
            .unwrap_or((0., 0.))
            .1,
        56.
    );
}

#[test]
fn proc_buffs_count_at_their_uptime() {
    let none = HashMap::new();
    let on = HashMap::from([("augment:lethal_tempo".to_string(), true)]);
    let crit = |p: &BuildPerformance| p.stats.get("crit_damage").copied().unwrap_or((0., 0.)).1;
    let base = crit(&augment_perf("missing_augment", 7, &none, &none));
    let perf = augment_perf("lethal_tempo", 7, &on, &none);
    let aps = crate::calc::skills::attacks_per_second(&perf.stats).1;
    // One strike per attack: min(aps × 12%, 1 / 1.5 s) procs/s × 4 s, at the mean share of 3 stacks.
    let floor = stacked_uptime(((aps * 0.12).min(1. / 1.5) * 4.).min(1.), 3.);
    let gained = crit(&perf) - base;
    assert!(
        gained >= 63. * floor - 1e-6 && gained <= 63. + 1e-6,
        "{gained} vs floor {}",
        63. * floor
    );
}

#[test]
fn hybrid_attacks_take_spell_nodes_and_plain_attacks_do_not() {
    let dps = |class: &str, skill: &str, nodes: &[u32]| {
        perf_with_tree(class, skill, 10, &[], &[], nodes)
            .avg_hit_dps_max
            .unwrap()
    };
    // Manahunger (777): +15% Total Magic Skill Damage behind the Spell tag.
    for (class, skill) in [
        ("pyromancer", "inferno_slash"),
        ("marksman", "homing_missile"),
    ] {
        assert!(
            dps(class, skill, &[777]) > dps(class, skill, &[]) * 1.1,
            "{skill}"
        );
    }
    assert_eq!(dps("viking", "zeal", &[777]), dps("viking", "zeal", &[]));
}

#[test]
fn stacked_buffs_need_a_proc_per_stack() {
    assert_eq!(stacked_uptime(1., 3.), 1.);
    assert_eq!(stacked_uptime(0.4, 1.), 0.4);
    assert!((stacked_uptime(0.5, 3.) - 0.875 / 3.).abs() < 1e-12);
}

fn augment_skill_perf(
    id: &str,
    class_id: &str,
    skill_id: &str,
    proc_toggles: &HashMap<String, bool>,
) -> BuildPerformance {
    let allocated = HashMap::new();
    let inventory: Inventory = HashMap::from([(
        "armor".to_string(),
        EquippedItem {
            base_id: "armors_normal_steel_armor".into(),
            augment: Some(crate::calc::types::AugmentRef {
                id: id.into(),
                level: 7,
            }),
            ..Default::default()
        },
    )]);
    let skill_ranks = HashMap::from([(skill_id.to_string(), 20)]);
    let subskill_ranks = HashMap::new();
    let active_buffs = HashMap::new();
    let custom_stats: Vec<CustomStat> = Vec::new();
    let alloc_tree = HashSet::new();
    let tree_socketed = HashMap::new();
    let enemy_conditions = HashMap::new();
    let player_conditions = HashMap::new();
    let skill_projectiles = HashMap::new();
    let enemy_resistances = HashMap::new();
    let mut deps = empty_deps(
        &allocated,
        &inventory,
        &skill_ranks,
        &subskill_ranks,
        &active_buffs,
        &custom_stats,
        &alloc_tree,
        &tree_socketed,
        &enemy_conditions,
        &player_conditions,
        &skill_projectiles,
        &enemy_resistances,
        proc_toggles,
    );
    deps.class_id = Some(class_id);
    deps.main_skill_id = Some(skill_id);
    compute_build_performance(&deps)
}

#[test]
fn monstrosity_bursts_for_part_of_the_fill_cycle() {
    let none = HashMap::new();
    let fcr = |p: &BuildPerformance| {
        p.stats
            .get("faster_cast_rate")
            .copied()
            .unwrap_or((0., 0.))
            .1
    };
    let gained = fcr(&augment_perf("monstrosity", 7, &none, &none))
        - fcr(&augment_perf("missing_augment", 7, &none, &none));
    // 1000 Manastream stacks fill, then 15 s of +70% cast rate: never the whole time.
    assert!(gained > 0. && gained < 70., "{gained}");
}

#[test]
fn survivors_shield_counts_its_immune_share_when_on() {
    let none = HashMap::new();
    let on = HashMap::from([("augment:survivors_shield".to_string(), true)]);
    let reduced = |p: &BuildPerformance| {
        p.stats
            .get("all_damage_taken_reduced_pct")
            .copied()
            .unwrap_or((0., 0.))
            .1
    };
    let base = reduced(&augment_perf("survivors_shield", 7, &none, &none));
    let gained = reduced(&augment_perf("survivors_shield", 7, &on, &none)) - base;
    // Immune for 3.5 s of every 15 s cooldown.
    assert!((gained - 3.5 / 15. * 100.).abs() < 0.01, "{gained}");
}

#[test]
fn zapper_discharges_a_share_of_lightning_hits_when_toggled() {
    let none = HashMap::new();
    let on = HashMap::from([("augment:zapper".to_string(), true)]);
    let off = augment_skill_perf("zapper", "stormweaver", "charged_bolts", &none);
    let zapped = augment_skill_perf("zapper", "stormweaver", "charged_bolts", &on);
    assert_eq!(off.proc_dps_max, 0.);
    assert!(zapped.proc_dps_max > 0., "{}", zapped.proc_dps_max);
    // 70% of the incoming hit damage, before the target's lightning resistance.
    assert!(zapped.proc_dps_max <= zapped.avg_hit_dps_max.unwrap() * 0.7 + 1e-6);
    // A skill without lightning damage never electrocutes.
    let frost = augment_skill_perf("zapper", "jotunn", "frost_sunder", &on);
    assert_eq!(frost.proc_dps_max, 0.);
}

#[test]
fn longevity_boosts_only_orbiting_skills() {
    let none = HashMap::new();
    let dps = |id: &str, class: &str, skill: &str| {
        augment_skill_perf(id, class, skill, &none)
            .avg_hit_dps_max
            .unwrap_or(0.)
    };
    let orbit = dps("longevity", "paladin", "holy_hammer");
    let plain = dps("missing_augment", "paladin", "holy_hammer");
    assert!(orbit > plain * 1.01, "{orbit} vs {plain}");
    let sunder = dps("longevity", "jotunn", "frost_sunder");
    assert_eq!(sunder, dps("missing_augment", "jotunn", "frost_sunder"));
}

#[test]
fn periodic_and_global_augments_reach_the_damage_stats() {
    let none = HashMap::new();
    let stat = |p: &BuildPerformance, key: &str| p.stats.get(key).copied().unwrap_or((0., 0.)).1;
    let base = augment_perf("missing_augment", 7, &none, &none);
    // Titan's Power: +210% damage for 2 s of every 30 s.
    let titan = augment_perf("titans_power", 7, &none, &none);
    assert!((stat(&titan, "damage") - stat(&base, "damage") - 210. * 2. / 30.).abs() < 1e-6);
    // Infinity: double casts as multicast.
    let infinity = augment_perf("infinity", 7, &none, &none);
    assert_eq!(
        stat(&infinity, "multicast_chance") - stat(&base, "multicast_chance"),
        14.
    );
    // Nordic Winter: Deep Freeze damage taken, while switched on.
    let on = HashMap::from([("augment:nordic_winter".to_string(), true)]);
    let nordic = augment_perf("nordic_winter", 7, &on, &none);
    assert!((stat(&nordic, "damage") - stat(&base, "damage") - 108.5).abs() < 1e-6);
    // Corrosion: +1% damage taken per second under DoT, 10 stacks by default.
    let corrosion_on = HashMap::from([("augment:corrosion".to_string(), true)]);
    let corrosion = augment_perf("corrosion", 7, &corrosion_on, &none);
    assert_eq!(stat(&corrosion, "enemy_damage_taken_increased"), 10.);
    let gravity_on = HashMap::from([("augment:gravity".to_string(), true)]);
    let gravity = augment_perf("gravity", 1, &gravity_on, &none);
    assert!(stat(&gravity, "all_damage_taken_reduced_pct") > 0.);
}

#[test]
fn echoes_of_the_void_recasts_the_skill_on_its_cooldown() {
    let none = HashMap::new();
    let on = HashMap::from([("augment:echoes_of_the_void".to_string(), true)]);
    let off = augment_skill_perf("echoes_of_the_void", "paladin", "holy_hammer", &none);
    let echo = augment_skill_perf("echoes_of_the_void", "paladin", "holy_hammer", &on);
    assert_eq!(off.proc_dps_max, 0.);
    assert!(echo.proc_dps_max > 0.);
    // One cast at +70% every 30 s (no kills configured).
    let step = echo
        .calculation
        .iter()
        .find(|step| step.label().contains("Echoes of the Void"))
        .expect("echo step");
    assert!(step.expression().contains("30"), "{}", step.expression());
}
