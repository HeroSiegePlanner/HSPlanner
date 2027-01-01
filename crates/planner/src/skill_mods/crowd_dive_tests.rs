use super::parity::{SKILL, made};
use super::{FIST, HITBOX, LANDING, PLAYER, SPREAD, TURN, throws};
use crate::skill_mods::charge;
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn fists(made: &[Spawn]) -> Vec<&Spawn> {
    made.iter().filter(|s| s.object == FIST).collect()
}

fn ends(spawn: &Spawn) -> Vec<(String, Option<u32>, u32)> {
    let end = |s: &Spawn| (s.object.clone(), s.life, s.fade);
    spawn.on_end.iter().map(end).collect()
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("crowd dive").spawn;
    let cast = made(&[]);
    assert_eq!(cast.len(), data.len());
    let (want, got) = (&data[0], &cast[0]);
    assert_eq!(
        (&want.object, want.life, want.ability),
        (&got.object, got.life, got.ability)
    );
    let ramp = |s: &Spawn| s.accel.map(|a| [s.speed, a.from, a.step, a.rate]);
    let (want_ramp, got_ramp) = (ramp(want).expect("a ramp"), ramp(got).expect("a ramp"));
    assert!(want_ramp.iter().zip(got_ramp).all(|(&w, g)| near(w, g)));
    assert_eq!(ends(want), ends(got));
}

#[test]
fn the_charge_stops_after_its_move_past_the_dummy() {
    let mover = &made(&[])[0];
    assert_eq!(mover.life, Some(11));
    let ([x, y], _) = charge::path(mover)[10];
    assert!((x - 178.1).abs() < 0.1 && near(y, 0.), "{x}, {y}");
}

#[test]
fn the_controller_throws_every_4th_step_sweeping_fist_dir() {
    let throws = throws(&made(&[])[0]);
    let frames: Vec<u32> = throws.iter().map(|t| t.frame).collect();
    assert_eq!(frames, (0..30).map(|n| 1 + 4 * n).collect::<Vec<_>>());
    let sweeps: Vec<f32> = throws.iter().take(14).map(|t| t.sweep).collect();
    let swept = [
        -48., -40., -32., -24., -16., -8., 0., 8., 16., 24., 32., 40., 48., -48.,
    ];
    assert_eq!(sweeps, swept);
    // It follows the player 6 px under its origin until the charge stops on frame 10.
    assert!(throws[0].at[0] < throws[2].at[0] && near(throws[0].at[1], 6.));
    assert!(throws[3..].iter().all(|t| t.at == throws[3].at));
}

#[test]
fn flying_fists_throws_two_fists_a_throw_within_their_spreads() {
    let made = made(&[("flying_fists", 1)]);
    let fists = fists(&made);
    assert_eq!(fists.len(), 60);
    for fist in &fists {
        let heading = fist.heading.expect("a heading");
        let faces = fist.faces.expect("a turn");
        assert!(
            heading.fract() == 0. && heading.abs() <= SPREAD,
            "{heading}"
        );
        assert!(
            faces.fract() == 0. && (0. ..=TURN).contains(&faces),
            "{faces}"
        );
        assert_eq!((fist.speed, fist.life), (10., Some(48)));
    }
    let throw = &throws(&made[0])[0];
    let (sin, cos) = (-48f32).to_radians().sin_cos();
    let first = fists[0].layout[0];
    assert_eq!(first.frame, 1);
    assert!(near(first.offset[0], throw.at[0] - 128. * cos));
    assert!(near(first.offset[1], throw.at[1] + 128. * sin));
}

#[test]
fn the_player_stands_until_the_last_fist_is_gone() {
    let made = made(&[("flying_fists", 1)]);
    let player = made[0].on_end.iter().find(|s| s.object == PLAYER);
    // The last throw on frame 117, its fists 48 frames, from the stop on frame 11.
    assert_eq!(player.and_then(|p| p.life), Some(117 + 48 - 11));
}

#[test]
fn uppercuts_rolls_a_hitbox_on_the_enemy_and_its_knock_up_hits_again() {
    let made = made(&[("uppercuts_so_many_uppercuts", 2)]);
    let landing = made[0].on_end.iter().find(|s| s.object == LANDING);
    let procs = &landing.expect("the landing").procs;
    let [roll, knock_up] = &procs[..] else {
        panic!("two procs, not {}", procs.len());
    };
    assert!(near(roll.chance, 0.1) && roll.spawn.share == Some(1.));
    assert!(near(knock_up.chance, 1.) && knock_up.spawn.share.is_some_and(|s| near(s, 0.7)));
    assert!(
        [roll, knock_up]
            .iter()
            .all(|p| p.spawn.object == HITBOX && p.spawn.at_enemy)
    );
}

#[test]
fn a_fist_rolls_uppercuts_hitbox_as_the_controller_hands_it_on() {
    let both = made(&[("flying_fists", 1), ("uppercuts_so_many_uppercuts", 2)]);
    for fist in fists(&both) {
        let [roll] = &fist.procs[..] else {
            panic!("one proc, not {}", fist.procs.len());
        };
        assert!(near(roll.chance, 0.1) && roll.spawn.object == HITBOX);
    }
    let alone = made(&[("flying_fists", 1)]);
    assert!(fists(&alone).iter().all(|fist| fist.procs.is_empty()));
}

#[test]
fn quick_dive_speeds_the_charge_up() {
    let base = &made(&[])[0];
    let quick = &made(&[("quick_dive", 3)])[0];
    assert!(quick.speed > base.speed && quick.life <= base.life);
}
