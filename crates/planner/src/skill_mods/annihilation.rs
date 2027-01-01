//! Annihilation: an explosion stuck to the enemy as its chain is ripped out, Explosive
//! Delivery's blood ripple on the hit.
use super::Tree;
use crate::skill_effects::Proc;
use crate::skill_sim::Spawn;

const EXPLOSION: &str = "Explosion_Item_obj";
const DELIVERY: &str = "explosive_delivery";
/// PC15Marauder 717 (0x14523fdcf): a Marauder_Annihilation_Blood_Ripple_obj (2599) on the enemy
/// with the hit's damage; Create_0 (0x14877a9b0): singleHit, deadlyFrames 0.25 s, 16 frames.
const RIPPLE: &str = "Marauder_Annihilation_Blood_Ripple_obj";
const RIPPLE_DEADLY: u32 = 15;
const RIPPLE_LIFE: u32 = 16;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let ripple = tree.proc(DELIVERY, "").map(|(chance, _)| Proc {
        chance,
        spawn: Spawn {
            object: RIPPLE.into(),
            at_enemy: true,
            deadly: Some(RIPPLE_DEADLY),
            life: Some(RIPPLE_LIFE),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    });
    spawns
        .iter()
        .map(|spawn| match &ripple {
            Some(ripple) if spawn.object == EXPLOSION => Spawn {
                procs: vec![ripple.clone()],
                ..spawn.clone()
            },
            _ => spawn.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "annihilation_parity_tests.rs"]
mod parity;
