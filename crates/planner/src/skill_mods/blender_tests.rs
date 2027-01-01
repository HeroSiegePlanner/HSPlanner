use super::parity::{
    CLASS, DUMMY, NEAR, SKILL, cursor_aim, made_at, mods, play_at, top, with_mods,
};
use super::{AOE_EFFECTIVENESS, BLADE, CASTS, CONTROLLER, Made, aimed, cast, shrinks, timer_out};
use crate::skill_attach::Attach;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_motion::Course;
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

/// The shapes of `object` drawn in `frame`.
fn drawn<'a>(timeline: &'a Timeline, object: &'a str, frame: usize) -> Vec<&'a Shape> {
    let shapes = timeline.frames.get(frame).map_or(&[][..], Vec::as_slice);
    shapes.iter().filter(|s| s.object.name == object).collect()
}

/// A cast with `ranks` on the dummy, aimed along +x, played.
fn play(ranks: &[(&str, u32)]) -> Timeline {
    play_at(&made_at(ranks, DUMMY, 0.), DUMMY)
}

fn orbit(spawn: &Spawn) -> Orbit {
    spawn.orbit.expect("an orbit")
}

#[test]
fn the_base_use_is_two_blades_spinning_on_the_spot_six_px_under_the_player() {
    let cast = made_at(&[], DUMMY, 0.);
    assert_eq!(cast.len(), 1);
    assert_eq!((cast[0].object.as_str(), orbit(&cast[0]).count), (BLADE, 2));
    let timeline = play(&[]);
    // Made in the player's Step, its age-2 check sees one turn of 4 degrees and one growth step.
    let blades = drawn(&timeline, BLADE, 2);
    let (sin, cos) = 4f32.to_radians().sin_cos();
    assert!(near(blades[0].angle, 4.) && near(blades[1].angle, 184.));
    assert!(near(blades[0].pos[0], cos) && near(blades[0].pos[1], 6. - sin));
    assert!(near(blades[1].pos[0], -cos) && near(blades[1].pos[1], 6. + sin));
    assert!(near(blades[0].scale[0], 0.175));
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("blender").spawn[0];
    let made = &made_at(&[], DUMMY, 0.)[0];
    assert_eq!(
        (&data.object, data.life, data.fade),
        (&made.object, made.life, made.fade)
    );
    let (ours, theirs) = (orbit(made), orbit(data));
    assert_eq!(
        (ours.count, ours.from, ours.late),
        (theirs.count, theirs.from, theirs.late)
    );
    assert!(near(ours.speed, theirs.speed) && near(ours.radius, theirs.radius));
    assert!(near(ours.below, theirs.below));
    let max = |spawn: &Spawn| spawn.grow.and_then(|grow| grow.max).expect("a cap");
    assert!(near(max(made), max(data)) && near(made.shrink, data.shrink));
    assert!(near(
        made.scale.expect("a scale")[0],
        data.scale.expect("a scale")[0]
    ));
}

#[test]
fn a_blade_turns_four_degrees_a_step_and_0_0095_more_each_step() {
    let timeline = play(&[]);
    let angle = |frame: usize| drawn(&timeline, BLADE, frame)[0].angle;
    assert!(near(angle(3), 8.0095) && near(angle(4), 12.0285));
    // 0.1 + 0.075 a Step up to 0.66, reached in the check at age 9.
    let scale = |frame: usize| drawn(&timeline, BLADE, frame)[0].scale[0];
    assert!(near(scale(8), 0.625) && near(scale(9), 0.66) && near(scale(40), 0.66));
}

#[test]
fn a_blades_wrap_forgets_the_dummy_a_frame_after_its_turn_passes_360() {
    let blade = made_at(&[], DUMMY, 0.)[0].clone();
    let late = orbit(&blade);
    assert!(late.wraps && late.late);
    let forgets = |orbit: Orbit| {
        let spawn = Spawn {
            orbit: Some(Orbit { count: 1, ..orbit }),
            ..blade.clone()
        };
        let mut course = Course::new(&spawn, 0.);
        let (mut pos, mut angle) = ([0.; 2], 0.);
        (0..120)
            .filter(|&age| course.orbit(orbit, age, &mut pos, &mut angle))
            .collect::<Vec<u32>>()
    };
    // The turn of the check at age a passes 360 at a = 84: Step 83 set singleHitListClear, which
    // the parent reads after its check in Step 84, so the check at age 85 sees the cleared map.
    assert_eq!(
        forgets(Orbit {
            late: false,
            ..late
        }),
        [84]
    );
    assert_eq!(forgets(late), [85]);
}

