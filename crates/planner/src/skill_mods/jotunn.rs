//! Objects several Jotunn skills make, and how long the build's Skill Duration keeps them.
use crate::skill_effects::{Breakout, Drift, Orbit};
use crate::skill_sim::{Grow, Spawn};

/// Jotunn_Avalanche_obj (Sep 16 exe): Create_0 L5-L9 makes it singleHit and 1 big; Other_7 ends it
/// with Jotunn_Freezing_Leap_spr's 14 frames at 32 fps (27 frames), deadly from the parent's
/// Alarm_11.
const AVALANCHE: &str = "Jotunn_Avalanche_obj";
const AVALANCHE_LIFE: u32 = 27;
/// Player_Damage_Parent_obj Alarm_11 stretches destroyTimer by the build's Skill Duration at
/// this age; Player_Ability_Parent_obj's does it a frame after creation.
const DAMAGE_STRETCH_AGE: f64 = 2.;
const ABILITY_STRETCH_AGE: f64 = 1.;
/// Explosion_Item_obj drawn with Jotunn_Hit_Impact_spr: deadly at 4 frames, gone with the
/// sprite's 8 frames at 30 fps × imgSpeedMult 0.75 (Create_0 L0x19).
const IMPACT: &str = "Explosion_Item_obj";
const IMPACT_ACTIVE: u32 = 4;
const IMPACT_LIFE: u32 = 21;
/// Jotunn_Ice_Nova_obj Create_0 L5-L0x10: singleHit, deadlyFrames 0.25 s, 0.1 big; Step_0 L5-L7
/// lerps it 0.075 a frame toward maxScale, L3 and L10-L0xb take dissolveAmount from 1 at 0.0125
/// a frame and destroy it at 0 (80 frames). The dissolve shader thins it out meanwhile: the
/// preview fades its last 40 frames.
const NOVA: &str = "Jotunn_Ice_Nova_obj";
const NOVA_START: f32 = 0.1;
const NOVA_LERP: f32 = 0.075;
const NOVA_DEADLY: u32 = 15;
const NOVA_LIFE: u32 = 38;
const NOVA_FADE: u32 = 40;

/// The age at which a damage object's destroyTimer of `timer` frames runs out under `stretch`
/// (the build's Skill Duration as a share): its Alarm_11 stretches what is left of it at age 2.
pub(super) fn damage_timer_out(timer: f64, stretch: f64) -> u32 {
    let left = (timer - DAMAGE_STRETCH_AGE) * (1. + stretch);
    DAMAGE_STRETCH_AGE as u32 + left.max(0.).ceil() as u32
}

/// Frames a damage object with a destroyTimer of `timer` frames lives under `stretch`: its Step_0
/// sets alarm[10] once the timer is out and Alarm_10 destroys it the frame after.
pub(super) fn damage_life(timer: f64, stretch: f64) -> u32 {
    damage_timer_out(timer, stretch) + 1
}

/// The age at which playerAbilityParentStep destroys an ability with a destroyTimer of `timer`
/// frames, stretched at its Alarm_11 by `stretch`.
pub(super) fn ability_last(timer: f64, stretch: f64) -> u32 {
    let left = (timer - ABILITY_STRETCH_AGE) * (1. + stretch);
    ABILITY_STRETCH_AGE as u32 + left.max(0.).ceil() as u32
}

/// `from` moved `out` px along `angle`, as GameMaker's lengthdir.
pub(super) fn along(from: [f32; 2], angle: f32, out: f32) -> [f32; 2] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [from[0] + cos * out, from[1] - sin * out]
}

/// Made at `from`, it stays there for `still` frames and then flies `speed` px a frame along
/// `angle`, turned that way.
pub(super) fn flight(from: [f32; 2], angle: f32, speed: f32, still: u32) -> Orbit {
    Orbit {
        at: angle,
        turns: true,
        drift: Some(Drift {
            from,
            step: [0., 0.],
        }),
        breakout: Some(Breakout { at: still, speed }),
        ..Orbit::CIRCLE
    }
}

/// A Jotunn_Avalanche_obj `scale` big, hitting each enemy once.
pub(super) fn avalanche(scale: f32) -> Spawn {
    Spawn {
        object: AVALANCHE.into(),
        scale: Some([scale; 2]),
        life: Some(AVALANCHE_LIFE),
        ..Spawn::default()
    }
}

/// An Explosion_Item_obj `scale` big drawn with Jotunn_Hit_Impact_spr, hitting each enemy once.
pub(super) fn impact(scale: f32) -> Spawn {
    Spawn {
        object: IMPACT.into(),
        scale: Some([scale; 2]),
        active_from: Some(IMPACT_ACTIVE),
        life: Some(IMPACT_LIFE),
        ..Spawn::default()
    }
}

/// A Jotunn_Ice_Nova_obj growing toward `max`.
pub(super) fn ice_nova(max: f32) -> Spawn {
    Spawn {
        object: NOVA.into(),
        scale: Some([NOVA_START; 2]),
        grow: Some(Grow {
            lerp: NOVA_LERP,
            max: Some(max),
            ..Grow::default()
        }),
        life: Some(NOVA_LIFE),
        fade: NOVA_FADE,
        deadly: Some(NOVA_DEADLY),
        ..Spawn::default()
    }
}
