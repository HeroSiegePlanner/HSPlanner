//! Viking's Whirlwind: TalentsViking case 17 (Sep 16 exe 0x1461f0b90, L0x480-L0x4a6) sweeps one
//! wedge round the player, its Step turning it −22° after event_inherited's hit check. Typhoon,
//! Sharpened Blades and Negative Pressure grow it by 12.5, 15 and 20 %/r (L0x435, L0x44b, L0x453,
//! L0x45c). Sharpened Blades adds a second Viking_Whirlwind_obj, 0.88 as big, with
//! Viking_Whirlwind_Edge_spr's mask, hitting for 1 + 50 %/r of the wedge (L0x495-L0x4a4). Only the
//! wedge carries Second Wind and Detonation (L0x48b-L0x48c): Second Wind rolls 5 %/r on its hit
//! for a Viking_Demolishing_Winds_obj on the enemy dealing 22 %/r of it, heading off along the
//! blade (ProjectileCollision01Viking L0x97-L0xa7); Detonation pools 15 %/r of its hit on the
//! player (PC01 L0xcc), which Whirlwind_Effect_obj sets off round the player as an
//! Explosion_Item_obj 74 × size × 2 / 64 big (L0x46b, Whirlwind_Effect_obj Step_0 L0x10-L0x26).
//! The sim sets the pool off at the hit; the game waits for the effect's 6 s timer or its end.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_motion::Accel;
use crate::skill_sim::Spawn;

const TYPHOON: &str = "typhoon";
const SHARPENED: &str = "sharpened_blades";
const NEGATIVE: &str = "negative_pressure";
const SECOND_WIND: &str = "second_wind";
const DETONATION: &str = "detonation";
const AREA: &str = "area_of_effect";
const PHYSICAL: &str = "physical_skill_damage";
const POOLED: &str = "of_total_damage";
const WEDGE: &str = "Viking_Whirlwind_obj";
const EDGE: &str = "Viking_Whirlwind_obj:Viking_Whirlwind_Edge_spr";
const TORNADO: &str = "Viking_Demolishing_Winds_obj";
const BLAST: &str = "Explosion_Item_obj";
const PERCENT: f32 = 0.01;
/// The wedge's image scale is the skill's size, 2 before the nodes grow it (L0x41f, L0x490); the
/// edge's is 0.88 of it (L0x4a3) and the blast's 74 × size × 2 / 64 (L0x46b).
const SIZE: f32 = 2.;
const EDGE_SCALE: f32 = 0.88;
const BLAST_SCALE: f32 = 74. * 2. / 64.;
/// Viking_Demolishing_Winds_obj: singleHit, 0.25 px a frame growing by 0.1 to 2 (Create_0 L0x9,
/// Step_0 L0xc-L0x10), destroyTimer 2 s.
const TORNADO_FROM: f32 = 0.25;
const TORNADO_STEP: f32 = 0.1;
const TORNADO_SPEED: f32 = 2.;
const TORNADO_LIFE: u32 = 120;
/// The explosion turns deadly 4 frames on and ends with Explosion_New_spr's 9 frames at 30 fps.
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 18;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let pct = |node, key| tree.own(node, key) * PERCENT;
    let size = SIZE * (1. + pct(TYPHOON, AREA) + pct(SHARPENED, AREA) + pct(NEGATIVE, AREA));
    let sharpened = tree
        .learned(SHARPENED)
        .then(|| 1. + pct(SHARPENED, PHYSICAL));
    let procs = procs(tree, size);
    let blades = |spawn: &Spawn| {
        if spawn.object != WEDGE {
            return vec![spawn.clone()];
        }
        let wedge = Spawn {
            scale: Some([size; 2]),
            procs: procs.clone(),
            ..spawn.clone()
        };
        let edge = sharpened.map(|share| Spawn {
            object: EDGE.into(),
            scale: Some([size * EDGE_SCALE; 2]),
            share: Some(share),
            ..spawn.clone()
        });
        [Some(wedge), edge].into_iter().flatten().collect()
    };
    spawns.iter().flat_map(blades).collect()
}

fn procs(tree: &Tree, size: f32) -> Vec<Proc> {
    let proc = |chance, spawn| Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    };
    let second_wind = tree.proc(SECOND_WIND, PHYSICAL).map(|(chance, damage)| {
        let tornado = Spawn {
            object: TORNADO.into(),
            at_enemy: true,
            along: true,
            accel: Some(Accel {
                from: TORNADO_FROM,
                step: TORNADO_STEP,
                rate: 0.,
                steer: None,
            }),
            speed: TORNADO_SPEED,
            life: Some(TORNADO_LIFE),
            share: Some(damage * PERCENT),
            ..Spawn::default()
        };
        proc(chance, tornado)
    });
    let pooled = tree.own(DETONATION, POOLED) * PERCENT;
    let blast = Spawn {
        object: BLAST.into(),
        at_player: true,
        scale: Some([size * BLAST_SCALE; 2]),
        active_from: Some(BLAST_ACTIVE),
        life: Some(BLAST_LIFE),
        share: Some(pooled),
        ..Spawn::default()
    };
    let detonation = (pooled > 0.).then(|| proc(1., blast));
    [second_wind, detonation].into_iter().flatten().collect()
}

#[cfg(test)]
#[path = "whirlwind_parity_tests.rs"]
mod parity;
