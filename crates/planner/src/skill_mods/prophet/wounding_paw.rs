//! Prophet's Wounding Paw: Talents_24_Prophet case 426 (Aug 25 exe) swings the weapon and, on 18 %
//! of uses, makes a ripple 70 px in front.
//! The replay makes the ripple on every use at an 0.18 share, the odds it is made at. No node
//! reshapes the swing or the ripple.
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

pub(super) fn apply(spawns: &[Spawn], _tree: &Tree) -> Vec<Spawn> {
    spawns.to_vec()
}

#[cfg(test)]
#[path = "wounding_paw_parity_tests.rs"]
mod parity;
