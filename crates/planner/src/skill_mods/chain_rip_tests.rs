use super::parity::{
    CARCASS, CHAINFUELED, CLASS, DUMMY, SKILL, cursor_aim, made_at, mods, play_at, top,
};
use super::{CARCASS_HOOK, CHAIN, CHAIN_DOWN, CHAIN_UP, chain_turn};
use crate::skill_mods::butcher::{HOOK, Reel};
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{DUMMY_RADIUS, Shape, Spawn, Timeline, uses};
use std::collections::BTreeSet;

const UNSEEN: &str = "Draw_Player_Buff_obj";

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Every shape of `object` drawn, with the frame it is drawn in.
fn shapes<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let frames = timeline.frames.iter().enumerate();
    let all = frames.flat_map(|(frame, shapes)| shapes.iter().map(move |shape| (frame, shape)));
    all.filter(|(_, shape)| shape.object.name == object)
        .collect()
}

/// Where `object` is drawn when `age` frames old.
fn at_age(timeline: &Timeline, object: &str, age: u32) -> Option<[f32; 2]> {
    let mut all = shapes(timeline, object).into_iter();
    all.find(|(_, s)| s.age == age).map(|(_, s)| s.pos)
}

/// A cast with `ranks` on the in-zone dummy, aimed along +x, played.
fn play(ranks: &[(&str, u32)]) -> Timeline {
    play_at(&made_at(ranks, DUMMY, 0.), DUMMY)
}

/// Whether a pixel of the dummy's disk falls in the axis-aligned box round `shape`'s turned box,
/// as GameMaker collides a box mask (sepMasks 0) of a turned instance.
fn aabb_meets(shape: &Shape, dummy: [f32; 2]) -> bool {
    let object = shape.object;
    let ([x0, y0, x1, y1], [ox, oy]) = (object.bounds.expect("a box"), object.origin);
    let (sin, cos) = shape.angle.to_radians().sin_cos();
    let corners = [[x0, y0], [x1 + 1., y0], [x0, y1 + 1.], [x1 + 1., y1 + 1.]];
    let turned = corners.map(|[x, y]| {
        let (dx, dy) = (x - ox, y - oy);
        [dx * cos + dy * sin, dy * cos - dx * sin]
    });
    let span = |axis: usize| {
        let values = turned.iter().map(|c| c[axis]);
        (
            values.clone().fold(f32::MAX, f32::min),
            values.fold(f32::MIN, f32::max),
        )
    };
    let ((left, right), (top, bottom)) = (span(0), span(1));
    let r = DUMMY_RADIUS;
    (-r..=r).any(|j| {
        (-r..=r).any(|i| {
            let x = dummy[0] + i as f32 - shape.pos[0];
            let y = dummy[1] + j as f32 - shape.pos[1];
            i * i + j * j <= r * r && (left..right).contains(&x) && (top..bottom).contains(&y)
        })
    })
}

/// Chains of a cast that would land a hit on the dummy `at` px out with GameMaker's boxes: each
/// chain is told apart by the frame it is made in.
fn aabb_hits(spawns: &[Spawn], at: f32) -> usize {
    let timeline = play_at(spawns, at);
    let frames = timeline.frames.iter().enumerate();
    let made = frames.flat_map(|(frame, shapes)| {
        let chains = shapes
            .iter()
            .filter(|s| s.active && s.object.name.starts_with(CHAIN));
        let met = chains.filter(|s| aabb_meets(s, timeline.dummy));
        met.map(move |s| frame + 1 - s.age as usize)
    });
    made.collect::<BTreeSet<usize>>().len()
}

#[test]
fn the_base_use_is_one_hook_that_hits_the_dummy_once_on_its_way_out() {
    let cast = made_at(&[], DUMMY, 0.);
    let objects: Vec<&str> = cast.iter().map(|s| s.object.as_str()).collect();
    assert_eq!(objects, [HOOK, UNSEEN]);
    let timeline = play(&[]);
    // The hook's box first reaches the dummy's disk 28 px out, at its 6th Step.
    assert_eq!(timeline.hits, [6]);
    assert_eq!(shares(&timeline), [1.]);
    assert_eq!(uses(SKILL, &Mods::default()).expect("uses").len(), 1);
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("chain rip").spawn;
    let cast = made_at(&[], DUMMY, 0.);
    let (hook, made) = (&data[0], &cast[0]);
    let (data_orbit, orbit) = (hook.orbit.expect("a reel"), made.orbit.expect("a reel"));
    assert_eq!(hook.object, made.object);
    assert_eq!(hook.life, made.life);
    assert_eq!(
        (data_orbit.radius, data_orbit.spread, data_orbit.widest),
        (orbit.radius, orbit.spread, orbit.widest)
    );
    assert_eq!(data_orbit.from, orbit.from);
    let breakout = |o: crate::skill_effects::Orbit| o.breakout.map(|b| (b.at, b.speed));
    assert_eq!(breakout(data_orbit), breakout(orbit));
    let pull = |s: &Spawn| s.pull.map(|p| (p.frames, p.at));
    assert_eq!(
        (data[1].frame, pull(&data[1])),
        (cast[1].frame, pull(&cast[1]))
    );
}

