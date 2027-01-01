//! Viking's Berserk: TalentsViking case 18 (Sep 16 exe 0x1461f0b90) buffs the attack and
//! attackClasses swings the axe once. Each use rolls Dual Swing's 6 %/r for a second volley,
//! another pack the dummy takes apart (L0x4e3-L0x4e4, pe[117]), and Axe Throw's 3 %/r for a
//! Viking_Ymirs_Champion_Flying_Axe_obj from the player at the aim, dealing the swing's damage
//! (L0x4e7-L0x4ea, L0x51f-L0x527).
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

const DUAL_SWING: &str = "dual_swing";
const AXE_THROW: &str = "axe_throw";
const SWING: &str = "Projectile_Player_obj";
const FLYING: &str = "Viking_Ymirs_Champion_Flying_Axe_obj";
/// The flying axe's deltaSpeed and 1.25 s destroyTimer; its image_angle starts at 0 and spins
/// apart from its flight.
const FLYING_SPEED: f32 = 12.;
const FLYING_LIFE: u32 = 75;
const FLYING_FACES: f32 = 0.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let odds = |node| tree.proc(node, "").map(|(chance, _)| chance);
    let extra = |spawn: &Spawn| {
        if spawn.object != SWING {
            return Vec::new();
        }
        let second = odds(DUAL_SWING).map(|chance| Spawn {
            chance: Some(chance),
            ..spawn.clone()
        });
        let thrown = odds(AXE_THROW).map(|chance| Spawn {
            object: FLYING.into(),
            frame: spawn.frame,
            chance: Some(chance),
            faces: Some(FLYING_FACES),
            speed: FLYING_SPEED,
            life: Some(FLYING_LIFE),
            ..Spawn::default()
        });
        [second, thrown].into_iter().flatten().collect()
    };
    let extras: Vec<Spawn> = spawns.iter().flat_map(extra).collect();
    spawns.iter().cloned().chain(extras).collect()
}

#[cfg(test)]
#[path = "berserk_parity_tests.rs"]
mod parity;
