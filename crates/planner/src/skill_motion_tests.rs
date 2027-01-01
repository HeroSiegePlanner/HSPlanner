use super::Accel;

#[test]
fn a_ramp_compounds_its_rate_and_step_up_to_the_cap() {
    let ramp = Accel {
        from: 0.1,
        step: 0.1,
        rate: 0.05,
        steer: None,
    };
    let speeds: Vec<f32> = std::iter::successors(Some(ramp.from), |&v| Some(ramp.next(v, 4.5)))
        .take(30)
        .collect();
    for (k, speed) in speeds.iter().take(24).enumerate() {
        let expected = 2.1 * 1.05f32.powi(k as i32) - 2.;
        assert!(
            (speed - expected).abs() < 1e-4,
            "{k}: {speed} vs {expected}"
        );
    }
    assert!(speeds[24..].iter().all(|&v| v == 4.5), "{speeds:?}");
}

#[test]
fn a_ramp_already_past_its_cap_keeps_its_speed() {
    let ramp = Accel {
        from: 3.,
        step: 0.1,
        rate: 0.05,
        steer: None,
    };
    assert_eq!(ramp.next(3., 2.), 3.);
}

#[test]
fn a_brake_waits_for_the_first_hit_then_slows_to_its_spawns_speed() {
    let brake = Accel {
        from: 4.,
        step: -0.1,
        rate: 0.,
        steer: None,
    };
    assert!(!brake.ramps(0) && brake.ramps(1));
    assert!((brake.next(4., 2.) - 3.9).abs() < 1e-6);
    assert_eq!(brake.next(2.05, 2.), 2.);
}

#[test]
fn a_negative_rate_slows_it_down_to_its_spawns_speed() {
    let slowing = Accel {
        from: 8.,
        step: 0.,
        rate: -0.1,
        steer: None,
    };
    assert!((slowing.next(8., 0.) - 7.2).abs() < 1e-6);
    assert_eq!(slowing.next(1., 2.), 2.);
    let gone: Vec<f32> = super::gone(0., Some(slowing)).take(4).collect();
    for (at, want) in gone.iter().zip([0., 8., 15.2, 21.68]) {
        assert!((at - want).abs() < 1e-4, "{gone:?}");
    }
}

fn rebounding(rebound: Option<super::Rebound>) -> super::Course {
    let spawn = crate::skill_sim::Spawn {
        rebound,
        ..crate::skill_sim::Spawn::default()
    };
    super::Course::new(&spawn, 0.)
}

#[test]
fn a_rebound_looks_on_the_first_frame_then_every_period_until_its_turns_run_out() {
    use super::Rebound;
    let rebound = Some(Rebound {
        count: 3,
        every: 16,
        reach: 320.,
    });
    let mut rebounds = rebounding(rebound);
    let turns: Vec<u32> = (0..80)
        .filter(|_| rebounds.turns(rebound, [0., 0.], [116., 0.]))
        .collect();
    assert_eq!(turns, [0, 16, 32]);
}

#[test]
fn a_rebound_skips_an_enemy_out_of_reach_but_waits_its_period_again() {
    use super::Rebound;
    let rebound = Some(Rebound {
        count: 2,
        every: 4,
        reach: 100.,
    });
    let mut rebounds = rebounding(rebound);
    let far: Vec<bool> = (0..5)
        .map(|_| rebounds.turns(rebound, [0., 0.], [150., 0.]))
        .collect();
    assert_eq!(far, [false; 5]);
    let near: Vec<u32> = (5..20)
        .filter(|_| rebounds.turns(rebound, [0., 0.], [50., 0.]))
        .collect();
    assert_eq!(near, [8, 12]);
    assert!(!rebounding(None).turns(None, [0., 0.], [0., 0.]));
}

/// A 48 px orbit at 3° a frame that lunges 40 frames at 3 px a frame and rejoins within 8 px.
fn lunging(chance: f32) -> crate::skill_sim::Spawn {
    use crate::skill_effects::{Lunge, Orbit};
    let orbit = Orbit {
        radius: 48.,
        speed: 3.,
        count: 1,
        below: 6.,
        lunge: Some(Lunge {
            chance,
            frames: 40,
            speed: 3.,
            near: 8.,
        }),
        ..Orbit::CIRCLE
    };
    crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    }
}