#[test]
fn the_hook_reels_out_seven_px_a_step_to_the_dummy_and_back_a_third_of_the_way() {
    let timeline = play(&[]);
    // A check sees the reel of two Steps before: the player at its 2nd Step, 7 px a Step on.
    let x = |age: u32| at_age(&timeline, HOOK, age + 1).map(|p| p[0]);
    assert_eq!(x(2), Some(0.));
    assert!(near(x(3).expect("out"), 7.));
    assert!(near(x(11).expect("out"), 63.));
    // Caught in its 10th Step (70 px of reel clamped to 64), then reeled in 7 px a Step.
    assert!(near(x(12).expect("caught"), 64.));
    assert!(near(x(13).expect("in"), 57.));
    // The 16th Step leaves 22 px of reel, under 0.35 x 64: it drops the dummy and ends.
    assert!(near(x(16).expect("last check"), 36.));
    assert_eq!(x(17), None);
    let reel = Reel::new(7., DUMMY - 48., DUMMY);
    assert_eq!((reel.caught(), reel.dropped()), (10, 16));
}

#[test]
fn alarm_1_adds_a_px_a_step_per_32_px_between_where_the_hook_is_made_and_its_enemy() {
    assert!(near(Reel::new(7., 16., 64.).speed, 7.));
    assert!(near(Reel::new(7., 32., 80.).speed, 8.));
    assert!(near(Reel::new(7., 112., 160.).speed, 10.));
    // A 0 px reel is caught on the first Step and dropped on the next.
    let still = Reel::new(7., 0., 0.);
    assert_eq!((still.caught(), still.dropped()), (1, 2));
}

#[test]
fn rocket_propelled_chains_reels_faster_and_still_hits_once() {
    let cast = made_at(&[("rocket_propelled_chains", 5)], DUMMY, 0.);
    let orbit = cast[0].orbit.expect("a reel");
    // 7 x (1 + 75 %) = 12.25 px a Step: out in 6 Steps, in 4 more.
    assert!(near(orbit.spread, 12.25));
    assert_eq!(cast[0].life, Some(11));
    let timeline = play_at(&cast, DUMMY);
    assert_eq!(timeline.hits.len(), 1);
    assert!(timeline.hits[0] < 6);
}

#[test]
fn the_pull_line_runs_from_the_step_after_the_catch_to_the_drop_point() {
    let timeline = play(&[]);
    assert_eq!(timeline.effects.pulls.len(), 1);
    let ([from, until], toward) = timeline.effects.pulls[0];
    assert_eq!((from, until), (11, 17));
    assert!(near(toward[0], 22.4) && near(toward[1], 0.), "{toward:?}");
}

#[test]
fn the_search_finds_the_dummy_ahead_and_the_range_nodes_only_widen_it() {
    // 128 px round a point 96 px out, against the dummy's 24 px box: 236 px ahead at most.
    let found = |ranks: &[(&str, u32)], at: f32| !made_at(ranks, at, 0.).is_empty();
    assert!(found(&[], DUMMY) && found(&[], 160.) && found(&[], 235.));
    assert!(!found(&[], 250.));
    assert!(found(&[("ranged_suffering", 1)], 250.));
    assert!(found(&[("chains_attached", 3)], 380.));
    for ranks in [[("ranged_suffering", 5)], [("chains_attached", 3)]] {
        assert_eq!(play(&ranks).hits, [6]);
    }
}

#[test]
fn carcass_rip_throws_a_second_hook_from_the_dummy_that_hits_it_a_step_later() {
    for rank in 1..=top(CARCASS) {
        let timeline = play(&[(CARCASS, rank)]);
        // Made in the hook's 6th Step, it is caught on its own first and checks on its second.
        assert_eq!(timeline.hits, [6, 8], "r{rank}");
        assert_eq!(shares(&timeline), [1., 1.]);
        let drawn = shapes(&timeline, CARCASS_HOOK);
        assert!(
            drawn
                .iter()
                .all(|(_, s)| near(distance(s.pos, [DUMMY, 0.]), 0.))
        );
        assert_eq!(drawn.len(), 2);
    }
}

#[test]
fn chainfueled_hunting_fans_four_chains_a_rank_four_degrees_apart_from_the_player() {
    let cast = made_at(&[(CHAINFUELED, 1)], DUMMY, 0.);
    assert_eq!(cast.len(), 4);
    let frames: Vec<u32> = cast.iter().map(|s| s.frame).collect();
    assert_eq!(frames, [1, 5, 9, 13]);
    // skillDirection - 2 x 4 + 4 x left + 2: skewed 4 degrees up.
    let turns: Vec<f32> = cast.iter().map(|s| s.orbit.expect("a flight").at).collect();
    assert_eq!(turns, [10., 6., 2., -2.]);
    assert_eq!(chain_turn(0., 12, 12), 26.);
    let timeline = play_at(&cast, DUMMY);
    // The first, 32 px out along 10 degrees from 6 px under the player; its age-2 check sees one
    // 8.5 px move.
    let start = at_age(&timeline, CHAIN, 2).expect("thrown");
    let (sin, cos) = 10f32.to_radians().sin_cos();
    assert!(
        distance(start, [32. * cos, 6. - 32. * sin]) < 1e-3,
        "{start:?}"
    );
    let moved = at_age(&timeline, CHAIN, 3).expect("flying");
    assert!(
        distance(moved, [40.5 * cos, 6. - 40.5 * sin]) < 1e-3,
        "{moved:?}"
    );
}

