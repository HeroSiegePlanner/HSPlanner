//! What Demon Slayer's skills share: the unseen carrier of a PC11 proc on the enemy hit and the
//! Demon_Slayer_Bullet_Hell_obj fragments it makes.
use super::demonspawn::unless_one;
use super::jotunn::{along, damage_life, flight};
use crate::skill_sim::Spawn;

/// PC11 607 / 613: three Demon_Slayer_Bullet_Hell_obj 8 px out of the enemy, 120° apart from
/// their carrier's direction, with its sprite; Create_0 destroyTimer 0.6 s. Step_1 runs PDP's
/// only once Alarm_0 activates it at age 1, after Begin Step, so a fragment first moves past its
/// age-2 check.
pub(super) const FRAGMENT: &str = "Demon_Slayer_Bullet_Hell_obj";
const FRAGMENTS: u32 = 3;
const FRAGMENT_OUT: f32 = 8.;
const FRAGMENT_TURN: f32 = 120.;
pub(super) const FRAGMENT_TIMER: f64 = 36.;
pub(super) const FRAGMENT_STILL: u32 = 3;

/// The three fragments round the enemy at `dummy`, heading `heading` + 120i at `speed`, each
/// dealing `share`; the build's Skill Duration stretches them by `stretch`.
pub(super) fn fragments(
    dummy: [f32; 2],
    heading: f32,
    speed: f32,
    share: f32,
    stretch: f64,
) -> impl Iterator<Item = Spawn> {
    let life = damage_life(FRAGMENT_TIMER, stretch);
    (0..FRAGMENTS).map(move |i| {
        let turn = heading + FRAGMENT_TURN * i as f32;
        Spawn {
            object: FRAGMENT.into(),
            orbit: Some(flight(
                along(dummy, turn, FRAGMENT_OUT),
                turn,
                speed,
                FRAGMENT_STILL,
            )),
            life: Some(life),
            share: unless_one(share),
            ..Spawn::default()
        }
    })
}

/// An unseen `object` on the enemy hit that ends at once, making all of `then` on one roll.
pub(super) fn burst(object: &str, then: Vec<Spawn>) -> Spawn {
    Spawn {
        object: object.into(),
        at_enemy: true,
        ability: true,
        life: Some(0),
        on_end: then,
        ..Spawn::default()
    }
}
