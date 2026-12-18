use super::*;

fn rate(p: &BuildPerformance) -> f64 {
    let steps = p.calculation();
    let step = steps
        .iter()
        .rev()
        .find(|s| s.label() == "Actions per second");
    step.unwrap().value().1
}

#[test]
fn amazon_neutral_elemental_hits_match_executable_coefficients() {
    // Supplied YYC: Amazon constructor + inherited zero intercept from s_TalentInfo.
    // Independently fixed neutral outputs at ranks 1/10/20; LoadTalentDamage ceil.
    for (id, expected) in [
        ("noxious_strike", [25, 151, 291]),
        ("caustic_spearhead", [13, 125, 250]),
        ("leaping_ambush", [28, 280, 560]),
        ("death_from_above", [22, 220, 440]),
        ("toxic_remains", [18, 180, 360]),
        ("envenom", [28, 280, 560]),
        ("astropes_gift", [18, 90, 170]),
        ("rebound", [8, 75, 149]),
        ("spearnage", [15, 150, 300]),
        ("storm_dash", [13, 125, 250]),
        ("thunder_fury", [20, 200, 400]),
    ] {
        let spec = data::get_skills_by_class("amazon")
            .iter()
            .find(|s| s.id == id)
            .unwrap();
        let skill = skill_spec_to_calc_skill(spec);
        for (rank, expected) in [1.0, 10.0, 20.0].into_iter().zip(expected) {
            let hit = compute_skill_damage(&SkillInput {
                skill: &skill,
                allocated_rank: rank,
                attributes: &HashMap::new(),
                stats: &HashMap::new(),
                skill_ranks_by_name: &HashMap::new(),
                skills_by_name: &HashMap::new(),
                item_skill_bonuses: &HashMap::new(),
                enemy_conditions: &HashMap::new(),
                enemy_resistances: &HashMap::new(),
                scoped: &HashMap::new(),
                projectile_count: 1,
                of_total_damage: 0.0,
                conversion_flat: 0.0,
                conversion_skill_damage_pct: 0.0,
            })
            .unwrap();
            assert_eq!(
                (hit.hit_min, hit.hit_max),
                (expected, expected),
                "{id} rank{rank}"
            );
        }
    }
}

#[test]
fn amazon_transformations_retain_damage_instead_of_subtracting_their_percentage() {
    for (skill, node, pct, max_rank) in [
        ("leaping_ambush", "master_of_agility", 30.0, 3),
        ("storm_dash", "agility_over_power", 15.0, 5),
    ] {
        let base = perf("amazon", skill, 10, &[], &[]).damage.unwrap().hit_max;
        for rank in 1..=max_rank {
            let changed = perf("amazon", skill, 10, &[(node, rank)], &[]);
            assert_eq!(
                changed.damage.unwrap().hit_max,
                (base as f64 * pct * rank as f64 / 100.0).floor() as i64,
                "{skill} r{rank}"
            );
        }
    }
}

#[test]
fn amazon_secondary_payloads_do_not_inflate_primary_hits() {
    for (skill, node) in [
        ("caustic_spearhead", "venomous_touch"),
        ("caustic_spearhead", "venomous_burst"),
        ("rebound", "rebomb"),
        ("rebound", "kickback_projectile"),
        ("astropes_gift", "thundering_storm"),
        ("leaping_ambush", "arc_of_spears"),
    ] {
        let base = perf("amazon", skill, 10, &[], &[]);
        let changed = perf("amazon", skill, 10, &[(node, 1)], &[]);
        assert_eq!(
            base.damage.as_ref().unwrap().hit_max,
            changed.damage.as_ref().unwrap().hit_max,
            "{skill}:{node}"
        );
        assert!(changed
            .calculation()
            .iter()
            .any(|s| s.label().starts_with("Model note ·")));
    }
}

#[test]
fn amazon_storm_orbs_use_cooldown_and_not_unconditional_extra_hits() {
    let result = perf("amazon", "storm_dash", 10, &[("storm_orbs", 1)], &[]);
    assert_eq!(result.damage.as_ref().unwrap().projectile_count, 1);
    assert!((result.skill_costs["storm_dash"].cast_rate_max.unwrap() - 1.0 / 2.25).abs() < 1e-9);
}

