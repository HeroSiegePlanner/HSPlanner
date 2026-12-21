//! Redneck's Chainsaw Massacre (Sep 16 exe, TalentsRedneck case 103, L0x329-L0x3c5): skillsCharge
//! runs the player for [11] = 300 Steps from [12] = 2 px a Step up to [13] = 5, turned toward the
//! cursor by at most [23] = 8° a Step, easing 0.035 a Step down to 4 (L0x2a-L0x3d), through the
//! dummy (L0x10c). It hits only through what it makes, each following the player:
//! - every 21 × (1 − [451]) Steps after the last (L0x12f-L0x151) a Viking_Whirlwind_obj [71] =
//!   1.5 big (Step_0 L0x15-L0x1f: turning −22° a Step after its hit check, gone on its 17th Step);
//! - on its last Step a Redneck_Chainsaw_Massacre_Hit_obj 14 px under it (L0x574-L0x586), 1.5 big
//!   growing 0.1 a Step to [71] × 2 then shrinking 0.2 a Step, hitting once, with damage
//!   × (1 + [449]).
//!
//! The nodes:
//! - Saw Through The Woods: [71] = 1.5 × (1 + 0.15r) (L0x341, L0x367).
//! - Final Stand: [449] = r (L0x257, L0x57e).
//! - Optimal Working Hours: the time × 0.5 (L0x34c-L0x34e); Charge_Controller_obj multiplies its
//!   damage by 1 + 0.15r every 60 Steps ([450]), which whirls and rings made later carry.
//! - Overtime and Calling In Sick: the time × (1 + 0.15r − 0.1r) (L0x343, L0x344, L0x368).
//! - Logging Machine: [12] and [13] × (1 + 0.08r) (L0x348, L0x369, L0x36a), [451] = 0.08r.
//! - Logger's Lil Helpers: r Redneck_Chainsaw_Massacre_Helper_obj (L0x37a-L0x38d) circling the
//!   player 32 × (1 + i) px out at 8 × (1 + i)° a Step from 360 / r × i°, spinning as fast, 0.1 big
//!   growing 0.01 a Step to 1, gone with the charge's time and forgetting whom they hit each time
//!   their turn passes 360° (Step_0 L0xf-L0x11), with the skill's damage.
//! - Raging Sawblades: [452] = 90 × (1 − 0.15r) (L0x357, L0x358); a ring like the last one each
//!   time [453], counting down from it, runs out (skillsCharge L0x248-L0x261).
//! - Standstill Focus: [12] = [13] = 0 (L0x35b-L0x35e), so the player creeps one px a Step.
//! - Woodcutter's Expertise: [455] holds [23] at 15 (L0x361-L0x363, skillsCharge L0x2a-L0x3d).
//! - Wielding The Saw, Sawing Execution, Critical Wounding and Resilient Sustain change damage,
//!   execution, bleeding or leech, not the hits on the dummy.
use crate::skill_mods::Tree;
use crate::skill_mods::charge;
use crate::skill_motion::Accel;
use crate::skill_orbit::{Orbit, Ride};
use crate::skill_scale::Grow;
use crate::skill_sim::Spawn;
use crate::skill_steer::{Ease, Steer, Turn};

