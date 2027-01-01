//! Prophet's Summon Spirit of the Forest: the Prophet_Spirit_obj shoots every 1.25 s a
//! Summon_Chain_Lightning_obj, which on a lone dummy hits once (chainType -1).
//! It replays one shot, as the engine counts a hit per entity action; the aura deals no hit.
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

pub(super) fn apply(spawns: &[Spawn], _tree: &Tree) -> Vec<Spawn> {
    spawns.to_vec()
}

#[cfg(test)]
#[path = "summon_spirit_of_the_forest_parity_tests.rs"]
mod parity;
