//! Marksman's Volatile Shot: TalentsMarksman case 46 (Sep 16 exe 0x1462a28c3) fires 1 + Volatile
//! Multishot's r Marksman_Volatile_Shot_obj 8° apart round D, the aim from the player's (x, y + 6)
//! (L0x2e6-L0x2f4): 0.45 big and 8 px out with Volatile Multishot, 2.5 big with Colossal Arrow
//! (L0x2d0, L0x2d6-L0x2d7), 10 px a frame and Far Sight's 10r % faster (L0x2a4, L0x2e2). It is
//! projType 2 (StepDamageParentCheckCollisions L0x62-L0x70): a shot whose centre meets the enemy
//! snaps onto it, stops, and is destroyed 3 frames later; the rest land ~460 px out. Destroy_0
//! (0x148933fa0) makes where it ends Fire in the Hole's [366] Marksman_Turret_Arrow_obj 360/n·i°
//! (L4-L0x19), Artillery's 2 × [367] Marksman_Raining_Arrow_obj (L0x1f-L0x38) and an
//! Explosion_Item_obj 1.85 × explosionRadius big (L0x3f-L0x56); a raining arrow explodes its
//! size, 1.0, big where it lands (Raining_Arrow Destroy_0 0x1488ff030).
//! The cursor sits on the dummy's centre, as the engine counts it; the build's extra
//! projectiles (XPR) are left out.
use super::{around, fan, turret_arrow};
use crate::skill_effects::Orbit;
use crate::skill_mods::Tree;
use crate::skill_mods::armageddon::{DESTROY_DELAY, STOP_REACH};
use crate::skill_mods::jotunn::{along, flight};
use crate::skill_mods::pyro::{self, toward};
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "volatile_shot";
const FAR_SIGHT: &str = "far_sight";
const TACTICS: &str = "explosive_tactics";
const COLOSSAL: &str = "colossal_arrow";
const MULTISHOT: &str = "volatile_multishot";
const HOLE: &str = "fire_in_the_hole";
const ARTILLERY: &str = "artillery";
const PERCENT: f32 = 0.01;
const SHOT: &str = "Marksman_Volatile_Shot_obj";
const FAN: f32 = 8.;
const AIM_FROM: [f32; 2] = [0., 6.];
const SPEED: f32 = 10.;
/// Create_0: yy 12, rising 1.5 a frame against gravity 0.075.
const SHOT_FALL: Fall = Fall {
    height: 12.,
    height_step: 0.,
    z_speed: 1.5,
    gravity: 0.075,
};
const COLOSSAL_SCALE: f32 = 2.5;
const COLOSSAL_RADIUS: f32 = 2.5;
const MULTI_SCALE: f32 = 0.45;
const MULTI_OUT: f32 = 8.;
const BLAST_SCALE: f32 = 1.85;
/// Destroy_0 L0x21-L0x27: row i 64 + 64i px from (host.x, host.y + 6) toward where the shot
/// ends, its two arrows 24 px either side, falling from 280 + 40i.
const RAIN: &str = "Marksman_Raining_Arrow_obj";
const ROW: f32 = 64.;
const ACROSS: [f32; 2] = [-24., 24.];
const RIGHT_ANGLE: f32 = 90.;
const RAIN_STEP: f32 = 40.;
/// Raining_Arrow Create_0: gravity 0.25 from a standstill, pointing down; Destroy_0's
/// Explosion_Item_obj takes its size and its Hit_Blood sprite.
const RAIN_FALL: Fall = Fall {
    height: 280.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.25,
};
const DOWN: f32 = 270.;
const RAIN_BLAST: &str = "Explosion_Item_obj:Marksman_Hit_Blood_spr";
const RAIN_SIZE: f32 = 1.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    Use::new(tree, [fx.dummy, 0.]).shots()
}

/// What case 46 reads from the subtree for every shot of a use.
struct Use<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    speed: f32,
    scale: f32,
    out: f32,
    /// explosionRadius: 1, Explosive Tactics' 15r % and Colossal Arrow's 2.5 more.
    radius: f32,
}

