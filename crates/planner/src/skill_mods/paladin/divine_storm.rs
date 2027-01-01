//! Paladin's Divine Storm: TalentsPaladin case 150 (Sep 16 exe) makes a Paladin_Divine_Storm_obj
//! 0.1 big, lerped 0.15 a Step toward maxScale 1 + Overloaded Coil's 0.15r and kept at the
//! player's (x, y + 6) unless it moves; Step_0 takes its dissolveAmount down 0.03 a Step and
//! destroys it once that runs out. Eye of the Storm gives it a 5 s destroyTimer on the player and
//! re-arms it each time the dissolve runs out, 0.1 big with its hit list cleared. Bad Omens makes
//! it at the cursor, 2.5 bigger, lerped 0.02 a Step, ticking every 0.25 s and dissolving only
//! within 0.1 of maxScale. Charged Hurricane makes it maxScale + 0.33 at Alarm_0, ticking every
//! 0.25 s for 3 s at 2 px a Step in a random direction, two 45° apart on Heaven's Interference's
//! 4r % roll, which otherwise has Destroy_0 make a plain storm where the cast's ends. Dashing
//! Flow moves it 6 px a Step along the aim, not under Eye. Each hit of the cast's storms lets
//! ProjectileCollision09Paladin's chains out on the enemy, Bad Omens' (532, 0.5r) and Chaining
//! Storm's (531, 0.5r, on an enemy its mark holds), and on Blow the Fuse's 3r % roll an
//! Alternative Current (530, 0.35r).
//! Chaining Storm's mark is taken as left by earlier uses (the hit that finds it run out,
//! one in about 4 s, marks instead); the hurricanes' Destroy_0 storms, 360 px out, are left off.
use super::holy_bolt::every_hit;
use crate::skill_effects::{Dice, Drift, Orbit, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::jotunn::{along, damage_life};
use crate::skill_mods::pyro::irandom;
use crate::skill_mods::thunder_fury::{CHAIN, CHAIN_LIFE};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn, TARGET_ABOVE};

const SKILL: &str = "divine_storm";
const COIL: &str = "overloaded_coil";
const INTERFERENCE: &str = "heavens_interference";
const FUSE: &str = "blow_the_fuse";
const DASHING: &str = "dashing_flow";
const CHAINING: &str = "chaining_storm";
const EYE: &str = "eye_of_the_storm";
const OMENS: &str = "bad_omens";
const HURRICANE: &str = "charged_hurricane";
const AREA: &str = "area_of_effect";
const LIGHTNING: &str = "lightning_skill_damage";
const PERCENT: f32 = 0.01;
/// Casts replayed, so the hurricane's direction and the cast's rolls show now and then.
pub(super) const CASTS: u64 = 8;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// Step_0 takes dissolveAmount from 1 down 0.03 a Step and destroys, or re-arms, the storm in the
/// Step it runs out.
const DISSOLVE: u32 = 34;
const START: f32 = 0.1;
/// Step_0 L0x7: with a [532] the dissolve waits until the storm is within this of maxScale.
const NEAR_MAX: f32 = 0.1;
const OMENS_SIZE: f32 = 2.5;
const OMENS_LERP: f32 = 0.02;
const HURRICANE_SIZE: f32 = 0.33;
const DASH_SPEED: f32 = 6.;
const HURRICANE_SPEED: f32 = 2.;
/// tick_frequency 0.25 s.
const TICK: f32 = 15.;
const EYE_TIMER: f64 = 5. * SECOND;
const HURRICANE_TIMER: f64 = 3. * SECOND;
/// Create_0's growthSize, all Destroy_0's storm gets.
const SECOND_LERP: f32 = 0.075;
/// Degrees between Heaven's Interference's two hurricanes.
const SPLIT: f32 = 45.;
/// irandom(360): a hurricane's direction.
pub(super) const TURNS: u32 = 360;
pub(super) const CURRENT: &str = "Paladin_Vengeance_Alternative_Current_obj";
/// Other_7 ends it after Paladin_Holy_Shock_spr's 5 frames at 21 fps.
pub(super) const CURRENT_LIFE: u32 = 15;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [storm] = spawns else {
        return spawns.to_vec();
    };
    let mut dice = Dice::of_cast(tree.cast);
    let mut rolls = |node| {
        tree.proc(node, "")
            .is_some_and(|(chance, _)| dice.roll(chance))
    };
    let (multi, fuse) = (rolls(INTERFERENCE), rolls(FUSE));
    let heading = irandom(&mut dice, TURNS);
    cast(
        storm,
        tree,
        Rolls {
            multi,
            fuse,
            heading,
        },
    )
}

