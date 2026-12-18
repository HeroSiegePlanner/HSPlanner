//! Samurai's Shadow Step, TalentsSamurai case 143 and skillsBlink (Sep 16 exe). The blink leaves a
//! Samurai_Shadowstep_obj ring on the landing point (skillsBlink L0x44) that forgets whom it hit
//! at each of its [117] pulses, 5 frames apart, and fades 5 frames after the last: Pulsating
//! Shadows' r, and Sonic Boom's r more when its cast roll comes up (case 143 L0x553-L0x554,
//! L0x570-L0x571). Vortex Step sends 12 Samurai_Shadow_Step_Vortex_Shadow_obj out of the ring,
//! 30° apart from 8 px out, with 1 + 0.3r of its damage (L0x6b-L0x75). Their hits carry Daggerstorms'
//! [512] (InheritModifiers), which drops 2r Samurai_Shadow_Step_Daggerstorm_obj where the shadow
//! is, from 320 + 48i px, each stabbing where it lands with 0.3r of the shadow's damage
//! (ProjectileCollision08Samurai L0x1cc-L0x1dc, Daggerstorm Destroy_0). Shadow Ally's clones blink
//! onto the cursor (case 143 L0x59e-L0x59f), the dummy itself, inside their rings' hollow, and
//! Bargain with Demons' blast needs corpses, so neither adds a hit; the dummy, an
//! Attack_Dummy_obj, stays where Vortex Step's pull would take it.
use super::omnislash::{BLAST, BLAST_FROM};
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::pyro;
use crate::skill_sim::{Fall, Placement, Spawn};

const PULSATING: &str = "pulsating_shadows";
const SONIC_BOOM: &str = "sonic_boom";
const VORTEX: &str = "vortex_step";
const DAGGERSTORMS: &str = "daggerstorms";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
/// Frames for the drawn scale to pass maxSize: 0.175 a frame past 0.75.
const PULSE: u32 = 5;
const SHADOW: &str = "Samurai_Shadow_Step_Vortex_Shadow_obj";
const SHADOWS: u32 = 12;
const SHADOW_TURN: f32 = 30.;
const SHADOW_OUT: f32 = 8.;
/// deltaSpeed 5, destroyTimer 2 s, tick_frequency 0.25 s (Create_0).
const SHADOW_SPEED: f32 = 5.;
const SHADOW_LIFE: u32 = 120;
const SHADOW_TICK: f32 = 15.;
const DAGGER: &str = "Samurai_Shadow_Step_Daggerstorm_obj";
const DAGGER_HEIGHT: f32 = 320.;
const DAGGER_STEP: f32 = 48.;
const DAGGER_GRAVITY: f32 = 0.25;
/// image_angle 270: the dagger points down.
const DAGGER_ANGLE: f32 = 270.;
/// The stab's destroyTimer, 0.1 s (Daggerstorm Destroy_0 L0x13).
const STAB_LIFE: u32 = 6;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let chance = tree
        .proc(SONIC_BOOM, COUNT)
        .map_or(0., |(chance, _)| chance);
    rolled(spawns, tree, dice.roll(chance))
}

/// The ring, with Sonic Boom's pulses if its roll came up, and what Vortex Step sends out of it.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, boomed: bool) -> Vec<Spawn> {
    let boom = tree
        .proc(SONIC_BOOM, COUNT)
        .filter(|_| boomed)
        .map_or(0., |(_, pulses)| pulses);
    let pulses = (tree.own(PULSATING, COUNT) + boom).round().max(0.) as u32;
    let ring = |spawn: &Spawn| Spawn {
        deadly: spawn.deadly.map(|deadly| deadly + PULSE * pulses),
        life: spawn.life.map(|life| life + PULSE * pulses),
        ..spawn.clone()
    };
    let share = 1. + tree.own(VORTEX, "arcane_skill_damage") * PERCENT;
    let storm = storm(tree, share);
    let mut out: Vec<Spawn> = spawns.iter().map(ring).collect();
    if tree.learned(VORTEX) {
        out.extend(
            spawns
                .iter()
                .flat_map(|spawn| shadows(spawn, share, &storm)),
        );
    }
    out
}

/// The 12 shadows out of the ring at each of its placements.
fn shadows(ring: &Spawn, share: f32, storm: &[Proc]) -> Vec<Spawn> {
    let shadow = |place: &Placement, i: u32| {
        let heading = SHADOW_TURN * i as f32;
        let [dx, dy] = pyro::lengthdir(SHADOW_OUT, heading);
        Spawn {
            object: SHADOW.into(),
            layout: vec![Placement {
                offset: [place.offset[0] + dx, place.offset[1] + dy],
                ..*place
            }],
            heading: Some(heading),
            speed: SHADOW_SPEED,
            life: Some(SHADOW_LIFE),
            tick: SHADOW_TICK,
            share: Some(share),
            procs: storm.to_vec(),
            ..Spawn::default()
        }
    };
    ring.layout
        .iter()
        .flat_map(|place| (0..SHADOWS).map(move |i| shadow(place, i)))
        .collect()
}

/// Daggerstorms' daggers, dropped on every hit of a shadow dealing `shadow` of the use's hit.
fn storm(tree: &Tree, shadow: f32) -> Vec<Proc> {
    let count = tree.own(DAGGERSTORMS, COUNT).round().max(0.) as u32;
    let share = shadow * tree.own(DAGGERSTORMS, "of_total_damage") * PERCENT;
    (0..count)
        .map(|i| Proc {
            chance: 1.,
            spawn: dagger(i, share),
            pull: None,
            once: false,
        })
        .collect()
}

fn dagger(i: u32, share: f32) -> Spawn {
    let stab = Spawn {
        object: BLAST.into(),
        active_from: Some(BLAST_FROM),
        life: Some(STAB_LIFE),
        share: Some(share),
        ..Spawn::default()
    };
    Spawn {
        object: DAGGER.into(),
        heading: Some(DAGGER_ANGLE),
        ability: true,
        fall: Some(Fall {
            height: DAGGER_HEIGHT + DAGGER_STEP * i as f32,
            height_step: 0.,
            z_speed: 0.,
            gravity: DAGGER_GRAVITY,
        }),
        on_end: vec![stab],
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "shadow_step_parity_tests.rs"]
mod parity;
