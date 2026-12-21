//! Necromancer's Bone Spirit: TalentsNecromancer case 116 (Sep 16 exe, L0x22c-L0x2cb) makes one
//! Necromancer_Bone_Spirit_obj 32 px along the aim, homing on the dummy (skill_homing.rs HOMERS).
//! Where its centre meets the dummy (Step_0 L0x3c) it makes an Explosion_Item_obj explosionAOE =
//! 1 + Life Infusion's 15r % big and spirits = 1 + Divide Soul's r + Furnace of Souls' 3r
//! Necromancer_Bone_Spirit_Shred_obj at its heading + 360/spirits·i°, each starting on the dummy
//! (L0x5f-L0x89). Ghouls of Agony makes one shred instead, dealing damage × ghoulsOfAgony = r (the
//! case's local starts at 0, L0x239, L0x256), ticking every 0.25 s at 2 px a frame (L0x3f-L0x56).
//! The shreds home on the lone dummy instance_nth_nearest clamps to (skill_homing.rs HOMERS).
//! Spirit Festival's spirits need Meat Bomb's corpses, which this scene lacks.
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_sim::Spawn;

const SHRED: &str = "Necromancer_Bone_Spirit_Shred_obj";
/// Ghouls of Agony's shred: no homingTarget, so it flies straight on.
const GHOUL: &str = "Necromancer_Bone_Spirit_Shred_obj:Ghoul";
const DIVIDE: &str = "divide_soul";
const FURNACE: &str = "furnace_of_souls";
const INFUSION: &str = "life_infusion";
const GHOULS: &str = "ghouls_of_agony";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// The ghoul's tick_frequency 0.25 s and deltaSpeed 2 (Step_0 L0x48-L0x49).
const GHOUL_TICK: f32 = 15.;
const GHOUL_SPEED: f32 = 2.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let ends = |spirit: &Spawn| Spawn {
        on_end: ends(&spirit.on_end, tree),
        ..spirit.clone()
    };
    spawns.iter().map(ends).collect()
}

/// What the spirit leaves where it meets the dummy: its blast and shreds, or the ghoul.
fn ends(base: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(shred) = base.iter().find(|spawn| spawn.object == SHRED) else {
        return base.to_vec();
    };
    let ghouls = tree.own(GHOULS, "arcane_skill_damage") * PERCENT;
    if ghouls > 0. {
        let ghoul = Spawn {
            object: GHOUL.into(),
            speed: GHOUL_SPEED,
            tick: GHOUL_TICK,
            share: unless_one(ghouls),
            ..shred.clone()
        };
        return vec![ghoul];
    }
    let spirits = 1 + (tree.own(DIVIDE, COUNT) + tree.own(FURNACE, COUNT)) as u32;
    let blast = explosion(1. + tree.own(INFUSION, "area_of_effect") * PERCENT);
    let shreds = (0..spirits).map(|i| Spawn {
        heading: Some(FULL_TURN / spirits as f32 * i as f32),
        ..shred.clone()
    });
    std::iter::once(blast).chain(shreds).collect()
}

#[cfg(test)]
#[path = "bone_spirit_parity_tests.rs"]
mod parity;
