//! Bombardment: eight waves of bombs lobbed in a fan ahead of the player, each wave one bomb more
//! and 48 px farther, every bomb landing as a blast.
use super::Tree;
use super::retiarius_net::thrown;
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "bombardment";
const BOMB: &str = "Marauder_Unstable_Bomb_obj";
const PRODUCTION: &str = "efficient_production";
const COUNT: &str = "projectile_count";
const FUEL: &str = "solid_explosive_fuel";
const AREA: &str = "area_of_effect";
/// Marauder_Bombardment_Controller_obj stays 6 px below the player (Step_0 L0x4/L0x5).
const CONTROLLER: [f32; 2] = [0., 6.];
const WAVES: u32 = 8;
const FIRST_BOMBS: u32 = 2;
const WAVE_EVERY: u32 = 16;
const FAN: f32 = 10.;
const FIRST_LENGTH: f32 = 64.;
const LENGTH_STEP: f32 = 48.;
/// The engine's rule 40: Alarm_0's discrete lob lands a bomb 96 % of the way to its target.
const LANDS: f32 = 0.96;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let aim = point_direction(CONTROLLER, [fx.dummy, 0.]);
    let extra = tree.own(PRODUCTION, COUNT) as u32;
    let blast = 1. + tree.own(FUEL, AREA) / 100.;
    (spawns.iter())
        .flat_map(|spawn| {
            if spawn.object == BOMB {
                waves(&fueled(spawn, blast), aim, extra)
            } else {
                vec![spawn.clone()]
            }
        })
        .collect()
}

/// Solid Explosive Fuel: the bomb's blast `blast` times as big (skillExplosionAOE).
fn fueled(bomb: &Spawn, blast: f32) -> Spawn {
    let grown = |end: &Spawn| Spawn {
        scale: end.scale.map(|scale| scale.map(|side| side * blast)),
        ..end.clone()
    };
    Spawn {
        on_end: bomb.on_end.iter().map(grown).collect(),
        ..bomb.clone()
    }
}

/// Wave k: 2 + k bombs (Efficient Production's `extra` more) at aim - m 10 / 2 + 10 i, the fan
/// leaning 5 degrees, 64 + 48 k px out.
fn waves(bomb: &Spawn, aim: f32, extra: u32) -> Vec<Spawn> {
    (0..WAVES)
        .flat_map(|wave| {
            let bombs = FIRST_BOMBS + extra + wave;
            let length = (FIRST_LENGTH + LENGTH_STEP * wave as f32) * LANDS;
            (0..bombs).map(move |i| {
                let angle = aim - bombs as f32 * FAN * 0.5 + FAN * i as f32;
                let (sin, cos) = angle.to_radians().sin_cos();
                let target = [CONTROLLER[0] + cos * length, CONTROLLER[1] - sin * length];
                Spawn {
                    frame: WAVE_EVERY * wave,
                    ..thrown(bomb, CONTROLLER, target)
                }
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "bombardment_parity_tests.rs"]
mod parity;
