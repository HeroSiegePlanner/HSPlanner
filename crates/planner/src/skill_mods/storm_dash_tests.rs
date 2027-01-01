use super::parity::{GATES, ORBS, PILLAR, SKILL, STRIKES, SURGE, TRAIL, ZAPPER, made};
use super::{CHAIN, LEAP, NOVA, ORB, PILLAR_OBJ, STORM, STRIKE, TRAIL_OBJ, chains, path};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, TARGET_ABOVE};

const CURSOR: [f32; 2] = [160., -TARGET_ABOVE];

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn near_pair(a: [f32; 2], b: [f32; 2]) -> bool {
    near(a[0], b[0]) && near(a[1], b[1])
}

/// The frames `object`'s instances hit the dummy on, played alone.
fn hits_of(spawns: &[Spawn], object: &str) -> Vec<u32> {
    let alone: Vec<Spawn> = spawns
        .iter()
        .filter(|s| s.object == object)
        .cloned()
        .collect();
    parity::play(SKILL, &alone, 1).hits
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("storm dash").spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.life, data.ability),
            (&made.object, made.life, made.ability)
        );
        let (want, got) = (&data.layout[0], &made.layout[0]);
        assert!(want.frame == got.frame && near_pair(want.offset, got.offset));
        let heading = |s: &Spawn| s.heading.unwrap_or(0.);
        assert!(near(heading(data), heading(made)));
        let scale = |s: &Spawn| s.scale.unwrap_or([1.; 2]);
        assert!(near_pair(scale(data), scale(made)));
    }
}

#[test]
fn the_leap_lands_on_the_cursor_at_call_24() {
    let path = path(LEAP, CURSOR);
    assert_eq!(path.len(), 25);
    assert!(near_pair(path[24], CURSOR));
    assert!(!near_pair(path[23], CURSOR));
}

#[test]
fn agile_zapper_spaces_the_chains_by_its_pixels() {
    let path = path(LEAP, CURSOR);
    let count = |r: f32| chains(&path, (72. * (1. - 0.0625 * r)).floor()).len();
    let counts: Vec<usize> = (0..12).map(|r| count(r as f32)).collect();
    assert_eq!(counts, [2, 2, 2, 2, 2, 3, 3, 3, 3, 4, 5, 5]);
    let calls: Vec<u32> = chains(&path, 72.).iter().map(|c| c.0).collect();
    assert_eq!(calls, [12, 23]);
}

#[test]
fn each_chain_hits_the_dummy_two_frames_after_it_leaves() {
    assert_eq!(hits_of(&made(&[]), CHAIN), [14, 25]);
}

#[test]
fn the_landing_nova_and_strike_hit_once_each() {
    let cast = made(&[(SURGE, 1), (STRIKES, 1)]);
    assert_eq!(hits_of(&cast, NOVA), [26]);
    assert_eq!(hits_of(&cast, STRIKE), [26]);
}

#[test]
fn the_trail_stops_short_of_the_dummy_even_at_full_stretch() {
    let cast = made(&[(TRAIL, 1)]);
    assert!(hits_of(&cast, TRAIL_OBJ).is_empty());
    let trail = cast
        .iter()
        .find(|s| s.object == TRAIL_OBJ)
        .expect("a trail");
    // Its last Step is 144: the hit map clears at 145.
    assert_eq!(trail.life, Some(145));
}

#[test]
fn each_storm_orb_zaps_the_dummy_three_times_and_never_touches_it() {
    let cast = made(&[(ORBS, 2)]);
    // Four orbs made at the landing on frame 24, chains out 15, 45 and 75 frames later.
    let mut zaps = vec![14, 25];
    zaps.extend([41, 71, 101].iter().flat_map(|&frame| [frame; 4]));
    assert_eq!(hits_of(&cast, CHAIN), zaps);
    assert!(hits_of(&cast, ORB).is_empty());
}

#[test]
fn storm_gates_blinks_113_px_and_its_storm_alone_ticks_on_the_dummy() {
    let leap = [(ZAPPER, 8), (SURGE, 1), (STRIKES, 1), (TRAIL, 1), (ORBS, 1)];
    let cast = made(&[leap.as_slice(), &[(GATES, 1)]].concat());
    let storm = cast.iter().find(|s| s.object == STORM).expect("storm");
    let at = storm.layout[0].offset;
    assert!(near(at[0].hypot(at[1]), 113.) && near(at[1] / at[0], CURSOR[1] / CURSOR[0]));
    // Made on the blink's frame 1, its map clears every 31 frames and the contact is checked
    // every third frame, until the fade ends 247 frames on.
    let ticks = [3, 36, 66, 96, 129, 159, 189, 222];
    assert_eq!(hits_of(&cast, STORM), ticks);
    assert_eq!(parity::play(SKILL, &cast, 1).hits, ticks);
}

#[test]
fn the_pillar_stands_where_the_cast_began_and_never_hits() {
    for gates in [0, 1] {
        let others = [(TRAIL, 1), (GATES, gates)];
        let bare = made(&others);
        let cast = made(&[others.as_slice(), &[(PILLAR, 3)]].concat());
        let pillar = cast
            .iter()
            .find(|s| s.object == PILLAR_OBJ)
            .expect("pillar");
        assert!(pillar.ability && pillar.layout[0].frame == 0);
        assert!(near_pair(pillar.layout[0].offset, [0.; 2]));
        let hits = |spawns: &[Spawn]| parity::play(SKILL, spawns, 1).hits;
        assert_eq!(hits(&cast), hits(&bare));
    }
}
