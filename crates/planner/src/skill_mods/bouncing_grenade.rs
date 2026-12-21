//! Bouncing Grenade: a grenade lobbed onto the cursor that bounces three times farther on, each
//! landing a blast, the last an explosion and six shrapnel.
use super::Tree;
use super::retiarius_net::{target, thrown};
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "bouncing_grenade";
const GRENADE: &str = "Marauder_Bouncing_Grenade_obj";
const SHRAPNEL: &str = "Marauder_Bomb_Shrapnel_obj";
const COAST: &str = "coast_to_coast";
const COUNT: &str = "projectile_count";
/// Made 8 px out along its throw (TalentsMarauder#255 L0x115).
const OUT: f32 = 8.;
/// Thrown at least 64 px out (L0x105).
const MIN_REACH: f32 = 64.;
/// Degrees between the grenades of a volley, centred on the aim (L0x106, L0x112).
const FAN: f32 = 12.;
/// Step_0 L0x2d: deltaSpeed × 0.9 at each bounce.
const BOUNCE_SPEED: f32 = 0.9;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let cursor = target(fx.dummy, 0.);
    let aim = point_direction([0., 0.], cursor);
    let reach = cursor[0].hypot(cursor[1]).max(MIN_REACH);
    let grenades = 1 + tree.own(COAST, COUNT) as u32;
    (spawns.iter())
        .flat_map(|spawn| {
            if spawn.object != GRENADE {
                return vec![spawn.clone()];
            }
            (0..grenades)
                .map(|j| {
                    let angle = aim - FAN * (grenades - 1) as f32 / 2. + FAN * j as f32;
                    let (sin, cos) = angle.to_radians().sin_cos();
                    let out = |length: f32| [cos * length, -sin * length];
                    let grenade = thrown(spawn, out(OUT), out(reach));
                    let speed = (grenade.orbit.and_then(|orbit| orbit.breakout))
                        .map_or(0., |breakout| breakout.speed);
                    Spawn {
                        on_end: bounced(&grenade.on_end, speed * BOUNCE_SPEED, angle),
                        ..grenade
                    }
                })
                .collect()
        })
        .collect()
}

/// The grenade's next flights, each a tenth slower, and its shrapnel at their absolute 60 i
/// degrees (Destroy_0), which the sim turns from the throw's `angle`.
fn bounced(ends: &[Spawn], speed: f32, angle: f32) -> Vec<Spawn> {
    (ends.iter())
        .map(|end| match end.object.as_str() {
            GRENADE => Spawn {
                speed,
                on_end: bounced(&end.on_end, speed * BOUNCE_SPEED, angle),
                ..end.clone()
            },
            SHRAPNEL => Spawn {
                turn: end.turn.map(|turn| turn - angle),
                ..end.clone()
            },
            _ => end.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "bouncing_grenade_parity_tests.rs"]
mod parity;
