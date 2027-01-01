//! Bard's Headbanger: TalentUseSetSpeed case 407 counts the attacks in playerEffect[282] (L0x1f3),
//! Hair Whipper holding it at 3 (L0x1f0-L0x1f1), and the third one headbangs. TalentsBard#407
//! puts the swing's sprite in projEffect[122] (L0x302-L0x305): Bard_Headbang_AOE_spr on a
//! headbang, else Bard_Headbang_spr, which LoadProjectileSettings makes the swing's sprite and
//! mask, 1.2 wide and 1.5 tall on a melee swing (L0x6b-L0x73). A Visual_Effect_obj on the player
//! shows the same sprite (1 + area %) big (L0x2af-L0x2c6), the area the sum of Hair Length's,
//! Hair Whipper's and Hair Tornado's (local 0x638). With Hair Tornado learned every attack sends a
//! Bard_Hair_Tornado_Controller_obj along the aim (L0x2ed-L0x2ff, gated on that node alone).
//! The strands share one height where the game stacks them 3 px apart, and the
//! controller's own half-alpha mask drawing is left out.
use super::{Tree, melee};
use crate::skill_centre::Drift;
use crate::skill_effects::Orbit;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "headbanger";
const WHIPPER: &str = "hair_whipper";
const TORNADO_NODE: &str = "hair_tornado";
const PERCENT: f32 = 0.01;
/// Uses in a turn: the counter headbangs on the third.
pub(super) const CASTS: u64 = 3;
/// LoadProjectileSettings L0x71-L0x73: a melee swing's special sprite is 1.2 wide and 1.5 tall.
const SPECIAL_SCALE: [f32; 2] = [1.2, 1.5];
pub(super) const HEADBANG: &str = "Projectile_Player_obj:Bard_Headbang_AOE_spr";
/// The Visual_Effect_obj ends with its sprite's animation: 6 or 8 frames at 18 fps.
pub(super) const WHIP_VISUAL: &str = "Visual_Effect_obj";
const WHIP_LIFE: u32 = 20;
pub(super) const HEADBANG_VISUAL: &str = "Visual_Effect_obj:Bard_Headbang_AOE_spr";
const HEADBANG_LIFE: u32 = 27;
/// Bard_Hair_Tornado_Controller_obj Create_0: deltaSpeed 3 × roomSpd, destroyTimer 2 s; projType
/// 0, so it flies on through the enemy it hits once.
pub(super) const TORNADO: &str = "Bard_Hair_Tornado_Controller_obj";
const TORNADO_SPEED: f32 = 3.;
const TORNADO_LIFE: u32 = 120;
/// Its Alarm_0 a Step on makes 20 Bard_Hair_Tornado_obj circling it (Step_0): orbitRadius 4
/// widening 0.75 a Step up to 36, orbit_speed 5; notDeadly.
pub(super) const STRAND: &str = "Bard_Hair_Tornado_obj";
const STRANDS: u32 = 20;
const STRAND_RADIUS: f32 = 4.;
const STRAND_SPREAD: f32 = 0.75;
const STRAND_WIDEST: f32 = 36.;
const STRAND_SPEED: f32 = 5.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    let headbang = tree.learned(WHIPPER) || (tree.cast + 1).is_multiple_of(CASTS);
    let area = 1. + tree.stat("area_of_effect") * PERCENT;
    let size = 1. + tree.mods.size_bonus;
    let swing = melee::strike(1.);
    let strike = Spawn {
        object: if headbang {
            HEADBANG.into()
        } else {
            swing.object.clone()
        },
        scale: Some(SPECIAL_SCALE.map(|side| side * size)),
        ..swing
    };
    let (visual, life) = match headbang {
        true => (HEADBANG_VISUAL, HEADBANG_LIFE),
        false => (WHIP_VISUAL, WHIP_LIFE),
    };
    let visual = Spawn {
        object: visual.into(),
        ability: true,
        life: Some(life),
        scale: (area != 1.).then_some([area; 2]),
        ..Spawn::default()
    };
    let mut made = vec![visual, strike];
    if tree.learned(TORNADO_NODE) {
        made.extend(tornado(area + tree.mods.size_bonus));
    }
    made
}

/// The tornado `scale` big flying along the aim and its strands circling it.
fn tornado(scale: f32) -> [Spawn; 2] {
    let controller = Spawn {
        object: TORNADO.into(),
        speed: TORNADO_SPEED,
        life: Some(TORNADO_LIFE),
        scale: (scale != 1.).then_some([scale; 2]),
        ..Spawn::default()
    };
    let strands = Spawn {
        object: STRAND.into(),
        frame: 1,
        ability: true,
        life: Some(TORNADO_LIFE - 1),
        orbit: Some(Orbit {
            radius: STRAND_RADIUS,
            speed: STRAND_SPEED,
            count: STRANDS,
            spread: STRAND_SPREAD,
            widest: Some(STRAND_WIDEST),
            drift: Some(Drift {
                from: [TORNADO_SPEED, 0.],
                step: [TORNADO_SPEED, 0.],
            }),
            ..Orbit::CIRCLE
        }),
        ..Spawn::default()
    };
    [controller, strands]
}

#[cfg(test)]
#[path = "headbanger_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "headbanger_tests.rs"]
mod tests;
