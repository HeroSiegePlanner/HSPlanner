//! DPS snapshot of every active skill on a fixed reference build.
//!
//! Not an assertion test: run it to compare planner numbers before and after a
//! model change.
//! `HSP_DPS_SNAPSHOT=/path/out.csv cargo test -p hsplanner-engine dps_snapshot -- --ignored`

use super::*;

const CLASSES: [&str; 24] = [
    "amazon",
    "bard",
    "butcher",
    "demon_slayer",
    "demonspawn",
    "exo",
    "illusionist",
    "jotunn",
    "marauder",
    "marksman",
    "necromancer",
    "nomad",
    "paladin",
    "pirate",
    "plague_doctor",
    "prophet",
    "pyromancer",
    "redneck",
    "samurai",
    "shaman",
    "shield_lancer",
    "stormweaver",
    "viking",
    "white_mage",
];

fn step_value(perf: &BuildPerformance, label: &str) -> Option<Ranged> {
    perf.calculation()
        .iter()
        .rev()
        .find(|s| s.label() == label)
        .map(|s| s.value())
}

fn fmt(v: Option<f64>) -> String {
    v.map_or(String::new(), |x| format!("{x:.3}"))
}

#[test]
#[ignore]
fn dps_snapshot() {
    let out = std::env::var("HSP_DPS_SNAPSHOT").unwrap_or_else(|_| "dps_snapshot.csv".into());
    let mut rows = vec![
        "class,skill,name,actions_per_s,hits_per_cast,hit_avg,hit_dps,combined_dps,dummy_conf"
            .to_string(),
    ];
    // Reference build: level 100, skill rank 20, no gear, no subskills; weapon
    // requirements lifted so attack skills still report.
    let stats = vec![CustomStat {
        stat_key: "skill_restrictions_removed".into(),
        value: "100".into(),
    }];
    let empty_f = HashMap::new();
    let empty_b = HashMap::new();
    let empty_u = HashMap::new();
    let inventory: Inventory = HashMap::new();
    for class in CLASSES {
        // HSP_ALL_BUFFS=1: every buff toggle of the class on.
        let buffs: HashMap<String, bool> = if std::env::var("HSP_ALL_BUFFS").is_ok() {
            crate::calc::data::get_skills_by_class(class)
                .iter()
                .map(|s| (s.id.clone(), true))
                .collect()
        } else {
            HashMap::new()
        };
        for spec in crate::calc::data::get_skills_by_class(class) {
            if spec.kind != crate::calc::types::SkillKind::Active {
                continue;
            }
            // HSP_ALL_SKILLS=1: every skill of the class at rank 20 (synergies on).
            let ranks: HashMap<String, u32> = if std::env::var("HSP_ALL_SKILLS").is_ok() {
                crate::calc::data::get_skills_by_class(class)
                    .iter()
                    .map(|s| (s.id.clone(), 20))
                    .collect()
            } else {
                [(spec.id.clone(), 20)].into_iter().collect()
            };
            let perf = compute_build_performance(&BuildPerformanceDeps {
                class_id: Some(class),
                level: 100,
                allocated_attrs: &HashMap::new(),
                inventory: &inventory,
                skill_ranks: &ranks,
                subskill_ranks: &empty_u,
                active_aura_id: None,
                active_buffs: &buffs,
                custom_stats: &stats,
                allocated_tree_nodes: &HashSet::new(),
                tree_socketed: &HashMap::new(),
                main_skill_id: Some(spec.id.as_str()),
                enemy_conditions: &empty_b,
                player_conditions: &HashMap::new(),
                skill_projectiles: &HashMap::new(),
                enemy_resistances: &HashMap::new(),
                proc_toggles: &empty_b,
                kills_per_sec: 0.0,
                entity_rates: &empty_f,
                stack_counts: &HashMap::new(),
                granted_skill_ranks: None,
                difficulty: None,
            });
            let rate = step_value(&perf, "Actions per second")
                .or_else(|| step_value(&perf, "Entity actions per second"))
                .map(|r| r.1)
                .or_else(|| {
                    perf.attack_damage
                        .as_ref()
                        .map(|a| a.attacks_per_second_max)
                });
            rows.push(format!(
                "{class},{},{},{},{},{},{},{},{}",
                spec.id,
                spec.name.replace(',', " "),
                fmt(rate),
                fmt(step_value(&perf, "Dummy hits per use")
                    .map(|h| h.1)
                    .or(perf.hits_per_cast.map(|h| h.1))
                    .or(Some(1.0))),
                fmt(perf
                    .attack_damage
                    .as_ref()
                    .map(|a| a.combined_avg_max as f64)
                    .or(perf.damage.as_ref().map(|d| d.avg_max as f64))),
                fmt(perf.hit_dps_max),
                fmt(perf.combined_dps_max),
                spec.dummy_hits.as_ref().map_or("-".to_string(), |d| d
                    .confidence
                    .clone()
                    .unwrap_or_default()),
            ));
        }
    }
    std::fs::write(&out, rows.join("\n") + "\n").expect("write snapshot");
    eprintln!("wrote {} rows to {out}", rows.len() - 1);
}

