use super::parity::{
    ARC, DUALITY, DUMMY, EXTRACTION, LOOMING, SCORCHING, SKILL, made_at, played, with_mods,
};
use super::{BALL, WAVE, armed};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::parity_tests as parity;

/// The wave's box, 68 px ahead of it, meets the dummy's edge 12 frames in: it waits for its
/// Alarm_0 and flies 8 px a frame from age 3.
const BASE_HIT: u32 = 12;

/// Shadow Duality's roll always coming up.
struct Lucky;

impl Fate for Lucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
}

#[test]
fn the_base_wave_hits_the_dummy_once_twelve_frames_in() {
    assert_eq!(played(&[]).hits, [BASE_HIT]);
}

#[test]
fn shadows_arc_fans_the_waves_24_degrees_apart() {
    let made = made_at(&[(ARC, 2)], DUMMY);
    let headings: Vec<f32> = made.iter().map(|s| s.orbit.expect("flies").at).collect();
    assert_eq!(headings, [-24., 0., 24.]);
    assert!(made.iter().all(|s| s.object == WAVE));
}

#[test]
fn looming_mist_lets_the_seven_wave_fans_48_degree_waves_reach_the_dummy() {
    assert_eq!(played(&[(ARC, 6)]).hits.len(), 3);
    assert_eq!(played(&[(ARC, 6), (LOOMING, 4)]).hits.len(), 5);
}

#[test]
fn scorching_shadow_fans_balls_in_place_of_the_waves() {
    let made = made_at(&[(SCORCHING, 1)], DUMMY);
    assert_eq!(made.len(), 3);
    assert!(made.iter().all(|s| s.object == BALL && s.life == Some(37)));
    assert_eq!(played(&[(SCORCHING, 1)]).hits.len(), 1);
}

#[test]
fn shadow_duality_sends_the_fan_again_when_its_alarm_rings() {
    let mods = parity::mods(SKILL, &[(DUALITY, 1), (ARC, 1)]);
    let made = with_mods(&mods, |tree| armed(tree, [DUMMY, 0.], &mut Lucky));
    let made_when: Vec<(u32, Option<u32>)> = made.iter().map(|s| (s.frame, s.life)).collect();
    assert_eq!(
        made_when,
        [(0, Some(30)), (0, Some(30)), (9, Some(21)), (9, Some(21))]
    );
    assert_eq!(parity::play(SKILL, &made, 1).hits.len(), 4);
}

#[test]
fn shadow_extraction_bursts_small_waves_on_the_dummy_at_their_share() {
    let timeline = played(&[(EXTRACTION, 1)]);
    let shares: Vec<f32> = timeline.effects.damage.iter().map(|d| d.share).collect();
    let near = |a: &f32, b: &f32| (a - b).abs() < 1e-4;
    assert!(shares.iter().zip(&[1., 0.6, 0.6]).all(|(a, b)| near(a, b)) && shares.len() == 3);
}
