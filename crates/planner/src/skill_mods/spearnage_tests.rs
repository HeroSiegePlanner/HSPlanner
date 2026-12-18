use super::parity::{BACK, BALLS, FUNNEL, SKILL, SPIN, TIPS, expected, made};
use super::{BALL, SPEAR, TIPS_BLAST, image_angle, landing_age};
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn heading(spawn: &Spawn) -> f32 {
    spawn.orbit.expect("orbit").at
}

fn holds(spawn: &Spawn, object: &str) -> usize {
    let procs = spawn.procs.iter();
    procs.filter(|proc| proc.spawn.object == object).count()
}

#[test]
fn a_spear_leans_about_half_its_turn_from_the_level() {
    assert!(near(image_angle(0.), 0.));
    assert!(near(image_angle(5.), 5. * (0.5 + 5. / 180.)));
    assert!(near(image_angle(-5.), 360. - 5. * (0.5 + 5. / 180.)));
    assert!(near(image_angle(185.), 180. + 5. * (0.5 + 5. / 180.)));
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("spearnage").spawn;
    let cast = made(&[], 0);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!((&data.object, data.frame), (&made.object, made.frame));
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && near(want.face, got.face));
        let (want_from, got_from) = (want.drift.expect("drift"), got.drift.expect("drift"));
        assert!(near(want_from.from[0], got_from.from[0]));
        assert!(near(want_from.from[1], got_from.from[1]));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
        assert_eq!(data.fall.map(|f| f.gravity), made.fall.map(|f| f.gravity));
    }
}

#[test]
fn a_spear_every_fourth_frame_lands_in_step_47() {
    let frames: Vec<u32> = made(&[], 0).iter().map(|spawn| spawn.frame).collect();
    assert_eq!(frames, [1, 5, 9, 13, 17, 21]);
    assert_eq!(landing_age(), 47);
}

#[test]
fn spinning_throws_two_spears_half_a_turn_apart_and_turns_each_throw() {
    let spun = made(&[(SPIN, 1)], 0);
    assert_eq!(spun.len(), 26);
    for pair in spun.chunks(2) {
        assert_eq!(pair[0].frame, pair[1].frame);
        assert!(near(
            (heading(&pair[0]) - heading(&pair[1])).rem_euclid(360.),
            180.
        ));
    }
    assert!(near(heading(&spun[2]) - heading(&spun[0]), 30. - 4.));
}

#[test]
fn only_a_throws_own_spear_holds_a_ball_flying_from_the_player() {
    let spun = made(&[(SPIN, 1), (BALLS, 1), (TIPS, 1)], 0);
    for pair in spun.chunks(2) {
        assert_eq!((holds(&pair[0], BALL), holds(&pair[1], BALL)), (1, 0));
        assert!(pair.iter().all(|spear| holds(spear, TIPS_BLAST) == 1));
    }
    let mut made = spun[0].procs.iter().map(|proc| &proc.spawn);
    let ball = made.find(|spawn| spawn.object == BALL).expect("a ball");
    let from = ball.orbit.expect("orbit").drift.expect("drift").from;
    assert!(ball.at_player && ball.ability && near(from[0], 0.) && near(from[1], 0.));
}

#[test]
fn boomerang_sends_a_landed_spear_back_and_copies_every_explosion() {
    for spear in made(&[(BACK, 1), (TIPS, 1)], 0) {
        let copy = &spear.on_end[0];
        assert_eq!(
            (copy.object.as_str(), copy.life),
            (SPEAR, Some(landing_age()))
        );
        let tip = &spear.procs[0].spawn;
        assert!(tip.at_enemy && tip.on_end.len() == 1 && !tip.on_end[0].at_enemy);
    }
}

#[test]
fn a_copy_carries_the_three_growths_of_its_spears_flight() {
    for rank in 1..=3 {
        let grown = (1. + 0.04 * rank as f32).powi(3) - 1.;
        let more = expected(&[(BACK, 1), (FUNNEL, rank)]) - expected(&[(BACK, 1)]);
        assert!(near(more, 6. * grown), "r{rank}: {more}");
        assert!(near(expected(&[(FUNNEL, rank)]), 6.));
    }
}
