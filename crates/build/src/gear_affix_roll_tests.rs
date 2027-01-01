use super::*;
use hsplanner_engine::calc::{affix::rolled_affix_value_with_stars, types::EquippedAffix};

#[test]
fn starred_strength_editor_preserves_reachable_value_and_lowest_tier() {
    let mut item = super::super::make_item("base_flask_achemists_flask").unwrap();
    item.stars = Some(5);
    item.affixes.push(EquippedAffix {
        affix_id: "1_5_to_strength_t3_force".into(),
        tier: 3,
        roll: 1.,
        custom_value: Some(999.),
        ..Default::default()
    });
    assert!(set_affix_value(&mut item, 0, 15.));
    let eq = &item.affixes[0];
    assert_eq!(eq.tier, 3);
    assert_eq!(eq.custom_value, None);
    assert_eq!(
        rolled_affix_value_with_stars(data::get_affix(&eq.affix_id).unwrap(), eq.roll, Some(5.)),
        15.
    );
}

#[test]
fn starred_flat_values_choose_nearest_reachable_and_lower_magnitude_on_ties() {
    use hsplanner_engine::calc::types::{AffixFormat, AffixSign};
    for (sign, cases) in [
        (AffixSign::Plus, [(13.8, 13.), (14., 13.), (14.2, 15.)]),
        (
            AffixSign::Minus,
            [(-15.8, -15.), (-16., -15.), (-16.2, -17.)],
        ),
    ] {
        let affix = Affix {
            id: "strength".into(),
            value_min: Some(5.),
            value_max: Some(15.),
            stat_key: Some("to_strength".into()),
            format: AffixFormat::Flat,
            sign,
            ..Default::default()
        };
        let mut eq = EquippedAffix::default();
        for (requested, expected) in cases {
            assert!(apply_affix_value(&mut eq, &[&affix], Some(5.), requested));
            assert_eq!(
                rolled_affix_value_with_stars(&affix, eq.roll, Some(5.)),
                expected
            );
        }
    }
}

#[test]
fn starred_percent_values_preserve_fractional_rolls_and_sign() {
    use hsplanner_engine::calc::types::{AffixFormat, AffixSign};
    for sign in [AffixSign::Plus, AffixSign::Minus] {
        let affix = Affix {
            id: "cast-rate".into(),
            value_min: Some(5.),
            value_max: Some(15.),
            stat_key: Some("faster_cast_rate".into()),
            format: AffixFormat::Percent,
            sign,
            ..Default::default()
        };
        let mut eq = EquippedAffix::default();
        assert!(apply_affix_value(&mut eq, &[&affix], Some(5.), 12.5));
        let expected = if sign == AffixSign::Minus {
            -12.5
        } else {
            12.5
        };
        assert!(
            (rolled_affix_value_with_stars(&affix, eq.roll, Some(5.)) - expected).abs() < 1e-10
        );
    }
}

#[test]
fn fractional_roundoff_does_not_select_a_higher_overlapping_tier() {
    let low = Affix {
        id: "low".into(),
        tier: 1,
        value_min: Some(0.),
        value_max: Some(11.),
        stat_key: Some("faster_cast_rate".into()),
        format: hsplanner_engine::calc::types::AffixFormat::Percent,
        ..Default::default()
    };
    let high = Affix {
        id: "high".into(),
        tier: 2,
        value_max: Some(1.),
        ..low.clone()
    };
    let mut eq = EquippedAffix::default();
    assert!(apply_affix_value(&mut eq, &[&low, &high], Some(5.), 1.));
    assert_eq!(eq.tier, 1);
    assert!((rolled_affix_value_with_stars(&low, eq.roll, Some(5.)) - 1.).abs() < 1e-10);
}

#[test]
fn starred_values_find_the_roll_that_shows_them_on_the_grade_of_the_base() {
    let mut item = super::super::make_item("base_throwing_javelin").unwrap();
    item.stars = Some(5);
    item.affixes.push(EquippedAffix {
        affix_id: "1_5_to_strength_t1_strength".into(),
        tier: 1,
        roll: 1.,
        ..Default::default()
    });
    // Five stars raise a D base by half: 25 shows as 37 and 30 as 45.
    for (shown, tier) in [(37., 4), (45., 5)] {
        assert!(set_affix_value(&mut item, 0, shown));
        let eq = &item.affixes[0];
        assert_eq!((eq.tier, eq.roll), (tier, 1.), "{shown}");
    }
}

#[test]
fn starred_amounts_per_level_find_the_roll_that_shows_them() {
    let mut item = super::super::make_item("base_throwing_javelin").unwrap();
    item.stars = Some(5);
    item.affixes.push(EquippedAffix {
        affix_id: "100_to_attack_rating_based_on_level_t1_accursed".into(),
        tier: 1,
        roll: 1.,
        ..Default::default()
    });
    // Ten steps of 0.2 a level on a D base: 1 becomes 3 a level and 5 becomes 7.
    for (shown, tier) in [(300., 1), (700., 5)] {
        assert!(set_affix_value(&mut item, 0, shown));
        let eq = &item.affixes[0];
        assert_eq!((eq.tier, eq.roll), (tier, 1.), "{shown}");
    }
}

