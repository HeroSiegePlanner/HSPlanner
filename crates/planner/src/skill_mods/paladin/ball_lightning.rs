//! Paladin's Ball Lightning: TalentsPaladin case 152 (Sep 16 exe) leaps the player, a ball of
//! lightning, to 6 px above the cursor, at least 128 px away, and skillsLeap's case 152 lands it
//! (L0x337-L0x35a) with a Paladin_Ball_Lightning_obj on the player: 0.1 big, lerped 0.075 a Step
//! toward maxScale 1.25 (1 + Pulsating Thunderball's 25r % + Charging Ball's 33r %), turning
//! 18 x dissolveAmount and gone once that runs out, 34 Steps on. While Pulsating Thunderball's
//! [544] lasts the player leaps again at once, L (0.75 - 0.1 [544]) px further along its aim, and
//! lands with another explosion. Hovering Bolt (gravity 0.475) lets a Paladin_Lightning_Fury_obj
//! chain out at (x, y + 6) every 48 px of a leap while an enemy is within 320 px. The first hit of
//! each explosion and chain lets Charged Bolts' 2r sparks out 8 px around it; each landing
//! explosion's hit draws Charging Ball's Paladin_Vengeance_Lightning_obj onto the enemy. On Phantom
//! Ball's cast roll r Paladin_Ball_Lightning_Phantom_obj lob onto the dummy and explode there.
//! The player leaps in a straight line onto each landing, and an explosion follows the
//! next bounce at its pace for its whole life.
use super::holy_bolt::every_hit;
use super::holy_hammer::{FURY, FURY_ACTIVE, FURY_LIFE};
use crate::skill_effects::{Dice, Drift, Orbit, Proc, Slowdown};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::leap::Jump;
use crate::skill_mods::pyro::{lengthdir, toward};
use crate::skill_mods::retiarius_net::thrown;
use crate::skill_mods::storm_dash::{self, placed};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "ball_lightning";
const PULSATING: &str = "pulsating_thunderball";
const HOVERING: &str = "hovering_bolt";
const CHARGED: &str = "charged_bolts";
const CHARGING: &str = "charging_ball";
const PHANTOM: &str = "phantom_ball";
const AREA: &str = "area_of_effect";
const COUNT: &str = "projectile_count";
const BOUNCES: &str = "projectile_bounces";
const OF_TOTAL: &str = "of_total_damage";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Phantom Ball's cast roll shows now and then.
pub(super) const CASTS: u64 = 8;
/// Case 152: the leap from [146] 16 px up with [144] 16 under the jump gravity 0.35 + [155] 0.5.
const LEAP: Jump = Jump {
    takeoff: 16.,
    rise: 64. + 16.,
    gravity: 0.85,
};
/// Hovering Bolt quarters [155]: 0.35 + 0.125.
const HOVER_GRAVITY: f64 = 0.475;
/// The leap aims the player's (x, y + 6) at the cursor and lands its (x, y) there.
const BELOW: f32 = 6.;
/// tupm[6]: the leap is at least this long.
const MIN_LENGTH: f32 = 128.;
/// skillsLeap L0x354: a bounce is [545] (0.75 - 0.1 [544]) px long, [544] counting down.
const BOUNCE_SHARE: f32 = 0.75;
const BOUNCE_STEP: f32 = 0.1;
/// [162]: px between Hovering Bolt's chains, let out only with an enemy this close.
const SPACING: f32 = 48.;
const CHAIN_RANGE: f32 = 320.;
/// What a chain draws: Paladin_Chainlightning_spr stretched from where it leaves to the dummy.
pub(super) const BOLT: &str = "Paladin_Lightning_Fury_obj:Paladin_Chainlightning_spr";
const BOLT_WIDTH: f32 = 424.;
pub(super) const BALL: &str = "Paladin_Ball_Lightning_obj";
const BALL_SCALE: f32 = 1.25;
const BALL_START: f32 = 0.1;
const BALL_LERP: f32 = 0.075;
/// Its dissolveAmount runs from 1 out 0.03 a Step.
const BALL_LIFE: u32 = 34;
/// image_angle += 18 x dissolveAmount.
const SPIN: f32 = 18.;
const SPINDOWN: Slowdown = Slowdown {
    rate: 0.54,
    floor: 0.,
};
/// PC09 541: Paladin_Ball_Lightning_Charged_Bolt_obj 8 px out along 360 / n x i, 3.25 px a Step.
pub(super) const SPARK: &str = "Paladin_Ball_Lightning_Charged_Bolt_obj";
const SPARK_OUT: f32 = 8.;
const SPARK_SPEED: f32 = 3.25;
const SPARK_LIFE: u32 = 150;
/// PC09 547: Paladin_Vengeance_Lightning_obj from the player onto the enemy, its 382 px mask
/// stretched to the distance.
pub(super) const BEAM: &str = "Paladin_Vengeance_Lightning_obj";
pub(super) const BEAM_WIDTH: f32 = 382.;
pub(super) const BEAM_LIFE: u32 = 13;
/// Case 152 L0x254-L0x266 and its Create_0: lobbed from 12 px up onto the nearest enemies.
pub(super) const PHANTOM_OBJ: &str = "Paladin_Ball_Lightning_Phantom_obj";
const LOB: Fall = Fall {
    height: 12.,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.25,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    let mut dice = Dice::of_cast(tree.cast);
    let phantoms = (tree.proc(PHANTOM, COUNT))
        .filter(|&(chance, _)| dice.roll(chance))
        .map_or(0, |(_, count)| count.round() as u32);
    cast(tree, phantoms)
}

