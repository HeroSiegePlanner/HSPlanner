//! Illusionist's Temporal Heroes: TalentsIllusionist#325 (Sep 16 exe 0x146730082) summons a
//! Temporal_Viking_obj, Temporal_Marksman_obj and Temporal_Pyromancer_obj by the player. The skill's
//! data holds the Viking's attack, a Viking_Ymirs_Champion_obj axe circling it (3 hits); a use shows
//! one hero's attack, the three in turn: the axe, then the Marksman's arrow and the Pyromancer's fire
//! bolt, SummonAttackScript's attackProj (Create_0: 6 px a frame from 22 px up, zSpeed 1,
//! gravityPower 0.1, gone on its hit).
//! The heroes stand still, the Viking by the dummy, and attack once, 0.25 s in; nodes are
//! not drawn (Augmented Heroics' augment skills, The Four Horsemen's White Mage, The Singularity's
//! Demonspawn): the parity tests pin the engine's rows for them as gaps.
use super::Tree;
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, Fall, Placement, Spawn};

pub(super) const CASTS: u64 = 3;
const SKILL: &str = "temporal_heroes";
const AXE: &str = "Viking_Ymirs_Champion_obj";
const ARROW: &str = "Illusionist_Summon_Arrow_obj";
const BOLT: &str = "Illusionist_Summon_Fire_Bolt_obj";
const MARKSMAN: &str = "Temporal_Marksman_obj";
const PYROMANCER: &str = "Temporal_Pyromancer_obj";
const SPEED: f32 = 6.;
const LOB: Fall = Fall {
    height: 22.,
    height_step: 0.,
    z_speed: 1.,
    gravity: 0.1,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let heroes = spawns.iter().filter(|spawn| spawn.ability).cloned();
    let attack = match tree.cast % CASTS {
        0 => spawns.iter().find(|spawn| spawn.object == AXE).cloned(),
        1 => shot(spawns, MARKSMAN, ARROW),
        _ => shot(spawns, PYROMANCER, BOLT),
    };
    heroes.chain(attack).collect()
}

/// `object` lobbed at the dummy from where `hero` stands, when the Viking's axe would be made.
fn shot(spawns: &[Spawn], hero: &str, object: &str) -> Option<Spawn> {
    let at = |name: &str| {
        spawns
            .iter()
            .find(|spawn| spawn.object == name)?
            .layout
            .first()
    };
    let (from, frame) = (at(hero)?.offset, at(AXE)?.frame);
    let dummy = [skill_sim::skill(SKILL)?.dummy, 0.];
    Some(Spawn {
        object: object.into(),
        layout: vec![Placement {
            frame,
            offset: from,
        }],
        heading: Some(point_direction(from, dummy)),
        speed: SPEED,
        fall: Some(LOB),
        ends_on_contact: true,
        ..Spawn::default()
    })
}

#[cfg(test)]
#[path = "temporal_heroes_parity_tests.rs"]
mod parity;
