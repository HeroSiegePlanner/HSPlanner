//! Redneck's Tire Fire (Sep 16 exe, TalentsRedneck case 95): 1 + Mini Tires' 2r Redneck_Tire_obj
//! 8° apart round the aim (L0x189-L0x194) roll at 3 (1 + Increased Stock's 0.2r) px a frame
//! (L0x184) for 2.5 s from 32 px up (Create L0xc-L0xd), hitting each enemy once, 1 + Scaling Up's
//! 0.15r + Monster Truck Tire's 0.75r big, 0.4 of that with Mini Tires (L0x177, L0x185).
//! - Bouncy Tire or Loose Tire: each landing makes an Explosion_Item_obj masked by
//!   Redneck_Tire_Pulse_spr, 0.75 of the tire's size, for 1 + 0.15r + 0.75r of the tire's damage
//!   (Alarm_0 L0x2f, Step L0x25-L0x3d), and throws the tire up again from 4 px at 4 px a frame
//!   (L0x3f-L0x42); Loose Tire makes it fall 2.25 times as fast (Alarm_0 L0x2b-L0x2c). Without
//!   either the tire makes no pulse.
//! - Donuts: the tire circles where it was made, from 8 px out and 1.15 px wider each frame,
//!   turning its speed in degrees a frame and forgetting whom it hit each full turn (Step
//!   L0x5-L0x14).
//! - Oily Tire's puddles carry oilMultiplier 0 (Create L0x20, never set by case 95), so a flame
//!   they light burns for none of the damage; Impact Angle adds damage to wall bounces only.
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Fall, Placement, Spawn};

const STOCK: &str = "increased_stock";
const SCALING: &str = "scaling_up";
const BOUNCY: &str = "bouncy_tire";
const MONSTER: &str = "monster_truck_tire";
const MINI: &str = "mini_tires";
const DONUTS: &str = "donuts";
const LOOSE: &str = "loose_tire";
const PULSE: &str = "Explosion_Item_obj:Pulse";
const PERCENT: f32 = 0.01;
const SPREAD: f32 = 8.;
const MINI_SIZE: f32 = 0.4;
const PULSE_SIZE: f32 = 0.75;
const PULSE_FROM: u32 = 4;
const PULSE_LIFE: u32 = 50;
const BOUNCE_HEIGHT: f32 = 4.;
const BOUNCE_LIFT: f32 = 4.;
const LOOSE_FALL: f32 = 2.25;
const DONUT_RADIUS: f32 = 8.;
const DONUT_SPREAD: f32 = 1.15;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [tire] = spawns else {
        return spawns.to_vec();
    };
    let mini = tree.own(MINI, "projectile_count").round().max(0.) as u32;
    let count = 1 + mini;
    let rolled = Rolled::new(tire, tree, mini > 0);
    let fan = |i: u32| SPREAD * (i as f32 - (count - 1) as f32 / 2.);
    (0..count).map(|i| rolled.tire(fan(i))).collect()
}

/// One use's tire, rolled at `heading` by `tire`.
struct Rolled<'a> {
    tire: &'a Spawn,
    size: f32,
    speed: f32,
    gravity: f32,
    /// What each landing leaves, with Bouncy Tire or Loose Tire.
    pulse: Option<Spawn>,
    donuts: bool,
}

impl<'a> Rolled<'a> {
    fn new(tire: &'a Spawn, tree: &Tree, mini: bool) -> Self {
        let pct = |node, stat| tree.own(node, stat) * PERCENT;
        let size = 1. + pct(SCALING, "projectile_size") + pct(MONSTER, "projectile_size");
        let size = if mini { MINI_SIZE * size } else { size };
        let loose = tree.learned(LOOSE);
        let gravity = tire.fall.map_or(0., |fall| fall.gravity);
        let extra = pct(BOUNCY, "fire_skill_damage") + pct(LOOSE, "fire_skill_damage");
        let pulse = (tree.learned(BOUNCY) || loose).then(|| Spawn {
            object: PULSE.into(),
            scale: Some([PULSE_SIZE * size; 2]),
            active_from: Some(PULSE_FROM),
            life: Some(PULSE_LIFE),
            share: Some(1. + extra),
            ..Spawn::default()
        });
        Self {
            tire,
            size,
            speed: tire.speed * (1. + pct(STOCK, "projectile_speed_pct")),
            gravity: if loose { gravity * LOOSE_FALL } else { gravity },
            pulse,
            donuts: tree.learned(DONUTS),
        }
    }

    fn tire(&self, heading: f32) -> Spawn {
        let tire = self.tire;
        let hops = match &self.pulse {
            Some(pulse) => Some(Box::new(bouncing(pulse, tire.life.unwrap_or(0)))),
            None => tire.hops.clone(),
        };
        let orbit = self.donuts.then_some(Orbit {
            radius: DONUT_RADIUS,
            spread: DONUT_SPREAD,
            speed: self.speed,
            wraps: true,
            ..Orbit::CIRCLE
        });
        Spawn {
            speed: if self.donuts { 0. } else { self.speed },
            layout: vec![Placement {
                frame: tire.frame,
                offset: [0.; 2],
            }],
            heading: Some(heading),
            scale: Some([self.size; 2]),
            fall: (tire.fall).map(|fall| Fall {
                gravity: self.gravity,
                ..fall
            }),
            hops,
            orbit,
            ..tire.clone()
        }
    }
}

/// Bounces from every landing of a tire living `life` frames, each leaving `pulse` and keeping
/// whom the tire hit.
fn bouncing(pulse: &Spawn, life: u32) -> Hops {
    Hops {
        count: life,
        height: BOUNCE_HEIGHT,
        lift: BOUNCE_LIFT,
        lands: vec![vec![pulse.clone()]; life as usize],
        remembers: true,
        ..Hops::default()
    }
}

#[cfg(test)]
#[path = "tire_fire_parity_tests.rs"]
mod parity;
