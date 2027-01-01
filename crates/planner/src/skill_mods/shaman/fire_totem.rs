//! Shaman's Fire Totem: the totem's Alarm_1 (Sep 16 exe 0x149e1d640) shoots 1 + Arcfire's r
//! fireballs, the r coming on its 7r % roll, 10° apart round the way to the nearest enemy and 8 px
//! out. Each Shaman_Totem_Fire_Projectile_obj is 1 + projectileSize big (Burning Radius' and
//! Paralyzing Napalm's 20r % each) and its Step_0 widens it by a quarter. Firestorm Totems spreads
//! them evenly round the totem instead, each spiralling out from 8 px round where it was made, 10°
//! and 0.75 px a frame for 2 s (Projectile Alarm_1 L0x21-L0x24, Step_0 L0x5-L0xc); Homing Flames'
//! fireball faces the nearest enemy 32 to 280 px off from 0.25 s on (Step_0 L0xe-L0x24). Light the
//! Soil's 3r % roll on a hit leaves a Shaman_Totem_Fire_Light_Soil_obj under the enemy for 3 s that
//! hits every 0.5 s for 0.35r of the hit (ProjectileCollision13Shaman [673]); Flamescarred
//! Sentry's Shaman_Totem_Fire_Flame_Sentry_obj burns round the totem every 0.5 s for 0.1r of it
//! (Alarm_2 L0x1e-L0x25).
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "fire_totem";
const TOTEM: &str = "Shaman_Totem_Fire_obj";
const FIREBALL: &str = "Shaman_Totem_Fire_Projectile_obj";
const HOMING_FIREBALL: &str = "Shaman_Totem_Fire_Projectile_obj:Homing";
const SOIL: &str = "Shaman_Totem_Fire_Light_Soil_obj";
const SENTRY: &str = "Shaman_Totem_Fire_Flame_Sentry_obj";
const SIZES: [&str; 2] = ["burning_radius", "paralyzing_napalm"];
const ARCFIRE: &str = "arcfire";
const FIRESTORM: &str = "firestorm_totems";
const HOMING: &str = "homing_flames";
const LIGHT_THE_SOIL: &str = "light_the_soil";
const FLAMESCARRED: &str = "flamescarred_sentry";
const PERCENT: f32 = 0.01;
const WIDENED: f32 = 0.25;
/// The way to the dummy from the totem standing over it.
const AIM: f32 = -90.;
const FAN: f32 = 10.;
const MUZZLE: f32 = 8.;
const FULL_TURN: f32 = 360.;
const SPIRAL: Orbit = Orbit {
    radius: 8.,
    speed: 10.,
    spread: 0.75,
    turns: true,
    face: 90.,
    ..Orbit::CIRCLE
};
const FIRESTORM_LIFE: u32 = 120;
const SOIL_LIFE: u32 = 180;
const SOIL_START: f32 = 0.05;
const SOIL_GROWTH: f32 = 0.075;
const TICK: f32 = 30.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let chance = tree
        .proc(ARCFIRE, "projectile_count")
        .map_or(0., |(chance, _)| chance);
    shot(spawns, tree, Dice::of_cast(tree.cast).roll(chance))
}

/// The totem's shot, Arcfire's roll having come up or not.
pub(super) fn shot(spawns: &[Spawn], tree: &Tree, arcs: bool) -> Vec<Spawn> {
    let size = 1.
        + SIZES
            .iter()
            .map(|node| tree.own(node, "projectile_size"))
            .sum::<f32>()
            * PERCENT;
    let extra = arcs.then(|| tree.proc(ARCFIRE, "projectile_count"));
    let count = 1 + extra
        .flatten()
        .map_or(0, |(_, more)| more.round().max(0.) as usize);
    let made = spawns.iter().flat_map(|spawn| match spawn.object.as_str() {
        FIREBALL => {
            let fireball = Spawn {
                scale: Some([size + WIDENED, size]),
                procs: procs(tree),
                ..spawn.clone()
            };
            (0..count)
                .map(|i| fired(&fireball, i, count, tree))
                .collect()
        }
        _ => vec![spawn.clone()],
    });
    made.chain(sentry(spawns, tree)).collect()
}

/// The `i`-th of `count` fireballs the totem shoots.
fn fired(fireball: &Spawn, i: usize, count: usize, tree: &Tree) -> Spawn {
    let aim = fireball.heading.unwrap_or(AIM);
    let firestorm = tree.learned(FIRESTORM);
    let heading = match () {
        _ if count == 1 => aim,
        _ if firestorm => FULL_TURN * i as f32 / count as f32,
        _ => aim + FAN * (i as f32 - (count as f32 - 1.) / 2.),
    };
    let (sin, cos) = heading.to_radians().sin_cos();
    let layout: Vec<Placement> = (fireball.layout.iter())
        .map(|place| Placement {
            frame: place.frame,
            offset: [
                place.offset[0] + MUZZLE * cos,
                place.offset[1] - MUZZLE * sin,
            ],
        })
        .collect();
    let shot = Spawn {
        layout,
        heading: Some(heading),
        ..fireball.clone()
    };
    if firestorm {
        return spiral(shot);
    }
    if tree.learned(HOMING) {
        return Spawn {
            object: HOMING_FIREBALL.into(),
            ..shot
        };
    }
    shot
}

/// A Firestorm fireball circling out round where it was made.
fn spiral(shot: Spawn) -> Spawn {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let route = (shot.layout.first())
        .map(|place| [dummy + place.offset[0], place.offset[1] - TARGET_ABOVE])
        .into_iter()
        .collect();
    Spawn {
        orbit: Some(SPIRAL),
        route,
        life: Some(FIRESTORM_LIFE),
        ..shot
    }
}

/// Light the Soil's burning ground under the enemy a fireball hits.
fn procs(tree: &Tree) -> Vec<Proc> {
    let soil = |(chance, share): (f32, f32)| Proc {
        chance,
        spawn: Spawn {
            object: SOIL.into(),
            at_enemy: true,
            scale: Some([SOIL_START; 2]),
            grow: Some(Grow {
                step: SOIL_GROWTH,
                max: Some(1.),
                ..Grow::default()
            }),
            life: Some(SOIL_LIFE),
            tick: TICK,
            share: Some(share * PERCENT),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    };
    tree.proc(LIGHT_THE_SOIL, "of_total_damage")
        .map(soil)
        .into_iter()
        .collect()
}

/// Flamescarred Sentry's burning round the totem while it stands.
fn sentry(spawns: &[Spawn], tree: &Tree) -> Option<Spawn> {
    let share = tree.own(FLAMESCARRED, "splash_of_total_damage") * PERCENT;
    let totem = spawns.iter().find(|spawn| spawn.object == TOTEM)?;
    (share > 0.).then(|| Spawn {
        object: SENTRY.into(),
        target: true,
        frame: totem.frame,
        life: totem.life.map(|life| life + totem.fade),
        tick: TICK,
        share: Some(share),
        ..Spawn::default()
    })
}

#[cfg(test)]
#[path = "fire_totem_parity_tests.rs"]
mod parity;
