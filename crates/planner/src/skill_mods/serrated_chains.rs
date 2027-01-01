//! Marauder's Serrated Chains: TalentsMarauder#263 (Sep 16 exe 0x14662a1a2) puts Aura_Hitbox_spr
//! in projEffect[122] (0x14662e1d4), a disc attackClasses swings round the player
//! (melee::strike), 1.2 wide and 1.5 tall as a melee swing's special sprite, and makes a
//! Marauder_Serrated_Rawest_Damage_obj there (0x14662e455) that grows to the swing's span.
//! Bouncing Chains rolls its odds once a use (cpr_irandom 0x14662b519) into projEffect[1007]: one
//! more hit on the struck enemy.
//! The bounce is drawn as a second swing on the enemy, and Gladiator's Dash's 200 px
//! dash before the swing is not drawn.
use super::{Tree, melee};
use crate::skill_effects::Proc;
use crate::skill_scale::Grow;
use crate::skill_sim::Spawn;

const BOUNCING: &str = "bouncing_chains";
const PERCENT: f32 = 0.01;
/// LoadProjectileSettings: a melee swing's special sprite is 1.2 wide and 1.5 tall.
const SPECIAL_SCALE: [f32; 2] = [1.2, 1.5];
const RING: &str = "Marauder_Serrated_Rawest_Damage_obj";
/// maxScale = 128 × the area scale / 134 (0x14662e501). Create_0 starts it at 0.2, Step_0 grows
/// it 0.1 a frame up to maxScale, then takes 0.1 off its alpha a frame.
const RING_SPAN: f32 = 128. / 134.;
const RING_START: f32 = 0.2;
const RING_STEP: f32 = 0.1;
const RING_FADE: u32 = 10;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let area = 1. + tree.stat("area_of_effect") * PERCENT;
    let size = 1. + tree.mods.size_bonus;
    let swing = Spawn {
        scale: Some(SPECIAL_SCALE.map(|side| side * size)),
        ..melee::strike(1.)
    };
    let bounce = tree
        .proc(BOUNCING, "projectile_bounces")
        .map(|(chance, _)| Proc {
            chance,
            spawn: Spawn {
                at_enemy: true,
                ..swing.clone()
            },
            pull: None,
            once: true,
        });
    let span = RING_SPAN * area;
    let grows = ((span - RING_START) / RING_STEP).ceil().max(0.) as u32;
    spawns
        .iter()
        .map(|spawn| match spawn.object.as_str() {
            RING => Spawn {
                grow: Some(Grow {
                    max: Some(span),
                    ..spawn.grow.unwrap_or_default()
                }),
                life: Some(grows + RING_FADE),
                ..spawn.clone()
            },
            object if object == swing.object => Spawn {
                procs: bounce.clone().into_iter().collect(),
                ..swing.clone()
            },
            _ => spawn.clone(),
        })
        .collect()
}

#[cfg(test)]
#[path = "serrated_chains_parity_tests.rs"]
mod parity;
