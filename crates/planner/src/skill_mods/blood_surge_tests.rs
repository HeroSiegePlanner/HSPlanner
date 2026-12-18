use super::parity::{CHANNEL, LINE, POWER, SKILL, WIDE, expected, made, with_mods};
use super::{BEAM, CHILD, ORB, held_frames, phases, surges};
use crate::skill_mods::parity_tests as parity;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("blood surge").spawn;
    let made = made(&[]);
    assert_eq!(data.len(), 1);
    assert_eq!(made.len(), 1);
    let (data, made) = (&data[0], &made[0]);
    assert_eq!(
        (&data.object, data.life, data.fade, data.tick),
        (&made.object, made.life, made.fade, made.tick)
    );
    let (want, got) = (data.scale.expect("scale"), made.scale.expect("scale"));
    assert!(near(want[0], got[0]) && near(want[1], got[1]));
    let (want, got) = (data.grow.expect("grow"), made.grow.expect("grow"));
    assert!(
        near(want.step, got.step) && want.y_step.zip(got.y_step).is_some_and(|(a, b)| near(a, b))
    );
    assert!(want.max.zip(got.max).is_some_and(|(a, b)| near(a, b)) && want.fade_y && got.fade_y);
    assert!(near(data.shrink, made.shrink));
    let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
    assert!(near(want.radius, got.radius) && near(want.at, got.at) && want.from == got.from);
    assert!(want.turns && got.turns && want.stop.is_none() && got.stop.is_none());
}

#[test]
fn a_beam_grows_holds_and_thins_as_its_step_counts_in_doubles() {
    let grow: Vec<u32> = (0..9)
        .map(|r| phases(1. + f64::from(15 * r) * 0.01, 0.)[0])
        .collect();
    assert_eq!(grow, [12, 15, 16, 17, 18, 19, 20, 21, 21]);
    let thin: Vec<u32> = (0..9)
        .map(|r| phases(1. + f64::from(15 * r) * 0.01, 0.)[2])
        .collect();
    assert_eq!(thin, [25, 29, 30, 31, 32, 33, 34, 35, 35]);
    let hold = |r: u32| phases(1., 30. + 30. * (f64::from(10 * r) * 0.01))[1];
    let holds: Vec<u32> = (0..9).map(hold).collect();
    assert_eq!(holds, [30, 33, 36, 39, 42, 45, 48, 51, 54]);
}

#[test]
fn the_base_beam_hits_at_its_activation_and_one_tick_later() {
    assert_eq!(parity::play(SKILL, &made(&[]), 1).hits, [2, 50]);
    assert!(near(expected(&[]), 2.));
}

#[test]
fn the_orb_makes_its_beams_on_its_surge_timer_and_once_at_a_frequency_of_one() {
    assert_eq!(surges(0.15, 120), [6, 45, 84]);
    assert_eq!(surges(0.3, 120), [6, 38, 70, 102]);
    assert_eq!(surges(0.45, 120), [6, 31, 56, 81, 106]);
    assert_eq!(surges(1., 120), [6]);
    assert_eq!(surges(1.05, 120), [6]);
}

#[test]
fn unlimited_power_sends_an_orb_whose_beams_each_hit_once() {
    let spawns = made(&[(POWER, 1)]);
    let objects: Vec<&str> = spawns.iter().map(|spawn| spawn.object.as_str()).collect();
    assert_eq!(objects, [ORB, CHILD, CHILD, CHILD]);
    assert!(near(expected(&[(POWER, 1)]), 3.));
    let lines = made(&[(POWER, 1), (LINE, 1)]);
    assert_eq!(lines.iter().filter(|spawn| spawn.object == ORB).count(), 2);
}

#[test]
fn blood_lines_beams_turn_apart_and_miss_the_dummy_on_the_aim() {
    let spawns = made(&[(LINE, 1)]);
    assert!(spawns.iter().all(|spawn| spawn.object == BEAM));
    let stops: Vec<Option<f32>> = spawns
        .iter()
        .map(|s| s.orbit.and_then(|o| o.stop))
        .collect();
    assert_eq!(stops, [Some(-90.), Some(90.)]);
    assert!(near(expected(&[(LINE, 1)]), 0.));
}

#[test]
fn a_channel_holds_its_beam_until_the_next_use_unless_a_line_or_the_orb_takes_it() {
    let mods = parity::mods(SKILL, &[(CHANNEL, 1)]);
    assert_eq!(with_mods(&mods, held_frames), Some(12 + 240));
    let mods = parity::mods(SKILL, &[(CHANNEL, 1), (WIDE, 2)]);
    assert_eq!(with_mods(&mods, held_frames), Some(16 + 240));
    for other in [LINE, POWER] {
        let mods = parity::mods(SKILL, &[(CHANNEL, 1), (other, 1)]);
        assert_eq!(with_mods(&mods, held_frames), None);
    }
}
