//! Nomad's Eye of Ra: TalentsNomad case 85 (Sep 16 exe) swings the weapon (melee::strike). God of
//! Gods puts Aura_Hitbox_spr in projEffect[122] (L0x56c-L0x56d), a disc round the player 1.2 wide
//! and 1.5 tall as a melee swing's special sprite, and its area in [130], which
//! LoadProjectileMeleeSettings adds to the swing's size. The swing's hit runs
//! hitboxCollisionEyeOfRa on the enemy: Pillar of Light's [427] makes a pillar on it, Orbiting the
//! Sun's [428] orbs circling the player, and only with neither an Eye_of_Ra_obj sits on it, whose
//! Destroy, with Lightbringer's [429], leaves a controller sending floor(18 (1 + [430])) beams
//! round the enemy.
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_mods::jotunn::damage_life;
use crate::skill_mods::pyro::{self, sure};
use crate::skill_mods::{Tree, melee};
use crate::skill_orbit::Sway;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "eye_of_ra";
const GOD: &str = "god_of_gods";
const PILLAR_NODE: &str = "pillar_of_light";
const ORBS_NODE: &str = "orbiting_the_sun";
const LIGHT_NODE: &str = "lightbringer";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// LoadProjectileSettings: a melee swing's special sprite is 1.2 wide and 1.5 tall.
const SPECIAL_SCALE: [f32; 2] = [1.2, 1.5];
const DISC: &str = "Projectile_Player_obj:Aura_Hitbox_spr";
/// hitboxCollisionEyeOfRa L0x21-L0x2f: a pillar on the enemy, its way the one from the player's
/// (x, y + 6) to it, numb [427]. Create_0: 1.25 big, singleHit; Alarm_1 makes it deadly a Step
/// on and sets image_index 0; Step_0 makes the next 48 × 1.25 px on once image_index reaches 3
/// (9 Steps at 25 fps); Other_7 ends it with its 12 frames.
const PILLAR: &str = "Nomad_Eye_of_Ra_Pillar_obj";
const BELOW: f32 = 6.;
const PILLAR_STEP: f32 = 60.;
const PILLAR_NEXT: u32 = 9;
const PILLAR_LIFE: u32 = 30;
/// L0x34-L0x46: [428] Nomad_Eye_of_Ra_Orbiting_obj made on the enemy, orbitAngle 360/n° apart.
/// Orbit_Parent_obj Step_0 checks for hits before it turns them 5° round the player's
/// (x, y + 6) at orbitRadius, which their own Step_0 then sways 1 px between 64 and 104; they
/// forget whom they hit as the angle passes 360°, read a Step late; destroyTimer 3 s.
const ORB: &str = "Nomad_Eye_of_Ra_Orbiting_obj";
const ORB_SPEED: f32 = 5.;
const ORB_RADIUS: f32 = 64.;
const ORB_SWAY: Sway = Sway {
    low: 64.,
    high: 104.,
    step: 1.,
};
const ORB_FROM: u32 = 2;
const ORB_TIMER: f64 = 180.;
/// L0xa-L0x1d: Eye_of_Ra_obj on the enemy, a Chain_Lightning_Parent_obj without projTravel: it
/// hits it once from frame 2 and, with no other enemy to jump to, is gone at its first jump.
const CHAIN: &str = "Eye_of_Ra_obj";
const CHAIN_LIFE: u32 = 13;
/// Lightbringer_Controller Step_0: a Nomad_Eye_of_Ra_Lightbringer_obj 8 + irandom(64) px out at
/// irandom(360)° once skillTimer is out, which then waits 0.075 s (6 Steps). The beam is 1.25
/// big and singleHit; Other_7 ends it with its 12 frames at 25 fps.
const BEAMS: f64 = 18.;
const BEAM: &str = "Nomad_Eye_of_Ra_Lightbringer_obj";
const BEAM_NEAR: f32 = 8.;
const BEAM_SPREAD: u32 = 64;
const BEAM_EVERY: u32 = 6;
const BEAM_LIFE: u32 = 30;
/// Made by a hit in its creator's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// Uses replayed, each rolling its own beams' spots before the chain exists.
pub(super) const CASTS: u64 = 8;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let beams = rolled(beams(tree), &mut Dice::of_cast(tree.cast));
    cast(tree, [fx.dummy, 0.], &beams)
}

