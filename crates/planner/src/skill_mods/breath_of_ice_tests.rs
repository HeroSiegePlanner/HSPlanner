use super::parity::{CLASS, SKILL};
use super::{cast, rolls};
use crate::skill_mods::Mods;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Shape, Spawn, Timeline, replay_use, uses};
use std::collections::HashMap;

const BREATH: &str = "Jotunn_Breath_of_Ice_obj";
const PLATE: &str = "Jotunn_Breath_of_Ice_Skating_obj";
const AVALANCHE: &str = "Jotunn_Avalanche_obj";
const DUMMY: [f32; 2] = [160., 0.];
/// A plate's last drawn age: 88 frames, the fade's 2-frame delay and 200 frames of fade.
const PLATE_END: u32 = 290;

fn mods(ranks: &[(&str, u32)]) -> Mods {
    let ranks: HashMap<String, u32> = ranks
        .iter()
        .map(|(node, rank)| (format!("{SKILL}:{node}"), *rank))
        .collect();
    Mods::of(SKILL, &ranks)
}

fn spawns(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let fx = crate::skill_sim::skill(SKILL).expect("breath");
    crate::skill_mods::apply_cast(SKILL, &fx.spawn, &mods(ranks), 0).into_owned()
}

/// The first cast with `ranks`, its rolls coming up `lucky`, `from` Frost Charged stacks before it.
fn rolled(ranks: &[(&str, u32)], lucky: bool, from: u32) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, &rolls(tree, |_, _| lucky), from)
    })
}

fn play(spawns: &[Spawn]) -> Timeline {
    let fx = crate::skill_sim::skill(SKILL).expect("breath");
    let hitbox = crate::hitbox::skill(SKILL).expect("breath hitboxes");
    replay_use(fx, hitbox, spawns, 1, 0)
}

fn shapes<'a>(timeline: &'a Timeline, object: &'a str) -> impl Iterator<Item = &'a Shape> {
    let all = timeline.frames.iter().flatten();
    all.filter(move |shape| shape.object.name == object)
}

/// The first drawn shape of every instance of `object`, with the frame it is drawn in.
fn births<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let framed = timeline.frames.iter().enumerate();
    framed
        .flat_map(|(frame, shapes)| shapes.iter().map(move |shape| (frame, shape)))
        .filter(|(_, shape)| shape.object.name == object && shape.age == 1)
        .collect()
}