/// The cast with Phantom Ball's roll come up for `phantoms` balls.
pub(super) fn cast(tree: &Tree, phantoms: u32) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    Ball::new(tree, dummy).spawns(phantoms)
}

/// Where one leap starts and lands the player's (x, y).
type Leg = [[f32; 2]; 2];

struct Ball {
    dummy: [f32; 2],
    jump: Jump,
    /// [544]: Pulsating Thunderball's bounces.
    bounces: u32,
    hovering: bool,
    /// [541]: Charged Bolts' 2r sparks, each 0.25r of the hit.
    sparks: u32,
    spark_share: f32,
    charging: bool,
    max: f32,
}

impl Ball {
    fn new(tree: &Tree, dummy: f32) -> Self {
        let hovering = tree.learned(HOVERING);
        let gravity = if hovering {
            HOVER_GRAVITY
        } else {
            LEAP.gravity
        };
        let area = (tree.own(PULSATING, AREA) + tree.own(CHARGING, AREA)) * PERCENT;
        Self {
            dummy: [dummy, 0.],
            jump: Jump { gravity, ..LEAP },
            bounces: tree.own(PULSATING, BOUNCES).round() as u32,
            hovering,
            sparks: tree.own(CHARGED, COUNT).round() as u32,
            spark_share: tree.own(CHARGED, OF_TOTAL) * PERCENT,
            charging: tree.learned(CHARGING),
            max: BALL_SCALE * (1. + area) + tree.mods.size_bonus,
        }
    }

    /// Each leap with its chains and landing, then the phantoms.
    fn spawns(&self, phantoms: u32) -> Vec<Spawn> {
        let legs = self.legs();
        let flight = self.jump.landing() + 1;
        let mut spawns = Vec::new();
        for (k, &leg) in legs.iter().enumerate() {
            let start = flight * k as u32;
            spawns.push(self.jump.mover(start + 1, leg[0], leg[1]));
            if self.hovering {
                spawns.extend(self.hover_chains(start, leg, flight));
            }
            let pace = legs.get(k + 1).map_or([0.; 2], |&next| self.pace(next));
            spawns.push(self.landing(start + flight, leg[1], pace));
        }
        spawns.extend((0..phantoms).map(|_| self.phantom()));
        spawns
    }

    /// The leap onto the cursor, then one bounce for each [544], L (0.75 - 0.1 [544]) px along
    /// the last leap's aim from the player's (x, y + 6).
    fn legs(&self) -> Vec<Leg> {
        let feet = [0., BELOW];
        let cursor = [self.dummy[0], -TARGET_ABOVE];
        let length = (cursor[0] - feet[0])
            .hypot(cursor[1] - feet[1])
            .max(MIN_LENGTH);
        let mut legs = vec![[[0.; 2], lengthdir(length, toward(feet, cursor))]];
        for left in (1..=self.bounces).rev() {
            let [from, to] = legs[legs.len() - 1];
            let aim = toward([from[0], from[1] + BELOW], to);
            let out = lengthdir(length * (BOUNCE_SHARE - BOUNCE_STEP * left as f32), aim);
            legs.push([to, [to[0] + out[0], to[1] + out[1]]]);
        }
        legs
    }

    /// The px a Step the mover of `leg` moves.
    fn pace(&self, [from, to]: Leg) -> [f32; 2] {
        let frames = self.jump.landing() as f32;
        [(to[0] - from[0]) / frames, (to[1] - from[1]) / frames]
    }