#[test]
fn amazon_storm_orbs_add_three_chains_an_orb_to_each_dash() {
    let one = perf("amazon", "storm_dash", 10, &[("storm_orbs", 1)], &[]);
    let three = perf("amazon", "storm_dash", 10, &[("storm_orbs", 3)], &[]);
    let got = three.avg_hit_dps_max.unwrap() / one.avg_hit_dps_max.unwrap();
    // 2 discharges and 6r orb chains a dash, both ranks under the orbs' 2.25 s cooldown.
    assert!((got - 20. / 8.).abs() < 1e-9, "{got}");
}

#[test]
fn amazon_storm_gates_blink_ends_the_use_a_step_in_and_its_storm_takes_the_hits() {
    let leap = perf("amazon", "storm_dash", 10, &[], &[]);
    let gates = perf("amazon", "storm_dash", 10, &[("storm_gates", 1)], &[]);
    // The blink lands 1 Step in, not the leap's 24, and its storm's 8 hits replace the 2 chains.
    assert!(rate(&gates) > rate(&leap));
    let got = gates.avg_hit_dps_max.unwrap() / leap.avg_hit_dps_max.unwrap();
    let expected = 8. * rate(&gates) / (2. * rate(&leap));
    assert!((got - expected).abs() < 1e-9, "{got} vs {expected}");
}

#[test]
fn amazon_pillar_of_storm_never_attacks_so_it_leaves_dps_alone() {
    for shaping in [&[][..], &[("storm_gates", 1)][..]] {
        let without = perf("amazon", "storm_dash", 10, shaping, &[]);
        let with: Vec<_> = shaping
            .iter()
            .copied()
            .chain([("pillar_of_storm", 3)])
            .collect();
        let with = perf("amazon", "storm_dash", 10, &with, &[]);
        let (got, base) = (
            with.avg_hit_dps_max.unwrap(),
            without.avg_hit_dps_max.unwrap(),
        );
        assert!(
            (got / base - 1.).abs() < 1e-9,
            "{shaping:?}: {got} vs {base}"
        );
    }
}

#[test]
fn amazon_death_waves_are_separate_from_projectiles_and_rehit_interval() {
    let base = perf("amazon", "death_from_above", 10, &[], &[]);
    let waves = perf(
        "amazon",
        "death_from_above",
        10,
        &[("storm_of_spears", 2)],
        &[],
    );
    assert_eq!(waves.damage.as_ref().unwrap().projectile_count, 1);
    // The rain lands 4 hits on the dummy (dps_cards, rule 20); each of the
    // 1 + 8 waves repeats it.
    assert_eq!(waves.hits_per_cast, Some((36.0, 36.0)));
    // Storm of Spears adds a 4 s cooldown (dps_cards p14, GetTalentCooldown),
    // so the 9x hits come at one use per 4 s instead of the attack rate.
    assert!((rate(&waves) - 0.25).abs() < 1e-9);
    let expected = 9.0 * rate(&waves) / rate(&base);
    assert!(
        (waves.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap() - expected).abs() < 1e-9
    );
}

#[test]
fn amazon_death_dual_and_detonation_raise_dps_only_through_their_dummy_hits() {
    let base = perf("amazon", "death_from_above", 10, &[], &[]);
    for (node, rank, ratio) in [
        ("dual_spearshower", 5, 1.15),
        ("detonation_shower", 3, 1.36),
    ] {
        let changed = perf("amazon", "death_from_above", 10, &[(node, rank)], &[]);
        let got = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        assert!((got - ratio).abs() < 1e-9, "{node} {rank}: {got}");
    }
}

#[test]
fn amazon_caustic_fan_and_wounds_raise_dps_only_through_their_dummy_hits() {
    let base = perf("amazon", "caustic_spearhead", 10, &[], &[]);
    for (node, rank, ratio) in [
        ("stocked_quiver", 1, 1.),
        ("stocked_quiver", 2, 4. / 3.),
        ("arrow_wound", 1, 1.045),
        ("erupting_spearheads", 2, 1.018),
    ] {
        let changed = perf("amazon", "caustic_spearhead", 10, &[(node, rank)], &[]);
        let got = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        assert!((got - ratio).abs() < 1e-9, "{node} {rank}: {got}");
    }
}