const SKILL: &str = "chainsaw_massacre";
const WOODS: &str = "saw_through_the_woods";
const FINAL: &str = "final_stand";
const OPTIMAL: &str = "optimal_working_hours";
const OVERTIME: &str = "overtime";
const SICK: &str = "calling_in_sick";
const LOGGING: &str = "logging_machine";
const HELPERS: &str = "loggers_lil_helpers";
const RAGING: &str = "raging_sawblades";
const STANDSTILL: &str = "standstill_focus";
const EXPERTISE: &str = "woodcutters_expertise";
const WHIRL: &str = "Viking_Whirlwind_obj";
const RING: &str = "Redneck_Chainsaw_Massacre_Hit_obj";
const HELPER: &str = "Redneck_Chainsaw_Massacre_Helper_obj";
/// global.zpm1, the game's percent.
const PERCENT: f32 = 0.01;
const ZPM1: f64 = 0.01;
const FULL_TURN: f32 = 360.;
const DUMMY: f32 = 160.;
/// game_get_speed × 5; the game's doubles decide the Step a countdown runs out on.
const TIME: f64 = 300.;
const OPTIMAL_TIME: f64 = 0.5;
const START_SPEED: f32 = 2.;
const TOP_SPEED: f32 = 5.;
const TURN: f32 = 8.;
const TURN_EASE: f32 = 0.035;
const TURN_FLOOR: f32 = 4.;
const EXPERT_TURN: f32 = 15.;
const WHIRL_SCALE: f32 = 1.5;
/// game_get_speed × 0.35.
const WHIRL_EVERY: f64 = 21.;
const WHIRL_LIFE: u32 = 18;
const WHIRL_SPIN: f32 = -22.;
/// angleStart 0 (Create L0x19) + angleFrame 360, its first turn coming after the first check.
const WHIRL_FACE: f32 = 22.;
/// Charge_Controller_obj's skillTimer: game_get_speed.
const GROWTH_EVERY: u32 = 60;
const RING_BELOW: f32 = 14.;
const RING_START: f32 = 1.5;
const RING_GROWTH: f32 = 0.1;
const RING_SHRINK: f32 = 0.2;
/// game_get_speed × 1.5.
const RAGE_EVERY: f64 = 90.;
const HELPER_RADIUS: f32 = 32.;
const HELPER_SPEED: f32 = 8.;
const HELPER_START: f32 = 0.1;
const HELPER_GROWTH: f32 = 0.01;
const HELPER_SCALE: f32 = 1.;
const HELPER_SHRINK: f32 = 0.025;
/// A helper's Step turns it after its hit check, so each check sees the last Step's turn: its
/// image_angle from 0, its spinAngle from its first Step.
const HELPER_FIRST_TURN: u32 = 2;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let charge = Charge::of(tree);
    let more = tree.own(FINAL, "physical_skill_damage") * PERCENT;
    let whirls = charge
        .whirl_steps(tree)
        .into_iter()
        .map(|step| charge.whirl(step));
    let rages = charge.rage_steps(tree).into_iter();
    let rings = rages
        .chain([charge.last])
        .map(|step| charge.ring(step, more));
    let count = tree.own(HELPERS, "projectile_count").round() as u32;
    let helpers = (0..count).map(|i| charge.helper(i, count));
    let movers = spawns.iter().map(|mover| charge.mover(mover));
    movers.chain(whirls).chain(rings).chain(helpers).collect()
}

/// One use's charge: its ramp and steering, the Step it ends on, its time, the controller's
/// damage growth and the whirls' size.
struct Charge {
    speed: f32,
    accel: Accel,
    last: u32,
    time: f64,
    growth: f32,
    scale: f32,
}

impl Charge {
    fn of(tree: &Tree) -> Self {
        let faster = 1. + tree.own(LOGGING, "movement_speed") * PERCENT;
        let standing = tree.learned(STANDSTILL);
        let (start, top) = if standing {
            (0., 0.)
        } else {
            (START_SPEED * faster, TOP_SPEED * faster)
        };
        let (speed, accel) = charge::ramp(start, top);
        let steer = Turn::Toward(steer(tree));
        let optimal = if tree.learned(OPTIMAL) {
            OPTIMAL_TIME
        } else {
            1.
        };
        let time = TIME * optimal;
        let time = time
            + time
                * (share(tree, OVERTIME, "skill_duration") + share(tree, SICK, "skill_duration"));
        Self {
            speed,
            accel: Accel {
                steer: Some(steer),
                ..accel
            },
            last: time.floor() as u32 + 1,
            time,
            growth: 1. + tree.own(OPTIMAL, "physical_skill_damage") * PERCENT,
            scale: WHIRL_SCALE * (1. + tree.own(WOODS, "area_of_effect") * PERCENT),
        }
    }

    /// The Steps a whirl is made on: the first, then each time playerEffect[21] has run out.
    fn whirl_steps(&self, tree: &Tree) -> Vec<u32> {
        let every = WHIRL_EVERY * (1. - share(tree, LOGGING, "spin_speed"));
        let mut wait = 0.;
        (1..=self.last)
            .filter(|_| {
                let due = wait <= 0.;
                wait = if due { every } else { wait - 1. };
                due
            })
            .collect()
    }

    /// The Steps Raging Sawblades makes a ring on, its countdown starting full.
    fn rage_steps(&self, tree: &Tree) -> Vec<u32> {
        if !tree.learned(RAGING) {
            return Vec::new();
        }
        let every = RAGE_EVERY - RAGE_EVERY * share(tree, RAGING, "faster_cast_rate");
        let mut wait = every;
        (1..=self.last)
            .filter(|_| {
                wait -= 1.;
                let due = wait <= 0.;
                if due {
                    wait = every;
                }
                due
            })
            .collect()
    }