#[test]
fn every_chainfueled_chain_lands_one_hit_inside_its_reach() {
    let hits: Vec<usize> = (1..=top(CHAINFUELED))
        .map(|r| play(&[(CHAINFUELED, r)]).hits.len())
        .collect();
    assert_eq!(hits, [4, 8, 9, 9, 9, 9]);
}

#[test]
fn gamemakers_axis_aligned_chain_boxes_would_land_more_hits_a_known_gap() {
    // Butcher_Hook_spr's box is a sepMasks-0 box: GameMaker collides the axis-aligned box round
    // the chain's turned one, where the sim turns the box itself. The engine follows the sim.
    let fan = |aim: f32| -> Vec<usize> {
        let ranks = 1..=top(CHAINFUELED);
        let cast = |r| made_at(&[(CHAINFUELED, r)], DUMMY, aim);
        ranks.map(|r| aabb_hits(&cast(r), DUMMY)).collect()
    };
    assert_eq!(fan(0.), [4, 8, 12, 16, 20, 21]);
    // Aimed at the cursor above the dummy, 25 degrees up.
    assert_eq!(fan(cursor_aim(DUMMY)), [4, 8, 10, 12, 14, 16]);
    // An unturned box is its own axis-aligned box.
    let hook = play(&[]);
    let met = shapes(&hook, HOOK).into_iter().filter(|(_, s)| s.active);
    assert!(met.clone().all(|(_, s)| s.angle == 0.));
    let first = met
        .filter(|(_, s)| aabb_meets(s, hook.dummy))
        .map(|(frame, _)| frame);
    assert_eq!(first.min(), Some(hook.hits[0] as usize));
}

#[test]
fn chainfueled_hunting_replaces_the_hook_and_with_it_carcass_rips() {
    let cast = made_at(&[(CHAINFUELED, 2), (CARCASS, 3)], DUMMY, 0.);
    assert!(cast.iter().all(|s| s.procs.is_empty()));
    assert!(cast.iter().all(|s| s.object != HOOK && s.object != UNSEEN));
    let timeline = play_at(&cast, DUMMY);
    assert!(timeline.effects.pulls.is_empty());
}

#[test]
fn a_chain_turned_past_its_sector_shows_the_hooks_diagonal_frame() {
    let cast = made_at(&[(CHAINFUELED, 3)], DUMMY, 0.);
    let objects: Vec<&str> = cast.iter().map(|s| s.object.as_str()).collect();
    // +26 degrees first, then +22 down to -18.
    assert_eq!(objects[0], CHAIN_UP);
    assert!(objects[1..].iter().all(|o| *o == CHAIN));
    let six = made_at(&[(CHAINFUELED, 6)], DUMMY, 0.);
    assert_eq!(six.last().map(|s| s.object.as_str()), Some(CHAIN_DOWN));
}

#[test]
fn every_hit_deals_only_the_physical_part() {
    let split = |ranks: &[(&str, u32)]| Mods {
        elemental: 0.2,
        ..mods(ranks)
    };
    for ranks in [&[][..], &[(CARCASS, 1)], &[(CHAINFUELED, 1)]] {
        let mods = split(ranks);
        let cast = super::parity::with_mods(&mods, |tree| super::cast(tree, [DUMMY, 0.]));
        let all = shares(&play_at(&cast, DUMMY));
        assert!(
            !all.is_empty() && all.iter().all(|s| near(*s, 0.8)),
            "{all:?}"
        );
    }
}

#[test]
fn the_cursor_aim_turns_the_chains_fan_away_from_the_dummy() {
    let aim = cursor_aim(DUMMY);
    assert!(near(aim, 25.115), "{aim}");
    let cast = made_at(&[(CHAINFUELED, 3)], DUMMY, aim);
    let hits = play_at(&cast, DUMMY).hits.len();
    assert!(hits < 8, "{hits}");
    // The hook always goes for the dummy, whatever the aim.
    assert_eq!(play_at(&made_at(&[], DUMMY, aim), DUMMY).hits, [6]);
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&[]);
    for node in [
        "chains_of_hatred",
        "torture_the_skin",
        "break_the_flesh",
        "the_real_monster",
        "shift_of_power",
        "chains_unchained",
        "rage_trance",
        "they_never_know_what_hit_them",
        "prey_on_the_weak",
    ] {
        let timeline = play(&[(node, 3)]);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    assert!(parity::owned(CLASS, SKILL).is_empty());
}
