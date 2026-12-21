use super::super::demonspawn::EXPLOSION;
use super::parity::{DUMMY, SKILL, with_mods};
use super::{BULLET, GHOST, HEART, RIPPLE, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{self, Spawn};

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

fn rolled(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(&parity::mods(SKILL, ranks), |tree| {
        cast(tree, [DUMMY, 0.], fate)
    })
}

fn hits(spawns: &[Spawn]) -> Vec<u32> {
    parity::play(SKILL, spawns, 1).hits
}

/// The ring a bullet's hit makes.
fn ring(bullet: &Spawn) -> Vec<&Spawn> {
    let made = bullet.procs.iter().map(|proc| &proc.spawn);
    made.filter(|spawn| spawn.object == BULLET).collect()
}

/// What else a hit of `spawn` makes.
fn rolls(spawn: &Spawn) -> Vec<&str> {
    let made = spawn.procs.iter().map(|proc| proc.spawn.object.as_str());
    made.filter(|&object| object != BULLET).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &skill_sim::skill(SKILL).expect("possessed bullet").spawn;
    let cast = rolled(&[], &mut Unlucky);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life, data.active_from),
            (&made.object, made.frame, made.life, made.active_from)
        );
        assert!(data.ends_on_contact && made.ends_on_contact);
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed) && near(want.at, got.at));
    }
}

#[test]
fn a_bullet_and_its_ring_of_eight_land_two_hits() {
    let cast = rolled(&[], &mut Unlucky);
    assert_eq!(cast.len(), 1);
    let ring = ring(&cast[0]);
    let turns: Vec<f32> = ring.iter().map(|ghost| ghost.turn.expect("turn")).collect();
    assert_eq!(turns, (0..8).map(|i| 45. * i as f32).collect::<Vec<_>>());
    assert!(
        ring.iter()
            .all(|ghost| ghost.at_enemy && near(ghost.offset, 10.))
    );
    assert_eq!(ring.iter().filter(|ghost| !ghost.ability).count(), 1);
    assert_eq!(hits(&cast), [21, 24]);
}

#[test]
fn spirits_within_rounds_and_malignance_widen_the_ring() {
    let cast = rolled(
        &[("spirits_within_rounds", 2), ("malignance", 1)],
        &mut Unlucky,
    );
    assert_eq!(ring(&cast[0]).len(), 12);
}

#[test]
fn the_demon_within_adds_three_ghosts_a_rank_when_it_comes_up() {
    let ranks = [("the_demon_within", 2)];
    assert_eq!(ring(&rolled(&ranks, &mut Lucky)[0]).len(), 14);
    assert_eq!(ring(&rolled(&ranks, &mut Unlucky)[0]).len(), 8);
}

#[test]
fn secondary_haunting_fires_a_second_bullet_nine_frames_later() {
    let cast = rolled(&[("secondary_haunting", 1)], &mut Lucky);
    let frames: Vec<u32> = cast.iter().map(|bullet| bullet.frame).collect();
    assert_eq!(frames, [3, 12]);
    assert_eq!(hits(&cast).len(), 4);
}

#[test]
fn seeking_host_turns_every_ghost_back_for_a_hit_at_its_share() {
    let cast = rolled(&[("seeking_host", 2)], &mut Unlucky);
    let ring = ring(&cast[0]);
    let backs: Vec<&Spawn> = ring.iter().flat_map(|ghost| &ghost.on_end).collect();
    assert_eq!(backs.len(), 8);
    assert!(backs.iter().all(|back| back.aim && back.share == Some(1.4)));
    assert_eq!(hits(&cast).len(), 2 + 8);
}

#[test]
fn ghostwhirl_keeps_the_ghosts_from_returning_and_its_ring_off_the_dummy() {
    for rank in 1..=6 {
        let cast = rolled(&[("ghostwhirl", rank), ("seeking_host", 1)], &mut Unlucky);
        assert!(ring(&cast[0]).iter().all(|ghost| ghost.on_end.is_empty()));
        assert_eq!(hits(&cast), [21], "rank {rank}");
    }
}

#[test]
fn the_bullet_and_the_rings_hitter_roll_a_ripple_a_heart_and_a_ghost() {
    let ranks = [("blood_ripples", 1), ("haunting", 1), ("malignance", 1)];
    let cast = rolled(&ranks, &mut Lucky);
    assert_eq!(rolls(&cast[0]), [RIPPLE, HEART, GHOST]);
    let ring = ring(&cast[0]);
    let (hitter, rest): (Vec<&Spawn>, Vec<&Spawn>) = ring.iter().partition(|g| !g.ability);
    assert_eq!(rolls(hitter[0]), [RIPPLE, HEART, GHOST]);
    assert!(rest.iter().all(|ghost| ghost.procs.is_empty()));
}

#[test]
fn hauntings_heart_ends_in_an_explosion_and_malignances_ghost_homes_in() {
    let cast = rolled(&[("haunting", 2), ("malignance", 1)], &mut Lucky);
    let made = |object: &str| {
        let mut procs = cast[0].procs.iter().map(|proc| &proc.spawn);
        procs
            .find(|spawn| spawn.object == object)
            .expect("made")
            .clone()
    };
    let heart = made(HEART);
    assert_eq!(heart.on_end[0].object, EXPLOSION);
    assert_eq!(heart.on_end[0].share, Some(1.8));
    let ghost = made(GHOST);
    assert!(ghost.at_player && ghost.share == Some(1.3));
    assert_eq!(hits(&[ghost]).len(), 1);
}