#[test]
fn the_blades_live_their_destroytimer_then_fade_still_hitting() {
    // destroyTimer 300 frames: the parent's Step finds it out at 301, Alarm_10 fades it from 302,
    // 0.075 a Step from 0.66: gone after the ninth shrink, at 310.
    assert_eq!(timer_out(300., 0., Made::InStep), 301);
    assert_eq!(timer_out(300., 0., Made::InAlarm), 300);
    assert_eq!(timer_out(300., 0.5, Made::InStep), 451);
    assert_eq!(shrinks(0.66), 9);
    assert_eq!(shrinks(0.3), 4);
    let blade = &made_at(&[], DUMMY, 0.)[0];
    assert_eq!((blade.life, blade.fade), (Some(301), 8));
    let timeline = play(&[]);
    assert_eq!(timeline.frames.len(), 311);
    assert!(near(drawn(&timeline, BLADE, 303)[0].scale[0], 0.66 - 0.075));
}

#[test]
fn the_base_use_lands_nine_hits_at_160_px_and_at_64_px() {
    // The cleaver sweeps the dummy once a turn: the blade from 180 deg 5 times, the other 4.
    assert_eq!(play(&[]).hits, [36, 76, 113, 148, 180, 211, 240, 268, 295]);
    let swing = play_at(&made_at(&[], NEAR, 0.), NEAR);
    assert_eq!(swing.hits, [27, 68, 105, 140, 173, 205, 234, 263, 290]);
}

#[test]
fn the_blades_turn_in_world_angles_whatever_the_aim() {
    for at in [DUMMY, NEAR] {
        let aimed = play_at(&made_at(&[], at, cursor_aim(at)), at);
        assert_eq!(aimed.hits, play_at(&made_at(&[], at, 0.), at).hits, "{at}");
    }
}

#[test]
fn extra_cleaver_addon_spreads_two_more_blades_a_rank_and_each_lands_its_passes() {
    let cast = made_at(&[("extra_cleaver_addon", 1)], DUMMY, 0.);
    assert_eq!(orbit(&cast[0]).count, 4);
    let timeline = play(&[("extra_cleaver_addon", 1)]);
    let angles: Vec<f32> = drawn(&timeline, BLADE, 2).iter().map(|s| s.angle).collect();
    assert_eq!(angles, [4., 94., 184., 274.]);
    let hits: Vec<usize> = (1..=top("extra_cleaver_addon"))
        .map(|r| play(&[("extra_cleaver_addon", r)]).hits.len())
        .collect();
    assert_eq!(hits, [18, 27, 36, 45, 54]);
}

#[test]
fn industrial_sized_grows_the_cleaver_fully_and_the_size_bonus_at_forty_percent() {
    let grown = &made_at(&[("industrial_sized", 5)], DUMMY, 0.)[0];
    let top_scale = |spawn: &Spawn| spawn.grow.and_then(|grow| grow.max).expect("a cap");
    assert!(near(top_scale(grown), 0.66 * 1.875));
    let mods = Mods {
        size_bonus: 0.5,
        ..mods(&[])
    };
    let sized = with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], &mut Odds));
    assert!(near(top_scale(&sized[0]), 0.66 + 0.2));
    // Season 11's 40 % AOE effectiveness is the hit area atlas's bonus.
    let hitbox = crate::hitbox::skill(SKILL).expect("hitboxes");
    let blade = hitbox.objects.iter().find(|o| o.name == BLADE);
    assert!(near(
        blade.expect("the blade").bonus as f32,
        AOE_EFFECTIVENESS
    ));
    // Alone it moves no pass at 160 px; at 64 px only the eighth rank adds one.
    assert_eq!(play(&[("industrial_sized", 8)]).hits.len(), 9);
    let swing = |r| play_at(&made_at(&[("industrial_sized", r)], NEAR, 0.), NEAR);
    assert_eq!([swing(7).hits.len(), swing(8).hits.len()], [9, 10]);
}