/// The cast's own rolls: Heaven's Interference's multiCast, Blow the Fuse's [530] and the
/// direction irandom(360) gives a hurricane.
#[derive(Clone, Copy)]
pub(super) struct Rolls {
    pub multi: bool,
    pub fuse: bool,
    pub heading: f32,
}

/// The cast made from the skill's `storm`, its rolls come up as `rolls`.
pub(super) fn cast(storm: &Spawn, tree: &Tree, rolls: Rolls) -> Vec<Spawn> {
    let cast = Cast::new(storm, tree, rolls.fuse);
    if tree.learned(HURRICANE) {
        let count = 1 + u32::from(rolls.multi);
        let heading = |i: u32| rolls.heading + SPLIT * i as f32;
        return (0..count).map(|i| cast.hurricane(heading(i))).collect();
    }
    if tree.learned(EYE) {
        return cast.eye(rolls.multi);
    }
    vec![cast.storm(rolls.multi)]
}

/// What the case sets on the cast's storms.
struct Cast<'a> {
    storm: &'a Spawn,
    max: f32,
    /// deltaSpeed, px a Step.
    speed: f32,
    /// The build's Skill Duration as a share.
    stretch: f64,
    omens: bool,
    procs: Vec<Proc>,
    dummy: f32,
}

impl<'a> Cast<'a> {
    fn new(storm: &'a Spawn, tree: &Tree, fuse: bool) -> Self {
        let when = |node, value| if tree.learned(node) { value } else { 0. };
        let size = when(OMENS, OMENS_SIZE) + when(HURRICANE, HURRICANE_SIZE);
        let dash = if tree.learned(EYE) {
            0.
        } else {
            when(DASHING, DASH_SPEED)
        };
        Self {
            storm,
            max: 1. + tree.own(COIL, AREA) * PERCENT + size + tree.mods.size_bonus,
            speed: dash + when(HURRICANE, HURRICANE_SPEED),
            stretch: f64::from(tree.mods.duration_pct) / 100.,
            omens: tree.learned(OMENS),
            procs: procs(tree, fuse),
            dummy: skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy),
        }
    }

    /// From `from` moving along `heading`, or at the player's (x, y + 6) while it neither moves nor
    /// `holds` its place (ignoreHost).
    fn course(&self, from: [f32; 2], heading: f32, holds: bool) -> Orbit {
        let orbit = self.storm.orbit.unwrap_or(Orbit::CIRCLE);
        if self.speed <= 0. && !holds {
            return orbit;
        }
        let step = along([0.; 2], heading, self.speed);
        Orbit {
            drift: Some(Drift { from, step }),
            ..orbit
        }
    }

    /// The storm on the player, or Bad Omens' at the cursor, ticking until it dissolves.
    fn storm(&self, multi: bool) -> Spawn {
        let grow = self.storm.grow.unwrap_or_default();
        let (from, lerp, life, tick) = if self.omens {
            let life = near_max(self.max) + DISSOLVE;
            ([self.dummy, -TARGET_ABOVE], OMENS_LERP, life, TICK)
        } else {
            ([0.; 2], grow.lerp, DISSOLVE, 0.)
        };
        let orbit = self.course(from, 0., self.omens);
        let spawn = Spawn {
            grow: Some(Grow {
                lerp,
                max: Some(self.max),
                ..grow
            }),
            life: Some(life),
            tick,
            orbit: Some(Orbit {
                spindown: orbit.spindown.filter(|_| !self.omens),
                ..orbit
            }),
            procs: self.procs.clone(),
            ..self.storm.clone()
        };
        self.ended(spawn, multi)
    }

    /// Eye of the Storm's storm on the player for its destroyTimer, re-armed 0.1 big with its hit
    /// list cleared each time its dissolve runs out.
    fn eye(&self, multi: bool) -> Vec<Spawn> {
        let life = damage_life(EYE_TIMER, self.stretch);
        let cycles = life.div_ceil(DISSOLVE);
        let grow = Grow {
            max: Some(self.max),
            ..self.storm.grow.unwrap_or_default()
        };
        let cycle = |k: u32| {
            let spawn = Spawn {
                frame: k * DISSOLVE,
                grow: Some(grow),
                life: Some(DISSOLVE.min(life - k * DISSOLVE)),
                active_from: if k == 0 {
                    self.storm.active_from
                } else {
                    Some(0)
                },
                procs: self.procs.clone(),
                ..self.storm.clone()
            };
            if k + 1 == cycles {
                self.ended(spawn, multi)
            } else {
                spawn
            }
        };
        (0..cycles).map(cycle).collect()
    }

    /// Charged Hurricane's storm, maxScale from Alarm_0 on, ticking for its destroyTimer as it
    /// moves along `heading`.
    fn hurricane(&self, heading: f32) -> Spawn {
        Spawn {
            scale: Some([self.max; 2]),
            grow: None,
            life: Some(damage_life(HURRICANE_TIMER, self.stretch)),
            tick: TICK,
            orbit: Some(Orbit {
                spindown: None,
                ..self.course([0.; 2], heading, false)
            }),
            procs: self.procs.clone(),
            ..self.storm.clone()
        }
    }

    /// `spawn` with Destroy_0's storm where it ends, on Heaven's Interference's multiCast.
    fn ended(&self, spawn: Spawn, multi: bool) -> Spawn {
        let last = spawn.life.unwrap_or(0).saturating_sub(1);
        let drift = spawn.orbit.and_then(|orbit| orbit.drift);
        let end = drift.map_or([0.; 2], |drift| drift.at(last));
        Spawn {
            on_end: multi.then(|| self.second(end)).into_iter().collect(),
            ..spawn
        }
    }

    /// Destroy_0's storm: maxScale and deltaSpeed copied, Create_0's growth, heading 0 and no eye,
    /// tick or 530-532; it follows the player unless it moves.
    fn second(&self, end: [f32; 2]) -> Spawn {
        Spawn {
            grow: Some(Grow {
                lerp: SECOND_LERP,
                max: Some(self.max),
                ..self.storm.grow.unwrap_or_default()
            }),
            orbit: Some(self.course(end, 0., false)),
            ..self.storm.clone()
        }
    }
}

