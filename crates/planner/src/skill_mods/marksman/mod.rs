//! Marksman's skills and what they share: the weapon arrow attackClasses fires.
use super::Modelled;
use super::jotunn::flight;
use crate::skill_sim::{Fall, Spawn};

mod arrow_rain;
mod arrow_rampage;
mod arrow_turret;
mod cannon_turret;
mod frag_grenade;
mod gunner_drone;
mod landmine;
mod multishot;
mod rocket_turret;
mod trickshot;
mod vault;
mod volatile_shot;

pub(super) const MODELLED: &[Modelled] = &[
    ("multishot", "marksman", multishot::apply, &[]),
    ("trickshot", "marksman", trickshot::apply, &[]),
    ("volatile_shot", "marksman", volatile_shot::apply, &[]),
    ("rocket_turret", "marksman", rocket_turret::apply, &[]),
    ("frag_grenade", "marksman", frag_grenade::apply, &[]),
    ("cannon_turret", "marksman", cannon_turret::apply, &[]),
    ("landmine", "marksman", landmine::apply, &[]),
    ("arrow_turret", "marksman", arrow_turret::apply, &[]),
    ("gunner_drone", "marksman", gunner_drone::apply, &[]),
    ("arrow_rain", "marksman", arrow_rain::apply, &[]),
    ("arrow_rampage", "marksman", arrow_rampage::apply, &[]),
    ("vault", "marksman", vault::apply, &[]),
];

pub(super) const RAMPAGE_CASTS: u64 = arrow_rampage::CASTS;

/// attackClasses (Sep 16 exe 0x14027a6c0): a weapon Projectile_Player_obj made a frame into the
/// attack, armed after alarm[11] = 2 and moved from the next Step at the bow's 12 px a frame.
const ARROW: &str = "Projectile_Player_obj";
const MADE: u32 = 3;
const STILL: u32 = 1;
const ARROW_SPEED: f32 = 12.;
/// The weapon's range sets the arrow's destroyTimer (GPV, unread); 26 frames carry it
/// past the dummy.
const ARROW_LIFE: u32 = 26;
/// Marksman_Turret_Arrow_obj Create_0 (0x1489206e0): deltaSpeed 10, yy 16 rising 3 a frame against
/// gravity 0.2, singleHit. Its Steps run the parent's only once Alarm_0 activates it at age 1
/// (Step_1 0x148921db0), so it first moves past its age-2 check; Step_0 ends it where it lands.
const TURRET_ARROW: &str = "Marksman_Turret_Arrow_obj";
const TURRET_SPEED: f32 = 10.;
const TURRET_STILL: u32 = 3;
const TURRET_FALL: Fall = Fall {
    height: 16.,
    height_step: 0.,
    z_speed: 3.,
    gravity: 0.2,
};
const FULL_TURN: f32 = 360.;

/// A weapon arrow flying `turn`° off the aim.
fn arrow(turn: f32) -> Spawn {
    Spawn {
        object: ARROW.into(),
        frame: MADE,
        orbit: Some(flight([0., 0.], turn, ARROW_SPEED, STILL)),
        active_from: Some(STILL),
        life: Some(ARROW_LIFE),
        ends_on_contact: true,
        ..Spawn::default()
    }
}

/// The turns of `n` arrows `apart`° from each other, centred on the aim.
fn fan(n: u32, apart: f32) -> impl Iterator<Item = f32> {
    let middle = (n as f32 - 1.) / 2.;
    (0..n).map(move |i| apart * (i as f32 - middle))
}

/// `n` headings evenly round the circle from 0°, as PC03's loops lay their arrows out (360/n·i).
fn around(n: u32) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| FULL_TURN / n as f32 * i as f32)
}

/// A Marksman_Turret_Arrow_obj made at `from` on the enemy, heading `heading`.
fn turret_arrow(from: [f32; 2], heading: f32) -> Spawn {
    Spawn {
        object: TURRET_ARROW.into(),
        at_enemy: true,
        orbit: Some(flight(from, heading, TURRET_SPEED, TURRET_STILL)),
        fall: Some(TURRET_FALL),
        ..Spawn::default()
    }
}
