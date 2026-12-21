use super::parity::{CLASS, DELIVERY, DETONATION, DEVICE, DUAL, SKILL, STORM, made};
use super::{BLAST, CONTROLLER, RAIN, SPEARS, TOWER, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

const DUMMY: f32 = 160.;

/// Every roll comes up.
struct Lucky;

impl Fate for Lucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
}

fn lucky(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, &mut Lucky)
}

/// The frames on which a use of `spawns` hits the dummy.
fn hits(spawns: &[Spawn]) -> Vec<u32> {
    let timeline = parity::play(SKILL, spawns, 1);
    timeline.effects.damage.iter().map(|d| d.frame).collect()
}

/// Where and on which frame each rain of a use of `spawns` comes down.
fn rains(spawns: &[Spawn]) -> Vec<(u32, [f32; 2])> {
    let timeline = parity::play(SKILL, spawns, 1);
    let frames = timeline.frames.iter().enumerate();
    let made = frames.flat_map(|(frame, shapes)| {
        let new = shapes
            .iter()
            .filter(|s| s.object.name == RAIN && s.age == 1);
        new.map(move |s| (frame as u32, s.pos))
    });
    made.collect()
}

fn near(a: [f32; 2], b: [f32; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-2 && (a[1] - b[1]).abs() < 1e-2
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("motion").spawn;
    let cast = made(&[]);
    let names = |s: &[Spawn]| -> Vec<String> {
        let deep = s.iter().flat_map(|s| {
            let under = s.on_end.iter().flat_map(|e| e.on_end.iter().chain([e]));
            under.map(|e| e.object.clone()).chain([s.object.clone()])
        });
        deep.collect()
    };
    assert_eq!(names(data), names(&cast));
    assert_eq!(hits(data), hits(&cast));
}

#[test]
fn a_bare_rain_hits_four_times_from_its_second_frame() {
    assert_eq!(hits(&made(&[])), [3, 21, 36, 51]);
    assert_eq!(rains(&made(&[])), [(1, [DUMMY, -TARGET_ABOVE])]);
}

#[test]
fn storm_of_spears_rains_again_every_12_frames_for_each_wave() {
    let frames: Vec<u32> = rains(&made(&[(STORM, 1)])).iter().map(|r| r.0).collect();
    assert_eq!(frames, [1, 13, 25, 37, 49]);
    assert_eq!(hits(&made(&[(STORM, 1)])).len(), 20);
}

#[test]
fn dual_spearshower_rains_a_second_time_9_frames_later() {
    let frames: Vec<u32> = rains(&lucky(&[(DUAL, 1)])).iter().map(|r| r.0).collect();
    assert_eq!(frames, [1, 10]);
}

#[test]
fn delivery_arrows_fan_out_and_each_rains_twice_where_it_lands() {
    let aim = TARGET_ABOVE.atan2(DUMMY).to_degrees();
    let reach = DUMMY.hypot(TARGET_ABOVE);
    let made = rains(&made(&[(DELIVERY, 1)]));
    assert_eq!(made.len(), 4, "{made:?}");
    for heading in [aim - 10., aim + 10.] {
        let point = along([0.; 2], heading, reach);
        let here: Vec<u32> = (made.iter())
            .filter(|&&(_, at)| near(at, point))
            .map(|r| r.0)
            .collect();
        assert_eq!(here.len(), 2, "{made:?}");
        assert_eq!(here[1] - here[0], 12);
    }
}

#[test]
fn an_ancient_device_shoots_five_times_and_each_shot_rains_twice_on_the_dummy() {
    let cast = made(&[(DEVICE, 1)]);
    assert_eq!(cast.iter().filter(|s| s.object == TOWER).count(), 1);
    let shots: Vec<u32> = (cast.iter())
        .filter(|s| s.object == CONTROLLER)
        .map(|s| s.layout[0].frame)
        .collect();
    assert_eq!(shots, [17, 78, 139, 200, 261]);
    let made = rains(&cast);
    assert_eq!(made.len(), 10);
    assert!(made.iter().all(|&(_, at)| near(at, [DUMMY, 0.])));
    assert_eq!(hits(&cast).len(), 40);
}

#[test]
fn a_detonated_rain_deals_half_again_a_rank_and_blows_its_spears_up() {
    let controller = &lucky(&[(DETONATION, 2)])[0];
    let rain = &controller.on_end;
    assert_eq!(rain[0].object, RAIN);
    assert_eq!(rain[0].share, Some(2.));
    assert_eq!(rain[1].object, SPEARS);
    assert_eq!(rain[1].on_end[0].object, BLAST);
}
