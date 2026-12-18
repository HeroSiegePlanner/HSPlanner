//! Viking's Seismic Slam: TalentsViking case 10 (Sep 16 exe 0x1461f0b90) slams the cursor point,
//! 2 big and turned to the aim; Step_0 (0x14b22bcb0) makes the next 0.4 of its width on along its
//! angle once pulseTimer's 0.25 s runs out, pulses − 1 left, and goes.
//! Echoing Slam adds r pulses (L0xd9), each dealing floor(35r % of the hit) more than the last
//! (Alarm_0 L0x22-L0x23, Step_0 L0x20). Seismic Crack makes the slam a crack 7 wide and half its
//! height, 64 px in front of the player (L0xe0-L0xe3, L0x111-L0x112), throwing what it hits 32 up
//! (projEffect[110], L0x101) with buff 47 of the node's damage % (projEffect[139], L0x10f) set off
//! at the landing. Polar Shift leaps the player
//! 180 px along the aim (L0x119-L0x122); the slam rides with it and lands with it, gone 3 frames
//! later before any pulse (Step_0 L0x5-L0xd). Shattered Earth's roll has every slam leave a
//! Viking_Shattered_Earth_obj on each enemy it hits (ProjectileCollision01Viking L0x3c-L0x4b),
//! dealing 1 + 30r % of its hit. Younger Dryas has the first slam's Alarm_0 drop a comet 0.75 of
//! the slam's width on (L0x26-L0x2f), from 320 px at gravity 0.65 (Create_0); it lands in an
//! Explosion_Item_obj and a Viking_Younger_Dryas_Tsunami_obj rolling on along the aim, each
//! dealing 1 + 75r % of the hit (Destroy_0).
use crate::skill_effects::Proc;
use crate::skill_knock::Knock;
use crate::skill_mods::Tree;
use crate::skill_mods::leap::Jump;
use crate::skill_mods::pyro::{self, lengthdir, toward};
use crate::skill_motion::Accel;
use crate::skill_sim::{Fall, Placement, Spawn};

const SKILL: &str = "seismic_slam";
const ECHOING: &str = "echoing_slam";
const CRACK: &str = "seismic_crack";
const POLAR: &str = "polar_shift";
const SHATTERED: &str = "shattered_earth";
const DRYAS: &str = "younger_dryas";
const PHYSICAL: &str = "physical_skill_damage";
const SHATTER: &str = "Viking_Shattered_Earth_obj";
const COMET: &str = "Viking_Younger_Dryas_Comet_obj";
const EXPLOSION: &str = "Explosion_Item_obj";
const TSUNAMI: &str = "Viking_Younger_Dryas_Tsunami_obj";
const PULSES: u32 = 2;
/// pulseTimer 15 frames from frame 1: the next slam comes as the last goes.
const APART: u32 = 16;
/// Viking_Seismic_Slam_Hitbox_spr's width.
const WIDTH: f32 = 69.;
const SCALE: f32 = 2.;
const PULSE_STEP: f32 = 0.4;
const CRACK_WIDE: f32 = 7.;
const CRACK_TALL: f32 = 0.5;
const CRACK_OUT: f32 = 64.;
const CRACK_LIFT: f32 = 32.;
const LEAP_LENGTH: f32 = 180.;
/// Step_0 L0xd: alarm[1] ends the landed slam 3 frames on.
const LEAP_LINGER: u32 = 3;
/// skillsLeap with playerEffect[144] = 16 and [155] = 0.75 (L0x121-L0x122).
const JUMP: Jump = Jump {
    takeoff: 16.,
    rise: 64. + 16.,
    gravity: 0.35 + 0.75,
};
/// destroyTimer 1.5 s.
const SHATTER_LIFE: u32 = 90;
const COMET_AHEAD: f32 = 0.75;
const COMET_HEIGHT: f32 = 320.;
const COMET_GRAVITY: f32 = 0.65;
const EXPLOSION_ACTIVE: u32 = 4;
const EXPLOSION_LIFE: u32 = 24;
const TSUNAMI_TALL: f32 = 0.75;
const TSUNAMI_SPEED: f32 = 4.;
const TSUNAMI_START: f32 = 0.1;
const TSUNAMI_RATE: f32 = 0.05;
/// Viking_Younger_Dryas_Tsunami_spr's 28 frames at 0.3 a frame: Other_7 ends it.
const TSUNAMI_LIFE: u32 = 94;
const PERCENT: f32 = 0.01;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let use_ = Use::of(tree);
    let mut made: Vec<Spawn> = spawns.iter().flat_map(|slam| use_.slams(slam)).collect();
    made.extend(use_.comet());
    if use_.leaps {
        made.push(JUMP.mover(1, [0.; 2], use_.at));
    }
    made
}

