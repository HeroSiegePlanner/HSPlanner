//! Shaman's Spirit Wolves: the wolves come from TalentsShaman case 230 (Sep 16 exe 0x14654e1f0,
//! L0x38c-L0x3ab); Alpha summons one wolf 2.25 × as big in place of the pack (the card's p12).
//! One wolf's bite is drawn, the engine's per-wolf hit, the pack's other wolves being the engine's
//! count. SummonAttackScript (L0x203-L0x206) hands the bite's Hitbox_Summon_obj Lightning Fangs'
//! [669], which ProjectileCollision13Shaman (L0xbc-L0xca) rolls on the hit at 16r %: it makes a
//! Chain_Lightning_Parent_obj without projTravel on the enemy, dealing the bite × (1 + 0.75r);
//! with no other enemy to jump to, its 4r bounces never come.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::thunder_fury::{CHAIN, CHAIN_LIFE};
use crate::skill_sim::Spawn;

const WOLF: &str = "Spirit_Wolf_obj";
const BITE: &str = "Hitbox_Summon_obj";
const ALPHA: &str = "alpha";
const FANGS: &str = "lightning_fangs";
const ALPHA_SCALE: f32 = 2.25;
const PERCENT: f32 = 0.01;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let fangs = fangs(tree);
    let alpha = tree.learned(ALPHA);
    spawns
        .iter()
        .map(|spawn| match spawn.object.as_str() {
            WOLF if alpha => Spawn {
                scale: Some([ALPHA_SCALE; 2]),
                ..spawn.clone()
            },
            BITE => Spawn {
                procs: fangs.iter().cloned().collect(),
                ..spawn.clone()
            },
            _ => spawn.clone(),
        })
        .collect()
}

/// Lightning Fangs' chain on the enemy the bite hits.
fn fangs(tree: &Tree) -> Option<Proc> {
    let (chance, more) = tree.proc(FANGS, "arcane_skill_damage")?;
    let chain = Spawn {
        object: CHAIN.into(),
        at_enemy: true,
        life: Some(CHAIN_LIFE),
        share: Some(1. + more * PERCENT),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn: chain,
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "spirit_wolves_parity_tests.rs"]
mod parity;
