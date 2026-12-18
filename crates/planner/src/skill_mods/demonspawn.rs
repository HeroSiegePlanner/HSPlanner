//! What Demonspawn's skills share: the Explosion_Item_obj their procs and spears leave, and the
//! builders of their procs.
use crate::skill_effects::Proc;
use crate::skill_sim::Spawn;

/// Explosion_Item_obj (1492) drawn with Enemy_Explosion_spr's 9 frames at 30 fps × 0.75; made in
/// its maker's Step, deadly from sim age 4.
pub(super) const EXPLOSION: &str = "Explosion_Item_obj";
const EXPLOSION_ACTIVE: u32 = 4;
const EXPLOSION_LIFE: u32 = 24;

/// An explosion `scale` big where it is made.
pub(super) fn explosion(scale: f32) -> Spawn {
    Spawn {
        object: EXPLOSION.into(),
        scale: Some([scale; 2]),
        active_from: Some(EXPLOSION_ACTIVE),
        life: Some(EXPLOSION_LIFE),
        ..Spawn::default()
    }
}

/// `value` unless it is 1, the spawn's default.
pub(super) fn unless_one(value: f32) -> Option<f32> {
    (value != 1.).then_some(value)
}

/// A proc's chance and the share its object deals: laid out at its odds (`weighs`), every hit
/// makes it at the chance's share.
pub(super) fn odds(weighs: bool, chance: f32, share: f32) -> (f32, f32) {
    if weighs {
        (1., share * chance)
    } else {
        (chance, share)
    }
}

/// A proc of `chance` a hit making `spawn`, on every hit of its object.
pub(super) fn rolled(chance: f32, spawn: Spawn) -> Proc {
    Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    }
}