fn near(a: [f32; 2], b: [f32; 2], within: f32) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < within
}

/// Where the orbit's step at `age` takes an unturned object from `pos`.
fn stepped(
    course: &mut super::Course,
    orbit: crate::skill_effects::Orbit,
    age: u32,
    mut pos: [f32; 2],
) -> [f32; 2] {
    course.orbit(orbit, age, &mut pos, &mut 0.);
    pos
}

#[test]
fn a_clearing_orbit_forgets_whom_it_hit_after_each_full_turn_of_its_own() {
    use crate::skill_effects::Orbit;
    let orbit = Orbit {
        radius: 96.,
        speed: 6.,
        below: 6.,
        clears: true,
        ..Orbit::CIRCLE
    };
    let spawn = crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    };
    let mut course = super::Course::new(&spawn, 0.);
    let mut pos = [0., 0.];
    let forgets: Vec<u32> = (0..200)
        .filter(|&age| course.orbit(orbit, age, &mut pos, &mut 0.))
        .collect();
    assert_eq!(forgets, [59, 119, 179]);
}

#[test]
fn a_late_clearing_orbit_forgets_a_frame_after_each_full_turn() {
    use crate::skill_effects::Orbit;
    let orbit = Orbit {
        radius: 96.,
        speed: 6.,
        clears: true,
        late: true,
        ..Orbit::CIRCLE
    };
    let spawn = crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    };
    let mut course = super::Course::new(&spawn, 0.);
    let mut pos = [0., 0.];
    let forgets: Vec<u32> = (0..200)
        .filter(|&age| course.orbit(orbit, age, &mut pos, &mut 0.))
        .collect();
    // The flag set after the parent's check is read only after the next one (PDP L0x67-L0x69).
    assert_eq!(forgets, [60, 120, 180]);
}

#[test]
fn a_resetting_orbit_counts_from_its_angle_and_starts_again_from_zero() {
    use crate::skill_effects::Orbit;
    let orbit = Orbit {
        speed: 13.,
        at: 100.,
        resets: true,
        ..Orbit::CIRCLE
    };
    let spawn = crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    };
    let mut course = super::Course::new(&spawn, 0.);
    let mut pos = [0., 0.];
    let forgets: Vec<u32> = (0..80)
        .filter(|&age| course.orbit(orbit, age, &mut pos, &mut 0.))
        .collect();
    // Rogue Chainsaw's spinAngle starts at the throw's angle and drops what passed 360°.
    assert_eq!(forgets, [19, 47, 75]);
}

#[test]
fn a_late_clear_held_as_the_orbit_breaks_out_still_lands() {
    use crate::skill_effects::{Breakout, Orbit};
    let orbit = Orbit {
        radius: 96.,
        speed: 6.,
        clears: true,
        late: true,
        breakout: Some(Breakout { at: 60, speed: 4. }),
        ..Orbit::CIRCLE
    };
    let spawn = crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    };
    let mut course = super::Course::new(&spawn, 0.);
    let mut pos = [0., 0.];
    let forgets: Vec<u32> = (0..200)
        .filter(|&age| course.orbit(orbit, age, &mut pos, &mut 0.))
        .collect();
    // The clear of the turn completed at age 59 empties the list its first broken-out check sees.
    assert_eq!(forgets, [60]);
}

#[test]
fn a_wrapping_orbit_forgets_whom_it_hit_as_its_turn_passes_360_and_widens_to_its_widest() {
    use crate::skill_effects::Orbit;
    let orbit = Orbit {
        radius: 1.,
        spread: 4.,
        widest: Some(30.),
        speed: 4.,
        at: 340.,
        wraps: true,
        ..Orbit::CIRCLE
    };
    let spawn = crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    };
    let mut course = super::Course::new(&spawn, 0.);
    let mut pos = [0., 0.];
    let forgets: Vec<u32> = (0..200)
        .filter(|&age| course.orbit(orbit, age, &mut pos, &mut 0.))
        .collect();
    // 340° + 4° a frame: 360° at age 4 is not past it, 364° at age 5 is.
    assert_eq!(forgets, [5, 95, 185]);
    assert!((pos[0].hypot(pos[1]) - 30.).abs() < 1e-3);
}

