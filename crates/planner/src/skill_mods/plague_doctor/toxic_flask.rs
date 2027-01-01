//! Plague Doctor's Toxic Flask: TalentsPlagueDoctor case 282 (Sep 16 exe, L0x291-L0x2a4) lobs n =
//! 1 + Toxin Vials' r Plague_Doctor_Toxic_Flask_obj 12° apart from 8 px in front, each at the speed
//! that lands it on the cursor in 34.3 frames (Alarm_0: the distance over the flight). Every landing
//! explodes (Explosion_Item_obj, 1.5 × (1 + One with the Poison's and Flask Flip's 10r %)), rings
//! out Plague Radiator's 2r clouds and Glassblowing Technician's 4r shards from the flask's heading
//! (Step_0 L0x22-L0x46); then the flask bounces 1 + Resistant Crystal's r times, each leg at 0.9 ×
//! the speed, from yy 8 with zSpeed 1 + 1.75 × the bounces left and gravity × 1.1.
//! Apothecary's roll gives every flask a second one aimed 80 px farther (L0x271-L0x2a4); Fake
//! Throw's lobs one more at the player (L0x2be-L0x2d5), zSpeed 12, no bounce and no clouds, its
//! explosion 0.2r bigger.
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_scale::Grow;
use crate::skill_sim::{Fall, Placement, Spawn};

const VIALS: &str = "toxin_vials";
const CRYSTAL: &str = "resistant_crystal";
const AREA: [&str; 2] = ["one_with_the_poison", "flask_flip"];
const RADIATOR: &str = "plague_radiator";
const GLASSBLOWING: &str = "glassblowing_technician";
const APOTHECARY: &str = "apothecary";
const FAKE_THROW: &str = "fake_throw";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
const FAN: f32 = 12.;
const BOUNCES: u32 = 1;
const BOUNCE_HEIGHT: f32 = 8.;
const BOUNCE_LIFT: f32 = 1.75;
const BOUNCE_SPEED: f32 = 0.9;
const BOUNCE_GRAVITY: f32 = 1.1;
const FARTHER: f32 = 80.;
const FAKE_LIFT: f32 = 12.;
/// Plague_Doctor_Toxic_Flask_Cloud_obj Create_0: 1.5 px a frame, scale 0.1 growing 0.05 a frame
/// to 1, re-hitting every 31 frames (tick 30) for destroyTimer 1.25 s, homing as skill_homing says.
const CLOUD: &str = "Plague_Doctor_Toxic_Flask_Cloud_obj:Radiator";
const CLOUD_SPEED: f32 = 1.5;
const CLOUD_SCALE: f32 = 0.1;
const CLOUD_GROW: f32 = 0.05;
const CLOUD_TICK: f32 = 30.;
const CLOUD_LIFE: u32 = 76;
/// Plague_Doctor_Toxic_Flask_Glass_obj Create_0: 8 px a frame, its mask never turned, one hit an
/// enemy (singleHit, projType 0), falling from yy 16 (zSpeed 2, gravity 0.075) for 60 frames, then
/// shrinking 0.05 a frame (Step_0).
const GLASS: &str = "Plague_Doctor_Toxic_Flask_Glass_obj";
const GLASS_SPEED: f32 = 8.;
const GLASS_LIFE: u32 = 60;
const GLASS_FADE: u32 = 20;
const GLASS_SHRINK: f32 = 0.05;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [flask] = spawns else {
        return spawns.to_vec();
    };
    let area = AREA
        .map(|node| tree.own(node, "area_of_effect"))
        .iter()
        .sum::<f32>()
        * PERCENT;
    let landing = [blast(flask, 1. + area, 0.), clouds(tree), shards(tree)].concat();
    let bounces = BOUNCES + tree.own(CRYSTAL, "projectile_bounces").round().max(0.) as u32;
    let landed = |flask: Spawn| Spawn {
        on_end: legs(&flask, &landing, bounces),
        ..flask
    };
    let n = 1 + tree.own(VIALS, "projectile_count").round().max(0.) as u32;
    let mut used: Vec<Spawn> = (0..n).map(|k| landed(aimed(flask, k, n))).collect();
    if let (Some((chance, _)), Some(fall)) = (tree.proc(APOTHECARY, "of_total_damage"), flask.fall)
    {
        let speed = flask.speed + FARTHER / flight(fall);
        let farther = |k: u32| Spawn {
            chance: Some(chance),
            ..landed(Spawn {
                speed,
                ..aimed(flask, k, n)
            })
        };
        used.extend((0..n).map(farther));
    }
    if let (Some((chance, bigger)), Some(fall)) =
        (tree.proc(FAKE_THROW, "area_of_effect"), flask.fall)
    {
        let fall = Fall {
            z_speed: FAKE_LIFT,
            ..fall
        };
        used.push(Spawn {
            chance: Some(chance),
            speed: flask.offset / flight(fall),
            fall: Some(fall),
            on_end: [blast(flask, 1. + area, bigger * PERCENT), shards(tree)].concat(),
            ..flask.clone()
        });
    }
    used
}

