use super::parity::{CLASS, SKILL};
use super::{Pose, cast, rolls, snowshade};
use crate::skill_mods::Mods;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Shape, Spawn, Timeline, replay_use};
use std::collections::HashMap;

const AVALANCHE: &str = "Jotunn_Avalanche_obj";
const SLAB: &str = "Jotunn_Avalanche_Tectonic_Energy_obj";
const FLAKE: &str = "Jotunn_Avalanche_Snow_Flake_obj";
const CLONE: &str = "Jotunn_Avalanche_Snowshade_obj";
const CLONE_CAST: &str = "Jotunn_Avalanche_Snowshade_obj:Aurgelmir_Jotunn_Attack_Down_spr";
const MARK: &str = "Jotunn_Avalanche_Nordic_Stigma_obj";
const STRIKE: &str = "Explosion_Item_obj:Jotunn_Avalanche_spr";
const DUMMY: [f32; 2] = [160., 0.];

fn mods(ranks: &[(&str, u32)]) -> Mods {
    let ranks: HashMap<String, u32> = ranks
        .iter()
        .map(|(node, rank)| (format!("{SKILL}:{node}"), *rank))
        .collect();
    Mods::of(SKILL, &ranks)
}

fn spawns(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let fx = crate::skill_sim::skill(SKILL).expect("avalanche");
    crate::skill_mods::apply_cast(SKILL, &fx.spawn, &mods(ranks), 0).into_owned()
}

/// The first cast with `ranks`, Further Collapse's echo coming up `echo`.
fn rolled(ranks: &[(&str, u32)], echo: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, &rolls(tree, |_, _| echo))
    })
}