#[test]
fn a_lunge_flies_at_the_enemy_hit_then_back_to_its_place_on_the_circle() {
    use crate::skill_effects::Dice;
    let spawn = lunging(1.);
    let orbit = spawn.orbit.expect("an orbit");
    let mut course = super::Course::new(&spawn, 30.);
    let start = stepped(&mut course, orbit, 0, [0., 0.]);
    let (sin, cos) = 33f32.to_radians().sin_cos();
    assert!(near(start, [48. * cos, 6. - 48. * sin], 1e-3), "{start:?}");
    let enemy = [72., 0.];
    assert!(!course.react(&spawn, start, enemy, true, &mut Dice::of_use(0)));
    let (sin, cos) = super::toward(start, enemy).to_radians().sin_cos();
    let mut pos = start;
    for age in 1..=40 {
        pos = stepped(&mut course, orbit, age, pos);
    }
    assert!(near(
        pos,
        [start[0] + 120. * cos, start[1] - 120. * sin],
        1e-2
    ));
    let back = (41..2000).find(|&age| {
        let next = stepped(&mut course, orbit, age, pos);
        let rejoined = next == pos;
        pos = next;
        rejoined
    });
    let back = back.expect("the moon comes back");
    let slot = |age: u32| {
        let (sin, cos) = (30. + 3. * (age + 1) as f32).to_radians().sin_cos();
        [48. * cos, 6. - 48. * sin]
    };
    assert!(near(pos, slot(back), 8.), "{pos:?} at {back}");
    let circling = stepped(&mut course, orbit, back + 1, pos);
    assert!(near(circling, slot(back + 1), 1e-3));
}

#[test]
fn only_a_lucky_hit_sends_it_lunging_and_never_while_it_lunges() {
    use crate::skill_effects::Dice;
    let mut dice = Dice::of_use(0);
    let mut second_frame = |spawn: &crate::skill_sim::Spawn, hit: bool| {
        let orbit = spawn.orbit.expect("an orbit");
        let mut course = super::Course::new(spawn, 0.);
        let pos = stepped(&mut course, orbit, 0, [0., 0.]);
        course.react(spawn, pos, [72., 0.], hit, &mut dice);
        stepped(&mut course, orbit, 1, pos)
    };
    let (sin, cos) = 6f32.to_radians().sin_cos();
    let slot = [48. * cos, 6. - 48. * sin];
    assert!(near(second_frame(&lunging(0.), true), slot, 1e-4));
    assert!(near(second_frame(&lunging(1.), false), slot, 1e-4));
    assert!(!near(second_frame(&lunging(1.), true), slot, 1.));
    let spawn = lunging(1.);
    let orbit = spawn.orbit.expect("an orbit");
    let mut course = super::Course::new(&spawn, 0.);
    let pos = stepped(&mut course, orbit, 0, [0., 0.]);
    course.react(&spawn, pos, [72., 0.], true, &mut dice);
    let out = stepped(&mut course, orbit, 1, pos);
    course.react(&spawn, out, [-72., 0.], true, &mut dice);
    let further = stepped(&mut course, orbit, 2, out);
    let first = super::toward(pos, [72., 0.]);
    assert!((super::toward(out, further) - first).abs() < 1e-3);
}

#[test]
fn a_trail_leaves_its_spawn_after_every_period_of_moves() {
    use super::Trail;
    let trail = Trail {
        every: 8,
        first: 0,
        gap: 0.,
        spawn: crate::skill_sim::Spawn::default(),
        next: None,
    };
    let mover = crate::skill_sim::Spawn::default();
    let due: Vec<u32> = (0..40).filter(|&moves| trail.due(&mover, moves)).collect();
    assert_eq!(due, [8, 16, 24, 32]);
}

#[test]
fn a_trail_with_a_first_drop_leaves_it_then_one_every_period() {
    use super::Trail;
    let trail = Trail {
        every: 26,
        first: 6,
        gap: 0.,
        spawn: crate::skill_sim::Spawn::default(),
        next: None,
    };
    let mover = crate::skill_sim::Spawn::default();
    let due: Vec<u32> = (0..100).filter(|&moves| trail.due(&mover, moves)).collect();
    assert_eq!(due, [6, 32, 58, 84]);
}

