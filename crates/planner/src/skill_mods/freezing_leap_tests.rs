use super::parity::{SKILL, expected, with_mods};
use super::{ECHO, JUMP, LEAP, SLAB, WAVE, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::leap::PLAYER;
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const ECHOING: &str = "echoing_frostquake";
const SEISMIC: &str = "seismic_icequake";
const TERRITORY: &str = "frosted_territory";
const SUPERHERO: &str = "superhero_landing";
const STAMPEDE: &str = "tectonic_stampede";
const GRAND: &str = "grand_impact";
const CONCENTRATED: &str = "concentrated_detonation";
const FROSTBENDING: &str = "frostbending_leap";
/// The cursor: the dummy's x, 30 px above it.
const CURSOR: [f32; 2] = [160., -30.];

/// Echoing Frostquake's roll comes up as `.0` says.
struct Rolled(bool);

impl Fate for Rolled {
    fn split(&mut self, _: f32) -> [f32; 2] {
        if self.0 { [1., 0.] } else { [0., 1.] }
    }
}

/// The cast with `ranks` whose roll comes up `lucky`.
fn spawns(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |spawns, tree| cast(spawns, tree, &mut Rolled(lucky)))
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Degrees of `pos` seen from `from`, counter-clockwise with y down.
fn bearing(from: [f32; 2], pos: [f32; 2]) -> f32 {
    (from[1] - pos[1]).atan2(pos[0] - from[0]).to_degrees()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_base_leap_lands_on_the_cursor_31_frames_on_and_hits_the_dummy_once() {
    assert_eq!(JUMP.landing(), 31);
    let timeline = play(&spawns(&[], false));
    let leaps = births(&timeline, LEAP);
    assert_eq!(leaps.len(), 1);
    let (frame, leap) = leaps[0];
    // skillsLeap makes it the frame after the landing, 6 px under the player.
    assert_eq!(frame, 32);
    assert!(near(leap.pos[0], 160.) && near(leap.pos[1], -24.));
    assert_eq!(leap.scale, [1., 1.]);
    assert_eq!(timeline.hits, [34]);
    assert_eq!(shares(&timeline), [1.]);
}

#[test]
fn the_player_takes_off_16_px_up_and_comes_down_on_the_cursor() {
    // From 16 px, sqrt(2 x 0.85 x 96) = 12.775 px a frame, 0.85 less each frame.
    assert!((JUMP.height(1) - 27.925).abs() < 1e-3);
    assert!(JUMP.height(30) > 0. && JUMP.height(31) <= 0.);
    let timeline = play(&spawns(&[], false));
    let player = shapes(&timeline, PLAYER);
    let (first, last) = (player[0], player[player.len() - 1]);
    assert_eq!((first.0, last.0), (1, 31));
    assert!(near(last.1.pos[0], CURSOR[0]) && near(last.1.pos[1], CURSOR[1]));
    assert_eq!(last.1.height, 0.);
    let top = player.iter().map(|(_, s)| s.height).fold(0., f32::max);
    assert!((top - 105.625).abs() < 1e-2, "{top}");
    // The flight draws but never hits.
    assert!(player.iter().all(|(_, s)| !s.active));
}

#[test]
fn seismic_icequake_echoes_the_leap_once_a_rank_27_frames_apart() {
    let timeline = play(&spawns(&[(SEISMIC, 3)], false));
    assert_eq!(timeline.hits, [34, 61, 88, 115]);
    assert_eq!(shares(&timeline), [1.; 4]);
    let echoes: Vec<usize> = births(&timeline, ECHO).iter().map(|b| b.0).collect();
    assert_eq!(echoes, [59, 86, 113]);
}

#[test]
fn echoing_frostquake_adds_one_more_echo_on_a_lucky_cast() {
    let ranks = [(ECHOING, 2), (SEISMIC, 1)];
    assert_eq!(play(&spawns(&ranks, true)).hits, [34, 61, 88]);
    assert_eq!(play(&spawns(&ranks, false)).hits, [34, 61]);
    // irandom(99) < 7r: 14 % of casts at r2, its echo after Seismic Icequake's.
    assert!(near(expected(&ranks), 2.14));
}

#[test]
fn frosted_territory_lays_a_slab_at_the_cursor_that_ticks_14_times() {
    let timeline = play(&spawns(&[(TERRITORY, 2)], false));
    let slabs = births(&timeline, SLAB);
    assert_eq!(slabs.len(), 1);
    let (frame, slab) = slabs[0];
    assert_eq!(frame, 32);
    assert!(near(slab.pos[0], CURSOR[0]) && near(slab.pos[1], CURSOR[1]));
    let ticks: Vec<f32> = shares(&timeline)
        .into_iter()
        .filter(|s| near(*s, 0.5))
        .collect();
    // floor(damage x 25r%) every 0.4 s through the 3 s wait and most of the fade.
    assert_eq!(ticks.len(), 14);
}

#[test]
fn the_slab_hits_longer_as_the_leap_grows_and_shorter_as_it_shrinks() {
    let ticks = |ranks: &[(&str, u32)]| {
        let timeline = play(&spawns(ranks, false));
        shares(&timeline).iter().filter(|s| near(**s, 0.25)).count()
    };
    assert_eq!(ticks(&[(TERRITORY, 1)]), 14);
    assert_eq!(ticks(&[(TERRITORY, 1), (GRAND, 1)]), 15);
    assert_eq!(ticks(&[(TERRITORY, 1), (GRAND, 2)]), 16);
    assert_eq!(ticks(&[(TERRITORY, 1), (FROSTBENDING, 3)]), 16);
    assert_eq!(ticks(&[(TERRITORY, 1), (CONCENTRATED, 5)]), 10);
}

#[test]
fn superhero_landing_fans_two_shockwaves_a_rank_fifteen_degrees_apart_from_the_cursor() {
    let timeline = play(&spawns(&[(SUPERHERO, 2)], false));
    let first: Vec<&Shape> = births(&timeline, WAVE)
        .into_iter()
        .filter(|(frame, _)| *frame == 32)
        .map(|(_, shape)| shape)
        .collect();
    assert_eq!(first.len(), 4);
    let mut bearings: Vec<f32> = first.iter().map(|s| bearing(CURSOR, s.pos)).collect();
    bearings.sort_by(f32::total_cmp);
    for (got, want) in bearings.iter().zip([-22.5, -7.5, 7.5, 22.5]) {
        assert!((got - want).abs() < 1e-2, "{bearings:?}");
    }
    assert!(first.iter().all(|s| near(distance(CURSOR, s.pos), 16.)));
    // Each fan's first shockwave reaches the dummy, at (1 + 20r%) of the hit.
    let waves: Vec<f32> = shares(&timeline).into_iter().filter(|s| *s > 1.).collect();
    assert_eq!(waves, [1.4; 4]);
}

#[test]
fn each_shockwave_makes_the_next_8_frames_on_and_floor_48_times_its_scale_further() {
    let timeline = play(&spawns(&[(SUPERHERO, 1), (FROSTBENDING, 1)], false));
    let made = births(&timeline, WAVE);
    // 2 fans of 1 + 3r: four shockwaves each, 8 frames apart, 67 px apart at 1.4 big.
    assert_eq!(made.len(), 8);
    let fan: Vec<(usize, [f32; 2])> = made
        .iter()
        .filter(|(_, s)| bearing(CURSOR, s.pos) > 0.)
        .map(|(f, s)| (*f, s.pos))
        .collect();
    let frames: Vec<usize> = fan.iter().map(|f| f.0).collect();
    assert_eq!(frames, [32, 40, 48, 56]);
    for pair in fan.windows(2) {
        assert!(near(distance(pair[0].1, pair[1].1), 67.));
    }
}

#[test]
fn tectonic_stampede_cascades_from_the_player_along_the_aim_to_past_the_cursor() {
    let timeline = play(&spawns(&[(STAMPEDE, 1)], false));
    let made: Vec<(usize, [f32; 2])> = births(&timeline, WAVE)
        .iter()
        .map(|(f, s)| (*f, s.pos))
        .collect();
    // numb = ceil(162.8 / floor(48 x 1.2)) = 3: four of them, 57 px apart from the player.
    assert_eq!(
        made,
        [
            (0, [0., 0.]),
            (8, [57., 0.]),
            (16, [114., 0.]),
            (24, [171., 0.])
        ]
    );
    // The last two reach the dummy before the leap lands.
    assert_eq!(timeline.hits, [18, 26, 34]);
}

#[test]
fn the_builds_size_bonus_grows_the_objects_and_their_spacing_but_not_the_stampedes_count() {
    let mods = Mods {
        size_bonus: 0.3,
        ..parity::mods(SKILL, &[(STAMPEDE, 1)])
    };
    let made = with_mods(&mods, |spawns, tree| cast(spawns, tree, &mut Rolled(false)));
    let leap = made.iter().find(|s| s.object == LEAP).expect("the leap");
    assert!(leap.scale.is_some_and(|[x, _]| near(x, 1.5)));
    // numb from the case's [71] (1.2) alone; each piece lays the next floor(48 x 1.5) px on.
    let waves: Vec<[f32; 2]> = made
        .iter()
        .filter(|s| s.object == WAVE)
        .map(|s| s.layout[0].offset)
        .collect();
    assert_eq!(waves, [[0., 0.], [72., 0.], [144., 0.], [216., 0.]]);
}

#[test]
fn the_leaps_size_is_concentrated_detonations_share_of_one_plus_the_area_the_others_add() {
    let ranks = [(GRAND, 2), (CONCENTRATED, 1), (FROSTBENDING, 1)];
    let made = spawns(&ranks, false);
    let leap = made.iter().find(|s| s.object == LEAP).expect("the leap");
    // (1 - 8%) x (1 + 30% + 40%)
    let size = 0.92 * 1.7;
    assert!(
        leap.scale
            .is_some_and(|[x, y]| near(x, size) && near(y, size))
    );
}

#[test]
fn frostbending_leap_pulls_the_dummy_toward_what_carries_the_controllers_effects() {
    let ranks = [
        (FROSTBENDING, 1),
        (TERRITORY, 1),
        (SUPERHERO, 1),
        (STAMPEDE, 1),
    ];
    let made = spawns(&ranks, false);
    let pulls = |object: &str| {
        let all = made.iter().filter(|s| s.object == object);
        all.map(|s| s.pull.is_some()).collect::<Vec<bool>>()
    };
    assert_eq!(pulls(LEAP), [true]);
    assert_eq!(pulls(SLAB), [true]);
    assert_eq!(pulls(PLAYER), [false]);
    // The fans pull, the stampede (made with SetAllModifiersNew, not the controller) does not.
    let waves = pulls(WAVE);
    assert_eq!(waves.iter().filter(|p| **p).count(), 8);
    assert_eq!(waves.len(), 8 + 4);
}

#[test]
fn the_preview_replays_eight_casts_for_echoing_frostquakes_odds() {
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:{ECHOING}"), 5)]);
    let replayed = uses(SKILL, &Mods::of(SKILL, &ranks)).expect("freezing leap");
    assert_eq!(replayed.len(), 8);
}
