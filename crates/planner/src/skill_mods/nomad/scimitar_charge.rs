//! Nomad's Scimitar Charge: TalentsNomad case 84 (Sep 16 exe) charges the player along the aim,
//! 12 px a frame speeding up to 20, × (1 + Deadly Rush's %), for [22], the cursor's distance,
//! through enemies (skillsCharge: unsteered with a distance, no stop on contact). Where it stops it
//! makes 1 + [438] Scimitar_Charge_obj (4286) on the player, the second, Doubleslash's cast roll,
//! woken 9 Steps after the first (alarm[0] = 1 + 9i). Each grows from 0.1 toward [71] +
//! playerEffect[24] and hits each enemy once in its 0.25 s deadlyFrames; its hit runs
//! ProjectileCollision05Nomad: Scimitar Storm's 439 throws [439] Flying_Scimitar_obj round it,
//! Static Blade Vortex's 440 leaves a vortex ticking on it and Phantom Charge's 441 a controller
//! sending phantoms at it from 220 px, each hitting on its way in and slashing where it stops.
use super::flying_scimitar::{FIRST_MOVE, SCIMITAR, spun};
use crate::skill_centre::Throw;
use crate::skill_effects::{Dice, Drift, Orbit};
use crate::skill_mods::Tree;
use crate::skill_mods::charge::{self, Stops};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::jotunn::{along, damage_life};
use crate::skill_mods::pyro::sure;
use crate::skill_sim::{self, ACTIVATION, Grow, Spawn};

const SKILL: &str = "scimitar_charge";
const WHIRLING: &str = "whirling_radius";
const DEADLY_RUSH: &str = "deadly_rush";
const DOUBLESLASH: &str = "doubleslash";
const STORM: &str = "scimitar_storm";
const STATIC_VORTEX: &str = "static_blade_vortex";
const PHANTOM_CHARGE: &str = "phantom_charge";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Doubleslash's second slash shows now and then.
pub(super) const CASTS: u64 = 8;
/// Case 84: playerEffect[12] = 12 px a frame and [13] = 20, × (1 + Deadly Rush's %).
const START: f32 = 12.;
const TOP: f32 = 20.;
const PLAYER: &str = "Player_obj";
/// Scimitar_Charge_obj Create_0: 0.1 big, deadlyFrames 0.25 s; Step_0 lerps it 0.075 a Step
/// toward maxScale and takes dissolveAmount from 0.8 by 0.015 a Step, destroying it at 0, 54 Steps
/// after its waking. The dissolve shader thins it out meanwhile: the preview fades its second half.
const SLASH: &str = "Scimitar_Charge_obj";
const SLASH_FROM: f32 = 0.1;
const SLASH_LERP: f32 = 0.075;
const SLASH_DEADLY: u32 = 15;
const SLASH_LIFE: u32 = 26;
const SLASH_FADE: u32 = 27;
/// skill_sim's 2 frames from a life running out to the fade.
const FADE_DELAY: u32 = 2;
/// skillsCharge: alarm[0] = 1 + 9i wakes slash i.
const SLASH_GAP: u32 = 9;
/// Made by a hit in its creator's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// PC05 439: [439] Flying_Scimitar_obj 360/n° apart, 8 px out of the slash, with disableReturning.
/// Create_0 flies it 12 px a frame for returnTimer 0.7 s; once that is out, where a returning
/// blade would turn (flying_scimitar.rs), its Step_0 destroys it.
const STORM_OUT: f32 = 8.;
const STORM_SPEED: f32 = 12.;
const STORM_LIFE: u32 = 45;
const FULL_TURN: f32 = 360.;
/// PC05 440: a Nomad_Scimitar_Charge_Static_Blade_Vortex_obj on the slash, Sand Tremors' sprite for
/// a mask, hitting every 0.33 s for destroyTimer 1.5 s × (1 + [440]).
const VORTEX: &str = "Nomad_Scimitar_Charge_Static_Blade_Vortex_obj";
const VORTEX_TICK: f32 = 19.8;
const VORTEX_TIMER: f64 = 90.;
/// Its Draw_0's ten Nomad_Big_Scimitar_spr, 72° apart: five 64 px out turning 5° a Step and five
/// 144 px out turning -8°.
const BLADE: &str = "Nomad_Scimitar_Charge_Static_Blade_Vortex_obj:Blade";
const BLADE_RINGS: [(f32, f32); 2] = [(64., 5.), (144., -8.)];
const BLADES_A_RING: u32 = 5;
const BLADE_GAP: f32 = 72.;
/// PC05 441: Nomad_Scimitar_Charge_Phantom_Controller_obj on the slash; Step_0 sends a phantom on
/// its first Step and every ceil(skillFrequency) + 1 after while its destroyTimer lasts, 1.25 s ×
/// (1 + [441]) and 0.35 s × (1 − [442]), neither stretched (no Alarm_11 among its parents).
const CONTROLLER_TIMER: f32 = 75.;
const CONTROLLER_EVERY: f32 = 21.;
/// Sends counted from its first Step: the last comes the Step before ceil(destroyTimer), on which
/// the timer runs out first.
const CONTROLLER_LAST: u32 = 2;
/// Nomad_Scimitar_Charge_Phantom_Charge_obj: 220 px out at random(360), flying 18 px a frame at the
/// controller and hitting each enemy once; its 12th move brings it within 18 px of it, where its
/// Step_0 makes a Scimitar_Charge_obj where it is, 1 big, and destroys it.
const PHANTOM: &str = "Nomad_Scimitar_Charge_Phantom_Charge_obj";
const PHANTOM_OUT: f32 = 220.;
const PHANTOM_SPEED: f32 = 18.;
const PHANTOM_LIFE: u32 = 13;
const PHANTOM_SLASH: f32 = 1.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, fx.dummy, &mut Dice::of_cast(tree.cast))
}