#[test]
fn ragefueled_energy_stretches_the_destroytimer_eight_percent_a_rank() {
    let blade = &made_at(&[("ragefueled_energy", 5)], DUMMY, 0.)[0];
    assert_eq!(blade.life, Some(421));
    let hits: Vec<usize> = (1..=top("ragefueled_energy"))
        .map(|r| play(&[("ragefueled_energy", r)]).hits.len())
        .collect();
    assert_eq!(hits, [10, 11, 12, 13, 14, 15, 16, 17]);
}

#[test]
fn nanoblenders_carry_the_blades_160_px_out_onto_the_dummy() {
    let cast = made_at(&[("a_i_empowered_nanoblenders", 1)], DUMMY, 0.);
    assert_eq!(cast.len(), 3);
    for (i, group) in cast.iter().enumerate() {
        let orbit = orbit(group);
        let swirl = orbit.swirl.expect("a swirl");
        assert_eq!((group.frame, orbit.count), (1, 2));
        assert!(near(swirl.at, 120. * i as f32) && near(swirl.radius, 160.));
        assert!(near(swirl.speed, 4.) && near(orbit.radius, 8.) && near(orbit.below, 12.));
        let max = group.grow.and_then(|grow| grow.max).expect("a cap");
        assert!(near(max, 0.264));
    }
    let hits = |r: u32| play(&[("a_i_empowered_nanoblenders", r)]).hits.len();
    assert_eq!([hits(1), hits(2), hits(3)], [21, 27, 33]);
    // A dummy 64 px out is never hit, unless Industrial Sized brings their blades in.
    let swing = |ranks: &[(&str, u32)]| play_at(&made_at(ranks, NEAR, 0.), NEAR).hits.len();
    assert_eq!(swing(&[("a_i_empowered_nanoblenders", 1)]), 0);
    let reached = [("a_i_empowered_nanoblenders", 1), ("industrial_sized", 5)];
    assert_eq!(swing(&reached), 4);
}

#[test]
fn blenderang_throws_the_blades_out_along_the_aim_and_home() {
    let cast = made_at(&[("blenderang", 1)], DUMMY, 0.);
    let throw = orbit(&cast[0]).throw.expect("a throw");
    // floor(320 x 1.3): out 12 px a Step until past 416 px (35 moves), then home 15 px a Step.
    assert!(near(throw.reach, 416.) && near(orbit(&cast[0]).speed, 8. - 0.0285));
    assert_eq!(throw.walk(35).0, [420., 0.]);
    let home = (1..).find_map(|moves| throw.walk(moves).1).expect("home");
    assert_eq!(home, 64);
    let thrown = |at: f32, aim: f32| play_at(&made_at(&[("blenderang", 1)], at, aim), at);
    let timeline = thrown(NEAR, 0.);
    let centre = |frame: usize| drawn(&timeline, BLADE, frame)[0].pos;
    assert!(near(centre(2)[0], 12.) && near(centre(2)[1], 0.));
    // Each blade hits once on the way out, as the centre passes the dummy, and once home.
    assert_eq!(timeline.hits, [6, 6, 56, 59]);
    assert_eq!(thrown(DUMMY, 0.).hits.len(), 4);
    // The game aims at the cursor, 30 px over the dummy: 10.6 degrees up at 160 px, 25 at 64.
    assert_eq!(thrown(DUMMY, cursor_aim(DUMMY)).hits.len(), 3);
    assert_eq!(thrown(NEAR, cursor_aim(NEAR)).hits.len(), 1);
}

#[test]
fn a_returned_blenderang_spins_up_two_and_a_half_percent_a_step() {
    let blade = &made_at(&[("blenderang", 1)], DUMMY, 0.)[0];
    let orbit = orbit(blade);
    let up = orbit.spinup.expect("a spinup");
    assert_eq!(up.from, 66);
    // The fading Step's spin: 1.025 x (8 + 0.0095 x 64), then 1.025 x that + 0.0095 more.
    let first = 1.025 * (8. + 0.0095 * 64.);
    assert!(near(orbit.speed_at(66), first));
    assert!(near(orbit.speed_at(67), 1.025 * (first + 0.0095)));
    assert_eq!(blade.life, Some(63));
}

#[test]
fn nanoblenders_keep_their_circle_with_blenderang() {
    let both = [("a_i_empowered_nanoblenders", 1), ("blenderang", 3)];
    let cast = made_at(&both, DUMMY, 0.);
    assert!(cast.iter().all(|group| orbit(group).throw.is_none()));
    assert_eq!(cast.len(), 3);
}

