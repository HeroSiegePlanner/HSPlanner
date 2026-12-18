use super::parity::{
    EXPLOSIVE, LINE, MANIAC, SHRAPNEL, SKILL, VACUUM, expected, expected_with, made, made_with,
};
use super::{SHOT, VACUUM_OBJ};
use crate::skill_mods::demon_slayer::FRAGMENT;
use crate::skill_mods::demonspawn::EXPLOSION;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn frames(spawns: &[Spawn]) -> Vec<u32> {
    spawns.iter().map(|spawn| spawn.frame).collect()
}

fn headings(spawns: &[Spawn]) -> Vec<f32> {
    let heading = |spawn: &Spawn| spawn.orbit.expect("orbit").at;
    spawns.iter().map(heading).collect()
}

/// What the shot that lands its pack's hit makes on it, by object.
fn made_on_hit<'a>(spawns: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    let hitter = spawns
        .iter()
        .find(|spawn| !spawn.ability)
        .expect("a hitter");
    let made = hitter.procs.iter().flat_map(|proc| {
        let spawn = &proc.spawn;
        std::iter::once(spawn).chain(&spawn.on_end)
    });
    made.filter(|spawn| spawn.object == object).collect()
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("absolute mayhem")
        .spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life),
            (&made.object, made.frame, made.life)
        );
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
        let (want_from, got_from) = (want.drift.expect("from"), got.drift.expect("from"));
        assert!(
            near(want_from.from[0], got_from.from[0]) && near(want_from.from[1], got_from.from[1])
        );
    }
}

#[test]
fn three_shots_go_from_the_first_step_every_16_frames_and_touch_at_age_8() {
    let base = made(&[]);
    assert!(
        base.iter()
            .all(|spawn| spawn.object == SHOT && !spawn.ends_on_contact)
    );
    assert_eq!(frames(&base), [1, 17, 33]);
    assert_eq!(parity::play(SKILL, &base, 1).hits, [9, 25, 41]);
    assert!(near(expected(&[]), 3.));
}

#[test]
fn line_of_fire_fans_trails_12_degrees_and_one_of_them_hits() {
    let fan = made(&[(LINE, 2)]);
    assert_eq!(headings(&fan[..3]), [-12., 0., 12.]);
    assert_eq!(fan.iter().filter(|spawn| !spawn.ability).count(), 3);
    assert!(near(expected(&[(LINE, 2)]), 3.));
}

#[test]
fn an_item_projectile_adds_a_shot_and_a_trail() {
    let armed = made_with(&[], 1);
    assert_eq!(frames(&armed), [1, 1, 17, 17, 33, 33, 49, 49]);
    assert!(near(expected_with(&[], 1), 4.));
}

#[test]
fn maniac_mayhem_fires_1_plus_r_times_as_many_half_sized_shots_every_9_frames() {
    let maniac = made(&[(MANIAC, 1)]);
    assert_eq!(frames(&maniac), [1, 10, 19, 28, 37, 46]);
    assert!(
        maniac
            .iter()
            .all(|spawn| near(spawn.scale.expect("scale")[0], 0.5))
    );
    assert!(near(expected(&[(MANIAC, 1)]), 6.));
}

#[test]
fn explosive_rounds_make_an_explosion_and_three_fragments_on_the_enemy() {
    let cast = made(&[(EXPLOSIVE, 1)]);
    assert_eq!(made_on_hit(&cast[..1], EXPLOSION).len(), 1);
    let fragments = made_on_hit(&cast[..1], FRAGMENT);
    assert_eq!(
        headings(&fragments.into_iter().cloned().collect::<Vec<_>>()),
        [0., 120., 240.]
    );
    assert!(near(expected(&[(EXPLOSIVE, 1)]), 3. * 1.12));
}

#[test]
fn impact_shrapnel_fans_2r_half_shots_10_degrees_and_ends_the_shot() {
    let cast = made(&[(SHRAPNEL, 2)]);
    assert!(cast[0].ends_on_contact);
    let pieces: Vec<Spawn> = made_on_hit(&cast[..1], SHOT).into_iter().cloned().collect();
    assert_eq!(headings(&pieces), [-15., -5., 5., 15.]);
    assert!(pieces.iter().all(|piece| piece.share == Some(0.5)));
    assert!(near(pieces[0].scale.expect("scale")[0], 0.5));
    assert!(near(expected(&[(SHRAPNEL, 2)]), 9.));
}

#[test]
fn shrapnel_from_a_half_sized_shot_misses_the_dummy() {
    assert!(near(expected(&[(SHRAPNEL, 3), (MANIAC, 1)]), 6.));
}

#[test]
fn explosion_vacuum_fires_one_shot_whose_vacuum_explodes() {
    let cast = made(&[(VACUUM, 2)]);
    assert_eq!(cast.len(), 1);
    let vacuum = made_on_hit(&cast, VACUUM_OBJ);
    assert!(vacuum[0].ability && near(vacuum[0].scale.expect("scale")[0], 3.5));
    assert_eq!(vacuum[0].on_end[0].object, EXPLOSION);
    assert!(near(expected(&[(VACUUM, 2)]), 2.));
    assert!(near(expected(&[(VACUUM, 1), (MANIAC, 2)]), 6.));
}
