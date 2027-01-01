//! Prophet's Summon Ent: a Prophet_Ent_obj attacks within 24 px every 1.1 s, a Hitbox_Summon_obj
//! 8 px toward its target once its attack reaches attack_frame. Each attack runs
//! SummonAttackScript (Sep 16 exe), whose rolls make more where the ent stands. Flaming Branch's
//! 12r % (L0x2b4-L0x2cb) leaves a Prophet_Ent_Fiery_Pulse_obj on the ent, 2 big, singleHit and
//! deadly for 15 of its 16 frames, at (1 + 30r %) of the attack's damage. Throwing Branches' r %
//! (L0x2cf-L0x2d1) casts Thorned Branch (talent 421) from the ent along the attack: one branch
//! 12 px in front of it, at the engine's ratio of a branch's hit to an ent's; the cast takes the
//! player's Thorned Branch nodes, which the ent's preview does not read.
use crate::skill_centre::Drift;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{self, lengthdir};
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "summon_ent";
const FLAMING: &str = "flaming_branch";
const THROWING: &str = "throwing_branches";
const BRANCH_SKILL: &str = "thorned_branch";
const PULSE: &str = "Prophet_Ent_Fiery_Pulse_obj";
const PERCENT: f32 = 0.01;
const PULSE_SIZE: f32 = 2.;
const PULSE_LIFE: u32 = 16;
const PULSE_DEADLY: u32 = 15;
const ACTIVE: u32 = 2;
/// d5 of Thorned Branch over an ent's hit at rank 20 (15L / 9L), as the engine's row takes it.
const BRANCH_RATIO: f32 = 15. / 9.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [ent, attack] = spawns else {
        return spawns.to_vec();
    };
    let (Some(stand), Some(bite)) = (ent.layout.first(), attack.layout.first()) else {
        return spawns.to_vec();
    };
    let pulse = tree
        .proc(FLAMING, "poison_skill_damage")
        .map(|(chance, damage)| Spawn {
            object: PULSE.into(),
            chance: Some(chance),
            target: true,
            layout: vec![Placement {
                frame: bite.frame,
                offset: stand.offset,
            }],
            scale: Some([PULSE_SIZE; 2]),
            active_from: Some(ACTIVE),
            life: Some(PULSE_LIFE),
            deadly: Some(PULSE_DEADLY),
            share: Some(1. + damage * PERCENT),
            ..Spawn::default()
        });
    let cursor = pyro::cursor(SKILL);
    let from = [cursor[0] + stand.offset[0], cursor[1] + stand.offset[1]];
    let along = attack.heading.unwrap_or(0.);
    let branch = tree
        .proc(THROWING, "")
        .and_then(|(chance, _)| thrown(from, along, bite.frame, chance));
    spawns.iter().cloned().chain(pulse).chain(branch).collect()
}

/// Thorned Branch's own branch, cast at `frame` from `from` along `along`.
fn thrown(from: [f32; 2], along: f32, frame: u32, chance: f32) -> Option<Spawn> {
    let base = crate::skill_sim::skill(BRANCH_SKILL)?.spawn.first()?;
    let orbit = base.orbit?;
    let drift = orbit.drift?;
    let front = lengthdir(drift.from[0], along);
    Some(Spawn {
        frame,
        chance: Some(chance),
        share: Some(BRANCH_RATIO),
        orbit: Some(Orbit {
            drift: Some(Drift {
                from: [from[0] + front[0], from[1] + front[1]],
                step: lengthdir(drift.step[0], along),
            }),
            ..orbit
        }),
        ..base.clone()
    })
}

#[cfg(test)]
#[path = "summon_ent_parity_tests.rs"]
mod parity;