#[test]
fn tick_hits_matches_rule_20_table() {
    // tools/tick_hits.py: (lifetime s, tick s) -> hits, active = life*60 - 2.
    for (life, tick, want) in [
        (1.25, 0.5, 3),
        (1.0, 0.5, 2),
        (2.0, 0.5, 4),
        (3.0, 0.5, 6),
        (4.0, 0.33, 12),
        (4.5, 0.4, 11),
        (5.0, 0.25, 19),
        (2.25, 0.5, 5),
    ] {
        let active = (life * 60.0_f64).round() as u32 - 2;
        assert_eq!(
            tick_hits(active, tick * 60.0, 0, 0),
            want,
            "{life} s / {tick} s"
        );
    }
}

fn dummy_hits_with(class: &str, skill: &str, subskills: &[(&str, u32)]) -> f64 {
    dummy_hits_with_stats(class, skill, subskills, &[])
}

fn dummy_hits_with_stats(
    class: &str,
    skill: &str,
    subskills: &[(&str, u32)],
    custom_stats: &[CustomStat],
) -> f64 {
    dummy_hits_of(class, skill, subskills, custom_stats, None)
}

/// The same with `projectiles` configured for the skill.
fn dummy_hits_at(class: &str, skill: &str, subskills: &[(&str, u32)], projectiles: u32) -> f64 {
    dummy_hits_of(class, skill, subskills, &[], Some(projectiles))
}

fn dummy_hits_of(
    class: &str,
    skill: &str,
    subskills: &[(&str, u32)],
    custom_stats: &[CustomStat],
    projectiles: Option<u32>,
) -> f64 {
    let ranks: HashMap<String, u32> = [(skill.to_string(), 20)].into_iter().collect();
    let sub_ranks: HashMap<String, u32> = subskills
        .iter()
        .map(|(id, r)| (subskill_key(skill, id), *r))
        .collect();
    let volley: HashMap<String, u32> = projectiles
        .map(|n| (skill.to_string(), n))
        .into_iter()
        .collect();
    let perf = compute_build_performance(&BuildPerformanceDeps {
        class_id: Some(class),
        level: 100,
        allocated_attrs: &HashMap::new(),
        inventory: &HashMap::new(),
        skill_ranks: &ranks,
        subskill_ranks: &sub_ranks,
        active_aura_id: None,
        active_buffs: &HashMap::new(),
        custom_stats,
        allocated_tree_nodes: &HashSet::new(),
        tree_socketed: &HashMap::new(),
        main_skill_id: Some(skill),
        enemy_conditions: &HashMap::new(),
        player_conditions: &HashMap::new(),
        skill_projectiles: &volley,
        enemy_resistances: &HashMap::new(),
        proc_toggles: &HashMap::new(),
        kills_per_sec: 0.0,
        entity_rates: &HashMap::new(),
        stack_counts: &HashMap::new(),
        granted_skill_ranks: None,
        difficulty: None,
    });
    step_value(&perf, "Dummy hits per use")
        .expect("dummy hits")
        .1
}

#[test]
fn skill_duration_stretches_storm_cloud_and_blade_barrier() {
    let stat = |key: &str, value: &str| CustomStat {
        stat_key: key.into(),
        value: value.into(),
    };
    // 8 s cloud at +25% Skill Duration: 20 ticks instead of 17.
    let cloud = dummy_hits_with_stats(
        "stormweaver",
        "storm_cloud",
        &[],
        &[stat("skill_duration", "25")],
    );
    assert!((cloud - 20.0).abs() < 1e-9, "{cloud}");
    // Barrier Extension r5 (+50%): the orbit simulation gives 1.50x the 35 hits.
    let unlocked = [stat("skill_restrictions_removed", "100")];
    let base = dummy_hits_with_stats("samurai", "blade_barrier", &[], &unlocked);
    let longer = dummy_hits_with_stats(
        "samurai",
        "blade_barrier",
        &[("barrier_extension", 5)],
        &unlocked,
    );
    assert!((base - 35.0).abs() < 1e-9, "{base}");
    assert!((longer / base - 1.5).abs() < 0.02, "{longer}");
}

