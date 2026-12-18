//! Shaman's Storm Totem: the totem's Alarm_1 (Sep 16 exe 0x149e30360) shoots 1 + Charged Totem's
//! 2r bolts 16° apart round the line to the nearest enemy, 4 px out. A bolt is a
//! Shaman_Totem_Storm_Projectile_obj, a non-travelling chain that moves onto the nearest enemy on
//! its frame 1 and hits it on frame 2, unless a node swaps it (L0x1d-L0x29, the last learned
//! winning): Lightning Rods' Shaman_Totem_Storm_Rod_obj, 0.85 big, strikes where it stands for its
//! 28-frame animation; Surging Sentry's Shaman_Totem_Storm_Surge_obj is a beam at full length that
//! thins 0.1 a frame; Charged Totem's Shaman_Totem_Storm_Charged_obj flies 3.25 px a frame for
//! 2.5 s. ProjectileCollision13Shaman then works on each bolt's hit where the bolt is: Stormclaw
//! Totem's [681] sends 1 + r Shaman_Stormclaw_obj 12° apart along it at 8 px a frame for 1.25 s,
//! once a bolt (L0xe-L0x28); Surging Sentry's [680] a Stormweaver_Thunder_Shockwave_New_obj of a
//! quarter of the damage, a disc growing from 32 to 128 px at 6 a frame (L0x15e-L0x16c); Storming
//! Bolt's [672] on its 4r % a Shaman_Totem_Storm_Bolt_obj strike for its 14-frame animation
//! (L0x181-L0x18c).
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const CHARGED: &str = "charged_totem";
const RODS: &str = "lightning_rods";
const SURGING: &str = "surging_sentry";
const STORMCLAW: &str = "stormclaw_totem";
const STORMING: &str = "storming_bolt";
const BOLT: &str = "Shaman_Totem_Storm_Projectile_obj:Bolt";
const HIT: &str = "Shaman_Totem_Storm_Projectile_obj:Hit";
const ROD: &str = "Shaman_Totem_Storm_Rod_obj";
const SURGE: &str = "Shaman_Totem_Storm_Surge_obj";
const CHARGED_BOLT: &str = "Shaman_Totem_Storm_Charged_obj";
const CLAW: &str = "Shaman_Stormclaw_obj";
const STRIKE: &str = "Shaman_Totem_Storm_Bolt_obj";
const SHOCKWAVE: &str = "Stormweaver_Thunder_Shockwave_New_obj";
/// The preview's totem stands over the dummy, so it shoots straight down.
const AIM: f32 = -90.;
const FAN: f32 = 16.;
const MUZZLE: f32 = 4.;
const ROD_SCALE: f32 = 0.85;
const ROD_LIFE: u32 = 29;
const SURGE_LIFE: u32 = 10;
const CHARGED_SPEED: f32 = 3.25;
const CHARGED_LIFE: u32 = 150;
const CLAW_FAN: f32 = 12.;
const CLAW_SPEED: f32 = 8.;
const CLAW_LIFE: u32 = 75;
const STRIKE_LIFE: u32 = 15;
const SHOCK_SHARE: f32 = 0.25;
/// 6 px a frame on a 32 px disc, up to 128 px, then a 0.05-a-frame fade.
const SHOCK_GROWTH: f32 = 0.1875;
const SHOCK_MAX: f32 = 4.;
const SHOCK_LIFE: u32 = 36;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Chain,
    Rod,
    Surge,
    Charged,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let charged = tree.own(CHARGED, "projectile_count").round().max(0.) as usize;
    let kind = match () {
        _ if charged > 0 => Kind::Charged,
        _ if tree.learned(SURGING) => Kind::Surge,
        _ if tree.learned(RODS) => Kind::Rod,
        _ => Kind::Chain,
    };
    let count = 1 + charged;
    spawns
        .iter()
        .flat_map(|spawn| match spawn.object.as_str() {
            BOLT if kind == Kind::Chain => vec![spawn.clone(); count],
            BOLT => vec![],
            HIT => (0..count)
                .map(|i| bolt(spawn, kind, fanned(AIM, FAN, i, count), tree))
                .collect(),
            _ => vec![spawn.clone()],
        })
        .collect()
}

/// The `i`-th of `count` directions `apart` degrees apart round `aim`.
fn fanned(aim: f32, apart: f32, i: usize, count: usize) -> f32 {
    aim + apart * (i as f32 - (count as f32 - 1.) / 2.)
}

/// The bolt the totem shoots `heading`, swapped for the node's object; `hit` is the chain's
/// landing on the dummy.
fn bolt(hit: &Spawn, kind: Kind, heading: f32, tree: &Tree) -> Spawn {
    let procs = procs(heading, tree);
    if kind == Kind::Chain {
        return Spawn {
            procs,
            ..hit.clone()
        };
    }
    let (sin, cos) = heading.to_radians().sin_cos();
    let layout = hit
        .layout
        .iter()
        .map(|place| Placement {
            frame: place.frame,
            offset: [MUZZLE * cos, -MUZZLE * sin],
        })
        .collect();
    let shot = Spawn {
        target: true,
        layout,
        heading: Some(heading),
        procs,
        ..Spawn::default()
    };
    match kind {
        Kind::Rod => Spawn {
            object: ROD.into(),
            faces: Some(0.),
            scale: Some([ROD_SCALE; 2]),
            life: Some(ROD_LIFE),
            ..shot
        },
        Kind::Surge => Spawn {
            object: SURGE.into(),
            life: Some(SURGE_LIFE),
            ..shot
        },
        _ => Spawn {
            object: CHARGED_BOLT.into(),
            faces: Some(0.),
            speed: CHARGED_SPEED,
            life: Some(CHARGED_LIFE),
            ..shot
        },
    }
}

/// What ProjectileCollision13Shaman makes where a bolt shot `heading` hits.
fn procs(heading: f32, tree: &Tree) -> Vec<Proc> {
    let claws = tree.own(STORMCLAW, "projectile_count").round().max(0.) as usize;
    let claws = (0..claws).map(|k| Proc {
        once: true,
        ..sure(claw(fanned(heading, CLAW_FAN, k, claws)))
    });
    let shock = tree.learned(SURGING).then(|| sure(shockwave()));
    let strike = tree
        .proc(STORMING, "of_total_damage")
        .map(|(chance, _)| Proc {
            chance,
            ..sure(Spawn {
                object: STRIKE.into(),
                faces: Some(0.),
                life: Some(STRIKE_LIFE),
                ..Spawn::default()
            })
        });
    claws.chain(shock).chain(strike).collect()
}

fn sure(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: false,
    }
}

fn claw(heading: f32) -> Spawn {
    Spawn {
        object: CLAW.into(),
        heading: Some(heading),
        speed: CLAW_SPEED,
        life: Some(CLAW_LIFE),
        ..Spawn::default()
    }
}

/// Surging Sentry's Stormweaver_Thunder_Shockwave_New_obj; Superstorm makes the same object.
pub(crate) fn shockwave() -> Spawn {
    Spawn {
        object: SHOCKWAVE.into(),
        share: Some(SHOCK_SHARE),
        faces: Some(0.),
        grow: Some(Grow {
            step: SHOCK_GROWTH,
            max: Some(SHOCK_MAX),
            ..Grow::default()
        }),
        life: Some(SHOCK_LIFE),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "storm_totem_parity_tests.rs"]
mod parity;
