//! Retiarius Net: a net lobbed onto the cursor, landing as a blast.
use super::Tree;
use super::jotunn::flight;
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, ACTIVATION, Spawn, TARGET_ABOVE};

const SKILL: &str = "retiarius_net";
const NET: &str = "Marauder_Retiarius_Net_obj";

pub(super) fn apply(spawns: &[Spawn], _tree: &Tree) -> Vec<Spawn> {
    lobbed(spawns, SKILL, NET)
}

/// `skill`'s spawns with its `object` thrown onto the cursor.
pub(super) fn lobbed(spawns: &[Spawn], skill: &str, object: &str) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(skill) else {
        return spawns.to_vec();
    };
    let cursor = target(fx.dummy, 0.);
    spawns
        .iter()
        .map(|spawn| {
            if spawn.object == object {
                thrown(spawn, [0., 0.], cursor)
            } else {
                spawn.clone()
            }
        })
        .collect()
}

/// Where a throw lands `beyond` px past the sim's cursor, on the dummy's body 30 px above it.
pub(super) fn target(dummy: f32, beyond: f32) -> [f32; 2] {
    let cursor = [dummy, -TARGET_ABOVE];
    let stretch = 1. + beyond / cursor[0].hypot(cursor[1]);
    cursor.map(|at| at * stretch)
}

/// A lobbed object thrown from `from` onto `target`: Alarm_0 (0x14881a100 for the net) gives
/// Marauder's thrown objects the one speed that lands them there.
pub(super) fn thrown(spawn: &Spawn, from: [f32; 2], target: [f32; 2]) -> Spawn {
    let Some(lob) = spawn.fall else {
        return spawn.clone();
    };
    let falls_from = if spawn.ability { 1 } else { ACTIVATION };
    let reach = (target[0] - from[0]).hypot(target[1] - from[1]);
    let speed = reach / landing(lob, falls_from) as f32;
    Spawn {
        orbit: Some(flight(from, point_direction(from, target), speed, 1)),
        ..spawn.clone()
    }
}

/// The age a lobbed object lands at, falling from age `from`: an ability's first Step, a damage
/// object's Alarm_11.
pub(super) fn landing(lob: skill_sim::Fall, from: u32) -> u32 {
    let (mut height, mut z_speed, mut age) = (lob.height, lob.z_speed, from - 1);
    while height > 0. {
        age += 1;
        z_speed -= lob.gravity;
        height += z_speed;
    }
    age
}

#[cfg(test)]
#[path = "retiarius_net_parity_tests.rs"]
mod parity;