/// What each hit of the cast's storms lets out on the enemy: Bad Omens' chain, Chaining Storm's
/// and, on Blow the Fuse's roll, the Alternative Current.
fn procs(tree: &Tree, fuse: bool) -> Vec<Proc> {
    let chain = |node| {
        let share = tree.own(node, LIGHTNING) * PERCENT;
        (share > 0.).then(|| {
            every_hit(Spawn {
                object: CHAIN.into(),
                at_enemy: true,
                life: Some(CHAIN_LIFE),
                share: unless_one(share),
                ..Spawn::default()
            })
        })
    };
    let current = (tree.proc(FUSE, LIGHTNING).filter(|_| fuse)).map(|(_, part)| {
        every_hit(Spawn {
            object: CURRENT.into(),
            at_enemy: true,
            life: Some(CURRENT_LIFE),
            share: unless_one(part * PERCENT),
            ..Spawn::default()
        })
    });
    let chains = chain(OMENS).into_iter().chain(chain(CHAINING));
    chains.chain(current).collect()
}

/// Steps Bad Omens' storm, lerped from 0.1, takes to come within 0.1 of `max`: its dissolve runs
/// from the Step after.
fn near_max(max: f32) -> u32 {
    let (mut scale, mut steps) = (START, 0);
    while scale < max - NEAR_MAX {
        scale += (max - scale) * OMENS_LERP;
        steps += 1;
    }
    steps
}

#[cfg(test)]
#[path = "divine_storm_parity_tests.rs"]
mod parity;
