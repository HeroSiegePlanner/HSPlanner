//! The Big Boom: a bomb lobbed onto the cursor, blowing up where it lands into six shreds.
use super::Tree;
use super::retiarius_net::{lobbed, target};
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "the_big_boom";
const BOMB: &str = "Marauder_The_Big_Boom_obj";

pub(super) fn apply(spawns: &[Spawn], _tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let throw = point_direction([0., 0.], target(fx.dummy, 0.));
    (lobbed(spawns, SKILL, BOMB).iter())
        .map(|spawn| {
            if spawn.object == BOMB {
                Spawn {
                    on_end: spawn
                        .on_end
                        .iter()
                        .map(|end| unturned(end, throw))
                        .collect(),
                    ..spawn.clone()
                }
            } else {
                spawn.clone()
            }
        })
        .collect()
}

/// A shred flying its absolute 60 i degrees (Destroy_0), which the sim turns from the throw.
fn unturned(end: &Spawn, throw: f32) -> Spawn {
    Spawn {
        turn: end.turn.map(|turn| turn - throw),
        ..end.clone()
    }
}

#[cfg(test)]
#[path = "the_big_boom_parity_tests.rs"]
mod parity;