#[test]
fn amazon_powerstasis_doubles_only_expected_elemental_damage() {
    let base = perf("amazon", "astropes_gift", 10, &[], &[]);
    let changed = perf("amazon", "astropes_gift", 10, &[("powerstasis", 5)], &[]);
    let a = base.attack_damage.unwrap();
    let b = changed.attack_damage.unwrap();
    assert_eq!(a.physical_avg_max, b.physical_avg_max);
    assert_eq!(a.poison_hit_max, b.poison_hit_max);
    assert!((b.poison_avg_max as f64 - a.poison_avg_max as f64 * 1.25).abs() <= 1.0);
}

#[test]
fn amazon_weapon_requirements_do_not_grant_bonuses_when_unarmed() {
    for (skill, node) in [
        ("noxious_strike", "corrosive_reach"),
        ("rebound", "marksmanship"),
        ("astropes_gift", "master_of_javelin"),
    ] {
        let base = perf("amazon", skill, 10, &[], &[]);
        let changed = perf("amazon", skill, 10, &[(node, 3)], &[]);
        assert_eq!(base.avg_hit_dps_max, changed.avg_hit_dps_max, "{skill}");
    }
}

#[test]
fn amazon_envenova_keeps_its_retained_damage_in_own_proc_scope() {
    let spec = data::get_skills_by_class("amazon")
        .iter()
        .find(|s| s.id == "envenom")
        .unwrap();
    let owner = crate::calc::stats::skill_spec_to_subskill_owner(spec);
    let ranks = HashMap::from([(subskill_key("envenom", "envenova"), 2)]);
    let agg = crate::calc::subskill::aggregate_subskill_stats(&owner, &ranks, None);
    assert_eq!(agg.stats.get("retained_damage_percent"), Some(&70.0));
    assert!(!agg.stats.contains_key("of_total_damage"));
    let scoped = agg.stats.into_iter().map(|(k, v)| (k, (v, v))).collect();
    let skill = skill_spec_to_calc_skill(spec);
    let damage = compute_skill_damage(&SkillInput {
        skill: &skill,
        allocated_rank: 10.0,
        attributes: &HashMap::new(),
        stats: &HashMap::new(),
        skill_ranks_by_name: &HashMap::new(),
        skills_by_name: &HashMap::new(),
        item_skill_bonuses: &HashMap::new(),
        enemy_conditions: &HashMap::new(),
        enemy_resistances: &HashMap::new(),
        scoped: &scoped,
        projectile_count: 1,
        of_total_damage: 0.0,
        conversion_flat: 0.0,
        conversion_skill_damage_pct: 0.0,
    })
    .unwrap();
    assert_eq!(damage.hit_max, 196); // 28*10*0.70, not 28*10*1.70.
}

#[test]
fn amazon_speed_conversion_is_own_multiplier_not_flat_damage() {
    let result = perf_with_stats(
        "amazon",
        "death_from_above",
        10,
        &[("need_for_speed", 2)],
        &[("movement_speed", "100")],
        1.0,
    );
    let d = result.damage.unwrap();
    let generic = d
        .calculation()
        .iter()
        .find(|s| s.label() == "Damage after generic helper rounding")
        .unwrap()
        .value()
        .1;
    let speed = result.stats["movement_speed"].1;
    assert_eq!(
        d.hit_max,
        (generic * (1.0 + speed * 0.20 / 100.0)).floor() as i64
    );
}

#[test]
fn amazon_third_strike_bonus_changes_average_but_not_every_hit() {
    let base = perf("amazon", "noxious_strike", 10, &[], &[]);
    let third = perf("amazon", "noxious_strike", 10, &[("noxian_slash", 5)], &[]);
    let a = base.attack_damage.unwrap();
    let b = third.attack_damage.unwrap();
    assert_eq!(
        (a.physical_hit_max, a.poison_hit_max),
        (b.physical_hit_max, b.poison_hit_max)
    );
    assert!(b.physical_avg_max > a.physical_avg_max);
    assert!(b.poison_avg_max > a.poison_avg_max);
    assert_eq!(a.projectile_count, b.projectile_count);
}