/// The cast against the dummy `dummy` px out, Doubleslash's roll decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let second = tree
        .proc(DOUBLESLASH, "")
        .map_or(0., |(chance, _)| fate.split(chance)[0]);
    let mut mover = charge_of(tree, dummy);
    let path = charge::path(&mover);
    let stopped = mover.life.unwrap_or(1).saturating_sub(1) as usize;
    let slashes = Slashes::new(tree, path[stopped.min(path.len() - 1)].0);
    mover.on_end = slashes.ends(second, &mut Dice::of_use(tree.cast));
    vec![mover]
}

/// The player charging along the aim, gone after the move past the cursor on the dummy.
fn charge_of(tree: &Tree, dummy: f32) -> Spawn {
    let quick = 1. + tree.own(DEADLY_RUSH, "movement_speed") * PERCENT;
    let (speed, accel) = charge::ramp(START * quick, TOP * quick);
    let mut mover = Spawn {
        object: PLAYER.into(),
        ability: true,
        speed,
        accel: Some(accel),
        ..Spawn::default()
    };
    let stops = Stops {
        contact: false,
        distance: Some(dummy),
    };
    mover.life = Some(charge::frames(&mover, dummy, stops));
    mover
}

/// Its share of the skill's hit: one dealing all of it leaves it unset.
fn shared(weight: f32) -> Option<f32> {
    (weight != 1.).then_some(weight)
}

/// A Scimitar_Charge_obj growing toward `max`, dealing `weight` of its hits.
fn slash(max: f32, weight: f32) -> Spawn {
    Spawn {
        object: SLASH.into(),
        scale: Some([SLASH_FROM; 2]),
        grow: Some(Grow {
            lerp: SLASH_LERP,
            max: Some(max),
            ..Grow::default()
        }),
        life: Some(SLASH_LIFE),
        fade: SLASH_FADE,
        deadly: Some(SLASH_DEADLY),
        share: shared(weight),
        ..Spawn::default()
    }
}

/// The controller's Steps that send a phantom: the first and every ceil(skillFrequency) + 1
/// after, while its destroyTimer has not run out.
fn sends(tree: &Tree) -> Vec<u32> {
    let timer = CONTROLLER_TIMER * (1. + tree.own(PHANTOM_CHARGE, "skill_duration") * PERCENT);
    let cut = 1. - tree.own(PHANTOM_CHARGE, "faster_cast_rate") * PERCENT;
    let every = (CONTROLLER_EVERY * cut).max(0.).ceil() as usize + 1;
    let last = timer.ceil() as u32 - CONTROLLER_LAST;
    (0..=last).step_by(every).collect()
}

/// What every slash of the cast holds: where the player stops and what its hit runs.
struct Slashes {
    at: [f32; 2],
    max: f32,
    storm: u32,
    /// Static Blade Vortex's life, when learned.
    vortex: Option<u32>,
    sends: Vec<u32>,
}

impl Slashes {
    fn new(tree: &Tree, at: [f32; 2]) -> Self {
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        let longer = 1. + tree.own(STATIC_VORTEX, "skill_duration") * PERCENT;
        let vortex = (tree.learned(STATIC_VORTEX))
            .then(|| damage_life(VORTEX_TIMER * f64::from(longer), stretch) - STEP_MADE);
        let whirling = tree.own(WHIRLING, "area_of_effect") * PERCENT;
        Self {
            at,
            max: 1. + whirling + tree.mods.size_bonus,
            storm: tree.own(STORM, "projectile_count").round().max(0.) as u32,
            vortex,
            sends: if tree.learned(PHANTOM_CHARGE) {
                sends(tree)
            } else {
                Vec::new()
            },
        }
    }

