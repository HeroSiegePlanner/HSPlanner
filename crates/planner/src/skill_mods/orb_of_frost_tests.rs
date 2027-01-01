//! Orb of Frost's game rules, each pinned to the case or the object event it comes from.
use super::parity::{CLASS, SKILL};
use crate::skill_effects::Drift;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const ICICLE: &str = "Jotunn_Orb_Of_Frost_Icicle_obj";

/// One cast with `ranks`, every Multicicles roll coming up `lucky`.
fn made(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        let orbs = super::orb_count(tree);
        super::apply_rolled(spawns, tree, orbs, |_, _| lucky)
    })
}

/// The icicles of the salvo let out at `age`.
fn salvo(spawns: &[Spawn], age: u32) -> Vec<&Spawn> {
    let icicles = spawns.iter().filter(|s| s.object == ICICLE);
    icicles.filter(|s| s.frame == age).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn the_orb_lets_a_salvo_of_five_icicles_out_every_19_frames_until_it_fades() {
    let spawns = made(&[], false);
    let mut ages: Vec<u32> = spawns.iter().skip(1).map(|s| s.frame).collect();
    assert_eq!(ages.len(), 30);
    ages.dedup();
    assert_eq!(ages, [1, 20, 39, 58, 77, 96]);
}

#[test]
fn the_orb_grows_by_a_fiftieth_of_its_cap_a_frame_and_shrinks_away_after_its_destroy_timer() {
    let orb = &made(&[], false)[0];
    let grow = orb.grow.expect("the orb grows");
    assert_eq!(orb.scale, Some([0.; 2]));
    assert!(near(grow.step, 0.02) && grow.per_max && grow.max == Some(1.));
    // Alarm_10 at age 112 sets fade; 25 steps of 0.04 take it to 0 and the next Step destroys it.
    assert_eq!((orb.life, orb.fade), (Some(110), 26));
    assert!(near(orb.shrink, 0.04));
}

#[test]
fn an_icicle_circles_the_moving_orb_a_frame_behind_and_flies_off_along_its_facing() {
    let spawns = made(&[], false);
    let icicle = salvo(&spawns, 20)[1];
    let orbit = icicle.orbit.expect("an orbit");
    // From 8 px, 4 px wider and 7° further a frame, a frame behind: radius 4 + 4 × age.
    assert!(near(orbit.radius, 4.) && near(orbit.spread, 4.) && near(orbit.speed, 7.));
    assert!(near(orbit.at, 72. - 14.));
    assert!(orbit.turns && near(orbit.face, 90.) && near(orbit.fly, 90.));
    // The orb's centre a frame behind: 16 px out, 2.4 px a frame, from the salvo's age.
    let drift = orbit.drift.expect("a drifting centre");
    assert!(near(drift.from[0], 16. + 2.4 * 19.) && near(drift.step[0], 2.4));
    // orbitTimer 21: released at age 22, so it forgets its hits at 23 and flies from 24 at 9.
    let breakout = orbit.breakout.expect("a release");
    assert_eq!((breakout.at, icicle.clears_at), (24, Some(23)));
    assert!(near(breakout.speed, 9.));
    assert_eq!(icicle.life, Some(46));
}

#[test]
fn a_released_icicle_leaves_the_circle_where_it_last_was() {
    let spawns = made(&[], false);
    let icicle = salvo(&spawns, 1)[0].clone();
    let orbit = icicle.orbit.expect("an orbit");
    let Drift { from, step } = orbit.drift.expect("a drifting centre");
    let (turn, last, _) = (0..24).fold((orbit.at, [0., 0.], 0.), |(turn, pos, angle), age| {
        orbit.step(age, turn, pos, angle)
    });
    let centre = [from[0] + step[0] * 23., from[1] + step[1] * 23.];
    let radius = (last[0] - centre[0]).hypot(last[1] - centre[1]);
    assert!(near(radius, 96.), "{radius}");
    let (_, flown, _) = orbit.step(24, turn, last, 0.);
    let (sin, cos) = (turn + 90.).to_radians().sin_cos();
    assert!(near(flown[0], last[0] + 9. * cos) && near(flown[1], last[1] - 9. * sin));
}

#[test]
fn frost_icicles_frozen_mass_icy_winds_and_cold_singularity_set_each_salvo() {
    let ranks = [
        ("frost_icicles", 2),
        ("frozen_mass", 2),
        ("icy_winds", 2),
        ("cold_singularity", 2),
    ];
    let spawns = made(&ranks, false);
    let icicles = salvo(&spawns, 1);
    assert_eq!(icicles.len(), 7);
    let orbit = icicles[1].orbit.expect("an orbit");
    // icicleSpeed 7 × 1.25, icicleRadius 4 × 0.6, maxScale 1.3 for the orb and its icicles.
    assert!(near(orbit.speed, 8.75) && near(orbit.spread, 2.4));
    assert!(near(orbit.at, 360. / 7. - 17.5));
    assert_eq!(icicles[1].scale, Some([1.3; 2]));
    assert_eq!(spawns[0].grow.and_then(|grow| grow.max), Some(1.3));
    assert!(near(orbit.breakout.expect("a release").speed, 10.75));
}

#[test]
fn a_lucky_multicicles_salvo_lets_r_more_icicles_out() {
    assert_eq!(salvo(&made(&[("multicicles", 3)], true), 39).len(), 8);
    assert_eq!(salvo(&made(&[("multicicles", 3)], false), 39).len(), 5);
}

#[test]
fn glacial_shredder_rings_the_full_size_orb_with_its_icicles_instead_of_salvos() {
    let spawns = made(&[("glacial_shredder", 1), ("frost_icicles", 1)], false);
    let orb = &spawns[0];
    assert_eq!(orb.scale, Some([1.25; 2]));
    let ring: Vec<&Spawn> = spawns.iter().filter(|s| s.object == ICICLE).collect();
    assert_eq!(ring.len(), 6);
    assert!(
        ring.iter()
            .all(|s| s.frame == 1 && s.scale == Some([2.5, 0.9]))
    );
    let orbit = ring[2].orbit.expect("an orbit");
    // 28 × maxScale out, never wider, 7.5° a frame from projDir 0, facing its turn + 50°.
    assert!(near(orbit.radius, 35.) && orbit.spread == 0. && near(orbit.speed, 7.5));
    assert!(near(orbit.at, 120. - 15.) && near(orbit.face, 50.));
    // orbitTimer and destroyTimer are the orb's 111 frames: it dies at 112 before its release.
    assert_eq!(ring[2].life, Some(112));
    assert_eq!(orbit.breakout.map(|b| b.at), Some(114));
}

#[test]
fn orb_of_duality_halves_the_orbs_and_their_spread_and_keeps_three_quarters_of_the_icicles() {
    let spawns = made(&[("orb_of_duality", 1)], false);
    assert_eq!(spawns[0].extra, 1);
    assert_eq!(spawns[0].grow.and_then(|grow| grow.max), Some(0.5));
    let icicles = salvo(&spawns, 20);
    assert_eq!(icicles.len(), 6);
    let orbit = icicles[0].orbit.expect("an orbit");
    assert!(near(orbit.spread, 2.) && near(orbit.at, -8. - 14.));
    assert!(near(icicles[3].orbit.expect("an orbit").at, 8. - 14.));
}

#[test]
fn enlargening_grows_each_salvos_damage_and_size_by_the_steps_before_it() {
    let spawns = made(&[("enlargening_frost_orb", 1)], false);
    let orb = &spawns[0];
    let (ramp, swell) = (orb.ramp.expect("a ramp"), orb.swell.expect("a swell"));
    assert!(ramp.every == 30 && near(ramp.rate, 0.12));
    assert!(swell.every == 30 && near(swell.step, 0.15) && swell.chance == 1.);
    let first = salvo(&spawns, 20)[0];
    assert_eq!((first.share, first.scale), (None, Some([1.; 2])));
    let late = salvo(&spawns, 77)[0];
    assert!(near(late.share.expect("a grown hit"), 1.12 * 1.12));
    assert_eq!(late.scale, Some([1.3; 2]));
}

#[test]
fn skill_duration_stretches_the_orbs_timer_into_more_salvos_and_the_icicles_flight() {
    let mods = Mods {
        duration_pct: 50.,
        ..parity::mods(SKILL, &[])
    };
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    let spawns = super::apply_rolled(base, &tree, 1, |_, _| false);
    // Alarm_11 stretches the 109 frames left: fade at 2 + 164 + 1 = 167, salvos up to 153.
    assert_eq!(spawns[0].life, Some(165));
    let last = spawns.iter().map(|s| s.frame).max();
    assert_eq!(last, Some(153));
    assert_eq!(spawns[1].life, Some(2 + 65 + 1));
}

#[test]
fn chaining_frost_gives_each_icicle_a_chain_of_3_plus_2r_jumps_and_its_touch_ends_it() {
    let spawns = made(
        &[("chaining_frost", 1), ("enlargening_frost_orb", 1)],
        false,
    );
    let icicle = salvo(&spawns, 39)[0];
    assert!(icicle.ends_on_contact);
    let chain = icicle.chain.as_deref().expect("a chain");
    assert_eq!(chain.bounces, 5);
    let link = &chain.spawn;
    assert_eq!(link.object, "Jotunn_Chain_Icicle_obj");
    assert!(link.at_enemy && near(link.tick, 1.));
    // It deals the icicle's damage at its scale (OrbOfFrostIcicleChaining L0x25, L0x2b).
    assert_eq!((link.share, link.scale), (icicle.share, icicle.scale));
    assert_eq!(
        made(&[("chaining_frost", 3)], false)[1]
            .chain
            .as_deref()
            .map(|c| c.bounces),
        Some(9)
    );
    // Glacial Shredder's ring never gets chainBounces (orb Alarm_1).
    let ring = made(&[("glacial_shredder", 1), ("chaining_frost", 3)], false);
    assert!(
        ring.iter()
            .skip(1)
            .all(|s| s.chain.is_none() && !s.ends_on_contact)
    );
}
