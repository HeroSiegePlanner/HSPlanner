use super::parity::{CLASS, SKILL, with_mods};
use super::{BLAST, ICICLE, RETURN, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::{Mods, melee, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const STRIKE: &str = "Projectile_Player_obj";
/// The in-zone dummy's distance from the player.
const DUMMY: f32 = 64.;

/// Each roll comes up as `lucky` says, in the order the cast rolls them.
struct Rolled<F: FnMut(f32) -> bool>(F);

impl<F: FnMut(f32) -> bool> Fate for Rolled<F> {
    fn split(&mut self, chance: f32) -> [f32; 2] {
        if (self.0)(chance) { [1., 0.] } else { [0., 1.] }
    }
}

/// The cast with `ranks` whose rolls all come up `lucky`.
fn spawns(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |spawns, tree| {
        cast(spawns, tree, &mut Rolled(|_| lucky))
    })
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

/// The shares of the hits, frostbite left out.
fn shares(timeline: &Timeline) -> Vec<f32> {
    let hits = timeline.effects.damage.iter().filter(|d| !d.frost);
    hits.map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Every shape of `object` drawn, with the frame it is drawn in.
fn shapes<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let frames = timeline.frames.iter().enumerate();
    let all = frames.flat_map(|(frame, shapes)| shapes.iter().map(move |shape| (frame, shape)));
    all.filter(|(_, shape)| shape.object.name == object)
        .collect()
}

/// The first drawn shape of every instance of `object`, with the frame it is drawn in.
fn births<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let all = shapes(timeline, object).into_iter();
    all.filter(|(_, shape)| shape.age == 1).collect()
}

/// Degrees of `pos` seen from `from`, counter-clockwise with y down.
fn bearing(from: [f32; 2], pos: [f32; 2]) -> f32 {
    (from[1] - pos[1]).atan2(pos[0] - from[0]).to_degrees()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_base_attack_is_the_swing_and_four_icicles_eight_degrees_apart() {
    let cast = spawns(&[], false);
    let icicles: Vec<&Spawn> = cast.iter().filter(|s| s.object == ICICLE).collect();
    assert_eq!(icicles.len(), 4);
    let timeline = play(&cast);
    // The swing hits a frame into its life; each icicle once as it flies through the dummy.
    assert_eq!(timeline.hits.len(), 5);
    assert_eq!(timeline.hits[0], 2);
    assert_eq!(shares(&timeline), [1.; 5]);
    let made = shapes(&timeline, ICICLE)
        .into_iter()
        .filter(|(f, _)| *f == 0);
    let mut bearings: Vec<f32> = made
        .map(|(_, s)| bearing([0., 0.], s.pos).round())
        .collect();
    bearings.sort_by(f32::total_cmp);
    assert_eq!(bearings, [-12., -4., 4., 12.]);
    let first = shapes(&timeline, ICICLE)
        .into_iter()
        .filter(|(f, _)| *f == 0);
    assert!(
        first
            .clone()
            .all(|(_, s)| near(distance([0., 0.], s.pos), 8.))
    );
    assert_eq!(uses(SKILL, &Mods::default()).expect("uses").len(), 8);
}

#[test]
fn the_swing_is_jotunns_melee_strike_from_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("frost sunder").spawn[0];
    let strike = melee::strike(1.);
    assert_eq!(data.object, strike.object);
    assert_eq!(
        (data.frame, data.active_from, data.life, data.scale),
        (strike.frame, strike.active_from, strike.life, strike.scale)
    );
    let cast = spawns(&[], false);
    assert_eq!(cast[0].object, STRIKE);
}

#[test]
fn an_icicle_stays_where_it_was_made_until_the_end_of_its_second_frame() {
    let timeline = play(&spawns(&[], false));
    let outermost = |frame: usize| {
        let at = shapes(&timeline, ICICLE)
            .into_iter()
            .filter(|(f, _)| *f == frame);
        at.map(|(_, s)| distance([0., 0.], s.pos))
            .fold(f32::MIN, f32::max)
    };
    // Asleep at its making, awake a frame on, its speed set at its second Begin Step: its check at
    // age 2 sees 8 px out, then 8 px a frame.
    assert!(near(outermost(0), 8.) && near(outermost(2), 8.));
    assert!(near(outermost(3), 16.) && near(outermost(5), 32.));
}

#[test]
fn frost_shrapnel_adds_two_icicles_a_rank_to_the_fan() {
    for rank in 1..=3 {
        let cast = spawns(&[("frost_shrapnel", rank)], false);
        let icicles = cast.iter().filter(|s| s.object == ICICLE).count();
        assert_eq!(icicles, 4 + 2 * rank as usize);
    }
    let timeline = play(&spawns(&[("frost_shrapnel", 3)], false));
    let made = shapes(&timeline, ICICLE)
        .into_iter()
        .filter(|(f, _)| *f == 0);
    let mut bearings: Vec<f32> = made
        .map(|(_, s)| bearing([0., 0.], s.pos).round())
        .collect();
    bearings.sort_by(f32::total_cmp);
    assert_eq!(
        bearings,
        [-36., -28., -20., -12., -4., 4., 12., 20., 28., 36.]
    );
}

#[test]
fn gelid_riptides_lucky_cast_wakes_rank_more_waves_a_tenth_of_a_second_apart() {
    let lucky = play(&spawns(&[("gelid_riptide", 3)], true));
    let mut frames: Vec<usize> = births(&lucky, ICICLE).iter().map(|(f, _)| *f).collect();
    frames.dedup();
    assert_eq!(frames, [0, 6, 12, 18]);
    assert_eq!(lucky.hits.len(), 1 + 4 * 4);
    let unlucky = play(&spawns(&[("gelid_riptide", 3)], false));
    assert_eq!(unlucky.hits.len(), 5);
}

#[test]
fn onslaught_sets_off_an_ice_explosion_on_every_icicle_hit() {
    let timeline = play(&spawns(&[("frost_sunder_onslaught", 2)], false));
    let blasts = births(&timeline, BLAST);
    assert_eq!(blasts.len(), 4);
    assert!(blasts.iter().all(|(_, s)| s.pos == [DUMMY, 0.]));
    assert!(blasts.iter().all(|(_, s)| near(s.scale[0], 1.5)));
    let got = shares(&timeline);
    assert_eq!(got.iter().filter(|s| near(**s, 1.5)).count(), 4);
    assert_eq!(got.len(), 5 + 4);
}

#[test]
fn dissecting_vortex_turns_frostbitten_icicles_back_for_a_second_hit() {
    let ranks = [("frozen_to_the_core", 5), ("dissecting_vortex", 1)];
    let timeline = play(&spawns(&ranks, true));
    let back = births(&timeline, RETURN);
    assert_eq!(back.len(), 4);
    // Each hits the dummy again once it has homed back, 15 frames or more after its first hit.
    assert_eq!(timeline.hits.len(), 1 + 4 + 4);
    let (first, second) = timeline.hits[1..].split_at(4);
    assert!(
        second.iter().all(|h| *h >= first[3] + 15),
        "{:?}",
        timeline.hits
    );
    // It flew on at 0.65 of its speed until then.
    let (frame, made) = back[0];
    let later = shapes(&timeline, RETURN).into_iter();
    let (_, moved) = later
        .filter(|(f, _)| *f == frame + 5)
        .find(|(_, s)| s.age == 6)
        .expect("a returning icicle");
    assert!(
        near(distance(made.pos, moved.pos), 5. * 8. * 0.65),
        "{:?} {:?}",
        made.pos,
        moved.pos
    );
}

#[test]
fn a_returning_icicle_heads_straight_back_still_facing_its_last_turn() {
    let ranks = [("frozen_to_the_core", 5), ("dissecting_vortex", 1)];
    let cast = spawns(&ranks, true);
    let timeline = play(&cast[..2]);
    let back: Vec<&Shape> = shapes(&timeline, RETURN)
        .into_iter()
        .map(|(_, s)| s)
        .collect();
    // 20 homing Steps turn it 2°, 2.2° ... 5.8° (78° in all); from turnRate 6 it heads straight at
    // the dummy (Step_0 L0x17-L0x1a) while image_angle stays where LoadHomingStep last set it.
    let homed = back
        .iter()
        .find(|s| s.age == 34)
        .expect("the last homing Step");
    let turned = (homed.angle - -12.).abs();
    assert!(near(turned, 78.), "{}", homed.angle);
    let straight: Vec<&&Shape> = back.iter().filter(|s| s.age >= 35).collect();
    assert!(straight.iter().all(|s| near(s.angle, homed.angle)));
    let [a, b] = [straight[3].pos, straight[4].pos];
    let heading = bearing(a, b);
    assert!(near(heading, bearing(a, [DUMMY, 0.])), "{heading}");
    assert!((heading - homed.angle).rem_euclid(360.) > 45.);
}

#[test]
fn dissecting_vortex_turns_none_back_when_the_cast_does_not_frostbite() {
    let alone = play(&spawns(&[("dissecting_vortex", 3)], true));
    assert_eq!(alone.hits.len(), 5);
    let unlucky = play(&spawns(
        &[("frozen_to_the_core", 5), ("dissecting_vortex", 3)],
        false,
    ));
    assert_eq!(unlucky.hits.len(), 5);
    assert!(births(&unlucky, RETURN).is_empty());
}

#[test]
fn frozen_to_the_core_frostbites_every_icicle_hit_of_a_lucky_cast() {
    let timeline = play(&spawns(&[("frozen_to_the_core", 2)], true));
    let frost: Vec<f32> = (timeline.effects.damage.iter())
        .filter(|d| d.frost)
        .map(|d| d.share)
        .collect();
    assert_eq!(frost.len(), 4);
    assert!(frost.iter().all(|s| near(*s, 0.6)));
    let unlucky = play(&spawns(&[("frozen_to_the_core", 2)], false));
    assert!(unlucky.effects.damage.iter().all(|d| !d.frost));
}

#[test]
fn unstoppable_assault_spirals_the_icicles_out_round_the_player() {
    let timeline = play(&spawns(&[("unstoppable_assault", 1)], false));
    let icicles = births(&timeline, ICICLE);
    assert_eq!(icicles.len(), 7);
    // orbitRadius 8, 16, 24, 32, 8... and orbitAngle 360/7 apart, each Step 4 px wider and 7° on;
    // the check at age 2 sees the first placement: 4 px and 7° on from them.
    let at_two: Vec<&Shape> = (shapes(&timeline, ICICLE).into_iter())
        .filter(|(_, s)| s.age == 3)
        .map(|(_, s)| s)
        .collect();
    let radii: Vec<f32> = at_two
        .iter()
        .map(|s| distance([0., 0.], s.pos).round())
        .collect();
    assert_eq!(radii, [12., 20., 28., 36., 12., 20., 28.]);
    let first = bearing([0., 0.], at_two[1].pos);
    assert!(near(first, 360. / 7. + 7.), "{first}");
    assert!(near(at_two[1].angle, first + 90.), "{}", at_two[1].angle);
    let lived = shapes(&timeline, ICICLE).iter().map(|(_, s)| s.age).max();
    assert_eq!(lived, Some(58));
}

#[test]
fn nodes_without_a_shape_leave_the_cast_alone() {
    let base = play(&spawns(&[], true));
    for node in [
        "arctic_breeze",
        "weakening_precision",
        "ice_trolls_lineage",
        "ice_trolls_agility",
        "shattering_coldstrike",
        "lingering_fissure",
        "frozen_death",
        "deaths_touch",
    ] {
        let timeline = play(&spawns(&[(node, 5)], true));
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    assert_eq!(parity::owned(CLASS, SKILL), ["frost_sunder_onslaught"]);
}