impl<'a> Use<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let colossal = tree.learned(COLOSSAL);
        let multishot = tree.learned(MULTISHOT);
        let scale = match (multishot, colossal) {
            (true, _) => MULTI_SCALE,
            (false, true) => COLOSSAL_SCALE,
            _ => 1.,
        };
        let colossal_radius = if colossal { COLOSSAL_RADIUS } else { 0. };
        Self {
            tree,
            dummy,
            speed: SPEED * (1. + tree.own(FAR_SIGHT, "skill_range") * PERCENT),
            scale,
            out: if multishot { MULTI_OUT } else { 0. },
            radius: 1. + tree.own(TACTICS, "area_of_effect") * PERCENT + colossal_radius,
        }
    }

    fn shots(&self) -> Vec<Spawn> {
        let n = 1 + self.tree.own(MULTISHOT, "projectile_count") as u32;
        let aim = toward(AIM_FROM, self.dummy);
        fan(n, FAN).map(|turn| self.shot(aim + turn)).collect()
    }

    /// A shot heading `heading`: on the dummy it ends with Destroy_0 DESTROY_DELAY frames on.
    fn shot(&self, heading: f32) -> Spawn {
        let start = along([0., 0.], heading, self.out);
        let (end, delay, life) = match self.stop(start, heading) {
            Some(moves) => (self.dummy, DESTROY_DELAY, Some(moves + 1)),
            None => {
                let flown = self.speed * pyro::landing(SHOT_FALL) as f32;
                (along(start, heading, flown), 0, None)
            }
        };
        Spawn {
            object: SHOT.into(),
            layout: vec![Placement {
                frame: 0,
                offset: start,
            }],
            heading: Some(heading),
            speed: self.speed,
            scale: Some([self.scale; 2]),
            fall: Some(SHOT_FALL),
            life,
            on_end: self.burst(end, delay),
            ..Spawn::default()
        }
    }

    /// Moves after which the shot's centre meets the dummy, if it does before it lands.
    fn stop(&self, start: [f32; 2], heading: f32) -> Option<u32> {
        (1..=pyro::landing(SHOT_FALL)).find(|&moves| {
            let [x, y] = along(start, heading, self.speed * moves as f32);
            (x - self.dummy[0]).hypot(y - self.dummy[1]) <= STOP_REACH
        })
    }

    /// What Destroy_0 makes at `at`, `delay` frames after the shot ends.
    fn burst(&self, at: [f32; 2], delay: u32) -> Vec<Spawn> {
        let blast = Spawn {
            orbit: Some(pinned(at, 0.)),
            ..pyro::blast(BLAST_SCALE * self.radius)
        };
        let holes = self.tree.own(HOLE, "projectile_count") as u32;
        let fragments = around(holes).map(|heading| turret_arrow(at, heading));
        let made = std::iter::once(blast).chain(fragments).chain(self.rain(at));
        made.map(|spawn| Spawn {
            frame: delay,
            ..spawn
        })
        .collect()
    }

    /// Artillery's rows toward `at`, each arrow exploding where it lands.
    fn rain(&self, at: [f32; 2]) -> Vec<Spawn> {
        let rows = self.tree.own(ARTILLERY, "projectile_count") as u32;
        let toward_burst = toward(AIM_FROM, at);
        let blast = Spawn {
            object: RAIN_BLAST.into(),
            ..pyro::blast(RAIN_SIZE)
        };
        let arrow = |row: u32, across: f32| {
            let out = along(AIM_FROM, toward_burst, ROW * (row + 1) as f32);
            Spawn {
                object: RAIN.into(),
                ability: true,
                orbit: Some(pinned(along(out, toward_burst - RIGHT_ANGLE, across), DOWN)),
                fall: Some(Fall {
                    height: RAIN_FALL.height + RAIN_STEP * row as f32,
                    ..RAIN_FALL
                }),
                on_end: vec![blast.clone()],
                ..Spawn::default()
            }
        };
        (0..rows)
            .flat_map(|row| ACROSS.map(|across| arrow(row, across)))
            .collect()
    }
}

/// Held at `at`, turned `facing`°.
fn pinned(at: [f32; 2], facing: f32) -> Orbit {
    flight(at, facing, 0., u32::MAX)
}

#[cfg(test)]
#[path = "volatile_shot_parity_tests.rs"]
mod parity;
