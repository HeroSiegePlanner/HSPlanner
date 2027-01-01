//! Illusionist's Sand Guardians: TalentsIllusionist#308 makes an Illusionist_Sand_Guardian_obj at
//! the aim point. Its Step_0 strikes the dummy it stands on through one Hitbox_obj, and Dashing
//! Sandstrike (L0xfc-L0x104) rolls dashingSandStrike = 3r % per attack for a second Hitbox_obj
//! dealing the strike's damage × dashingSandStrikeDamage = 0.45r.
//! The dash strike lands where the strike does; its lengthdir offset waits for the game.
use super::Tree;
use crate::skill_sim::Spawn;

pub(super) const STRIKE: &str = "Hitbox_obj";
const DASH: &str = "dashing_sandstrike";
const PERCENT: f32 = 0.01;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let dash = tree
        .proc(DASH, "of_total_damage")
        .and_then(|(chance, damage)| {
            let strike = spawns.iter().find(|spawn| spawn.object == STRIKE)?;
            Some(Spawn {
                chance: Some(chance),
                share: Some(damage * PERCENT),
                ..strike.clone()
            })
        });
    spawns.iter().cloned().chain(dash).collect()
}

#[cfg(test)]
#[path = "sand_guardians_parity_tests.rs"]
mod parity;
