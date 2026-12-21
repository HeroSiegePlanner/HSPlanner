use super::parity::{GROUNDSLAM, SKILL, STOMPER, TRIBAL, made};
use super::{BLAST, BURST, ENVENOM, HOP, LEAP, RAINING, SPLASH};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn near_pair(a: [f32; 2], b: [f32; 2]) -> bool {
    near(a[0], b[0]) && near(a[1], b[1])
}

/// What a hit of `spawn` can make, by object.
fn made_by(spawn: &Spawn) -> Vec<&str> {
    spawn
        .procs
        .iter()
        .map(|p| p.spawn.object.as_str())
        .collect()
}

#[test]
fn the_base_cast_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("leaping ambush")
        .spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.life, data.fade),
            (&made.object, made.life, made.fade)
        );
        let (want, got) = (&data.layout[0], &made.layout[0]);
        assert!(want.frame == got.frame && near_pair(want.offset, got.offset));
        assert_eq!(data.scale, made.scale);
        let grown = |s: &Spawn| s.grow.map(|g| (g.step, g.max, g.per_max));
        assert_eq!(grown(data), grown(made));
        let fall = |s: &Spawn| s.fall.map(|f| [f.height, f.z_speed, f.gravity]);
        if let (Some(want), Some(got)) = (fall(data), fall(made)) {
            assert!(want.iter().zip(got).all(|(a, b)| near(*a, b)));
        }
        let drift = |s: &Spawn| s.orbit.and_then(|o| o.drift).map(|d| (d.from, d.step));
        if let (Some(want), Some(got)) = (drift(data), drift(made)) {
            assert!(near_pair(want.0, got.0) && near_pair(want.1, got.1));
        }
    }
}

#[test]
fn the_leap_and_each_hop_land_29_frames_apart() {
    assert_eq!((LEAP.landing(), HOP.landing()), (28, 28));
    let blasts = made(&[(STOMPER, 3)])
        .into_iter()
        .filter(|s| s.object == BLAST);
    let frames: Vec<u32> = blasts.map(|s| s.layout[0].frame).collect();
    assert_eq!(frames, [29, 58, 87, 116]);
}

#[test]
fn what_a_proc_makes_rolls_the_other_proc_but_never_its_own() {
    let cast = made(&[(TRIBAL, 1), (GROUNDSLAM, 1)]);
    let blast = cast.iter().find(|s| s.object == BLAST).expect("a blast");
    assert_eq!(made_by(blast), [RAINING, ENVENOM]);
    let (raining, envenom) = (&blast.procs[0].spawn, &blast.procs[1].spawn);
    let (splash, burst) = (&raining.on_end[0], &envenom.on_end[0]);
    assert_eq!(
        (splash.object.as_str(), burst.object.as_str()),
        (SPLASH, BURST)
    );
    assert_eq!(
        (made_by(splash), made_by(burst)),
        (vec![ENVENOM], vec![RAINING])
    );
    let deepest = [
        &splash.procs[0].spawn.on_end[0],
        &burst.procs[0].spawn.on_end[0],
    ];
    assert!(deepest.iter().all(|spawn| spawn.procs.is_empty()));
}

#[test]
fn every_object_a_lucky_landing_makes_hits_the_dummy_once() {
    let cast = made(&[(TRIBAL, 1), (GROUNDSLAM, 1)]);
    let lucky: Vec<Spawn> = cast.iter().map(|s| parity::rolled(s, 1.)).collect();
    let timeline = parity::play(SKILL, &lucky, 1);
    let mut shares: Vec<f32> = timeline.effects.damage.iter().map(|d| d.share).collect();
    shares.sort_by(f32::total_cmp);
    let (spear, envenom) = (0.2, 1.35);
    let want = [spear, spear * envenom, spear * envenom, 1., envenom];
    assert_eq!(shares.len(), want.len(), "{shares:?}");
    assert!(
        shares.iter().zip(want).all(|(got, want)| near(*got, want)),
        "{shares:?}"
    );
}
