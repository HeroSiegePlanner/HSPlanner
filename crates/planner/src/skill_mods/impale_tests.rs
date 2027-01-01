use super::super::demonspawn::EXPLOSION;
use super::parity::{DUMMY, SKILL, with_mods};
use super::{FLAMES, GROUND, HITBOX, SPEAR, SPIKES, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, TARGET_ABOVE, Timeline};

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

fn made(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(&parity::mods(SKILL, ranks), |tree| {
        cast(tree, [DUMMY, 0.], fate)
    })
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

fn of<'a>(spawns: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    spawns
        .iter()
        .filter(|spawn| spawn.object == object)
        .collect()
}

fn spots(spawn: &Spawn) -> Vec<(u32, [f32; 2])> {
    spawn.layout.iter().map(|p| (p.frame, p.offset)).collect()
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
    let data = &crate::skill_sim::skill(SKILL).expect("impale").spawn;
    let cast = made(&[], &mut Unlucky);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(data.object, made.object);
        assert_eq!(spots(data), spots(made));
        assert_eq!(
            (data.scale, data.life, data.fade),
            (made.scale, made.life, made.fade)
        );
        assert_eq!(tree(data), tree(made));
    }
}

#[test]
fn the_impale_at_the_cursor_hits_the_dummy_once_from_its_third_frame() {
    let timeline = play(&made(&[], &mut Unlucky));
    assert_eq!(timeline.hits, vec![2]);
}

#[test]
fn hungers_impales_fan_round_the_player_96_px_apart_across_the_cursors_distance() {
    let spawns = made(&[("hunger_of_the_demon", 2)], &mut Unlucky);
    let impales = spots(of(&spawns, HITBOX)[0]);
    let reach = DUMMY.hypot(TARGET_ABOVE);
    let turn = |at: [f32; 2]| (-at[1]).atan2(at[0]).to_degrees();
    let cursor = turn([DUMMY, -TARGET_ABOVE]);
    assert_eq!(impales.len(), 3);
    for (i, (frame, at)) in impales.into_iter().enumerate() {
        let gap = 96. * (i as f32 - 1.);
        assert_eq!(frame, 0);
        assert!(near(at[0].hypot(at[1]), reach));
        assert!(near(turn(at) - cursor, (gap / reach).atan().to_degrees()));
    }
}

#[test]
fn via_dolorosa_starts_8_px_out_and_steps_three_times_a_rank_growing_and_dealing_more() {
    let spawns = made(&[("via_dolorosa", 1)], &mut Unlucky);
    let impales = of(&spawns, HITBOX);
    assert_eq!(impales.len(), 4);
    assert_eq!(spots(impales[0]), vec![(0, [8., 0.])]);
    let mut out = 8.;
    for (k, step) in impales.iter().enumerate().skip(1) {
        let scale = 3. * 1.05_f32.powi(k as i32);
        out += 16. * scale;
        let [(frame, at)] = spots(step)[..] else {
            panic!("one impale a step");
        };
        assert_eq!(frame, 16 * k as u32);
        assert!(near(at[0], out) && near(at[1], 0.), "step {k} at {at:?}");
        assert!(near(step.scale.expect("scaled")[0], scale));
        assert!(near(step.share.expect("shared"), 1.15_f32.powi(k as i32)));
        assert_eq!((step.active_from, step.life), (Some(0), Some(16)));
    }
    assert_eq!(of(&spawns, GROUND).len(), 4);
    assert_eq!(of(&spawns, SPIKES).len(), 4);
}

#[test]
fn via_dolorosas_two_middle_steps_hit_the_dummy_for_their_grown_damage() {
    let timeline = play(&made(&[("via_dolorosa", 1)], &mut Unlucky));
    let shares: Vec<f32> = timeline.effects.damage.iter().map(|d| d.share).collect();
    assert_eq!(shares.len(), 2, "{shares:?}");
    assert!(near(shares[0], 1.15_f32.powi(2)) && near(shares[1], 1.15_f32.powi(3)));
}

#[test]
fn the_spear_replaces_the_impales_and_lands_its_explosion_past_the_dummy() {
    let spawns = made(&[("spear_of_amaymon", 1)], &mut Unlucky);
    assert_eq!(spawns.len(), 1);
    assert_eq!(spawns[0].object, SPEAR);
    assert_eq!(spawns[0].on_end[0].object, EXPLOSION);
    assert_eq!(play(&spawns).hits.len(), 1);
}

#[test]
fn spiked_fields_roll_grows_every_impale_of_the_cast() {
    let ranks = [("spiked_fields", 2), ("hunger_of_the_demon", 1)];
    let lucky = made(&ranks, &mut Lucky);
    let unlucky = made(&ranks, &mut Unlucky);
    let scale = |spawns: &[Spawn]| of(spawns, HITBOX)[0].scale.expect("scaled")[0];
    assert!(near(scale(&lucky), 3. * 1.4));
    assert!(near(scale(&unlucky), 3.));
}

#[test]
fn hells_ascensions_impale_holds_the_flames_but_not_its_own_roll() {
    let ranks = [("hells_ascension", 1), ("impaling_flames", 1)];
    let spawns = made(&ranks, &mut Unlucky);
    let held = tree(of(&spawns, HITBOX)[0]);
    let ascension = (
        HITBOX.to_owned(),
        vec![SPIKES.to_owned(), FLAMES.to_owned()],
    );
    assert_eq!(held, vec![ascension, (FLAMES.to_owned(), Vec::new())]);
    assert_eq!(of(&spawns, HITBOX)[0].procs[0].spawn.scale, Some([1.; 2]));
}

#[test]
fn impaling_flames_burn_the_dummy_six_times() {
    let spawns = made(&[("impaling_flames", 5)], &mut Unlucky);
    let flames = of(&spawns, HITBOX)[0].procs[0].spawn.clone();
    let lone = Spawn {
        at_enemy: false,
        layout: vec![crate::skill_sim::Placement {
            frame: 0,
            offset: [DUMMY, 0.],
        }],
        ..flames
    };
    assert_eq!(play(&[lone]).hits.len(), 6);
}