#[test]
fn stars_leave_an_unholy_roll_as_it_was_typed() {
    let mut item = super::super::make_item("ring_heroic_signet_of_shadows_arcane").unwrap();
    item.stars = Some(5);
    for (id, typed) in [
        ("random_unholy_life_bol", 600.),
        ("random_unholy_to_strength", 30.),
    ] {
        let row = data::get_affix(id).unwrap();
        item.affixes = vec![EquippedAffix {
            affix_id: id.into(),
            tier: row.tier,
            roll: 1.,
            ..Default::default()
        }];
        assert_eq!(
            affix_roll_bounds(id, Some(5.)),
            row.value_min.zip(row.value_max),
            "{id}"
        );
        assert!(set_affix_value(&mut item, 0, typed));
        let roll = item.affixes[0].roll;
        assert_eq!(rolled_affix_value_with_stars(row, roll, Some(5.)), typed);
    }
}

#[test]
fn defense_family_changes_tier_and_roll_and_clears_override() {
    let id = "gear_enhanced_defense_t1_armorer_s";
    let tiers = affix_tiers(id);
    assert_eq!(tiers.len(), 5);
    assert_eq!(affix_roll_bounds(id, None), Some((25., 350.)));
    let mut item = super::super::EquippedItem::default();
    item.affixes.push(EquippedAffix {
        affix_id: id.into(),
        tier: 1,
        roll: 1.,
        custom_value: Some(999.),
        ..Default::default()
    });
    for (value, tier) in [(40., 1), (100., 2), (150., 3), (215., 4), (350., 5)] {
        assert!(set_affix_value(&mut item, 0, value));
        let eq = &item.affixes[0];
        assert_eq!(eq.tier, tier);
        assert_eq!(eq.custom_value, None);
        assert!(
            (rolled_affix_value_with_stars(data::get_affix(&eq.affix_id).unwrap(), eq.roll, None)
                - value)
                .abs()
                < 0.001
        );
    }
}

#[test]
fn random_pool_effects_do_not_become_tiers_of_other_stats() {
    let affix = data::data()
        .affixes
        .values()
        .find(|a| a.group_id == "random_unholy")
        .unwrap();
    assert_eq!(affix_tiers(&affix.id).len(), 1);
}

#[test]
fn negative_values_and_gaps_resolve_to_reachable_rolls() {
    use hsplanner_engine::calc::types::{AffixFormat, AffixSign};
    let low = Affix {
        id: "low".into(),
        tier: 1,
        value_min: Some(10.),
        value_max: Some(20.),
        sign: AffixSign::Minus,
        format: AffixFormat::Percent,
        ..Default::default()
    };
    let high = Affix {
        id: "high".into(),
        tier: 2,
        value_min: Some(30.),
        value_max: Some(40.),
        ..low.clone()
    };
    let mut eq = EquippedAffix::default();
    for (requested, expected, tier) in [
        (0., -10., 1),
        (25., -20., 1),
        (28., -30., 2),
        (100., -40., 2),
    ] {
        assert!(apply_affix_value(&mut eq, &[&low, &high], None, requested));
        assert_eq!(eq.tier, tier);
        let affix = if tier == 1 { &low } else { &high };
        assert_eq!(
            rolled_affix_value_with_stars(affix, eq.roll, None),
            expected
        );
    }
    assert!(!apply_affix_value(&mut eq, &[&low], None, f64::NAN));
}

#[test]
fn an_affix_takes_only_the_skills_and_chances_it_rolls() {
    let mut chest = super::super::make_item("armors_normal_steel_armor").unwrap();
    for id in [
        "chance_when_struck_to_cast_x_level_x_t1_juggernaut_s",
        "to_x_t5_sacrilegious",
        "15_30_to_life_t5_mastodon",
    ] {
        super::super::add_affix(&mut chest, id).unwrap();
    }
    let skill =
        |item: &super::super::EquippedItem, index: usize| item.affixes[index].skill_id.clone();
    // Only the ranks land on any skill; Life lands on none.
    for (index, id, is_taken) in [
        (0, "comet", true),
        (0, "fireball", false),
        (1, "fireball", true),
        (1, "no_such_skill", false),
        (2, "comet", false),
        (3, "comet", false),
    ] {
        let set = set_affix_skill(&mut chest, index, Some(id));
        assert_eq!(set.is_ok(), is_taken, "{index} {id}: {set:?}");
    }
    assert_eq!(skill(&chest, 0).as_deref(), Some("comet"));
    assert_eq!(skill(&chest, 1).as_deref(), Some("fireball"));
    assert_eq!(skill(&chest, 2), None);
    set_affix_skill(&mut chest, 1, None).unwrap();
    assert_eq!(skill(&chest, 1), None);

    // The game rolls 3-6 %, whole; the highest needs no note.
    for (typed, kept) in [(4.4, Some(4.)), (1., Some(3.)), (20., None)] {
        assert!(set_affix_chance(&mut chest, 0, typed));
        assert_eq!(chest.affixes[0].chance, kept);
    }
    assert!(!set_affix_chance(&mut chest, 1, 4.));
    assert!(!set_affix_chance(&mut chest, 3, 4.));
}

#[test]
fn another_level_keeps_the_skill_and_the_chance() {
    let mut chest = super::super::make_item("armors_normal_steel_armor").unwrap();
    let id = "chance_when_struck_to_cast_x_level_x_t1_juggernaut_s";
    super::super::add_affix(&mut chest, id).unwrap();
    chest.affixes[0].skill_id = Some("comet".into());
    chest.affixes[0].chance = Some(4.);
    assert_eq!(affix_roll_bounds(id, None), Some((3., 50.)));
    assert!(set_affix_value(&mut chest, 0, 40.));
    let worn = &chest.affixes[0];
    assert_eq!(worn.tier, 5);
    assert_eq!(worn.skill_id.as_deref(), Some("comet"));
    assert_eq!(worn.chance, Some(4.));
}