    /// What the charge leaves where it stops: slash 0, Doubleslash's second at its odds and the
    /// player standing until the last object is gone.
    fn ends(&self, second: f32, dice: &mut Dice) -> Vec<Spawn> {
        let player = Spawn {
            object: PLAYER.into(),
            ability: true,
            life: Some(self.stay(second > 0.)),
            ..Spawn::default()
        };
        let woken = [(0, 1.), (1, second)].into_iter();
        let slashes = woken.filter(|&(_, weight)| weight > 0.);
        let made = slashes.map(|(i, weight)| self.slash(i, weight, dice));
        made.chain([player]).collect()
    }

    /// Frames the player stands: until the last slash, vortex or phantom's slash is gone.
    fn stay(&self, twice: bool) -> u32 {
        let slash = SLASH_LIFE + FADE_DELAY + SLASH_FADE;
        let vortex = self.vortex.unwrap_or(0);
        let phantoms = (self.sends.last()).map_or(0, |&last| last + PHANTOM_LIFE + slash);
        let gap = if twice { SLASH_GAP } else { 0 };
        ACTIVATION + gap + slash.max(vortex).max(phantoms)
    }

    /// Slash `i`, its hit running the learned cases, every object it makes dealing `weight` of
    /// its hits.
    fn slash(&self, i: u32, weight: f32, dice: &mut Dice) -> Spawn {
        let phantoms = self.phantoms(weight, dice);
        let made = (self.storm(weight).chain(self.vortex(weight))).chain(phantoms);
        Spawn {
            frame: SLASH_GAP * i,
            procs: made.map(sure).collect(),
            ..slash(self.max, weight)
        }
    }

    /// Scimitar Storm's blades round the slash, flying out until their returnTimer is out.
    fn storm(&self, weight: f32) -> impl Iterator<Item = Spawn> + '_ {
        let n = self.storm;
        (0..n).map(move |i| {
            let heading = FULL_TURN / n as f32 * i as f32;
            let out = Throw {
                from: along(self.at, heading, STORM_OUT),
                aim: heading,
                out: STORM_SPEED,
                reach: f32::INFINITY,
                back: STORM_SPEED,
                home: self.at,
                near: 0.,
                first: FIRST_MOVE,
            };
            Spawn {
                object: SCIMITAR.into(),
                orbit: Some(Orbit {
                    throw: Some(out),
                    ..spun(0)
                }),
                active_from: Some(STEP_MADE),
                life: Some(STORM_LIFE),
                share: shared(weight),
                ..Spawn::default()
            }
        })
    }

    /// Static Blade Vortex's vortex on the slash and the blades circling it, harmless.
    fn vortex(&self, weight: f32) -> impl Iterator<Item = Spawn> + '_ {
        self.vortex.into_iter().flat_map(move |life| {
            let vortex = Spawn {
                object: VORTEX.into(),
                active_from: Some(STEP_MADE),
                tick: VORTEX_TICK,
                life: Some(life),
                share: shared(weight),
                ..Spawn::default()
            };
            let rings = BLADE_RINGS.into_iter();
            let blades = rings.flat_map(move |(radius, speed)| {
                (0..BLADES_A_RING).map(move |k| Spawn {
                    object: BLADE.into(),
                    ability: true,
                    heading: Some(BLADE_GAP * k as f32),
                    orbit: Some(Orbit {
                        radius,
                        speed,
                        drift: Some(Drift {
                            from: self.at,
                            step: [0.; 2],
                        }),
                        ..Orbit::CIRCLE
                    }),
                    life: Some(life),
                    ..Spawn::default()
                })
            });
            std::iter::once(vortex).chain(blades)
        })
    }

    /// Phantom Charge's phantoms, each flying in from random(360) and slashing where it stops.
    fn phantoms(&self, weight: f32, dice: &mut Dice) -> Vec<Spawn> {
        let phantom = |send: u32, from: f32| Spawn {
            object: PHANTOM.into(),
            frame: send,
            heading: Some(from + FULL_TURN / 2.),
            offset: -PHANTOM_OUT,
            speed: PHANTOM_SPEED,
            life: Some(PHANTOM_LIFE),
            share: shared(weight),
            on_end: vec![slash(PHANTOM_SLASH, weight)],
            ..Spawn::default()
        };
        let sent = self.sends.iter();
        sent.map(|&send| phantom(send, dice.unit() * FULL_TURN))
            .collect()
    }
}

#[cfg(test)]
#[path = "scimitar_charge_parity_tests.rs"]
mod parity_tests;
