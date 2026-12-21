//! Viking's Zeal: TalentsViking case 12 (Sep 16 exe 0x1461f0b90) arms the attack and
//! attackClasses swings the axe once a use. Blood Ripple rolls 15 %/r on each hit for an
//! Explosion_Item_obj with White_Mage_Blood_Ripple_spr at the enemy, 1 + 20 %/r big, dealing the
//! hit × (1 + 50 %/r) (ProjectileCollision01Viking L0x67-L0x7c, projEffect[295]).
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

const BLOOD_RIPPLE: &str = "blood_ripple";
const PHYSICAL: &str = "physical_skill_damage";
const AREA: &str = "area_of_effect";
const RIPPLE: &str = "Explosion_Item_obj";
const PERCENT: f32 = 0.01;
/// Explosion_Item_obj turns deadly 4 frames on and ends with its sprite's 16 frames.
const RIPPLE_ACTIVE: u32 = 4;
const RIPPLE_LIFE: u32 = 16;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some((chance, damage)) = tree.proc(BLOOD_RIPPLE, PHYSICAL) else {
        return spawns.to_vec();
    };
    let area = tree.proc(BLOOD_RIPPLE, AREA).map_or(0., |(_, area)| area);
    let ripple = Proc {
        chance,
        spawn: Spawn {
            object: RIPPLE.into(),
            at_enemy: true,
            scale: Some([1. + area * PERCENT; 2]),
            active_from: Some(RIPPLE_ACTIVE),
            life: Some(RIPPLE_LIFE),
            share: Some(1. + damage * PERCENT),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    };
    let strike = |spawn: &Spawn| Spawn {
        procs: [spawn.procs.clone(), vec![ripple.clone()]].concat(),
        ..spawn.clone()
    };
    spawns.iter().map(strike).collect()
}

#[cfg(test)]
#[path = "zeal_parity_tests.rs"]
mod parity;
