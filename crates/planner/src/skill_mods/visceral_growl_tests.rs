use super::parity::made;
use super::{AFTER, GROWL, NOTE};
use crate::skill_mods::thunder_fury::CHAIN;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn a_lone_growl_grows_16_px_in_front_for_12_steps() {
    let made = made(&[]);
    let [growl] = &made[..] else {
        panic!("one growl")
    };
    let grow = growl.grow.expect("a growing growl");
    assert_eq!(
        (growl.object.as_str(), growl.offset, growl.extra),
        (GROWL, 16., 0)
    );
    assert!(near(grow.step, 0.07) && grow.y_step.is_some_and(|y| near(y, 0.025)));
    assert_eq!((growl.life, growl.fade, growl.tick), (Some(11), 20, 15.));
}

#[test]
fn echoes_line_up_on_the_aim_a_fade_timer_apart() {
    let made = made(&[("echo_in_the_darkness", 3)]);
    let at: Vec<(u32, f32)> = made.iter().map(|s| (s.frame, s.offset)).collect();
    assert_eq!(at, [(0, 0.), (12, 36.), (24, 72.), (36, 108.)]);
}

#[test]
fn echoes_keep_their_own_height_growth() {
    let made = made(&[("echo_in_the_darkness", 1), ("vocal_concentration", 1)]);
    let heights: Vec<f32> = made.iter().filter_map(|s| s.grow?.y_step).collect();
    assert!(
        near(heights[0], 0.005) && near(heights[1], 0.025),
        "{heights:?}"
    );
}

#[test]
fn unleash_the_metal_fans_three_on_the_player_without_echoes() {
    let made = made(&[("unleash_the_metal", 1), ("echo_in_the_darkness", 2)]);
    let [growl] = &made[..] else {
        panic!("one volley")
    };
    assert_eq!((growl.extra, growl.offset), (2, 0.));
}

#[test]
fn after_growl_rolls_a_wider_growl_96_px_out() {
    let made = made(&[("after_growl", 2)]);
    let after = made
        .iter()
        .find(|s| s.object == AFTER)
        .expect("an after growl");
    let grow = after.grow.expect("a growing growl");
    assert_eq!((after.offset, after.life, after.tick), (96., Some(0), 0.));
    assert!(after.chance.is_some_and(|c| near(c, 0.1)));
    assert!(near(grow.step, 0.175) && grow.y_step.is_some_and(|y| near(y, 0.0375)));
}

#[test]
fn trembling_growls_note_carries_acoustic_piercings_chain() {
    let made = made(&[("acoustic_piercing", 1), ("trembling_growl", 2)]);
    let [chain, note] = &made[0].procs[..] else {
        panic!("two procs")
    };
    assert_eq!(
        (chain.spawn.object.as_str(), note.spawn.object.as_str()),
        (CHAIN, NOTE)
    );
    assert!(near(chain.chance, 0.05) && chain.spawn.share.is_some_and(|s| near(s, 1.35)));
    assert!(near(note.chance, 0.1) && note.spawn.share.is_some_and(|s| near(s, 1.7)));
    let carried = note.spawn.procs[0].spawn.share;
    assert!(carried.is_some_and(|s| near(s, 1.7 * 1.35)), "{carried:?}");
}
