//! Pirate's Explosive Bullets: TalentsPirate case 60 (Sep 16 exe, L0x1c2-L0x23a) arms the weapon
//! shot with [90] = 1, so its hit sticks a Pirate_Exploding_Shot_obj on the enemy; 0.75 s later its
//! Destroy_0 leaves an Explosion_Item_obj pulsing [387] = Chain Reaction's r more times and, with
//! Shotwave ([388]), a Pirate_Explosive_Bullet_Shotwave_obj. Sudden Scatter ([385], 4r %) rolls a
//! second charge and Multiplosion ([386], 3r %) a second explosion.
//! The pulses are further explosions 0.15 s apart, Shotwave's later waves are left out.
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

const CHAIN: &str = "chain_reaction";
const SHOTWAVE: &str = "shotwave";
const SCATTER: &str = "sudden_scatter";
const MULTIPLOSION: &str = "multiplosion";
const WAVE: &str = "Pirate_Explosive_Bullet_Shotwave_obj";
/// 0.15 s between pulses.
const PULSE_GAP: u32 = 9;
const SCATTER_CHANCE: f32 = 0.04;
const MULTIPLOSION_CHANCE: f32 = 0.03;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [shot] = spawns else {
        return spawns.to_vec();
    };
    let mut shot = shot.clone();
    let Some(charge) = shot.procs.first_mut().map(|proc| &mut proc.spawn) else {
        return vec![shot];
    };
    charge.on_end = blasts(&charge.on_end, tree);
    let scatter = tree.mods.rank(SCATTER) as f32 * SCATTER_CHANCE;
    if scatter > 0. {
        let mut second = shot.procs[0].clone();
        second.chance = scatter;
        shot.procs.push(second);
    }
    vec![shot]
}

/// The charge's explosion with its pulses, Multiplosion's second roll and Shotwave's wave.
fn blasts(ends: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(blast) = ends.first() else {
        return ends.to_vec();
    };
    let pulse = |k: u32| Spawn {
        frame: PULSE_GAP * k,
        ..blast.clone()
    };
    let mut made: Vec<Spawn> = (0..=tree.mods.rank(CHAIN)).map(pulse).collect();
    let multiplosion = tree.mods.rank(MULTIPLOSION) as f32 * MULTIPLOSION_CHANCE;
    if multiplosion > 0. {
        made.push(Spawn {
            chance: Some(multiplosion),
            ..blast.clone()
        });
    }
    if tree.learned(SHOTWAVE) {
        made.push(Spawn {
            object: WAVE.into(),
            ..blast.clone()
        });
    }
    made
}

#[cfg(test)]
#[path = "explosive_bullets_parity_tests.rs"]
mod parity;
