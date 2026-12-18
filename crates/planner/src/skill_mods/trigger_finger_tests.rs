use super::parity::{
    DUMMY, FRAGMENTATION, KILLSHOT, RAINING, SKILL, SLINGING, expected, expected_with, made,
    made_with,
};
use super::{BULLET, EXPLOSION, FRAGMENT, RAIN};
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn headings(spawns: &[Spawn]) -> Vec<f32> {
    let heading = |spawn: &Spawn| spawn.orbit.expect("orbit").at;
    spawns.iter().map(heading).collect()
}

fn frames(spawns: &[Spawn]) -> Vec<u32> {
    spawns.iter().map(|spawn| spawn.frame).collect()
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("trigger finger")
        .spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life, data.active_from),
            (&made.object, made.frame, made.life, made.active_from)
        );
        assert_eq!(data.ends_on_contact, made.ends_on_contact);
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && want.turns && got.turns);
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
    }
}

#[test]
fn the_volleys_fly_along_the_aim_then_from_minus_2n_up_4_degrees_a_volley() {
    let base = made(&[]);
    assert!(base.iter().all(|spawn| spawn.object == BULLET));
    assert_eq!(headings(&base), [0., -4., 0.]);
    assert_eq!(frames(&base), [3, 6, 8]);
    assert_eq!(headings(&made(&[(SLINGING, 1)])), [0., -6., -2., 2.]);
}

#[test]
fn four_degree_volleys_hit_and_six_degree_ones_miss() {
    let hits: Vec<f32> = (1..=4).map(|rank| expected(&[(SLINGING, rank)])).collect();
    assert!(near(expected(&[]), 3.));
    assert_eq!(hits, [3., 4., 3., 4.]);
}

#[test]
fn an_item_projectile_adds_two_volleys() {
    assert_eq!(headings(&made_with(&[], 1)), [0., -8., -4., 0., 4.]);
    assert!(near(expected_with(&[], 1), 4.));
}

#[test]
fn killshot_fires_one_bullet_grown_by_the_volleys_it_spends() {
    let shot = made(&[(KILLSHOT, 1)]);
    assert_eq!(headings(&shot), [0.]);
    assert!(near(shot[0].scale.expect("scale")[0], 1.3));
    let slung = made(&[(KILLSHOT, 1), (SLINGING, 3)]);
    assert!(near(slung[0].scale.expect("scale")[0], 1.75));
    assert!(near(expected(&[(KILLSHOT, 3)]), 1.));
}

#[test]
fn the_rain_lobs_two_plus_four_a_rank_onto_two_rings_every_third_late() {
    let rain = made(&[(RAINING, 2)]);
    assert_eq!(rain.len(), 10);
    assert!(
        rain.iter()
            .all(|spawn| spawn.object == RAIN && spawn.ability)
    );
    assert_eq!(frames(&rain), [0, 0, 6, 0, 0, 6, 0, 0, 6, 0]);
    assert_eq!(made(&[(RAINING, 1), (KILLSHOT, 1)]).len(), 4);
}

#[test]
fn a_rain_lands_in_a_mask_dot_explosion_grown_by_the_rains_area() {
    let rain = made(&[(RAINING, 2)]).remove(0);
    let explosion = &rain.on_end[0];
    assert_eq!(explosion.object, EXPLOSION);
    assert!(near(explosion.scale.expect("scale")[0], 3.));
    assert!(near(expected(&[(RAINING, 1)]), 4.));
}

#[test]
fn a_fragmenting_hit_sends_three_fragments_120_degrees_apart_from_8_px_out() {
    let bullet = made(&[(FRAGMENTATION, 1)]).remove(1);
    let burst = &bullet.procs[0].spawn;
    assert!(burst.at_enemy && burst.ability);
    assert_eq!(headings(&burst.on_end), [-4., 116., 236.]);
    for fragment in &burst.on_end {
        let orbit = fragment.orbit.expect("orbit");
        let from = orbit.drift.expect("drift").from;
        assert_eq!(fragment.object, FRAGMENT);
        assert!(near((from[0] - DUMMY).hypot(from[1]), 8.));
    }
    assert!(near(expected(&[(FRAGMENTATION, 1)]), 3.27));
}