#[test]
fn comet_extras_fall_on_the_cursor_and_volcano_stretches_with_duration() {
    let stat = |key: &str, value: &str| CustomStat {
        stat_key: key.into(),
        value: value.into(),
    };
    // Every extra comet falls on the cursor point, 30 px from the dummy.
    let comets = dummy_hits_with_stats(
        "pyromancer",
        "comet",
        &[],
        &[stat("additional_spell_projectile", "1")],
    );
    assert!((comets - 2.0).abs() < 1e-9, "{comets}");
    // 4 s volcano at +25% Skill Duration: 5 s of 0.5 s ticks.
    let volcano = dummy_hits_with_stats(
        "pyromancer",
        "volcano",
        &[],
        &[stat("skill_duration", "25")],
    );
    let want = 8.0 * tick_hits(298, 30.0, 0, 0) as f64 / tick_hits(238, 30.0, 0, 0) as f64;
    assert!((volcano - want).abs() < 1e-9, "{volcano} vs {want}");
}

#[test]
fn mine_field_ring_mines_reach_the_dummy_only_at_rank_one() {
    // 40 % r mines; rank 1 puts two ring mines below the cursor point, within the 37.6 px reach.
    for (rank, want) in [(1, 1.2), (2, 0.8), (3, 1.2)] {
        let hits = dummy_hits_with("marksman", "landmine", &[("mine_field", rank)]);
        assert!((hits - want).abs() < 1e-9, "rank {rank}: {hits}");
    }
}

#[test]
fn temporal_marksman_fires_one_lobbed_arrow_per_attack() {
    // Viking 3, Marksman 1, Pyromancer 1 hits, weighted by their attack rates.
    let base = dummy_hits_with("illusionist", "temporal_heroes", &[]);
    assert!((base - 1.67).abs() < 1e-9, "{base}");
    let augmented = dummy_hits_with(
        "illusionist",
        "temporal_heroes",
        &[("augmented_heroics", 1)],
    );
    assert!((augmented - 1.67 * 1.77).abs() < 1e-9, "{augmented}");
}

#[test]
fn holy_hammer_band_uses_the_full_size_hammer() {
    // The cast writes scale 1.0 over Create's 0.75: r 27 + 12 = 39 px band, 78 of every 87 px of spiral.
    let hits = dummy_hits_with("paladin", "holy_hammer", &[]);
    assert!((hits - 0.9).abs() < 1e-9, "{hits}");
    // Size bonuses widen every spiral hammer and add up in its scale.
    let colossus = dummy_hits_with("paladin", "holy_hammer", &[("colossus_hammer", 1)]);
    assert!((colossus - 0.9 * 1.104).abs() < 1e-9, "{colossus}");
    let both = dummy_hits_with(
        "paladin",
        "holy_hammer",
        &[("colossus_hammer", 1), ("orbital_light", 1)],
    );
    assert!((both - 0.9 * (1.0 + 0.104 + 0.208)).abs() < 1e-9, "{both}");
}

#[test]
fn cannonball_chain_finds_no_second_target_on_a_lone_dummy() {
    // The chain skips the enemy the ball hit; its pop-up bomb hits instead, so longer chains add nothing.
    let base = dummy_hits_with("pirate", "cannonball", &[]);
    assert!((base - 5.0).abs() < 1e-9, "{base}");
    let scatter = dummy_hits_with("pirate", "cannonball", &[("cannon_scatter", 3)]);
    assert!((scatter - 5.0).abs() < 1e-9, "{scatter}");
}

#[test]
fn hydras_breeze_cones_hit_as_the_fan_lays_them_out() {
    // Capped at x1.25, cones 15 deg apart reach the dummy only within 7.5 deg: 2, 1, 2 hit.
    for (rank, want) in [(1, 2.0), (2, 1.0), (3, 2.0)] {
        let hits = dummy_hits_with("pyromancer", "breath_of_fire", &[("hydras_breeze", rank)]);
        assert!((hits - want).abs() < 1e-9, "rank {rank}: {hits}");
    }
    // With Molten Orb each of the 1 + r orbs breathes at the dummy.
    let orbs = [("hydras_breeze", 2), ("molten_orb", 2)];
    let hits = dummy_hits_with("pyromancer", "breath_of_fire", &orbs);
    assert!((hits - 15.0).abs() < 1e-9, "{hits}");
}