#[test]
fn a_chained_trail_leaves_its_own_spawn_on_its_own_schedule() {
    use super::Trail;
    use crate::skill_sim::Spawn;
    let named = |object: &str| Spawn {
        object: object.into(),
        ..Spawn::default()
    };
    let once = |first: u32, object: &str, next: Option<Trail>| Trail {
        every: u32::MAX,
        first,
        gap: 0.,
        spawn: named(object),
        next: next.map(Box::new),
    };
    let mover = Spawn {
        trail: Some(Box::new(once(53, "shot", Some(once(62, "burst", None))))),
        ..Spawn::default()
    };
    let drops: Vec<(u32, &str)> = (0..200)
        .filter_map(|moves| Trail::dropped(&mover, moves).map(|s| (moves, s.object.as_str())))
        .collect();
    assert_eq!(drops, [(53, "shot"), (62, "burst")]);
}

/// Solar Dash's charge: 10 px on the first move, each next one 2.5 % more less 0.025, up to 13.
fn charging(life: Option<u32>) -> crate::skill_sim::Spawn {
    crate::skill_sim::Spawn {
        speed: 13.,
        accel: Some(Accel {
            from: 10.,
            step: -0.025,
            rate: 0.025,
            steer: None,
        }),
        life,
        ..crate::skill_sim::Spawn::default()
    }
}

#[test]
fn a_ramping_mover_goes_its_first_speed_then_the_ramp_up_to_its_cap() {
    let gone: Vec<f32> = super::gone(13., charging(None).accel).take(15).collect();
    assert_eq!(gone[..3], [0., 10., 20.225]);
    assert!((gone[12] - 136.16).abs() < 0.01, "{gone:?}");
    assert!(
        gone.windows(2).skip(12).all(|w| w[1] - w[0] == 13.),
        "{gone:?}"
    );
}

#[test]
fn a_gap_trail_drops_once_its_mover_is_the_gap_past_its_last_drop() {
    use super::Trail;
    let trail = Trail {
        every: 0,
        first: 0,
        gap: 48.,
        spawn: crate::skill_sim::Spawn::default(),
        next: None,
    };
    let mover = charging(Some(40));
    let drops: Vec<(u32, f32)> = trail.drops(&mover, 23).collect();
    let moves: Vec<u32> = drops.iter().map(|(moves, _)| *moves).collect();
    assert_eq!(moves, [5, 10, 14, 18, 22]);
    for ((_, at), want) in drops.iter().zip([52.31, 110.83, 162.16, 214.16, 266.16]) {
        assert!((at - want).abs() < 0.01, "{drops:?}");
    }
    let due: Vec<u32> = (0..40).filter(|&moves| trail.due(&mover, moves)).collect();
    assert_eq!(due[..5], moves);
}

#[test]
fn a_charge_drops_nothing_in_the_frame_it_stops() {
    use super::Trail;
    let trail = Trail {
        every: 0,
        first: 0,
        gap: 48.,
        spawn: crate::skill_sim::Spawn::default(),
        next: None,
    };
    // A mover living 15 frames stops after 14 moves, where a flame was due.
    assert!(trail.due(&charging(Some(16)), 14));
    assert!(!trail.due(&charging(Some(15)), 14));
    assert_eq!(trail.drops(&charging(Some(15)), 40).count(), 2);
}

#[test]
fn a_riding_orbit_circles_a_centre_that_dashes_along_the_aim() {
    use crate::skill_effects::{Orbit, Ride};
    let ride = Ride {
        speed: 13.,
        accel: charging(None).accel,
        after: 0,
        until: None,
    };
    let orbit = Orbit {
        radius: 120.,
        speed: 6.,
        below: 6.,
        ride: Some(ride),
        ..Orbit::CIRCLE
    };
    let spawn = crate::skill_sim::Spawn {
        orbit: Some(orbit),
        ..crate::skill_sim::Spawn::default()
    };
    let mut course = super::Course::new(&spawn, 0.);
    let at = |age: u32, course: &mut super::Course| stepped(course, orbit, age, [0., 0.]);
    let first = at(0, &mut course);
    let (sin, cos) = 6f32.to_radians().sin_cos();
    assert!(
        near(first, [120. * cos, 6. - 120. * sin], 1e-3),
        "{first:?}"
    );
    let later = (1..=12)
        .map(|age| at(age, &mut course))
        .last()
        .expect("a turn");
    let (sin, cos) = 78f32.to_radians().sin_cos();
    assert!(
        near(later, [136.16 + 120. * cos, 6. - 120. * sin], 0.02),
        "{later:?}"
    );
}