#[test]
fn amazon_noxious_bolts_spears_and_turns_raise_dps_only_through_their_dummy_hits() {
    let base = perf("amazon", "noxious_strike", 10, &[], &[]);
    for (node, rank, ratio) in [
        ("noxious_bolts", 1, 1.0),
        ("noxious_bolts", 2, 2.1887 / 1.89),
        ("spinning_speartips", 1, (1.89 + 0.6667) / 1.89),
        ("noxious_sequence", 2, (1.89 + 0.717) / 1.89),
    ] {
        let changed = perf("amazon", "noxious_strike", 10, &[(node, rank)], &[]);
        let got = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        assert!((got - ratio).abs() < 1e-9, "{node} {rank}: {got}");
    }
}

#[test]
fn amazon_astropes_storm_pulse_and_eye_raise_dps_only_through_their_dummy_hits() {
    let base = perf("amazon", "astropes_gift", 10, &[], &[]);
    let eye_and_all = [
        ("eye_of_storm", 1),
        ("thundering_storm", 3),
        ("surging_stormbolt", 3),
        ("astropes_revenge", 5),
    ];
    for (ranks, hits) in [
        (&[("thundering_storm", 1)][..], 8.25),
        (
            &[("thundering_storm", 1), ("astropes_revenge", 5)][..],
            8.25,
        ),
        (&[("surging_stormbolt", 2)][..], 2. + 1.3103),
        (&eye_and_all[..], 1.),
    ] {
        let changed = perf("amazon", "astropes_gift", 10, ranks, &[]);
        let got = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        assert!((got - hits / 2.).abs() < 1e-9, "{ranks:?}: {got}");
    }
}

#[test]
fn amazon_rebound_cascade_raises_dps_only_through_its_dummy_hits() {
    let base = perf("amazon", "rebound", 10, &[], &[]);
    let (p, e) = (0.11, 0.89);
    for (ranks, hits) in [
        (&[("jumping_spear", 3)][..], p + 3. * e),
        (&[("rebomb", 3)][..], p + e * (1.24 + 2. * 1.24 * 1.24)),
        (&[("kickback_projectile", 2)][..], p + e * (2. + 1.8)),
        (&[("splitting_speartip", 1)][..], (p + 2. * e) * 1.04),
        (&[("orbital_rebound", 1)][..], p),
    ] {
        let changed = perf("amazon", "rebound", 10, ranks, &[]);
        let got = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        assert!((got - hits / 1.89).abs() < 1e-9, "{ranks:?}: {got}");
    }
}

#[test]
fn amazon_thunder_fury_nodes_that_make_nothing_on_the_dummy_leave_dps_alone() {
    let base = perf("amazon", "thunder_fury", 10, &[], &[]);
    let dps = |p: &BuildPerformance| (p.avg_hit_dps_max, p.combined_dps_max);
    for node in ["tectonic_impact", "vacuuming_thunder", "thunders_reach"] {
        let changed = perf("amazon", "thunder_fury", 10, &[(node, 5)], &[]);
        assert_eq!(dps(&changed), dps(&base), "{node}");
    }
}

#[test]
fn amazon_thunder_fury_arcs_and_chains_add_bolt_hits_at_the_base_split() {
    let per_hit = |p: &BuildPerformance| p.attack_damage.as_ref().unwrap().combined_avg_max as f64;
    let base = perf("amazon", "thunder_fury", 10, &[], &[]);
    let physical = base.attack_damage.as_ref().unwrap().physical_avg_max as f64;
    let lightning = per_hit(&base) - physical;
    let split = 0.99095;
    for (ranks, hits, raise) in [
        (&[("arc_lightning", 1)][..], 1. + 3. * split, 0.4),
        (&[("leaping_thunder", 2)][..], 1. + split, 0.6),
        (
            &[("arc_lightning", 3), ("leaping_thunder", 1)][..],
            1. + 11. * split,
            1.5,
        ),
        (&[("roaring_thunder", 5)][..], 1., 0.4),
    ] {
        let changed = perf("amazon", "thunder_fury", 10, ranks, &[]);
        let hit = physical + lightning * (1. + raise);
        assert!((per_hit(&changed) / hit - 1.).abs() < 1e-2, "{ranks:?} hit");
        let dps = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
        let got = dps * per_hit(&base) / per_hit(&changed);
        assert!((got - hits).abs() < 1e-6, "{ranks:?}: {got}");
    }
}
