//! Samurai's Smoke Bomb: TalentsSamurai case 131 lobs one Samurai_Smoke_Bomb_Projectile_obj onto
//! the cursor, and where it lands it leaves the cloud that hits every 60 frames for 3.5 s. Stealth
//! Zone lobs 8 instead, 45° apart from 0° whatever the aim, 180 px out, and leaves one more cloud
//! on the player (L0x1c0-L0x1f3). Preparation's roll, once a use, bounces each bomb once where it
//! lands, 8 px up at zSpeed 4 with 0.65 of its speed, for a second cloud (Step_0 L0x27-L0x2d).
//! Smoke Trail lobs nothing: its Samurai_Smoke_Bomb_Trail_Controller_obj leaves 15 plain clouds
//! where the player stands, 10 frames apart (L0x1b2-L0x1be, the controller's Step_0). Thick Clouds
//! scales the lobbed clouds by 1 + its area (explosionAOE, L0x1a6) and Key to Precision the
//! gravity by 1 + its speed (L0x1a5), so the bombs land sooner on the same spot.
use crate::skill_effects::Dice;
use crate::skill_homing::point_direction;
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_mods::retiarius_net::{landing, target};
use crate::skill_sim::{self, ACTIVATION, Fall, Placement, Spawn};

const SKILL: &str = "smoke_bomb";
const BOMB: &str = "Samurai_Smoke_Bomb_Projectile_obj";
const TRAIL_CLOUD: &str = "Samurai_Smoke_Bomb_obj";
const PREPARATION: &str = "preparation";
const STEALTH_ZONE: &str = "stealth_zone";
const SMOKE_TRAIL: &str = "smoke_trail";
const THICK_CLOUDS: &str = "thick_clouds";
const KEY_TO_PRECISION: &str = "key_to_precision";
const PERCENT: f32 = 0.01;
const STEALTH_BOMBS: u32 = 8;
const STEALTH_REACH: f32 = 180.;
const BOUNCE_HEIGHT: f32 = 8.;
const BOUNCE_LIFT: f32 = 4.;
const BOUNCE_KEEPS: f32 = 0.65;
const TRAIL_CLOUDS: u32 = 15;
/// skillTimer is 0.15 s, counted down to 0 before the next cloud.
const TRAIL_EVERY: u32 = 10;
/// The controller's first Step, the frame after the use.
const TRAIL_FIRST: u32 = 1;
const AT_PLAYER: Placement = Placement {
    frame: 0,
    offset: [0., 0.],
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let chance = tree
        .proc(PREPARATION, "of_total_damage")
        .map_or(0., |(chance, _)| chance);
    rolled(spawns, tree, dice.roll(chance))
}

/// The use's bombs and clouds, each bomb bouncing once if `bounces`.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, bounces: bool) -> Vec<Spawn> {
    let bomb = spawns.iter().find(|spawn| spawn.object == BOMB);
    let (Some(fx), Some(bomb)) = (skill_sim::skill(SKILL), bomb) else {
        return spawns.to_vec();
    };
    if tree.learned(SMOKE_TRAIL) {
        return bomb.on_end.iter().map(trail).collect();
    }
    let area = 1. + tree.own(THICK_CLOUDS, "area_of_effect") * PERCENT;
    let wide = |cloud: &Spawn| Spawn {
        scale: cloud.scale.map(|scale| scale.map(|s| s * area)),
        ..cloud.clone()
    };
    let clouds: Vec<Spawn> = bomb.on_end.iter().map(wide).collect();
    let quick = 1. + tree.own(KEY_TO_PRECISION, "projectile_speed_pct") * PERCENT;
    let lobbed = Spawn {
        fall: (bomb.fall).map(|fall| Fall {
            gravity: fall.gravity * quick,
            ..fall
        }),
        hops: bounces.then(|| bounce(&clouds)),
        on_end: clouds.clone(),
        ..bomb.clone()
    };
    if !tree.learned(STEALTH_ZONE) {
        let cursor = target(fx.dummy, 0.);
        let heading = point_direction([0., 0.], cursor);
        return vec![throw(&lobbed, heading, cursor[0].hypot(cursor[1]))];
    }
    let step = 360. / STEALTH_BOMBS as f32;
    let ring = (0..STEALTH_BOMBS).map(|i| throw(&lobbed, step * i as f32, STEALTH_REACH));
    ring.chain(clouds).collect()
}

/// `bomb` lobbed `reach` px along `heading`: Alarm_0 gives it the one speed that lands it there.
fn throw(bomb: &Spawn, heading: f32, reach: f32) -> Spawn {
    let from = if bomb.ability { 1 } else { ACTIVATION };
    let frames = bomb.fall.map_or(1, |fall| landing(fall, from));
    Spawn {
        layout: vec![AT_PLAYER],
        heading: Some(heading),
        speed: reach / frames as f32,
        orbit: None,
        ..bomb.clone()
    }
}

/// Preparation's bounce, leaving a cloud where it lands.
fn bounce(clouds: &[Spawn]) -> Box<Hops> {
    Box::new(Hops {
        count: 1,
        height: BOUNCE_HEIGHT,
        lift: BOUNCE_LIFT,
        keeps: Some(BOUNCE_KEEPS),
        lands: vec![clouds.to_vec()],
        ..Hops::default()
    })
}

/// Smoke Trail's clouds: the plain cloud at Create's size where the player stands.
fn trail(cloud: &Spawn) -> Spawn {
    let at = |i| Placement {
        frame: TRAIL_FIRST + TRAIL_EVERY * i,
        offset: [0., 0.],
    };
    Spawn {
        object: TRAIL_CLOUD.into(),
        scale: None,
        layout: (0..TRAIL_CLOUDS).map(at).collect(),
        ..cloud.clone()
    }
}

#[cfg(test)]
#[path = "smoke_bomb_parity_tests.rs"]
mod parity;