    /// The player's move, `mover` carrying the use's ramp, steering and Steps.
    fn mover(&self, mover: &Spawn) -> Spawn {
        Spawn {
            speed: self.speed,
            accel: Some(self.accel),
            life: Some(self.last + 1),
            ..mover.clone()
        }
    }

    /// What is made on `step` follows the player from there until the charge stops.
    fn ride(&self, step: u32) -> Ride {
        Ride {
            speed: self.speed,
            accel: Some(self.accel),
            after: step,
            until: Some(self.last),
        }
    }

    /// The controller's damage when the player's Step `step` reads it: grown on each 60th Step.
    fn share(&self, step: u32) -> f32 {
        let growths = step.saturating_sub(1) / GROWTH_EVERY;
        self.growth.powi(growths as i32)
    }

    fn whirl(&self, step: u32) -> Spawn {
        Spawn {
            object: WHIRL.into(),
            frame: step,
            scale: Some([self.scale; 2]),
            life: Some(WHIRL_LIFE),
            share: Some(self.share(step)),
            orbit: Some(Orbit {
                spin: WHIRL_SPIN,
                face: WHIRL_FACE,
                ride: Some(self.ride(step)),
                ..Orbit::CIRCLE
            }),
            ..Spawn::default()
        }
    }

    /// A ring made on `step` with damage × (1 + `more`).
    fn ring(&self, step: u32, more: f32) -> Spawn {
        let max = self.scale * 2.;
        Spawn {
            object: RING.into(),
            frame: step,
            scale: Some([RING_START; 2]),
            grow: Some(Grow {
                step: RING_GROWTH,
                max: Some(max),
                ..Grow::default()
            }),
            life: Some(((max - RING_START) / RING_GROWTH).ceil() as u32),
            fade: (max / RING_SHRINK).ceil() as u32,
            shrink: RING_SHRINK,
            share: Some((1. + more) * self.share(step)),
            orbit: Some(Orbit {
                below: RING_BELOW,
                ride: Some(self.ride(step)),
                ..Orbit::CIRCLE
            }),
            ..Spawn::default()
        }
    }

    /// The `i`-th of `count` helpers, made with the cast.
    fn helper(&self, i: u32, count: u32) -> Spawn {
        let nth = (i + 1) as f32;
        let speed = HELPER_SPEED * nth;
        let life = self.time.ceil() as u32;
        let size = (HELPER_START + HELPER_GROWTH * life as f32).min(HELPER_SCALE);
        Spawn {
            object: HELPER.into(),
            scale: Some([HELPER_START; 2]),
            grow: Some(Grow {
                step: HELPER_GROWTH,
                max: Some(HELPER_SCALE),
                ..Grow::default()
            }),
            life: Some(life),
            fade: (size / HELPER_SHRINK).ceil() as u32,
            shrink: HELPER_SHRINK,
            orbit: Some(Orbit {
                radius: HELPER_RADIUS * nth,
                speed,
                at: FULL_TURN / count as f32 * i as f32,
                spin: speed,
                face: -speed,
                from: HELPER_FIRST_TURN,
                wraps: true,
                late: true,
                ride: Some(self.ride(0)),
                ..Orbit::CIRCLE
            }),
            ..Spawn::default()
        }
    }
}

/// A node's percent as the game's double share of one.
fn share(tree: &Tree, node: &str, key: &str) -> f64 {
    f64::from(tree.own(node, key)) * ZPM1
}

/// The steering toward the cursor held on the dummy: easing from 8° a Step, or 15° throughout.
fn steer(tree: &Tree) -> Steer {
    let toward = [dummy(), 0.];
    if tree.learned(EXPERTISE) {
        return Steer {
            rate: EXPERT_TURN,
            toward,
            ease: None,
        };
    }
    Steer {
        rate: TURN,
        toward,
        ease: Some(Ease {
            step: TURN_EASE,
            floor: TURN_FLOOR,
        }),
    }
}

fn dummy() -> f32 {
    crate::skill_sim::skill(SKILL).map_or(DUMMY, |fx| fx.dummy)
}

#[cfg(test)]
#[path = "chainsaw_massacre_parity_tests.rs"]
mod parity;