#[test]
fn extra_projectiles_land_as_each_fan_lays_them_out() {
    // Fireball's volley leaves 6 deg off-centre, so 1..5 balls 12 deg apart hit 1, 1, 2, 1, 2;
    // Breath of Fire's centred cones hit 1, 2, 1, 2, 1.
    let fans = [
        ("fireball", [1.0, 1.0, 2.0, 1.0, 2.0]),
        ("breath_of_fire", [1.0, 2.0, 1.0, 2.0, 1.0]),
    ];
    for (skill, want) in fans {
        let hits: Vec<f64> = (1..=5)
            .map(|n| dummy_hits_at("pyromancer", skill, &[], n))
            .collect();
        assert_eq!(hits, want, "{skill}");
    }
}

#[test]
fn a_fractional_extra_projectile_count_takes_the_fans_expected_hits() {
    let fan = crate::calc::types::DummyHitsSpec {
        base: 1.0,
        by_projectiles: Some(vec![1.0, 1.0, 2.0]),
        per_extra_projectile: 0.5,
        ..Default::default()
    };
    let hits: Vec<f64> = [0.0, 1.0, 1.5, 2.0, 4.0]
        .into_iter()
        .map(|extra| fan.hits_with(extra))
        .collect();
    assert_eq!(hits, [1.0, 1.0, 1.5, 2.0, 3.0]);
}

#[test]
fn a_negated_requirement_holds_only_while_no_sibling_named_is_learned() {
    let hits = |nodes: &[(&str, u32)]| dummy_hits_with("pyromancer", "fireball", nodes);
    assert!((hits(&[("orbital_fire", 3)]) - 13.0).abs() < 1e-9);
    // Path of Destruction's ball wins over Orbital Fire's ring and flies once per orbital ball.
    let both = hits(&[("orbital_fire", 3), ("path_of_destruction", 1)]);
    assert!((both - 4.6 * 13.0).abs() < 1e-9, "{both}");
    // Splitfire's splits come out of the plain ball only.
    let split = hits(&[("splitfire", 3), ("orbital_fire", 3)]);
    assert!((split - 13.0).abs() < 1e-9, "{split}");
    assert!((hits(&[("splitfire", 3)]) - 10.0).abs() < 1e-9);
}

#[test]
fn requirements_joined_by_and_must_all_hold() {
    let hits = |nodes: &[(&str, u32)]| dummy_hits_with("pyromancer", "hydra", nodes);
    // The Herder's floor(N / 2) cap of N = 1 + 2r hydras, but never the lone Kraken's.
    let pack = [("hydra_herder", 1), ("more_heads_more_fire", 5)];
    assert!((hits(&pack) - 0.4545).abs() < 1e-9, "{}", hits(&pack));
    assert!((hits(&[("more_heads_more_fire", 5)]) - 1.0).abs() < 1e-9);
    assert!((hits(&[("hydra_herder", 1)]) - 1.0).abs() < 1e-9);
    let kraken = [
        ("hydra_herder", 1),
        ("more_heads_more_fire", 5),
        ("scorching_kraken", 1),
    ];
    assert!((hits(&kraken) - 2.0).abs() < 1e-9, "{}", hits(&kraken));
}

#[test]
fn sand_gush_waves_need_the_controller_of_sandstorm_or_sand_tornado() {
    // Base use: the player-centred wave; its two tornadoes miss a dummy within 20 px.
    let base = dummy_hits_with("nomad", "sand_gush", &[]);
    assert!((base - 1.0).abs() < 1e-9, "{base}");
    for (node, set) in [("sandstorm", 41.34), ("sand_tornado", 7.0)] {
        let hits = dummy_hits_with("nomad", "sand_gush", &[(node, 1)]);
        assert!((hits - set).abs() < 1e-9, "{node}: {hits}");
    }
    // Without the controller a tornado bonus only grows the script tornadoes' graze.
    let winds = dummy_hits_with("nomad", "sand_gush", &[("gushing_winds", 1)]);
    assert!((winds - 1.00744).abs() < 1e-9, "{winds}");
    let storm = dummy_hits_with(
        "nomad",
        "sand_gush",
        &[("sandstorm", 1), ("desert_storm", 1)],
    );
    assert!((storm - (41.34 + 10.86749)).abs() < 1e-9, "{storm}");
}

