//! Madness Control: a hook at the enemy and a bomb dropped just ahead of the player, bursting into
//! shreds where it lands.
use super::Tree;
use crate::skill_sim::Spawn;

const BOMB: &str = "Marauder_The_Big_Boom_obj";
const SURGING: &str = "surging_madness";
const SURGE: &str = "arcane_skill_damage";

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if !tree.learned(SURGING) {
        return spawns.to_vec();
    }
    let surge = 1. + tree.own(SURGING, SURGE) / 100.;
    (spawns.iter())
        .map(|spawn| {
            if spawn.object == BOMB {
                surged(spawn, surge)
            } else {
                spawn.clone()
            }
        })
        .collect()
}

/// Surging Madness: the bomb's blasts, its shreds' too, dealing `surge` times its hit.
fn surged(spawn: &Spawn, surge: f32) -> Spawn {
    Spawn {
        share: Some(spawn.share.unwrap_or(1.) * surge),
        on_end: spawn.on_end.iter().map(|end| surged(end, surge)).collect(),
        ..spawn.clone()
    }
}

#[cfg(test)]
#[path = "madness_control_parity_tests.rs"]
mod parity;
