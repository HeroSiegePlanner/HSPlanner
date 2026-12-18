//! Nomad's Sand Gush: TalentsNomad case 76 (L0x182-L0x235, Sep 16 exe) makes a Sand_Gush_obj on
//! the player that grows from 0.1 by a fifth of the gap a Step up to 0.7 × (1 + Desert's Sand's
//! and Sandstorm's area), and 2 + Desert Storm's and Dust Devils' Orbiting_Tornado_obj 24 px out
//! at 360°·i/n (L0x1ec-L0x209). Each circles where it was made, or the player with Tamed Winds'
//! setHost, from 32 px out, its circle widening 0.5 + random(1.5) px a Step; with Dust Devils'
//! stopOrbit it flies straight out instead, half as big. Sandstorm or Sand Tornado adds a
//! Nomad_Sand_Gush_Controller_obj (L0x210-L0x22c) whose Step_0 makes 18 more waves, each with its
//! tornadoes round it: every 6 frames 8 + irandom(64) px from the player at irandom(360)°, or
//! every 16 where Sand Tornado's controller has moved along the aim. Desert Cyclones' 421, held by
//! the tornadoes and the controller's waves, makes their hits send 2r tornadoes out of the enemy
//! (ProjectileCollision05Nomad), each dealing 0.5r of the hit.
//! The waves never turn their masks (7° × dissolve a Step in the game), Dust Devils'
//! tornadoes fly straight (a 3° wobble) and the cyclones head out at 360°·i/n, where the game
//! turns them by the way from the hit's object to the enemy.
use super::sand_tremors::{TORNADO, tornado};
use crate::skill_effects::{Dice, Drift, Orbit, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::damage_life;
use crate::skill_mods::pyro::{irandom, lengthdir, sure};
use crate::skill_sim::{self, Grow, Placement, Spawn};

const SKILL: &str = "sand_gush";
const DESERTS_SAND: &str = "deserts_sand";
const GUSHING: &str = "gushing_winds";
const GUSTING: &str = "gusting_winds";
const DESERT_STORM: &str = "desert_storm";
const TAMED: &str = "tamed_winds";
const CYCLONES: &str = "desert_cyclones";
const SANDSTORM: &str = "sandstorm";
const SAND_TORNADO: &str = "sand_tornado";
const DUST_DEVILS: &str = "dust_devils";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// The aim, the sim's +x.
const AIM: f32 = 0.;
/// Casts replayed: Gushing Winds' roll, the tornadoes' spreads and the waves' spots change.
pub(super) const CASTS: u64 = 8;
/// Sand_Gush_obj: Create_0 makes it 0.1 big, Step_0 lerps it 0.2 a Step toward maxScale and its
/// dissolve, 0.025 off 1 a Step, ends it.
const WAVE: &str = "Sand_Gush_obj";
const WAVE_FROM: f32 = 0.1;
const WAVE_LERP: f32 = 0.2;
const WAVE_MAX: f32 = 0.7;
const WAVE_LIFE: u32 = 40;
/// The case's tornadoes: 24 px out, 0.6 big, orbit_speed 4.5 (Dust Devils' deltaSpeed, in px),
/// destroyTimer 0.5 s, orbit_radius 32 widening 0.5 + random(1.5) px a Step.
const TORNADOES: u32 = 2;
const TORNADO_OUT: f32 = 24.;
const TORNADO_SIZE: f32 = 0.6;
const TORNADO_SPEED: f32 = 4.5;
const TORNADO_TIMER: f64 = 30.;
const RADIUS: f32 = 32.;
const SPREAD_FROM: f32 = 0.5;
const SPREAD_RANDOM: f32 = 1.5;
const DEVILS_SIZE: f32 = 0.5;
/// Orbiting_Tornado_obj's Alarm_10 fades it 0.05 a Step, 2 frames after its timer runs out.
const TORNADO_FADE: u32 = 20;
const FADE_DELAY: u32 = 2;
/// The controller's Step_0: skillAmount 18 waves, skillFrequency 0.075 s apart (Sand Tornado's
/// 0.25 s) firing every ceil(T) + 1 frames; a Sandstorm wave 8 + irandom(64) px out at
/// irandom(360)°, Sand Tornado's controller moving half the tornadoes' speed a Step along the aim.
/// Tornado i of a wave circles at orbit_speed + 0.5i, widening 0.25 + 0.25i px a Step.
const WAVES: u32 = 18;
const STORM_EVERY: u32 = 6;
const SAND_TORNADO_EVERY: u32 = 16;
const NEAR: f32 = 8.;
const SPREAD: u32 = 64;
const TURN: u32 = 360;
const CONTROLLER_SPEED: f32 = 0.5;
const STORM_SPREAD: f32 = 0.25;
const STORM_TURN: f32 = 0.5;
/// PC05 421: [421] Orbiting_Tornado_obj 8 px out of the enemy, Create_0's 0.75 big.
const CYCLONE_OUT: f32 = 8.;
const CYCLONE_SIZE: f32 = 0.75;
/// Made in the controller's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    let mut dice = Dice::of_cast(tree.cast);
    let lucky = (tree.proc(GUSHING, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let gush = Gush::of(tree, lucky);
    let spreads: Vec<f32> = (0..gush.count)
        .map(|_| SPREAD_FROM + SPREAD_RANDOM * dice.unit())
        .collect();
    let waves = gush.every.map_or(0, |_| WAVES);
    let spots: Vec<[f32; 2]> = (0..waves).map(|k| gush.spot(k, &mut dice)).collect();
    gush.cast(&spreads, &spots)
}

/// What a cast's nodes and Gushing Winds' roll make of its waves and tornadoes.
struct Gush {
    /// The waves' maxScale, the size bonus added.
    max: f32,
    /// Tornadoes a wave makes, how big, how fast (° a Step, Dust Devils' px a Step) and how long
    /// they last before they fade.
    count: u32,
    size: f32,
    speed: f32,
    life: u32,
    /// What a tornado deals of the wave's hit: Gushing Winds' lucky 0.14r. Sand Tornado's 0.5r on
    /// them is its LSSD on the waves, which the engine gives every hit.
    share: f32,
    hosted: bool,
    devils: bool,
    /// The controller's frames between waves and Sand Tornado's px a Step along the aim.
    every: Option<u32>,
    moves: Option<f32>,
    cyclones: u32,
    cyclone_share: f32,
    stretch: f64,
}

impl Gush {
    fn of(tree: &Tree, lucky: bool) -> Self {
        let own = |node, key| tree.own(node, key) * PERCENT;
        let rolled = |key: &str| match tree.proc(GUSHING, key) {
            Some((_, value)) if lucky => value * PERCENT,
            _ => 0.,
        };
        let area = own(DESERTS_SAND, "area_of_effect") + own(SANDSTORM, "area_of_effect");
        let devils = tree.learned(DUST_DEVILS);
        let halved = if devils { DEVILS_SIZE } else { 1. };
        let faster =
            own(GUSTING, "projectile_speed_pct") + own(DUST_DEVILS, "projectile_speed_pct");
        let speed = TORNADO_SPEED * (1. + faster);
        let extra =
            tree.own(DESERT_STORM, "projectile_count") + tree.own(DUST_DEVILS, "projectile_count");
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        let timer = TORNADO_TIMER * (1. + f64::from(tree.own(TAMED, "skill_duration")) / 100.);
        let every = if tree.learned(SAND_TORNADO) {
            Some(SAND_TORNADO_EVERY)
        } else {
            tree.learned(SANDSTORM).then_some(STORM_EVERY)
        };
        Self {
            max: WAVE_MAX * (1. + area) + tree.mods.size_bonus,
            count: TORNADOES + extra.round().max(0.) as u32,
            size: TORNADO_SIZE * halved * (1. + rolled("area_of_effect")) + tree.mods.size_bonus,
            speed,
            life: damage_life(timer, stretch) - FADE_DELAY,
            share: 1. + rolled("arcane_skill_damage"),
            hosted: tree.learned(TAMED),
            devils,
            every,
            moves: tree
                .learned(SAND_TORNADO)
                .then_some(CONTROLLER_SPEED * speed),
            cyclones: tree.own(CYCLONES, "projectile_count").round().max(0.) as u32,
            cyclone_share: own(CYCLONES, "of_total_damage"),
            stretch,
        }
    }

    /// The cast: the wave on the player, its tornadoes widening `spreads` px a Step and the
    /// controller's waves at `spots`.
    fn cast(&self, spreads: &[f32], spots: &[[f32; 2]]) -> Vec<Spawn> {
        let own = std::iter::once(self.wave([0.; 2], 0, false));
        let thrown = (spreads.iter().enumerate()).map(|(i, &spread)| self.thrown(i as u32, spread));
        let every = self.every.unwrap_or(0);
        let stormed =
            (spots.iter().enumerate()).flat_map(|(k, &at)| self.storm(at, k as u32 * every));
        own.chain(thrown).chain(stormed).collect()
    }

    /// Where the controller's `k`-th wave stands: Sandstorm's spot round the player, which the
    /// game rolls for Sand Tornado's waves too, or where Sand Tornado's controller has moved.
    fn spot(&self, k: u32, dice: &mut Dice) -> [f32; 2] {
        let out = NEAR + irandom(dice, SPREAD);
        let heading = irandom(dice, TURN);
        match (self.moves, self.every) {
            (Some(speed), Some(every)) => lengthdir(speed * (k * every) as f32, AIM),
            _ => lengthdir(out, heading),
        }
    }

    /// A wave at `at` from `frame`; the controller's hold Desert Cyclones' 421.
    fn wave(&self, at: [f32; 2], frame: u32, by_controller: bool) -> Spawn {
        let made = if by_controller { STEP_MADE } else { 0 };
        Spawn {
            object: WAVE.into(),
            layout: vec![Placement { frame, offset: at }],
            scale: Some([WAVE_FROM; 2]),
            grow: Some(Grow {
                lerp: WAVE_LERP,
                max: Some(self.max),
                ..Grow::default()
            }),
            active_from: by_controller.then_some(STEP_MADE),
            life: Some(WAVE_LIFE - made),
            procs: if by_controller {
                self.cyclones(1.)
            } else {
                Vec::new()
            },
            ..Spawn::default()
        }
    }

    /// The controller's wave at `at` from `frame` and its tornadoes.
    fn storm(&self, at: [f32; 2], frame: u32) -> Vec<Spawn> {
        let tornadoes = (0..self.count).map(|i| self.stormed(i, at, frame));
        std::iter::once(self.wave(at, frame, true))
            .chain(tornadoes)
            .collect()
    }

    /// The case's `i`-th tornado, its circle widening `spread` px a Step.
    fn thrown(&self, i: u32, spread: f32) -> Spawn {
        let heading = FULL_TURN * i as f32 / self.count as f32;
        let out = lengthdir(TORNADO_OUT, heading);
        let spawn = Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: out,
            }],
            ..self.tornado(self.life)
        };
        if self.devils {
            return Spawn {
                heading: Some(heading),
                speed: self.speed,
                ..spawn
            };
        }
        let centre = (!self.hosted).then_some(Drift {
            from: out,
            step: [0.; 2],
        });
        Spawn {
            orbit: Some(Orbit {
                radius: RADIUS + spread,
                spread,
                speed: self.speed,
                at: heading,
                drift: centre,
                ..Orbit::CIRCLE
            }),
            ..spawn
        }
    }

    /// Tornado `i` of the controller's wave at `wave`, made at `frame`.
    fn stormed(&self, i: u32, wave: [f32; 2], frame: u32) -> Spawn {
        let heading = FULL_TURN * i as f32 / self.count as f32;
        let [x, y] = lengthdir(TORNADO_OUT, heading);
        let spread = STORM_SPREAD * (i + 1) as f32;
        Spawn {
            frame,
            orbit: Some(Orbit {
                radius: RADIUS + spread,
                spread,
                speed: self.speed + STORM_TURN * i as f32,
                at: heading,
                drift: Some(Drift {
                    from: [wave[0] + x, wave[1] + y],
                    step: [0.; 2],
                }),
                ..Orbit::CIRCLE
            }),
            active_from: Some(STEP_MADE),
            ..self.tornado(self.life - STEP_MADE)
        }
    }

    /// A tornado of the cast that starts fading `life` frames on.
    fn tornado(&self, life: u32) -> Spawn {
        Spawn {
            object: TORNADO.into(),
            scale: Some([self.size; 2]),
            life: Some(life),
            fade: TORNADO_FADE,
            share: Some(self.share),
            procs: self.cyclones(self.share),
            ..Spawn::default()
        }
    }

    /// Desert Cyclones' tornadoes out of the enemy on a hit dealing `carried` of the wave's.
    fn cyclones(&self, carried: f32) -> Vec<Proc> {
        let n = self.cyclones;
        let cyclone = |i: u32| {
            sure(Spawn {
                at_enemy: true,
                heading: Some(FULL_TURN * i as f32 / n as f32),
                offset: CYCLONE_OUT,
                scale: Some([CYCLONE_SIZE; 2]),
                ..tornado(self.cyclone_share * carried, self.stretch)
            })
        };
        (0..n).map(cyclone).collect()
    }
}

#[cfg(test)]
#[path = "sand_gush_parity_tests.rs"]
mod parity;