fn shares(timeline: &Timeline) -> Vec<f32> {
    let hits = timeline.effects.damage.iter().filter(|d| !d.frost);
    hits.map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_skill_fx_base_follows_create_0_step_0_and_the_talent_case() {
    let base = &crate::skill_sim::skill(SKILL).expect("breath").spawn[0];
    assert_eq!((base.object.as_str(), base.offset), (BREATH, 8.));
    assert_eq!((base.life, base.fade, base.tick), (Some(30), 7, 0.));
    assert_eq!((base.clears_at, base.scale), (Some(30), Some([0.75, 1.])));
    let grow = base.grow.expect("a growth");
    assert!(near(grow.step, 0.035) && grow.y_step == Some(0.01) && grow.max == Some(3.5));
    assert!(grow.fade_y && near(base.shrink, 0.2));
}

#[test]
fn the_base_breath_hits_the_dummy_at_frame_5_and_again_after_alarm_1_clears_its_map() {
    let timeline = play(&spawns(&[]));
    assert_eq!(timeline.hits, [5, 32]);
    assert_eq!(shares(&timeline), [1., 1.]);
    // 30 frames, the fade 2 frames later and 7 fading: 1 + 0.01 × 31 high, 0.2 a frame.
    assert_eq!(shapes(&timeline, BREATH).count(), 39);
}

#[test]
fn the_breath_stays_8_px_ahead_grows_both_ways_and_fades_by_its_height_alone() {
    let timeline = play(&spawns(&[]));
    let drawn: Vec<&Shape> = shapes(&timeline, BREATH).collect();
    assert!(
        drawn
            .iter()
            .all(|s| near(s.pos[0], 8.) && near(s.pos[1], 0.))
    );
    let at = |age: u32| drawn.iter().find(|s| s.age == age).expect("a frame");
    assert!(near(at(11).scale[0], 0.75 + 0.035 * 10.) && near(at(11).scale[1], 1.1));
    // A shape's age counts the step it was drawn after: the fade's first shrink is at age 32.
    let widest = at(32).scale;
    assert!(near(widest[0], 0.75 + 0.035 * 31.) && near(widest[1], 1.31));
    let fading = at(34).scale;
    assert!(fading[0] == widest[0] && near(fading[1], 1.31 - 0.2 * 2.));
}

#[test]
fn expansive_gasp_and_absolute_control_speed_up_the_growth_and_raise_maxscale() {
    let wide = spawns(&[("expansive_gasp", 5), ("absolute_control", 3)]);
    let grow = wide[0].grow.expect("a growth");
    // scalePower 1 and lengthPower 2.25: the width × 4.25, the height × 2 (L0xcc, Step_0 L0xd).
    assert!(near(grow.step, 0.035 * 4.25) && near(grow.max.expect("a cap"), 3.5 * 4.25));
    assert!(near(grow.y_step.expect("a height step"), 0.02));
    assert_eq!(play(&wide).hits.len(), 2);
}

#[test]
fn the_lungs_stretch_the_destroy_timer_and_frostbitten_lungs_ticks_every_half_second_less_its_rate()
{
    let both = spawns(&[("ironfrost_lungs", 2), ("frostbitten_lungs", 1)]);
    // 0.5 s × (1 + 0.3 + 0.175) = 44.25 frames, counted down to 45; tick 0.5 s × (1 − 0.125).
    assert_eq!((both[0].life, both[0].tick), (Some(45), 26.25));
    assert_eq!(spawns(&[("ironfrost_lungs", 5)])[0].tick, 0.);
    let ticks: Vec<usize> = (1..=6)
        .map(|rank| play(&spawns(&[("frostbitten_lungs", rank)])).hits.len())
        .collect();
    assert_eq!(ticks, [2, 3, 4, 5, 6, 9]);
}

#[test]
fn skill_duration_stretches_what_is_left_of_the_timer_at_alarm_11() {
    let stretched = Mods {
        duration_pct: 50.,
        ..mods(&[])
    };
    let fx = crate::skill_sim::skill(SKILL).expect("breath");
    let breath = crate::skill_mods::apply_cast(SKILL, &fx.spawn, &stretched, 0);
    // 30 frames, the 28 left at Alarm_11 × 1.5: out at age 44, not 45.
    assert_eq!(breath[0].life, Some(44));
}

#[test]
fn frosted_throat_fans_its_breaths_20_degrees_apart_and_the_outer_ones_miss() {
    let fan = play(&spawns(&[("frosted_throat", 3)]));
    let mut angles: Vec<f32> = births(&fan, BREATH).iter().map(|(_, s)| s.angle).collect();
    angles.sort_by(f32::total_cmp);
    assert_eq!(angles, [-30., -10., 10., 30.]);
    let hits: Vec<usize> = (1..=3)
        .map(|rank| play(&spawns(&[("frosted_throat", rank)])).hits.len())
        .collect();
    assert_eq!(hits, [4, 6, 4]);
}

#[test]
fn a_breath_rolls_its_cascade_once_and_the_cascade_breathes_from_the_dummy_without_growing() {
    let breath = spawns(&[("cascading_exhale", 5)]).remove(0);
    let cascade = breath.procs.first().expect("a cascade");
    assert!(cascade.once && near(cascade.chance, 0.2));
    let spawn = &cascade.spawn;
    assert!(spawn.at_enemy && spawn.turn.is_none() && !spawn.aim);
    assert_eq!((spawn.life, spawn.fade, spawn.tick), (Some(30), 6, 0.));
    // InheritModifiers leaves 797 out of its collision list: a cascade never cascades.
    assert!(spawn.procs.is_empty());
    let timeline = play(&[parity::rolled(&breath, 1.)]);
    let made = births(&timeline, BREATH);
    assert_eq!(made.len(), 2);
    let (_, cascaded) = made[1];
    assert!(near(cascaded.pos[0], DUMMY[0]) && near(cascaded.angle, 0.));
    let kept: Vec<&Shape> = (shapes(&timeline, BREATH))
        .filter(|s| s.pos == cascaded.pos)
        .collect();
    // 30 frames, the fade 2 frames later and 6 fading: 1.0 − 0.2 × 5 is still above 0 in doubles.
    assert!(kept.iter().all(|s| s.scale[0] == 0.75) && kept.len() == 38);
    assert_eq!(timeline.hits.len(), 4);
}

#[test]
fn frost_charged_breath_makes_an_avalanche_on_the_hit_finding_max_stacks() {
    let ranks = [("frost_charged_breath", 1)];
    let found = |from: u32| shares(&play(&rolled(&ranks, false, from)));
    // 5 stacks: the 6th stacking hit makes it, dealing the hit × 5, and the next hit stacks anew.
    assert_eq!(found(0), [1., 1.]);
    assert_eq!(found(4), [1., 1., 5.]);
    assert_eq!(found(5), [1., 5., 1.]);
    let timeline = play(&rolled(&ranks, false, 5));
    let avalanche = births(&timeline, AVALANCHE);
    assert_eq!(avalanche.len(), 1);
    assert!(near(avalanche[0].1.scale[0], 1.2) && avalanche[0].1.pos == DUMMY);
    let turn = uses(SKILL, &mods(&ranks)).expect("uses");
    let made: usize = turn.iter().map(|use_| births(use_, AVALANCHE).len()).sum();
    assert_eq!((turn.len(), made), (16, 5));
}

#[test]
fn ice_skating_lays_five_plates_50_px_apart_15_frames_apart() {
    let ranks = [("ice_skating", 5)];
    let timeline = play(&rolled(&ranks, true, 0));
    let plates = births(&timeline, PLATE);
    let laid: Vec<(usize, f32)> = plates.iter().map(|(f, s)| (*f, s.pos[0])).collect();
    assert_eq!(
        laid,
        [(0, 50.), (16, 100.), (32, 150.), (48, 200.), (64, 250.)]
    );
    let plate_hits = shares(&timeline).iter().filter(|s| near(**s, 2.)).count();
    assert_eq!(plate_hits, 40);
    let last = shapes(&timeline, PLATE).map(|s| s.age).max();
    assert_eq!(last, Some(PLATE_END));
    assert!(rolled(&ranks, false, 0).len() == 1 && spawns(&[]).len() == 1);
}

#[test]
fn vacuuming_inhale_pulls_the_dummy_toward_the_breath_on_a_lucky_cast() {
    let lucky = rolled(&[("vacuuming_inhale", 5)], true, 0);
    let pull = lucky[0].pull.expect("a pull");
    assert_eq!((pull.frames, pull.beyond), (60, 16.));
    let pulls = play(&lucky).effects.pulls;
    assert!(!pulls.is_empty() && pulls.iter().all(|(_, to)| *to == [8., 0.]));
    assert!(
        rolled(&[("vacuuming_inhale", 5)], false, 0)[0]
            .pull
            .is_none()
    );
}

#[test]
fn frostbourne_winds_rolls_frostbite_a_cast_and_the_avalanche_keeps_the_casts() {
    let cast = spawns(&[("frostbourne_winds", 5), ("frost_charged_breath", 1)]);
    let frost = cast[0].frostbite.expect("a frostbite roll");
    assert!(near(frost.chance, 0.15) && near(frost.share, 1.75) && frost.lasts == 60);
    let avalanche = &cast[0].procs[0].spawn;
    let kept = avalanche.frostbite.expect("the carrier's frostbite").share;
    assert!(near(kept * avalanche.share.expect("its share"), 1.75));
}

#[test]
fn damage_and_debuff_nodes_leave_the_cast_as_it_is() {
    let base = play(&spawns(&[]));
    for node in [
        "fresh_mint",
        "crumbling_winds",
        "freezing_point",
        "frozen_exhale",
    ] {
        let cast = spawns(&[(node, 5)]);
        assert!(
            cast[0].procs.is_empty() && cast[0].frostbite.is_none(),
            "{node}"
        );
        let cast = play(&cast);
        assert_eq!((shares(&cast), &cast.hits), (shares(&base), &base.hits));
    }
}

#[test]
fn only_the_nodes_whose_objects_deal_their_own_damage_keep_it_off_the_hit() {
    assert_eq!(
        parity::owned(CLASS, SKILL),
        ["ice_skating", "cascading_exhale"]
    );
}