/// Where and how one use slams.
struct Use<'a> {
    tree: &'a Tree<'a>,
    aim: f32,
    at: [f32; 2],
    wide: f32,
    leaps: bool,
    first: u32,
    pulses: u32,
    echo: f32,
    knock: Knock,
}

impl<'a> Use<'a> {
    fn of(tree: &'a Tree<'a>) -> Self {
        let cursor = pyro::cursor(SKILL);
        let aim = toward([0., 0.], cursor);
        let crack = tree.learned(CRACK);
        let leaps = tree.learned(POLAR);
        let at = match (leaps, crack) {
            (true, _) => lengthdir(LEAP_LENGTH, aim),
            (false, true) => lengthdir(CRACK_OUT, aim),
            (false, false) => cursor,
        };
        let echoes = tree.own(ECHOING, "projectile_count").round() as u32;
        Use {
            tree,
            aim,
            at,
            wide: if crack { CRACK_WIDE } else { SCALE },
            leaps,
            first: if leaps { JUMP.landing() + 1 } else { 0 },
            pulses: if leaps { 0 } else { PULSES + echoes },
            echo: tree.own(ECHOING, PHYSICAL) * PERCENT,
            knock: Knock {
                lift: if crack { CRACK_LIFT } else { 0. },
                landing: if crack {
                    tree.own(CRACK, PHYSICAL) * PERCENT
                } else {
                    0.
                },
            },
        }
    }

    /// The slam and its pulses, each 0.4 of its width on from the last.
    fn slams(&self, slam: &Spawn) -> Vec<Spawn> {
        let tall = if self.wide > SCALE {
            SCALE * CRACK_TALL
        } else {
            SCALE
        };
        let step = PULSE_STEP * WIDTH * self.wide;
        (0..=self.pulses)
            .map(|k| {
                let share = 1. + self.echo * k as f32;
                let along = lengthdir(step * k as f32, self.aim);
                Spawn {
                    target: false,
                    layout: vec![Placement {
                        frame: self.first + APART * k,
                        offset: [self.at[0] + along[0], self.at[1] + along[1]],
                    }],
                    heading: Some(self.aim),
                    scale: Some([self.wide, tall]),
                    life: if self.leaps {
                        Some(LEAP_LINGER)
                    } else {
                        slam.life
                    },
                    share: Some(share),
                    knock: self.knock,
                    procs: self.shatter(share),
                    ..slam.clone()
                }
            })
            .collect()
    }

    /// Shattered Earth's object on the enemy a slam dealing `share` hits.
    fn shatter(&self, share: f32) -> Vec<Proc> {
        let Some((chance, more)) = self.tree.proc(SHATTERED, PHYSICAL) else {
            return Vec::new();
        };
        vec![Proc {
            chance,
            spawn: Spawn {
                object: SHATTER.into(),
                at_enemy: true,
                life: Some(SHATTER_LIFE),
                share: Some(share * (1. + more * PERCENT)),
                ..Spawn::default()
            },
            pull: None,
            once: false,
        }]
    }

    /// Younger Dryas' comet, made by the first slam's Alarm_0 the frame after it lands.
    fn comet(&self) -> Option<Spawn> {
        let more = self.tree.own(DRYAS, PHYSICAL) * PERCENT;
        if more <= 0. {
            return None;
        }
        let share = Some(1. + more);
        let ahead = lengthdir((COMET_AHEAD * WIDTH * self.wide).floor(), self.aim);
        let blast = Spawn {
            object: EXPLOSION.into(),
            active_from: Some(EXPLOSION_ACTIVE),
            life: Some(EXPLOSION_LIFE),
            share,
            ..Spawn::default()
        };
        let wave = Spawn {
            object: TSUNAMI.into(),
            heading: Some(self.aim),
            scale: Some([1., TSUNAMI_TALL]),
            speed: TSUNAMI_SPEED,
            accel: Some(Accel {
                from: TSUNAMI_START,
                step: TSUNAMI_START,
                rate: TSUNAMI_RATE,
                steer: None,
            }),
            life: Some(TSUNAMI_LIFE),
            share,
            ..Spawn::default()
        };
        Some(Spawn {
            object: COMET.into(),
            ability: true,
            layout: vec![Placement {
                frame: self.first + 1,
                offset: [self.at[0] + ahead[0], self.at[1] + ahead[1]],
            }],
            heading: Some(self.aim),
            fall: Some(Fall {
                height: COMET_HEIGHT,
                gravity: COMET_GRAVITY,
                ..Fall::default()
            }),
            on_end: vec![blast, wave],
            ..Spawn::default()
        })
    }
}

#[cfg(test)]
#[path = "seismic_slam_parity_tests.rs"]
mod parity;
