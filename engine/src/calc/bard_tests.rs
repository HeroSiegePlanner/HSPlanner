use super::*;

fn per_hit(p: &BuildPerformance) -> f64 {
    p.attack_damage.as_ref().unwrap().combined_avg_max as f64
}

fn hits(p: &BuildPerformance) -> f64 {
    p.hits_per_cast.map_or(1., |hits| hits.1)
}

#[test]
fn bard_headbanger_hair_tornado_adds_a_full_swing_hit_with_every_attack() {
    let base = perf("bard", "headbanger", 10, &[], &[]);
    let changed = perf("bard", "headbanger", 10, &[("hair_tornado", 1)], &[]);
    assert_eq!((hits(&base), hits(&changed)), (1., 2.));
    let dps = changed.avg_hit_dps_max.unwrap() / base.avg_hit_dps_max.unwrap();
    let got = dps * per_hit(&base) / per_hit(&changed);
    assert!((got - 2.).abs() < 1e-6, "{got}");
    let whipped = perf(
        "bard",
        "headbanger",
        10,
        &[("hair_tornado", 3), ("hair_whipper", 1)],
        &[],
    );
    assert_eq!(hits(&whipped), 2.);
}

#[test]
fn bard_headbanger_area_nodes_leave_the_dummys_hits_alone() {
    let base = perf("bard", "headbanger", 10, &[], &[]);
    let changed = perf("bard", "headbanger", 10, &[("hair_length", 5)], &[]);
    assert_eq!(base.hits_per_cast, changed.hits_per_cast);
    assert_eq!(base.avg_hit_dps_max, changed.avg_hit_dps_max);
}

#[test]
fn bard_visceral_growl_echoes_reach_the_dummy_from_the_second_rank() {
    let growl = |subskills: &[(&str, u32)]| perf("bard", "visceral_growl", 10, subskills, &[]);
    let echoes = (1..=3).map(|rank| hits(&growl(&[("echo_in_the_darkness", rank)])));
    assert_eq!(echoes.collect::<Vec<_>>(), [0., 2., 4.]);
    assert_eq!(
        growl(&[("echo_in_the_darkness", 1)]).avg_hit_dps_max,
        Some(0.)
    );
    let dps = |p: BuildPerformance| p.avg_hit_dps_max.unwrap();
    let got = dps(growl(&[("echo_in_the_darkness", 3)])) / dps(growl(&[]));
    // Twice the hits, each with Echo in the Darkness's 3 × 35 % subtree damage.
    assert!((got - 2. * 2.05).abs() < 1e-3, "{got}");
}

#[test]
fn bard_pyro_technician_burning_surface_ticks_four_times_at_rank_one() {
    let pyro = |subskills: &[(&str, u32)]| perf("bard", "pyro_technician", 10, subskills, &[]);
    let (base, scorched) = (pyro(&[]), pyro(&[("burning_surface", 1)]));
    assert_eq!(hits(&base), 1.);
    assert!((hits(&scorched) - 2.6).abs() < 1e-9, "{}", hits(&scorched));
    let dps = |p: &BuildPerformance| p.avg_hit_dps_max.unwrap();
    // The nova, then four ticks of the ground, each 40 % of its hit.
    let got = dps(&scorched) / dps(&base);
    assert!((got - 2.6).abs() < 1e-3, "{got}");
}

#[test]
fn bard_crowd_dive_flying_fists_land_about_fifteen_of_their_sixty_fists() {
    let dive = |subskills: &[(&str, u32)]| perf("bard", "crowd_dive", 10, subskills, &[]);
    let (base, fists) = (dive(&[]), dive(&[("flying_fists", 1)]));
    assert_eq!(hits(&base), 1.);
    assert!((hits(&fists) - 16.3).abs() < 1e-9, "{}", hits(&fists));
    let dps = |p: &BuildPerformance| p.avg_hit_dps_max.unwrap();
    assert!(dps(&fists) > 16. * dps(&base));
}