#[test]
fn sand_vortex_keeps_hitting_while_it_fades() {
    let hits = dummy_hits_with("nomad", "sand_vortex", &[]);
    assert!((hits - 13.0).abs() < 1e-9, "{hits}");
}

#[test]
fn lunar_orbit_casts_one_moon_until_lunar_architect() {
    // One moon on the next ring of the player's counter, dummy at 72 px.
    let base = dummy_hits_with("exo", "lunar_orbit", &[]);
    assert!((base - 2.6).abs() < 1e-9, "{base}");
    // Extrasolar Moons adds moons only inside Lunar Architect's branch.
    let lone = dummy_hits_with("exo", "lunar_orbit", &[("extrasolar_moons", 2)]);
    assert!((lone - 2.6).abs() < 1e-9, "{lone}");
    let architect = dummy_hits_with("exo", "lunar_orbit", &[("lunar_architect", 1)]);
    assert!((architect - 13.8).abs() < 1e-9, "{architect}");
    let both = dummy_hits_with(
        "exo",
        "lunar_orbit",
        &[("lunar_architect", 1), ("extrasolar_moons", 2)],
    );
    assert!((both - 18.2).abs() < 1e-9, "{both}");
}

#[test]
fn black_hole_keeps_hitting_while_it_shrinks() {
    let hits = dummy_hits_with("exo", "black_hole", &[]);
    assert!((hits - 12.0).abs() < 1e-9, "{hits}");
}

#[test]
fn solar_dash_burns_the_dummy_through_one_loop_round_the_cursor() {
    // With the cursor held on the dummy the dash turns back at it, loops once and the player
    // cancels over it: the 8 flames it drops and the aura it ends in tick the dummy 26 times.
    let hits = dummy_hits_with("exo", "solar_dash", &[]);
    assert!((hits - 26.0).abs() < 1e-9, "{hits}");
}

