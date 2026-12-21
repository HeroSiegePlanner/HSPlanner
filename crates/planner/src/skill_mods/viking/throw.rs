//! Viking's Throw: TalentsViking case 13 (Sep 16 exe 0x1461f0b90) makes 1 + Dimensional Pitch's r
//! Viking_Monster_Throw_obj at the player, 18° apart about the aim (L0x2c2-L0x2c5); the first
//! carries the enemy, the rest carry nothing (L0x2c9-L0x2cc). Each falls with gravity 0.35 × (1 +
//! Power Throw's 10 %/r), doubled by Ragesling (L0x28f, L0x2a1), at the deltaSpeed that still
//! lands it as far out (Alarm_1), and each landing makes the Viking_Odins_Fury_spr blast there
//! (Step_0 L0xc-L0x24). Bouncing Around bounces it r times, growing its damage 5 %/r before each
//! landing's blast and starting it again 8 + b px up at 2 + b px a frame for the b bounces it has
//! left (L0x8-L0x9, L0x61-L0x63). Echoing Throw's r pulses make a blast again where it stands
//! 0.15 s on, its damage × (1 + 25 %/r) (Explosion_Item_obj Step_0 L0x38-L0x4f), and Bull's Eye
//! makes a Universal_Damage_Return_obj of 25 %/r of a blast's damage at each enemy it hits (PC01
//! L0x28-L0x2a). Dimensional Pitch's 40 %/r is loaded (L0x296) but never used.
use crate::skill_effects::Proc;
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_sim::{Fall, Spawn};

const DIMENSIONAL: &str = "dimensional_pitch";
const BOUNCING: &str = "bouncing_around";
const ECHOING: &str = "echoing_throw";
const BULLS_EYE: &str = "bulls_eye";
const POWER_THROW: &str = "power_throw";
const RAGESLING: &str = "ragesling";
const COUNT: &str = "projectile_count";
const BOUNCES: &str = "projectile_bounces";
const ARCANE: &str = "arcane_skill_damage";
const HEAVIER: &str = "projectile_speed_pct";
const RETURN: &str = "Universal_Damage_Return_obj";
const PERCENT: f32 = 0.01;
const FAN: f32 = 18.;
const RAGESLING_GRAVITY: f32 = 2.;
const BOUNCE_HEIGHT: f32 = 8.;
const BOUNCE_LIFT: f32 = 2.;
/// Explosion_Item_obj's pulseTimer: 0.15 s.
const PULSE_EVERY: u32 = 9;
/// Universal_Damage_Return_obj: one hit within 0.1 s.
const RETURN_LIFE: u32 = 6;

struct Throw<'a> {
    carrier: &'a Spawn,
    blast: &'a Spawn,
    count: u32,
    speed: f32,
    fall: Fall,
    bounces: u32,
    bounce_growth: f32,
    pulses: u32,
    pulse_growth: f32,
    bulls_eye: f32,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(throw) = spawns.first().and_then(|carrier| Throw::new(carrier, tree)) else {
        return spawns.to_vec();
    };
    (0..throw.count).map(|i| throw.carrier(i)).collect()
}

impl<'a> Throw<'a> {
    fn new(carrier: &'a Spawn, tree: &Tree) -> Option<Self> {
        let fall = carrier.fall?;
        let rage = if tree.learned(RAGESLING) {
            RAGESLING_GRAVITY
        } else {
            1.
        };
        let gravity = fall.gravity * rage * (1. + tree.own(POWER_THROW, HEAVIER) * PERCENT);
        let heavier = Fall { gravity, ..fall };
        Some(Self {
            carrier,
            blast: carrier.on_end.first()?,
            count: 1 + tree.own(DIMENSIONAL, COUNT).round() as u32,
            speed: carrier.speed * flight(&fall) / flight(&heavier),
            fall: heavier,
            bounces: tree.own(BOUNCING, BOUNCES).round() as u32,
            bounce_growth: tree.own(BOUNCING, ARCANE) * PERCENT,
            pulses: tree.own(ECHOING, COUNT).round() as u32,
            pulse_growth: tree.own(ECHOING, ARCANE) * PERCENT,
            bulls_eye: tree.own(BULLS_EYE, ARCANE) * PERCENT,
        })
    }

    /// The `i`-th carrier: only the first carries the enemy, so only its last blast is made on
    /// the dummy.
    fn carrier(&self, i: u32) -> Spawn {
        let carries = i == 0;
        let last = Spawn {
            at_enemy: carries,
            ..self.blast.clone()
        };
        Spawn {
            heading: Some(FAN * (i as f32 + 0.5 - self.count as f32 / 2.)),
            speed: self.speed,
            fall: Some(self.fall),
            hops: self.hops(),
            carries,
            on_end: self.blasts(&last, 1.),
            ..self.carrier.clone()
        }
    }

    fn hops(&self) -> Option<Box<Hops>> {
        let left = || (1..=self.bounces).rev().map(|b| b as f32);
        let lands = self.blasts(self.blast, 1. + self.bounce_growth);
        (self.bounces > 0).then(|| {
            Box::new(Hops {
                count: self.bounces,
                lifts: left().map(|b| BOUNCE_LIFT + b).collect(),
                heights: left().map(|b| BOUNCE_HEIGHT + b).collect(),
                grows: self.bounce_growth,
                lands: vec![lands; self.bounces as usize],
                ..Hops::default()
            })
        })
    }

    /// A blast and Echoing Throw's pulses of it, each with Bull's Eye's return off its hits.
    fn blasts(&self, blast: &Spawn, share: f32) -> Vec<Spawn> {
        let pulse = |k: u32| {
            let share = share * (1. + self.pulse_growth).powi(k as i32);
            Spawn {
                frame: blast.frame + PULSE_EVERY * k,
                share: Some(share),
                procs: self.returns(share),
                ..blast.clone()
            }
        };
        (0..=self.pulses).map(pulse).collect()
    }

    fn returns(&self, share: f32) -> Vec<Proc> {
        let spawn = Spawn {
            object: RETURN.into(),
            at_enemy: true,
            faces: Some(0.),
            life: Some(RETURN_LIFE),
            share: Some(self.bulls_eye * share),
            ..Spawn::default()
        };
        let proc = Proc {
            chance: 1.,
            spawn,
            pull: None,
            once: false,
        };
        (self.bulls_eye > 0.).then_some(proc).into_iter().collect()
    }
}

/// Frames a fall lasts as Alarm_1 works them out: (zSpeed + √(zSpeed² + 2·g·yy)) / g.
fn flight(fall: &Fall) -> f32 {
    let z = fall.z_speed;
    (z + (z * z + 2. * fall.gravity * fall.height).sqrt()) / fall.gravity
}

#[cfg(test)]
#[path = "throw_parity_tests.rs"]
mod parity;