/// The `k`-th of `n` flasks of the fan.
fn aimed(flask: &Spawn, k: u32, n: u32) -> Spawn {
    if n == 1 {
        return flask.clone();
    }
    let heading = FAN * (k as f32 + 0.5 - n as f32 / 2.);
    Spawn {
        layout: vec![Placement {
            frame: 0,
            offset: lengthdir(flask.offset, heading),
        }],
        heading: Some(heading),
        ..flask.clone()
    }
}

/// Frames from the lob to the landing: zSpeed up from yy under gravity (Alarm_0 L0x5).
pub(super) fn flight(fall: Fall) -> f32 {
    (fall.z_speed + (fall.z_speed.powi(2) + 2. * fall.gravity * fall.height).sqrt()) / fall.gravity
}

/// The flask's explosions at `times` their scale and `more` bigger.
fn blast(flask: &Spawn, times: f32, more: f32) -> Vec<Spawn> {
    (flask.on_end.iter())
        .map(|end| Spawn {
            scale: end.scale.map(|scale| scale.map(|s| s * times + more)),
            ..end.clone()
        })
        .collect()
}

/// `count` spawns ringed out from the flask's heading.
fn ring(count: u32, made: impl Fn(f32) -> Spawn) -> Vec<Spawn> {
    (0..count)
        .map(|i| made(FULL_TURN * i as f32 / count as f32))
        .collect()
}

fn clouds(tree: &Tree) -> Vec<Spawn> {
    let count = tree.own(RADIATOR, "projectile_count").round().max(0.) as u32;
    ring(count, |turn| Spawn {
        object: CLOUD.into(),
        turn: Some(turn),
        speed: CLOUD_SPEED,
        scale: Some([CLOUD_SCALE; 2]),
        grow: Some(Grow {
            step: CLOUD_GROW,
            max: Some(1.),
            ..Grow::default()
        }),
        tick: CLOUD_TICK,
        life: Some(CLOUD_LIFE),
        ..Spawn::default()
    })
}

fn shards(tree: &Tree) -> Vec<Spawn> {
    let count = tree.own(GLASSBLOWING, "projectile_count").round().max(0.) as u32;
    ring(count, |turn| Spawn {
        object: GLASS.into(),
        turn: Some(turn),
        faces: Some(0.),
        speed: GLASS_SPEED,
        life: Some(GLASS_LIFE),
        fade: GLASS_FADE,
        shrink: GLASS_SHRINK,
        ..Spawn::default()
    })
}

/// What a landing leaves: its explosion, clouds and shards and, while bounces are left, the next
/// leg.
fn legs(leg: &Spawn, landing: &[Spawn], left: u32) -> Vec<Spawn> {
    let mut ends = landing.to_vec();
    if left == 0 {
        return ends;
    }
    let fall = leg.fall.map(|fall| Fall {
        height: BOUNCE_HEIGHT,
        z_speed: 1. + BOUNCE_LIFT * left as f32,
        gravity: fall.gravity * BOUNCE_GRAVITY,
        ..fall
    });
    let next = Spawn {
        layout: Vec::new(),
        offset: 0.,
        speed: leg.speed * BOUNCE_SPEED,
        fall,
        ..leg.clone()
    };
    ends.push(Spawn {
        on_end: legs(&next, landing, left - 1),
        ..next
    });
    ends
}

#[cfg(test)]
#[path = "toxic_flask_parity_tests.rs"]
mod parity;
