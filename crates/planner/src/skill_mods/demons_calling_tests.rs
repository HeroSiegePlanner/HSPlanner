use super::cast;
use super::parity::{
    INFUSED, METEORS, MIND, RADIUS, SHADOWS, SHOCKWAVE, SKILL, UNHOLY, expected, with_mods,
};
use crate::skill_mods::flash_freeze::{Fate, Odds};
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{self, SkillFx, Spawn, replay_use};

/// Nodes learned and the frames the dummy is hit on.
type Case = (&'static [(&'static str, u32)], &'static [u32]);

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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn made_with(mods: &Mods, fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(mods, |tree| cast(tree, fate))
}

fn made(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    made_with(&parity::mods(SKILL, ranks), fate)
}

/// The frames one use of `spawns` hits a dummy standing `dummy` px out on the aim.
fn hits_at(spawns: &[Spawn], dummy: f32) -> Vec<u32> {
    let fx = SkillFx {
        dummy,
        fan: 0.,
        skew: 0.,
        random: false,
        spawn: Vec::new(),
    };
    let hitbox = crate::hitbox::skill(SKILL).expect("skill hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0).hits
}

fn hits(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<u32> {
    parity::play(SKILL, &made(ranks, fate), 1).hits
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &skill_sim::skill(SKILL).expect("skill motion").spawn;
    let cast = made(&[], &mut Unlucky);
    assert_eq!(data.len(), cast.len());
    let placed = |spawn: &Spawn| -> Vec<(u32, [f32; 2])> {
        spawn.layout.iter().map(|p| (p.frame, p.offset)).collect()
    };
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.scale, data.life, data.deadly, data.fade),
            (&made.object, made.scale, made.life, made.deadly, made.fade)
        );
        assert_eq!(placed(data), placed(made));
        assert!(near(data.shrink, made.shrink));
    }
}

/// The frames Step_0 and the collision cooldown give the pentagram's phases (pulses_exact.py): the
/// blast at age 2 of the landing, each pulse 4 Steps after it is re-armed, its first check finding
/// the dummy still listed, pulses 20 Steps apart; Appearing from Shadows keeps the shifted pulses
/// off the dummy, as does Pentagram Radius' rank 8 past the first.
#[test]
fn the_pentagrams_phases_hit_on_the_frames_step_0_gives_them() {
    let cases: [Case; 7] = [
        (&[], &[31]),
        (&[(UNHOLY, 3)], &[31, 68, 88, 108]),
        (&[(SHOCKWAVE, 1)], &[31, 68, 88]),
        (&[(SHOCKWAVE, 3)], &[31, 68, 88]),
        (&[(SHADOWS, 1)], &[31]),
        (&[(SHADOWS, 1), (SHOCKWAVE, 1)], &[31, 68]),
        (&[(RADIUS, 8), (SHOCKWAVE, 1)], &[31, 68]),
    ];
    for (ranks, want) in cases {
        assert_eq!(hits(ranks, &mut Unlucky), want, "{ranks:?}");
    }
}

#[test]
fn hell_infused_aftershock_adds_a_pulse_and_demons_mind_lands_later() {
    assert_eq!(hits(&[(INFUSED, 1)], &mut Lucky), [31, 68]);
    assert_eq!(hits(&[(MIND, 1)], &mut Lucky), [51]);
}

/// The hit list clears after a pulse's first check: a pulse after a phase that missed hits on that
/// check and again 3 Steps on (pulses_exact.py, the dummy 130 px out).
#[test]
fn a_pulse_after_a_miss_hits_on_its_first_check_and_again_after_the_clear() {
    let spawns = made(&[(UNHOLY, 3)], &mut Unlucky);
    assert_eq!(hits_at(&spawns, 130.), [65, 68, 88, 108]);
}

#[test]
fn the_size_bonus_grows_the_pulses_and_the_fades_pace_not_the_blast() {
    let mods = Mods {
        size_bonus: 0.5,
        ..parity::mods(SKILL, &[(UNHOLY, 1)])
    };
    let cast = made_with(&mods, &mut Unlucky);
    let blast = &cast[0];
    assert_eq!(blast.scale, Some([1.75; 2]));
    let pulse = blast.on_end[0].scale.expect("pulse scale")[0];
    assert!(near(pulse, 1.75 + 0.5 + 0.15), "pulse {pulse}");
    // 1.75 / (0.05 · 2.25) = 15.6: 16 Steps of fade, the sim's fade delay taking 2.
    assert_eq!(blast.fade, 14);
}

/// Dark Meteors rolls on the blast and on every pulse; each meteor explodes on the dummy for 0.15r.
#[test]
fn dark_meteors_roll_on_every_hit_of_the_cast() {
    let meteor = 0.03 * 5. * 0.15 * 5.;
    assert!(near(expected(&[(METEORS, 5)]), 1. + meteor));
    let pulses = expected(&[(METEORS, 5), (UNHOLY, 3)]);
    assert!(near(pulses, 4. * (1. + meteor)), "{pulses}");
}

/// The blast's hit rolls a meteor that falls 320 px at 0.225 a frame (53 frames) into an
/// explosion, which hits as it activates.
#[test]
fn a_meteor_falls_on_the_dummy_after_the_hit_that_rolled_it() {
    let spawns = made_with(&parity::mods(SKILL, &[(METEORS, 1)]), &mut Odds);
    assert_eq!(parity::play(SKILL, &spawns, 1).hits, [31, 90]);
}