fn play(spawns: &[Spawn]) -> Timeline {
    let fx = crate::skill_sim::skill(SKILL).expect("avalanche");
    let hitbox = crate::hitbox::skill(SKILL).expect("avalanche hitboxes");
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
fn the_skill_fx_base_follows_the_case_and_create_0() {
    let fx = crate::skill_sim::skill(SKILL).expect("avalanche");
    let base = &fx.spawn[0];
    assert_eq!(
        (fx.dummy, base.object.as_str(), base.offset),
        (160., AVALANCHE, 0.)
    );
    assert_eq!(
        (base.scale, base.life, base.tick),
        (Some([1.35; 2]), Some(27), 0.)
    );
}

#[test]
fn the_avalanche_lands_on_the_player_and_hits_the_dummy_once_at_frame_2() {
    let timeline = play(&spawns(&[]));
    assert_eq!(
        (timeline.hits.as_slice(), shares(&timeline)),
        (&[2][..], vec![1.])
    );
    let drawn: Vec<&Shape> = shapes(&timeline, AVALANCHE).collect();
    assert!(
        drawn
            .iter()
            .all(|s| s.pos == [0., 0.] && s.scale == [1.35; 2])
    );
    assert_eq!(drawn.len(), 27);
}

#[test]
fn devouring_snowpour_widens_the_avalanche_15_percent_a_rank() {
    let wide = spawns(&[("devouring_snowpour", 5)]);
    let scale = wide[0].scale.expect("a scale")[0];
    assert!(near(scale, 1.35 * 1.75), "{scale}");
    assert_eq!(play(&wide).hits, [2]);
}

#[test]
fn further_collapse_replays_the_avalanche_once_and_clears_its_hit_map() {
    let echoed = rolled(&[("further_collapse", 5)], true);
    assert_eq!((echoed[0].life, echoed[0].clears_at), (Some(54), Some(27)));
    // The hit map clears at age 27; the contact checks come every 3 frames: 2, 5 … 29.
    assert_eq!(play(&echoed).hits, [2, 29]);
    let missed = rolled(&[("further_collapse", 5)], false);
    assert_eq!((missed[0].life, missed[0].clears_at), (Some(27), None));
}

#[test]
fn nordic_stigma_strikes_each_avalanche_hit_45_frames_later_for_the_hit_times_1_plus_70r_percent() {
    let timeline = play(&rolled(
        &[("nordic_stigma", 1), ("further_collapse", 1)],
        true,
    ));
    assert_eq!(shares(&timeline), [1., 1., 1.7, 1.7]);
    let marks: Vec<usize> = births(&timeline, MARK).iter().map(|(f, _)| *f).collect();
    let strikes: Vec<(usize, [f32; 2])> = (births(&timeline, STRIKE).iter())
        .map(|(f, s)| (*f, s.pos))
        .collect();
    // Marked at the hit, it follows the dummy for 45 frames; the strike is deadly at 4 frames.
    assert_eq!(marks, [3, 30]);
    assert_eq!(strikes, [(48, DUMMY), (75, DUMMY)]);
    assert_eq!(timeline.hits, [2, 29, 52, 79]);
}

#[test]
fn a_stigma_strike_never_marks_again() {
    let avalanche = &spawns(&[("nordic_stigma", 3)])[0];
    let mark = &avalanche.procs[0].spawn;
    assert!(mark.ability && mark.at_enemy && mark.on_end.len() == 1);
    assert!(mark.on_end[0].procs.is_empty() && near(mark.on_end[0].share.unwrap_or(0.), 3.1));
}

#[test]
fn neverending_winter_lays_its_flakes_seven_to_a_ring_32_degrees_apart_in_place_of_the_avalanche() {
    let winter = spawns(&[("neverending_winter", 1)]);
    // floor(40 × 1.4) flakes, a frame after the cast; no avalanche.
    assert_eq!(winter.len(), 56);
    assert!(winter.iter().all(|s| s.object == FLAKE && s.frame == 1));
    let orbit = |i: usize| winter[i].orbit.expect("an orbit");
    assert_eq!(
        (orbit(0).widest, orbit(6).widest, orbit(7).widest),
        (Some(32.), Some(32.), Some(48.))
    );
    assert_eq!(
        (orbit(55).widest, orbit(55).at + 4.),
        (Some(144.), 32. * 55.)
    );
    // Orbit_Parent_obj's wrap (Step_0 L0x16-L0x19) sets the flag after event_inherited: late.
    assert!(orbit(9).wraps && orbit(9).late && orbit(9).below == 12. && orbit(9).speed == 4.);
    let more = spawns(&[("neverending_winter", 1), ("devouring_snowpour", 1)]);
    assert_eq!(more.len(), 62);
}

#[test]
fn a_flake_widens_4_px_a_frame_to_its_ring_and_turns_deadly_there() {
    let flake = &spawns(&[("neverending_winter", 1)])[55];
    assert_eq!((flake.active_from, flake.life), (Some(36), Some(241)));
    let timeline = play(std::slice::from_ref(flake));
    let at = |age: u32| {
        shapes(&timeline, FLAKE)
            .find(|s| s.age == age + 1)
            .expect("a flake")
    };
    let radius = |s: &Shape| s.pos[0].hypot(s.pos[1] - 12.);
    // Each hit check sees where the last Step left it: 1 + 4 × (age - 1) px out, at most its ring.
    assert!(near(radius(at(1)), 1.) && near(radius(at(20)), 77.));
    assert!(near(radius(at(36)), 141.) && near(radius(at(37)), 144.));
    assert!(!at(35).active && at(36).active);
}

#[test]
fn a_flake_forgets_whom_it_hit_as_it_passes_360_degrees_over_the_dummy() {
    let winter = spawns(&[("neverending_winter", 2)]);
    let hits = |i: usize| play(std::slice::from_ref(&winter[i])).hits;
    // A 160 px flake's first pass straddles 0°: a hit, the clear, a hit 3 frames on.
    assert_eq!(hits(56), [93, 96, 186]);
    assert_eq!(hits(49), [59, 149, 239]);
}

#[test]
fn the_flakes_land_17_hits_from_one_ring_and_54_once_three_rings_reach_the_dummy() {
    let count = |ranks: &[(&str, u32)]| play(&spawns(ranks)).hits.len();
    assert_eq!(count(&[("neverending_winter", 1)]), 17);
    assert_eq!(count(&[("neverending_winter", 2)]), 54);
    assert_eq!(
        count(&[("neverending_winter", 1), ("devouring_snowpour", 2)]),
        50
    );
}

#[test]
fn the_clone_drops_an_avalanche_each_time_its_cast_passes_frame_7() {
    let drops = |rank: u32| {
        let freq = 72. * (1. - 0.2 * f64::from(rank));
        let last = 120. * (1. + 0.25 * f64::from(rank));
        snowshade(freq, last.ceil() as u32).0
    };
    let all: Vec<Vec<u32>> = (1..=6).map(drops).collect();
    assert_eq!(
        all,
        [
            vec![42, 130],
            vec![42, 116],
            vec![42, 114, 186],
            vec![42, 114, 186],
            vec![42],
            vec![42]
        ]
    );
}

#[test]
fn the_clone_idles_until_its_timer_runs_out_and_casts_until_the_animation_ends() {
    let (_, poses) = snowshade(57.6, 150);
    let pose = |frame, frames, casting| Pose {
        frame,
        frames,
        casting,
    };
    assert_eq!(
        poses,
        [
            pose(1, 28, false),
            pose(29, 42, true),
            pose(71, 58, false),
            pose(129, 14, true),
            pose(143, 7, false)
        ]
    );
}

#[test]
fn snowshade_bait_stands_on_the_player_and_its_avalanches_keep_the_echo_and_the_stigma() {
    let ranks = [
        ("snowshade_bait", 1),
        ("nordic_stigma", 1),
        ("further_collapse", 1),
    ];
    let cast = rolled(&ranks, true);
    let looks: Vec<&str> = (cast.iter().filter(|s| s.ability))
        .map(|s| s.object.as_str())
        .collect();
    assert_eq!(looks, [CLONE, CLONE_CAST, CLONE, CLONE_CAST, CLONE]);
    let timeline = play(&cast);
    let dropped: Vec<(usize, [f32; 2])> = (births(&timeline, AVALANCHE).iter())
        .map(|(f, s)| (*f, s.pos))
        .collect();
    assert_eq!(dropped, [(42, [0., 0.]), (130, [0., 0.])]);
    // Two avalanches, each hit twice by its echo and struck twice by its stigma.
    assert_eq!(
        shares(&timeline).iter().filter(|s| near(**s, 1.)).count(),
        4
    );
    assert_eq!(
        shares(&timeline).iter().filter(|s| near(**s, 1.7)).count(),
        4
    );
}

#[test]
fn glacial_radiance_lays_a_slab_that_ticks_every_24_frames_and_shrinks_after_its_wait() {
    let slab = spawns(&[("glacial_radiance", 1)]).remove(1);
    assert_eq!(slab.object, SLAB);
    // activateTimer 2 s × 1.35 = 162 frames; the fade's 2-frame delay comes off it.
    assert_eq!((slab.life, slab.fade, slab.tick), (Some(160), 200, 24.));
    assert!(near(slab.shrink, 0.005) && slab.procs.is_empty() && slab.clears_at.is_none());
    // At 1.6 big (Devouring Snowpour r4) it reaches the dummy: 7 ticks before it shrinks off it.
    let wide = spawns(&[("glacial_radiance", 1), ("devouring_snowpour", 4)]);
    assert!(near(wide[1].scale.expect("a scale")[0], 1.6));
    assert_eq!(play(&wide).hits.len(), 8);
    assert_eq!(play(&spawns(&[("glacial_radiance", 3)])).hits, [2]);
}

#[test]
fn timeless_cold_rolls_frostbite_once_a_cast_on_everything_the_cast_makes() {
    let cast = spawns(&[("timeless_cold", 5), ("nordic_stigma", 1)]);
    let frost = cast[0].frostbite.expect("a frostbite roll");
    assert!(near(frost.chance, 0.15) && near(frost.share, 0.75) && frost.lasts == 60);
    let strike = &cast[0].procs[0].spawn.on_end[0];
    let kept = strike.frostbite.expect("the carrier's frostbite").share;
    assert!(near(kept * strike.share.expect("its share"), 0.75));
    let winter = spawns(&[
        ("timeless_cold", 1),
        ("neverending_winter", 1),
        ("glacial_radiance", 1),
    ]);
    assert!(winter.iter().all(|s| s.frostbite.is_some()));
}

#[test]
fn skill_duration_stretches_the_flakes_the_clone_and_the_mark_but_not_the_slab() {
    let stretched = Mods {
        duration_pct: 50.,
        ..mods(&[("neverending_winter", 1), ("glacial_radiance", 1)])
    };
    let fx = crate::skill_sim::skill(SKILL).expect("avalanche");
    let winter = crate::skill_mods::apply_cast(SKILL, &fx.spawn, &stretched, 0);
    // 240 frames, 238 left at Alarm_11 × 1.5, then Alarm_10 the frame after it runs out.
    assert_eq!(winter[0].life, Some(360));
    assert_eq!(winter.last().expect("the slab").life, Some(160));
    let clone = Mods {
        duration_pct: 50.,
        ..mods(&[("snowshade_bait", 1)])
    };
    let looks = crate::skill_mods::apply_cast(SKILL, &fx.spawn, &clone, 0);
    let last = looks
        .iter()
        .filter(|s| s.ability)
        .map(|s| s.frame + s.life.unwrap_or(0));
    assert_eq!(last.max(), Some(1 + (149. * 1.5_f64).ceil() as u32));
}

#[test]
fn damage_and_debuff_nodes_leave_the_cast_as_it_is() {
    let base = play(&spawns(&[]));
    for node in [
        "devastating_snowslide",
        "colossus_of_yggdrasil",
        "acute_hoarfrost",
        "frigid_safeguard",
        "snow_cataclysm",
        "ephemeral_flurry",
        "mending_winter",
    ] {
        let cast = spawns(&[(node, 5)]);
        assert!(cast.len() == 1 && cast[0].procs.is_empty(), "{node}");
        let cast = play(&cast);
        assert_eq!((shares(&cast), &cast.hits), (shares(&base), &base.hits));
    }
}

#[test]
fn only_the_stigma_keeps_its_damage_off_the_hit() {
    assert_eq!(parity::owned(CLASS, SKILL), ["nordic_stigma"]);
}