#[test]
fn attachable_microblades_make_a_group_of_three_on_the_dummy_at_their_odds() {
    let blade = &made_at(&[("attachable_microblades", 3)], DUMMY, 0.)[0];
    let proc = &blade.procs[0];
    // Laid out at their odds: every hit makes the group, its blades at 9 % of 1 + 0.75.
    assert_eq!((proc.chance, proc.spawn.object.as_str()), (1., CONTROLLER));
    let group = &proc.spawn.on_end;
    assert_eq!(group.len(), 3);
    for (i, micro) in group.iter().enumerate() {
        let orbit = orbit(micro);
        assert!(near(micro.share.expect("a share"), 0.09 * 1.75));
        assert!(near(orbit.at, 120. * i as f32) && near(orbit.radius, 8.));
        let centre = orbit.drift.expect("on the dummy").from;
        assert!(near(centre[0], DUMMY) && near(centre[1], 6.));
        assert!(micro.procs.is_empty(), "microblades never make more");
    }
    // Each group lands 7 hits: 9 + 9 x 7 x 0.1575.
    assert!(near(
        parity::weighted(&play(&[("attachable_microblades", 3)])),
        18.9225
    ));
}

#[test]
fn attachment_malfunction_sends_a_blade_down_and_back_and_leaves_it_15_px_off() {
    let made = made_at(&[("attachment_malfunction", 5)], NEAR, 0.);
    let attach = orbit(&made[0]).attach.expect("an attachment");
    assert!(near(attach.chance, 0.5) && near(attach.reach, 260.));
    // The first roll comes up: the blade from 180 deg leaves at its first hit on a dummy 64 px
    // out (age 27).
    let lone = Spawn {
        orbit: Some(Orbit {
            count: 1,
            at: 180.,
            attach: Some(Attach {
                plan: Some(1),
                ..attach
            }),
            ..orbit(&made[0])
        }),
        ..made[0].clone()
    };
    let timeline = play_at(&[lone], NEAR);
    let pos = |frame: usize| drawn(&timeline, BLADE, frame)[0].pos;
    assert!(pos(27)[1] < 8.);
    assert!(pos(40)[1] > 100., "{:?}", pos(40));
    // Home again, it stands 15 px over its place: the speed of its last move home.
    let back = pos(150);
    assert!(
        ((back[0]).hypot(back[1] - 6.) - 15.).abs() < 1.1,
        "{back:?}"
    );
}

#[test]
fn every_blade_deals_only_the_physical_part() {
    for ranks in [
        &[][..],
        &[("a_i_empowered_nanoblenders", 1), ("industrial_sized", 5)],
        &[("blenderang", 1)],
    ] {
        let mods = Mods {
            elemental: 0.2,
            ..mods(ranks)
        };
        let made = with_mods(&mods, |tree| aimed(tree, [DUMMY, 0.], 0., &mut Odds));
        let all = shares(&play_at(&made, DUMMY));
        assert!(
            !all.is_empty() && all.iter().all(|s| near(*s, 0.8)),
            "{ranks:?}: {all:?}"
        );
    }
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&[]);
    for node in [
        "sharpened_cleavers",
        "no_bits_nor_pieces",
        "obsidian_blades",
        "it_will_blend",
        "blood_thirsting_killing_machine",
        "will_it_blend",
        "blending_blood_pact",
    ] {
        let timeline = play(&[(node, 3)]);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    assert!(parity::owned(CLASS, SKILL).is_empty());
}

#[test]
fn the_preview_replays_eight_uses_once_a_proc_rolls_and_one_without() {
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:attachable_microblades"), 1)]);
    let mods = Mods::of(SKILL, &ranks);
    assert_eq!(uses(SKILL, &mods).expect("uses").len(), 8);
    assert_eq!(
        uses(SKILL, &Mods::default()).expect("uses").len() as u64,
        CASTS
    );
    // Attachment Malfunction rolls on the blades' hits: eight uses show its odds.
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:attachment_malfunction"), 1)]);
    let mods = Mods::of(SKILL, &ranks);
    assert_eq!(uses(SKILL, &mods).expect("uses").len(), 8);
}