#[test]
fn circle_of_guardians_strikes_miss_a_dummy_far_under_or_just_above_a_guardian() {
    // The strike starts 32 px above the guardian: it hits 0.875 of the dummy's places on the ring.
    let hits = dummy_hits_with("illusionist", "circle_of_guardians", &[]);
    assert!((hits - 0.875).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_leaves_the_single_holy_bolt_hit() {
    // The base bolt has no tick (only Divine Assbeating adds one), so it hits once.
    let stat = CustomStat {
        stat_key: "skill_duration".into(),
        value: "50".into(),
    };
    let hits = dummy_hits_with_stats("paladin", "holy_bolt", &[], &[stat]);
    assert!((hits - 1.0).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_leaves_the_plague_doctor_base_hits() {
    // Miasma's and Toxic Flask's ticking clouds belong to sub-skills, not the base use.
    let stat = |key: &str, value: &str| CustomStat {
        stat_key: key.into(),
        value: value.into(),
    };
    let longer = [
        stat("skill_duration", "50"),
        stat("skill_restrictions_removed", "100"),
    ];
    let miasma = dummy_hits_with_stats("plague_doctor", "miasma", &[], &longer);
    assert!((miasma - 2.0).abs() < 1e-9, "{miasma}");
    let flask = dummy_hits_with_stats("plague_doctor", "toxic_flask", &[], &longer);
    assert!((flask - 1.0).abs() < 1e-9, "{flask}");
}

#[test]
fn plague_rats_with_the_24_px_mask_hit_less_off_axis() {
    // Rats at +-10 deg pass 27.8 px from the dummy and hit for 47.9 % of aim directions.
    let rats = dummy_hits_with("plague_doctor", "plague_of_rats", &[]);
    assert!((rats - 1.48).abs() < 1e-9, "{rats}");
}

#[test]
fn skill_duration_leaves_the_passing_shurikens() {
    // Each single-hit shuriken flies past the dummy in ~5 frames; a longer life adds no hit.
    let stat = |key: &str, value: &str| CustomStat {
        stat_key: key.into(),
        value: value.into(),
    };
    let longer = [
        stat("skill_duration", "50"),
        stat("skill_restrictions_removed", "100"),
    ];
    let hits = dummy_hits_with_stats("samurai", "shuriken_throw", &[], &longer);
    assert!((hits - 6.0).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_leaves_the_single_lightning_surge_ray() {
    // The ticking tether exists only with Concurrent Current; the base ray hits once.
    let stat = CustomStat {
        stat_key: "skill_duration".into(),
        value: "50".into(),
    };
    let hits = dummy_hits_with_stats("stormweaver", "lightning_surge", &[], &[stat]);
    assert!((hits - 1.0).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_leaves_the_two_torrent_explosions() {
    // The ticking vortex is Whirlpool's; the base marker makes two single-hit explosions.
    let stat = |key: &str, value: &str| CustomStat {
        stat_key: key.into(),
        value: value.into(),
    };
    let longer = [
        stat("skill_duration", "50"),
        stat("skill_restrictions_removed", "100"),
    ];
    let hits = dummy_hits_with_stats("pirate", "torrent", &[], &longer);
    assert!((hits - 2.0).abs() < 1e-9, "{hits}");
}

#[test]
fn torrent_markers_leave_the_cursor_with_extra_projectiles() {
    // With n > 1 the markers ring the cursor 70 px out; only their r 80 second blast reaches: 2, 2, 3, 4, 4 hits.
    let with = |extra: &str| {
        let stats = [
            CustomStat {
                stat_key: "additional_spell_projectile".into(),
                value: extra.into(),
            },
            CustomStat {
                stat_key: "skill_restrictions_removed".into(),
                value: "100".into(),
            },
        ];
        dummy_hits_with_stats("pirate", "torrent", &[], &stats)
    };
    assert!((with("1") - 2.5).abs() < 1e-9, "{}", with("1"));
    assert!((with("4") - 4.0).abs() < 1e-9, "{}", with("4"));
}

#[test]
fn multinet_extra_net_lands_past_the_dummy() {
    // The extra net lands 64 px further along the aim, outside the 43 px blast reach.
    let unlocked = [CustomStat {
        stat_key: "skill_restrictions_removed".into(),
        value: "100".into(),
    }];
    let hits = dummy_hits_with_stats(
        "marauder",
        "retiarius_net",
        &[("multinet_throw", 5)],
        &unlocked,
    );
    assert!((hits - 1.0).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_leaves_the_passing_shadow_bolt() {
    // The bolt's 3 ticks land while it crosses the dummy (frames 31-49 of 120), not over its life.
    let stat = CustomStat {
        stat_key: "skill_duration".into(),
        value: "50".into(),
    };
    let hits = dummy_hits_with_stats("white_mage", "shadow_bolt", &[], &[stat]);
    assert!((hits - 3.0).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_leaves_the_marching_black_mass() {
    // Each cultist hits once while it marches past; a longer life only lengthens the march.
    let stat = CustomStat {
        stat_key: "skill_duration".into(),
        value: "50".into(),
    };
    let hits = dummy_hits_with_stats("white_mage", "black_mass", &[], &[stat]);
    assert!((hits - 15.0).abs() < 1e-9, "{hits}");
}

#[test]
fn skill_duration_stretches_the_four_second_shredder_trap() {
    // The case sets destroyTimer to 4 s (240 frames); +50% gives 358 active frames = 15 ticks.
    let stat = |key: &str, value: &str| CustomStat {
        stat_key: key.into(),
        value: value.into(),
    };
    let longer = [
        stat("skill_duration", "50"),
        stat("skill_restrictions_removed", "100"),
    ];
    let hits = dummy_hits_with_stats("demon_slayer", "shredder_trap", &[], &longer);
    let want = 10.0 * tick_hits(358, 24.0, 0, 0) as f64 / tick_hits(238, 24.0, 0, 0) as f64;
    assert!((hits - want).abs() < 1e-9, "{hits} vs {want}");
}

#[test]
fn bone_barrage_bones_all_cross_the_dummy_on_the_aim_line() {
    // Offsets -12, -6, then 0/+6 px off the aim line: every bone's box crosses the dummy.
    let hits = dummy_hits_with("demonspawn", "bone_barrage", &[]);
    assert!((hits - 20.0).abs() < 1e-9, "{hits}");
}

#[test]
fn subskill_dummy_effects_change_hits() {
    let base = dummy_hits_with("shaman", "twisters", &[]);
    assert!((base - 1.36).abs() < 1e-9, "{base}");
    // Explosive Gust: an explosion on every hit doubles the hits.
    let gust = dummy_hits_with("shaman", "twisters", &[("explosive_gust", 1)]);
    assert!((gust - 2.0 * base).abs() < 1e-9, "{gust}");
    // Twistering Multitude r3: the card's H(6) = 2.72 replaces the projectile slope.
    let multi = dummy_hits_with("shaman", "twisters", &[("twistering_multitude", 3)]);
    assert!((multi - (base + 1.36)).abs() < 1e-9, "{multi}");
}