/// Where a beam lands: px out of the enemy and the way, in degrees.
struct Beam {
    out: f32,
    heading: f32,
}

/// Lightbringer's beams after a chain, none unlearned.
fn beams(tree: &Tree) -> u32 {
    if !tree.learned(LIGHT_NODE) {
        return 0;
    }
    let longer = f64::from(tree.own(LIGHT_NODE, "skill_duration")) / 100.;
    (BEAMS * (1. + longer)).floor() as u32
}

/// `n` beams' spots on the cast's dice.
fn rolled(n: u32, dice: &mut Dice) -> Vec<Beam> {
    let beam = |_| Beam {
        out: BEAM_NEAR + pyro::irandom(dice, BEAM_SPREAD),
        heading: pyro::irandom(dice, FULL_TURN as u32),
    };
    (0..n).map(beam).collect()
}

/// The swing and what its hit makes on the enemy at `dummy`; `beams` follow the chain.
fn cast(tree: &Tree, dummy: [f32; 2], beams: &[Beam]) -> Vec<Spawn> {
    let made = if tree.learned(PILLAR_NODE) || tree.learned(ORBS_NODE) {
        pillars(tree, dummy).chain(orbs(tree)).collect()
    } else {
        vec![sure(chain(beams))]
    };
    vec![Spawn {
        procs: made,
        ..swing(tree)
    }]
}

/// The swing, God of Gods' disc round the player with its area added to the size.
fn swing(tree: &Tree) -> Spawn {
    let size = 1. + tree.mods.size_bonus;
    if !tree.learned(GOD) {
        return melee::strike(size);
    }
    let size = size + tree.own(GOD, "area_of_effect") * PERCENT;
    Spawn {
        object: DISC.into(),
        scale: Some(SPECIAL_SCALE.map(|side| side * size)),
        ..melee::strike(1.)
    }
}

/// Pillar of Light's pillar on the enemy and the numb after it, each a step further on.
fn pillars(tree: &Tree, dummy: [f32; 2]) -> impl Iterator<Item = Proc> {
    let count = if tree.learned(PILLAR_NODE) {
        tree.own(PILLAR_NODE, "projectile_count").round() as u32 + 1
    } else {
        0
    };
    let heading = pyro::toward([0., BELOW], dummy);
    (0..count).map(move |k| {
        sure(Spawn {
            object: PILLAR.into(),
            frame: PILLAR_NEXT * k,
            at_enemy: true,
            heading: Some(heading),
            offset: PILLAR_STEP * k as f32,
            active_from: Some(STEP_MADE),
            life: Some(PILLAR_LIFE),
            ..Spawn::default()
        })
    })
}

/// Orbiting the Sun's orbs, made on the enemy and circling the player.
fn orbs(tree: &Tree) -> impl Iterator<Item = Proc> {
    let count = tree.own(ORBS_NODE, "projectile_count").round() as u32;
    let stretch = f64::from(tree.mods.duration_pct) / 100.;
    let life = damage_life(ORB_TIMER, stretch) - STEP_MADE;
    (0..count).map(move |i| {
        sure(Spawn {
            object: ORB.into(),
            at_enemy: true,
            orbit: Some(Orbit {
                radius: ORB_RADIUS - (ORB_FROM - 1) as f32 * ORB_SWAY.step,
                speed: ORB_SPEED,
                below: BELOW,
                from: ORB_FROM,
                at: FULL_TURN * i as f32 / count as f32,
                wraps: true,
                late: true,
                sway: Some(ORB_SWAY),
                ..Orbit::CIRCLE
            }),
            active_from: Some(STEP_MADE),
            life: Some(life),
            ..Spawn::default()
        })
    })
}

/// The chain on the enemy and the beams its controller sends round it once the chain is gone.
fn chain(beams: &[Beam]) -> Spawn {
    let beam = |(k, beam): (usize, &Beam)| Spawn {
        object: BEAM.into(),
        frame: BEAM_EVERY * k as u32,
        heading: Some(beam.heading),
        offset: beam.out,
        active_from: Some(STEP_MADE),
        life: Some(BEAM_LIFE),
        ..Spawn::default()
    };
    Spawn {
        object: CHAIN.into(),
        at_enemy: true,
        life: Some(CHAIN_LIFE),
        on_end: beams.iter().enumerate().map(beam).collect(),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "eye_of_ra_parity_tests.rs"]
mod parity;
