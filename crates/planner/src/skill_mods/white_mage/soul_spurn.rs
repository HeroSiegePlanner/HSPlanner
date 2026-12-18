//! White Mage's Soul Spurn: TalentsWhiteMage#240 (Sep 16 exe) drops an invisible
//! White_Mage_Soul_Spurn_AOE_obj (r 96) on the cursor point, which hits the dummy once. Consume
//! rolls 3r % to run the cast's loop once more (L0x217-L0x218, L0x249): a second AoE on the same
//! point whose alarm[0], and with it its activation, comes 0.15 s later (L0x24b). With Last Mortal
//! Act each AoE hit makes a White_Mage_Soul_Spurn_Damaging_obj of floor(0.1r × the damage) on the
//! enemy (ProjectileCollision00Skills L0x7ad-L0x7af); it grows from 0 by 0.05 a Step, hits the
//! dummy once and flies to the player once grown.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::Spawn;

const LAST: &str = "last_mortal_act";
const CONSUME: &str = "consume";
const AOE: &str = "White_Mage_Soul_Spurn_AOE_obj";
const SOUL: &str = "White_Mage_Soul_Spurn_Damaging_obj";
const PERCENT: f32 = 0.01;
/// Frames between the loop's AoEs: alarm[0] = 1 + 0.15 s × i.
const AGAIN_AFTER: u32 = 9;
/// The soul's Step_0 growth a frame, up to its maxScale 1, after which it flies off.
const SOUL_GROWTH: f32 = 0.05;
const SOUL_LIFE: u32 = 20;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let soul = soul(tree);
    let aoe = |spawn: &Spawn| Spawn {
        procs: soul.clone().into_iter().collect(),
        ..spawn.clone()
    };
    let cast = spawns.iter().map(|spawn| match spawn.object == AOE {
        true => aoe(spawn),
        false => spawn.clone(),
    });
    let again = tree.proc(CONSUME, "").map(|(chance, _)| {
        let first = spawns.iter().find(|spawn| spawn.object == AOE);
        let first = aoe(first.expect("Soul Spurn's area"));
        Spawn {
            chance: Some(chance),
            active_from: first.active_from.map(|from| from + AGAIN_AFTER),
            ..first
        }
    });
    cast.chain(again).collect()
}

/// Last Mortal Act's soul, made on the enemy each AoE hit.
fn soul(tree: &Tree) -> Option<Proc> {
    let share = tree.own(LAST, "of_total_damage") * PERCENT;
    (share > 0.).then(|| Proc {
        chance: 1.,
        spawn: Spawn {
            object: SOUL.into(),
            at_enemy: true,
            scale: Some([0.; 2]),
            grow: Some(Grow {
                step: SOUL_GROWTH,
                max: Some(1.),
                ..Grow::default()
            }),
            life: Some(SOUL_LIFE),
            share: Some(share),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "soul_spurn_parity_tests.rs"]
mod parity;