    /// Hovering Bolt's chains of the leap taking off on `start`, one each 48 px from its start.
    fn hover_chains(&self, start: u32, [from, to]: Leg, flight: u32) -> Vec<Spawn> {
        let path: Vec<[f32; 2]> = (0..=flight)
            .map(|n| {
                let t = n as f32 / flight as f32;
                [
                    from[0] + (to[0] - from[0]) * t,
                    from[1] + (to[1] - from[1]) * t,
                ]
            })
            .collect();
        let near =
            |at: &[f32; 2]| (at[0] - self.dummy[0]).hypot(at[1] - self.dummy[1]) < CHAIN_RANGE;
        (storm_dash::chains(&path, SPACING).into_iter())
            .filter(|(_, at)| near(at))
            .flat_map(|(call, at)| self.chain(start + call, [at[0], at[1] + BELOW]))
            .collect()
    }

    /// A chain let out at `from` on `frame`: its bolt drawn to the dummy and its hit there.
    fn chain(&self, frame: u32, from: [f32; 2]) -> [Spawn; 2] {
        let hit = Spawn {
            active_from: Some(FURY_ACTIVE),
            life: Some(FURY_LIFE),
            procs: self.sparks(),
            ..placed(FURY, frame, self.dummy)
        };
        [drawn(frame, from, self.dummy, 1.), hit]
    }

    /// The explosion landing at `at` on `frame`, its sparks and Charging Ball's beam.
    fn landing(&self, frame: u32, at: [f32; 2], pace: [f32; 2]) -> Spawn {
        let mut procs = self.sparks();
        if self.charging {
            procs.push(self.beam(at));
        }
        Spawn {
            layout: vec![Placement { frame, offset: at }],
            procs,
            ..self.explosion(at, pace)
        }
    }

    /// A Paladin_Ball_Lightning_obj at `at`, following the player at `pace` px a Step.
    fn explosion(&self, at: [f32; 2], pace: [f32; 2]) -> Spawn {
        Spawn {
            object: BALL.into(),
            scale: Some([BALL_START; 2]),
            grow: Some(Grow {
                lerp: BALL_LERP,
                max: Some(self.max),
                ..Grow::default()
            }),
            life: Some(BALL_LIFE),
            orbit: Some(Orbit {
                drift: Some(Drift {
                    from: at,
                    step: pace,
                }),
                spin: SPIN,
                spindown: Some(SPINDOWN),
                ..Orbit::CIRCLE
            }),
            ..Spawn::default()
        }
    }

    /// Charged Bolts' sparks the first hit of an explosion or chain lets out around it.
    fn sparks(&self) -> Vec<Proc> {
        let spark = |i: u32| Proc {
            once: true,
            ..every_hit(Spawn {
                object: SPARK.into(),
                heading: Some(360. * i as f32 / self.sparks as f32),
                offset: SPARK_OUT,
                speed: SPARK_SPEED,
                life: Some(SPARK_LIFE),
                share: unless_one(self.spark_share),
                ..Spawn::default()
            })
        };
        (0..self.sparks).map(spark).collect()
    }

    /// Charging Ball's beam from the player landed at `at` onto the enemy hit.
    fn beam(&self, at: [f32; 2]) -> Proc {
        let (dx, dy) = (at[0] - self.dummy[0], at[1] - self.dummy[1]);
        every_hit(Spawn {
            object: BEAM.into(),
            at_enemy: true,
            heading: Some((-dy).atan2(dx).to_degrees()),
            scale: Some([dx.hypot(dy) / BEAM_WIDTH, 1.]),
            life: Some(BEAM_LIFE),
            ..Spawn::default()
        })
    }

    /// A phantom ball lobbed onto the dummy, exploding where it lands with its sparks.
    fn phantom(&self) -> Spawn {
        let blast = Spawn {
            procs: self.sparks(),
            ..self.explosion(self.dummy, [0.; 2])
        };
        let lob = Spawn {
            ability: true,
            fall: Some(LOB),
            on_end: vec![blast],
            ..placed(PHANTOM_OBJ, 0, [0.; 2])
        };
        thrown(&lob, [0.; 2], self.dummy)
    }
}

/// A chain's bolt drawn from `from` to `to` on `frame`, `thick` times its sprite's height.
pub(super) fn drawn(frame: u32, from: [f32; 2], to: [f32; 2], thick: f32) -> Spawn {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    Spawn {
        ability: true,
        heading: Some((-dy).atan2(dx).to_degrees()),
        scale: Some([dx.hypot(dy) / BOLT_WIDTH, thick]),
        life: Some(FURY_LIFE),
        ..placed(BOLT, frame, [from[0] + dx / 2., from[1] + dy / 2.])
    }
}

#[cfg(test)]
#[path = "ball_lightning_parity_tests.rs"]
mod parity;
