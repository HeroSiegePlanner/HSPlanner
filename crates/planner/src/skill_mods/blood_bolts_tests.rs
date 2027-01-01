use super::parity::{
    BLOODSHED, DUMMY, MARK, METABOLISM, SENTRY, SKILL, WAVE, expected, made, with_mods,
};
use super::{BOLT, DEMON, HOMING, MARK_OBJ, WAVE_OBJ, cast, shots};
use crate::skill_mods::parity_tests as parity;

/// A demon's life: ability_last of 10 s.
const LIFE: u32 = 600;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn objects(ranks: &[(&str, u32)]) -> Vec<String> {
    let mods = parity::mods(SKILL, ranks);
    let spawns = with_mods(&mods, |tree| cast(tree, [DUMMY, 0.]));
    spawns.into_iter().map(|spawn| spawn.object).collect()
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("blood bolts").spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life),
            (&made.object, made.frame, made.life)
        );
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && want.turns && got.turns);
        let (want_from, got_from) = (want.drift.expect("drift"), got.drift.expect("drift"));
        assert!(near(want_from.from[0], got_from.from[0]));
        assert!(near(want_from.from[1], got_from.from[1]));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
    }
}

#[test]
fn three_volleys_four_frames_apart_land_their_middle_bolts() {
    let frames: Vec<u32> = made(&[]).iter().map(|spawn| spawn.frame).collect();
    assert_eq!(frames, [1, 1, 1, 5, 5, 5, 9, 9, 9]);
    assert!(near(expected(&[]), 3.));
}

#[test]
fn advanced_metabolism_homes_every_bolt_onto_the_dummy() {
    let spawns = made(&[(METABOLISM, 1)]);
    assert!(spawns.iter().all(|spawn| spawn.object == HOMING));
    assert!(near(expected(&[(METABOLISM, 1)]), 9.));
}

#[test]
fn the_highest_learned_transformation_takes_the_use() {
    assert_eq!(objects(&[(MARK, 1), (WAVE, 1), (SENTRY, 1)]), [MARK_OBJ]);
    assert_eq!(
        objects(&[(WAVE, 1), (SENTRY, 1), (BLOODSHED, 1)]),
        [WAVE_OBJ]
    );
    let demons = objects(&[(SENTRY, 1), (BLOODSHED, 1)]);
    assert_eq!(demons.iter().filter(|object| *object == DEMON).count(), 2);
    assert_eq!(objects(&[(BLOODSHED, 1)]), [BOLT]);
}

#[test]
fn a_mark_hits_five_times_and_sends_a_bolt_at_each_hit() {
    let mut mark = made(&[(MARK, 1)]).remove(0);
    mark.procs.clear();
    assert_eq!(parity::play(SKILL, &[mark], 1).hits, [2, 35, 65, 95, 128]);
    assert!(near(expected(&[(MARK, 1)]), 10.));
}

#[test]
fn a_wave_and_a_bloodshed_bolt_hit_once() {
    assert!(near(expected(&[(WAVE, 1)]), 1.));
    assert!(near(expected(&[(BLOODSHED, 1)]), 1.));
}

#[test]
fn a_demon_bursts_from_age_six_turning_ten_degrees_a_bolt_its_shot_timer_held_between_bursts() {
    let fired = shots(3, 0.3, LIFE);
    assert_eq!(fired[..4], [(6, -10.), (10, 0.), (14, 10.), (93, -10.)]);
    let counts: Vec<usize> = [0.3, 0.6, 0.9]
        .map(|speed| shots(3, speed, LIFE).len())
        .into();
    assert_eq!(counts, [22, 39, 148]);
}

#[test]
fn a_demon_past_rank_3_bursts_once_its_reload_at_or_under_zero() {
    assert_eq!(shots(3, 1.2, LIFE).len(), 3);
    assert_eq!(shots(7, 1.5, LIFE).len(), 7);
}
