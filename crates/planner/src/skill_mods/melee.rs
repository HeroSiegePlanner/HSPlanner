//! The weapon swing every class's melee attack skill makes (attackClasses, Sep 16 exe).
use crate::skill_sim::{Placement, Spawn};

/// A Projectile_Player_obj at the player, made a frame into the attack; its Alarm_11 runs
/// LoadProjectileSettings, which gives it the weapon's hitbox as sprite and mask
/// (Hitbox_Two_Axe_spr for an axe or a mace) and makes it live, and LoadProjectileMeleeSettings
/// sets alarm[0] = 2, by which the swing is over.
const STRIKE: &str = "Projectile_Player_obj";
const STRIKE_FRAME: u32 = 1;
const STRIKE_ACTIVE: u32 = 1;
const STRIKE_LIFE: u32 = 3;

/// The weapon's swing, `scale` big: LoadProjectileMeleeSettings adds (melee size + projEffect[130])
/// / 100 to both of its scales.
pub(super) fn strike(scale: f32) -> Spawn {
    Spawn {
        object: STRIKE.into(),
        frame: STRIKE_FRAME,
        active_from: Some(STRIKE_ACTIVE),
        life: Some(STRIKE_LIFE),
        scale: (scale != 1.).then_some([scale; 2]),
        ..Spawn::default()
    }
}

/// The swing, `scale` big, of an attack begun on frame `attack`, made at `at`.
pub(super) fn strike_at(at: [f32; 2], attack: u32, scale: f32) -> Spawn {
    Spawn {
        layout: vec![Placement {
            frame: attack + STRIKE_FRAME,
            offset: at,
        }],
        ..strike(scale)
    }
}
