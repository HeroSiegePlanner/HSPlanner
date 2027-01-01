use super::parity::{DUMMY, SKILL, with_mods};
use super::{BONE, CONTROLLER, cast, held_frames};
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::{Mods, bone_fragments::PIERCING};
use crate::skill_sim::Spawn;

fn made_with(mods: &Mods) -> Vec<Spawn> {
    with_mods(mods, |tree| cast(tree, [DUMMY, 0.], false))
}

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_with(&parity::mods(SKILL, ranks))
}

fn rings(spawns: &[Spawn]) -> Vec<f32> {
    let widest = |spawn: &Spawn| spawn.orbit.and_then(|orbit| orbit.widest);
    spawns.iter().filter_map(widest).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The objects a hit of `spawn` makes, each with what its own hits or end make.
fn tree(spawn: &Spawn) -> Vec<(String, Vec<String>)> {
    let made = spawn.procs.iter().map(|proc| &proc.spawn);
    made.map(|child| {
        let hits = child.procs.iter().map(|p| p.spawn.object.clone());
        let ends = child.on_end.iter().map(|end| end.object.clone());
        (child.object.clone(), hits.chain(ends).collect())
    })
    .collect()
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("bone storm").spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(data.object, made.object);
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.radius, got.radius) && near(want.speed, got.speed));
        assert!(near(want.below, got.below) && near(want.at, got.at));
        assert!(near(want.spread, got.spread) && want.widest == got.widest);
        assert!(want.wraps && got.wraps && want.late && got.late);
        assert_eq!(data.active_from, made.active_from);
        assert_eq!(data.life, made.life);
        assert_eq!(data.scale, made.scale);
    }
}

#[test]
fn the_storm_lays_six_bones_on_its_first_circle_and_four_on_its_second() {
    let base = made(&[]);
    assert_eq!(
        rings(&base),
        [48., 48., 48., 48., 48., 48., 64., 64., 64., 64.]
    );
    let armed: Vec<_> = base.iter().filter_map(|bone| bone.active_from).collect();
    assert_eq!(armed, [12, 12, 12, 12, 12, 12, 16, 16, 16, 16]);
    let starts: Vec<_> = base
        .iter()
        .filter_map(|bone| bone.orbit)
        .map(|o| o.at)
        .collect();
    assert!(near(starts[1], 93.) && near(starts[4], 384.));
}

#[test]
fn forming_storm_lays_its_bones_on_wider_circles() {
    let one = rings(&made(&[("forming_storm", 1)]));
    assert_eq!(one.len(), 15);
    assert_eq!(&one[10..], [80.; 5]);
    let two = rings(&made(&[("forming_storm", 2)]));
    assert_eq!(
        (two.len(), two[0], two[6], two[10], two[15]),
        (20, 51., 68., 85., 102.)
    );
}

#[test]
fn demonic_winds_turns_and_widens_the_storm_faster() {
    let bone = made(&[("demonic_winds", 1)]).remove(0);
    let orbit = bone.orbit.expect("orbit");
    assert!(near(orbit.speed, 4.6) && near(orbit.spread, 4.6));
    assert_eq!(bone.active_from, Some(11));
}

#[test]
fn bone_devils_rings_the_storms_bones_round_the_cursor() {
    let devils = made(&[("bone_devils", 1), ("forming_storm", 1)]);
    assert_eq!(devils.len(), 15);
    let bone = &devils[0];
    let orbit = bone.orbit.expect("orbit");
    let drift = orbit.drift.expect("drift");
    assert_eq!((drift.from, drift.step), ([DUMMY, -24.], [0., 0.]));
    assert_eq!(
        (bone.frame, orbit.widest, bone.scale),
        (1, Some(32.), Some([0.65; 2]))
    );
    assert_eq!((bone.active_from, bone.life), (Some(8), Some(121)));
    assert!(near(devils[1].orbit.expect("orbit").at, 24. - 4.));
}

#[test]
fn bone_tornado_runs_its_ring_along_the_aim() {
    let tornado = made(&[("bone_tornado", 2), ("forming_storm", 3)]);
    assert_eq!(tornado.len(), 16);
    let drift = |spawns: &[Spawn]| {
        spawns[0]
            .orbit
            .and_then(|orbit| orbit.drift)
            .expect("drift")
    };
    assert_eq!(drift(&tornado).from, [-4., 6.]);
    let windy = made(&[("bone_tornado", 1), ("demonic_winds", 1)]);
    let (from, step) = (drift(&windy).from, drift(&windy).step);
    assert!(near(from[0], -4.6) && near(step[0], 4.6));
    assert!(near(windy[0].orbit.expect("orbit").speed, 4.));
    let both = made(&[("bone_tornado", 1), ("bone_devils", 1)]);
    assert_eq!(drift(&both).from, [DUMMY - 4., -24.]);
}

#[test]
fn a_storm_bones_hit_makes_a_fragment_and_a_cyclone_that_end_the_chain() {
    let ranks = [("spontanious_dislocation", 1), ("cycloning_bones", 1)];
    let bone = made(&ranks).remove(0);
    let fragment = (PIERCING.to_string(), vec![CONTROLLER.to_string()]);
    let cyclone = (CONTROLLER.to_string(), vec![BONE.to_string(); 4]);
    assert_eq!(tree(&bone), [fragment, cyclone]);
    let ring = &bone.procs[1].spawn.on_end[0];
    assert_eq!(tree(ring), [(PIERCING.to_string(), vec![])]);
    let from_fragment = &bone.procs[0].spawn.procs[0].spawn.on_end[0];
    assert!(from_fragment.procs.is_empty());
}

#[test]
fn the_controllers_bones_hold_spontanious_dislocation_but_never_cycloning_bones() {
    let ranks = [
        ("bone_devils", 1),
        ("spontanious_dislocation", 1),
        ("cycloning_bones", 1),
    ];
    let bone = made(&ranks).remove(0);
    assert_eq!(tree(&bone), [(PIERCING.to_string(), vec![])]);
}

#[test]
fn a_cyclone_reaches_the_dummy_once_as_it_arms_at_29_px() {
    let bone = made(&[("cycloning_bones", 1)]).remove(0);
    let cyclone = bone.procs[0].spawn.clone();
    assert_eq!(parity::play(SKILL, &[cyclone], 1).hits, [9]);
}

#[test]
fn everlasting_storm_holds_the_storm_as_eight_seconds_without_skill_duration() {
    let mods = |ranks: &[(&str, u32)]| Mods {
        duration_pct: 50.,
        ..parity::mods(SKILL, ranks)
    };
    assert_eq!(made_with(&mods(&[]))[0].life, Some(720));
    let held = mods(&[("everlasting_storm", 1)]);
    assert_eq!(made_with(&held)[0].life, Some(481));
    assert_eq!(with_mods(&held, held_frames), Some(481));
    let ring = mods(&[("everlasting_storm", 1), ("bone_devils", 1)]);
    assert_eq!(made_with(&ring)[0].life, Some(180));
    assert_eq!(with_mods(&ring, held_frames), None);
}
