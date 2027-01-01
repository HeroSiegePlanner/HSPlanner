use super::super::demonspawn::EXPLOSION;
use super::parity::{DUMMY, SKILL, expected, with_mods};
use super::{BONE, BURST, GROUND, TAP, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{Spawn, Timeline};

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

fn made_with(mods: &Mods, fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(mods, |tree| cast(tree, [DUMMY, 0.], fate))
}

fn made(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    made_with(&parity::mods(SKILL, ranks), fate)
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

fn taps(spawns: &[Spawn]) -> Vec<&Spawn> {
    spawns.iter().filter(|spawn| spawn.object == TAP).collect()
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
    let data = &crate::skill_sim::skill(SKILL).expect("spinal tap").spawn;
    let cast = made(&[], &mut Unlucky);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(data.object, made.object);
        let spots = |s: &Spawn| {
            s.layout
                .iter()
                .map(|p| (p.frame, p.offset))
                .collect::<Vec<_>>()
        };
        assert_eq!(spots(data), spots(made));
        assert_eq!(
            (data.scale, data.life, data.fade),
            (made.scale, made.life, made.fade)
        );
        assert_eq!(tree(data), tree(made));
    }
}

#[test]
fn the_tap_hits_the_dummy_under_the_cursor_once_on_its_second_frame() {
    let spawns = made(&[], &mut Unlucky);
    assert_eq!(taps(&spawns).len(), 1);
    assert_eq!(play(&spawns).hits, vec![2]);
}

#[test]
fn bringer_of_pains_second_tap_hits_nine_frames_after_the_first() {
    let spawns = made(&[("bringer_of_pain", 1)], &mut Lucky);
    assert_eq!(taps(&spawns).len(), 2);
    assert_eq!(play(&spawns).hits, vec![2, 10]);
    assert_eq!(
        taps(&made(&[("bringer_of_pain", 3)], &mut Unlucky)).len(),
        1
    );
}

#[test]
fn the_indicator_is_drawn_by_the_cases_scale_and_the_taps_grow_by_the_size_bonus() {
    // Inevitable Carnage r1: 5 × 1.15 = 5.75, floor(32 × 5.75) = 184 px across.
    let mods = Mods {
        size_bonus: 0.5,
        ..parity::mods(SKILL, &[("inevitable_carnage", 1)])
    };
    let spawns = made_with(&mods, &mut Unlucky);
    let ground = spawns
        .iter()
        .find(|s| s.object == GROUND)
        .expect("an indicator");
    assert!(near(ground.scale.expect("scaled")[0], 184. / 91.));
    assert!(near(taps(&spawns)[0].scale.expect("scaled")[0], 6.25));
}

#[test]
fn skill_duration_stretches_only_the_first_taps_timer() {
    let mods = Mods {
        duration_pct: 100.,
        ..parity::mods(SKILL, &[("bringer_of_pain", 1)])
    };
    let spawns = made_with(&mods, &mut Lucky);
    let lives: Vec<Option<u32>> = taps(&spawns).iter().map(|tap| tap.life).collect();
    assert_eq!(lives, vec![Some(13), Some(8)]);
}

#[test]
fn every_tap_hit_bursts_the_spine_and_its_procs_run_two_deep() {
    let spawns = made(
        &[("spinal_explosion", 1), ("eternal_suffering", 1)],
        &mut Lucky,
    );
    let made = tree(taps(&spawns)[0]);
    let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(
        made,
        vec![
            (BURST.into(), Vec::new()),
            (EXPLOSION.into(), names(&[BONE])),
            (BONE.into(), names(&[BURST, EXPLOSION])),
        ]
    );
}

#[test]
fn the_bone_flies_from_the_player_and_the_explosion_lands_on_the_dummy() {
    let spawns = made(
        &[("spinal_explosion", 1), ("eternal_suffering", 1)],
        &mut Lucky,
    );
    let procs = &taps(&spawns)[0].procs;
    let (explosion, bone) = (&procs[1].spawn, &procs[2].spawn);
    assert!(explosion.at_enemy && !explosion.at_player);
    assert!(bone.at_player && bone.orbit.is_some());
    assert!(near(explosion.share.expect("a share"), 0.25));
    assert!(near(bone.share.expect("a share"), 1.55));
    // The explosion's bone and the bone's explosion: 0.25 × 1.55 each.
    assert!(near(
        explosion.procs[0].spawn.share.expect("a share"),
        0.3875
    ));
    assert!(near(bone.procs[1].spawn.share.expect("a share"), 0.3875));
}

#[test]
fn a_tap_hit_adds_the_bone_the_explosion_and_both_of_their_children() {
    // 1 + m13 + p·m9 + 2·p·m9·m13: p = 0.05 r9, m9 = 0.25 r9, m13 = 1 + 0.55 r13.
    let both = expected(&[("spinal_explosion", 8), ("eternal_suffering", 3)]);
    assert!(near(both, 8.69), "{both}");
    let low = expected(&[("spinal_explosion", 4), ("eternal_suffering", 1)]);
    assert!(near(low, 3.37), "{low}");
}

#[test]
fn the_bone_hits_the_dummy_once_on_its_way_out() {
    let spawns = made(&[("eternal_suffering", 1)], &mut Unlucky);
    let timeline = play(&spawns);
    assert_eq!(timeline.hits.len(), 2);
    assert!(timeline.hits[1] > timeline.hits[0]);
}