#[test]
fn bard_slaying_riffs_splitting_sound_splits_only_the_notes() {
    let riffs =
        |subskills: &[(&str, u32)]| hits(&perf("bard", "slaying_riffs", 10, subskills, &[]));
    assert!((riffs(&[]) - 1.75).abs() < 1e-9);
    // Two notes at 4 % a rank on the note's 0.8 of the base use, never on the pulse or the explosion.
    let split = riffs(&[("splitting_sound", 5)]);
    assert!((split - (1.75 + 0.4 * 0.8)).abs() < 1e-9, "{split}");
    let burst = riffs(&[("bursting_sound", 1), ("splitting_sound", 5)]);
    assert!((burst - 0.95).abs() < 1e-9, "{burst}");
    // Echoing's notes split and leave Satanic's notes like the base use's.
    let rolled = riffs(&[
        ("echoing_sound_wall", 1),
        ("satanic_notes", 1),
        ("splitting_sound", 5),
    ]);
    let expected = 1.75 * 2. + 0.4 * 0.8 + 0.5714 * (2. + 0.4);
    assert!((rolled - expected).abs() < 1e-9, "{rolled}");
}

#[test]
fn bard_sacrilegious_symphony_waves_hit_once_a_pulse_and_the_spiral_is_the_whole_use() {
    let symphony = |subskills: &[(&str, u32)]| {
        hits(&perf("bard", "sacrilegious_symphony", 10, subskills, &[]))
    };
    assert!((symphony(&[]) - 2.56).abs() < 1e-9);
    let waved = symphony(&[("symphony_of_destruction", 1)]);
    assert!((waved - 3.56).abs() < 1e-9, "{waved}");
    // Encore r2's four echoes, each with its wave.
    let echoed = symphony(&[("sacrilegious_encore", 2), ("symphony_of_destruction", 1)]);
    assert!((echoed - (2.56 + 3. + 4.)).abs() < 1e-9, "{echoed}");
    // Three salvos from rank 5: ten of the 25 notes gone.
    let anxious = symphony(&[("symphony_of_anxiety", 5)]);
    assert!((anxious - (2.56 - 0.625)).abs() < 1e-9, "{anxious}");
    let spiral = symphony(&[
        ("spiraling_to_insanity", 1),
        ("sacrilegious_encore", 3),
        ("symphony_of_destruction", 3),
        ("symphony_of_anxiety", 5),
    ]);
    assert!((spiral - 18.63).abs() < 1e-9, "{spiral}");
}

#[test]
fn bard_progenies_orbital_multiplies_the_salvos_and_crushing_halves_the_notes() {
    let progenies = |subskills: &[(&str, u32)]| {
        hits(&perf(
            "bard",
            "progenies_of_the_great_cataclysm",
            10,
            subskills,
            &[],
        ))
    };
    assert!((progenies(&[]) - 100.).abs() < 1e-9);
    let orbital = progenies(&[("orbital_soundwaves", 3)]);
    assert!((orbital - 165.).abs() < 1e-9, "{orbital}");
    // Nine notes a salvo crush into four chains.
    let crushed = progenies(&[("crushing_sound_levels", 1), ("black_metals_reach", 2)]);
    assert!((crushed - 80.).abs() < 1e-9, "{crushed}");
    // The cord passes over the dummy without touching it.
    let corded = progenies(&[("tripping_electric_cord", 3)]);
    assert!((corded - 100.).abs() < 1e-9, "{corded}");
}

#[test]
fn bard_moshpit_counts_one_punch_a_fighter_action_whatever_the_pit() {
    let moshpit =
        |subskills: &[(&str, u32)]| hits(&perf("bard", "moshpit_massacre", 10, subskills, &[]));
    assert!((moshpit(&[]) - 1.).abs() < 1e-9);
    // The crowd, the colossus and Total Anarchy change who punches and how often, not the punch.
    for node in [
        "pit_crowd",
        "pitfighting_colossus",
        "total_anarchy",
        "beach_balls",
    ] {
        let hits = moshpit(&[(node, 3)]);
        assert!((hits - 1.).abs() < 1e-9, "{node}: {hits}");
    }
}
