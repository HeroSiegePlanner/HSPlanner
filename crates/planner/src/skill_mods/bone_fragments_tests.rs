use super::parity::{DUMMY, SKILL, with_mods};
use super::{ALTAR_OBJ, FRAGMENT, HITBOX, PIERCING, RIPPLE, SEEKING, SPIKES, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, TARGET_ABOVE, Timeline};

/// Every roll comes up.
struct Lucky;

impl Fate for Lucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
}

/// No roll comes up.
struct Unlucky;

impl Fate for Unlucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [0., 1.]
    }
}

fn made(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(&parity::mods(SKILL, ranks), |tree| {
        cast(tree, [DUMMY, 0.], fate)
    })
}

fn hits(spawns: &[Spawn]) -> usize {
    play(spawns).hits.len()
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

fn of<'a>(spawns: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    spawns
        .iter()
        .filter(|spawn| spawn.object == object)
        .collect()
}

/// The objects a hit of `spawn` makes, each with what its own hits make.
fn tree(spawn: &Spawn) -> Vec<(String, Vec<String>)> {
    let made = spawn.procs.iter().map(|proc| &proc.spawn);
    made.map(|child| {
        let grand = child.procs.iter().map(|p| p.spawn.object.clone());
        (child.object.clone(), grand.collect())
    })
    .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("bone fragments")
        .spawn;
    let cast = made(&[], &mut Unlucky);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(data.object, made.object);
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && want.turns && got.turns);
        let (want_from, got_from) = (want.drift.expect("drift"), got.drift.expect("drift"));
        assert!(near(want_from.from[0], got_from.from[0]));
        assert!(near(want_from.from[1], got_from.from[1]));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
        let (want_fall, got_fall) = (data.fall.expect("fall"), made.fall.expect("fall"));
        assert!(near(want_fall.height, got_fall.height));
        assert!(near(want_fall.z_speed, got_fall.z_speed));
        assert!(near(want_fall.gravity, got_fall.gravity));
    }
}

#[test]
fn the_three_fragments_all_reach_the_dummy() {
    assert_eq!(hits(&made(&[], &mut Unlucky)), 3);
}

#[test]
fn heterotopic_ossification_and_bone_frenzy_widen_the_fan_by_two_a_rank() {
    let more = made(&[("heterotopic_ossification", 1)], &mut Unlucky);
    let frenzied = made(&[("bone_frenzy", 2)], &mut Lucky);
    let calm = made(&[("bone_frenzy", 2)], &mut Unlucky);
    assert_eq!((more.len(), frenzied.len(), calm.len()), (5, 7, 3));
    let headings: Vec<f32> = frenzied
        .iter()
        .map(|s| s.orbit.expect("orbit").at)
        .collect();
    let fan = [-24., -16., -8., 0., 8., 16., 24.];
    assert!(headings.iter().zip(fan).all(|(&got, want)| near(got, want)));
}

#[test]
fn bone_cannonade_throws_the_volley_twice_in_the_same_frame() {
    let spawns = made(&[("bone_cannonade", 1)], &mut Lucky);
    assert_eq!(spawns.len(), 6);
    assert!(spawns.iter().all(|spawn| spawn.frame == 0));
    assert_eq!(hits(&spawns), 6);
}

#[test]
fn smart_bone_homes_every_fragment_of_a_wide_fan_into_the_dummy() {
    let wide = [("heterotopic_ossification", 3)];
    let homing = [("heterotopic_ossification", 3), ("smart_bone", 1)];
    let fanned = hits(&made(&wide, &mut Unlucky));
    let homed = made(&homing, &mut Unlucky);
    assert!(fanned < 9, "{fanned} of the fanned fragments hit");
    assert_eq!(hits(&homed), 9);
    let pierced = made(&[("smart_bone", 1), ("sharp_bonerangs", 1)], &mut Unlucky);
    assert_eq!(pierced[0].object, SEEKING);
}

#[test]
fn sharp_bonerangs_fly_on_through_the_dummy() {
    let spawns = made(&[("sharp_bonerangs", 1)], &mut Unlucky);
    assert!(spawns.iter().all(|spawn| spawn.object == PIERCING));
    assert_eq!(hits(&spawns), 3);
}

#[test]
fn demons_grip_holds_a_fragment_on_the_dummy_harmless_until_its_first_wrap() {
    let spawns = made(&[("demons_grip", 1)], &mut Unlucky);
    let thrown = &spawns[1];
    let grip = &thrown.procs.last().expect("grip").spawn;
    assert!(thrown.ends_on_contact && thrown.procs.last().expect("grip").once);
    assert_eq!(grip.object, PIERCING);
    assert_eq!(grip.active_from, Some(41));
    assert_eq!(grip.life, Some(41));
    assert_eq!(hits(&spawns), 3);
}

#[test]
fn the_altar_shoots_the_volley_at_the_dummy_every_31_frames_from_frame_17() {
    let spawns = made(&[("bone_altar", 1)], &mut Unlucky);
    let altar = of(&spawns, ALTAR_OBJ)[0];
    assert_eq!(altar.life, Some(225));
    assert_eq!(altar.layout[0].offset, [DUMMY, -TARGET_ABOVE]);
    let fragments = of(&spawns, FRAGMENT);
    let mut frames: Vec<u32> = fragments.iter().map(|spawn| spawn.frame).collect();
    frames.dedup();
    assert_eq!(frames, [17, 48, 79, 110, 141, 172, 203]);
    assert_eq!(fragments.len(), 21);
    assert_eq!(hits(&spawns), 21);
}

#[test]
fn exoskeletals_impale_holds_bloodsheds_ripple_and_the_ripple_holds_the_impale() {
    let ranks = [
        ("exoskeletal", 1),
        ("blood_dipped_fragments", 1),
        ("bloodshed", 1),
    ];
    let spawns = made(&ranks, &mut Lucky);
    let held = vec![
        (
            HITBOX.to_string(),
            vec![SPIKES.to_string(), RIPPLE.to_string()],
        ),
        (RIPPLE.to_string(), vec![HITBOX.to_string()]),
    ];
    assert_eq!(tree(&spawns[0]), held);
}

#[test]
fn bloodshed_ripples_only_on_a_bleeding_dummy() {
    let ranks = [("blood_dipped_fragments", 1), ("bloodshed", 1)];
    let dry = made(&ranks, &mut Unlucky);
    let bleeding = made(&ranks, &mut Lucky);
    assert!(dry[0].procs.is_empty());
    assert_eq!(tree(&bleeding[0]), [(RIPPLE.to_string(), vec![])]);
    assert_eq!(hits(&bleeding), 6);
}
