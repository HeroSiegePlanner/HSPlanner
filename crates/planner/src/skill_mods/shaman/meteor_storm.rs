//! Shaman's Meteor Storm: TalentsShaman case 224 (Sep 16 exe 0x14654e1f0) makes a
//! Shaman_Meteor_Storm_Controller_obj at the cursor, or with Back into Orbit 1 + its 3 + r of them
//! 360 / n° apart round the player (L0x2d3-L0x2f5). skillAmount is floor(20 × (1 + Extended
//! Meteorshower's 15r % + Rain from Hell's 40r %)), on twice 20 with Storm of Comets, and
//! skillRadius floor(96 × (1 + Massive Stone's 15r % − Concentrated Shattering's 15r % + Storm of
//! Comets' 50r % + the size bonus)) (L0x295-L0x2c9). The controller's Step_0 (0x149db0fa0) drops
//! two Shaman_Meteor_Storm_obj at lengthdir(irandom(skillRadius), irandom(360)) from it while
//! skillAmount is above 0, taking 2 off it, then waits 0.075 s: a pair on its first Step and every
//! 6 frames after (L0x1f-L0x3e). Astroheated Shower keeps it 6 px under the player, waits 0.2 s and
//! never counts down (L0x16-L0x18, L0x37-L0x38); Back into Orbit's controllers stand 130 px from
//! the player, 5° further round each Step (Create_0, L0x1a-L0x1d); Heat-Seeking Storm's heads for
//! the enemy at 2 × (1 + 15r %) px a frame once its 0.1 s skillFollowTimer runs out (L0x3-L0x11).
//! A meteor falls 260 px under gravityPower 1.25 and its Destroy_0 leaves an Explosion_Item_obj
//! (L0x3-L0x13). Rolling Meteorite's roll in its Alarm_0 ([663], L0x26-L0x27) rolls it on landing,
//! deadly, 3 px a frame for 1.5 s away from the controller (Step_0 L0x4-L0x9, controller L0x2c),
//! and it explodes where it stops. Destroy_0 rolls Meteoric Fragmentation for each of its five
//! pieces ([662], L0x1f-L0x36): a lucky one flies a Marksman_Frag_Grenade_Shrapnel_obj 8 px out
//! at 72 i°, the k-th made with x = 0, 0.5, 1 over and over: 2 + x px a frame from yy 12 + 4x at
//! zSpeed 1 + x, under the shrapnel's gravity 0.15. No event turns the meteor's or the pieces'
//! masks (image_angle 0); the pieces wear the meteor's Shaman_Meteor_Shred_spr (L0x15-L0x26).
use crate::skill_effects::Dice;
use crate::skill_mods::{Tree, pyro};
use crate::skill_sim::{Fall, Placement, Spawn};

const SKILL: &str = "meteor_storm";
const METEOR: &str = "Shaman_Meteor_Storm_obj";
const INDICATOR: &str = "Skill_Ground_Effect_obj";
const SHRAPNEL: &str = "Marksman_Frag_Grenade_Shrapnel_obj";
const MASSIVE: &str = "massive_stone";
const CONCENTRATED: &str = "concentrated_shattering";
const EXTENDED: &str = "extended_meteorshower";
const RAIN: &str = "rain_from_hell";
const SEEKING: &str = "heat_seeking_storm";
const FRAGMENTATION: &str = "meteoric_fragmentation";
const ROLLING: &str = "rolling_meteorite";
const ASTROHEATED: &str = "astroheated_shower";
const COMETS: &str = "storm_of_comets";
const ORBIT: &str = "back_into_orbit";
/// Nodes that change what a cast drops; without them it drops the base use's meteors.
const SHAPING: [&str; 10] = [
    MASSIVE,
    CONCENTRATED,
    EXTENDED,
    RAIN,
    SEEKING,
    FRAGMENTATION,
    ROLLING,
    ASTROHEATED,
    COMETS,
    ORBIT,
];
/// zpm1: the case turns a node's percent into a share.
const PERCENT: f64 = 0.01;
/// L0x29e-L0x2c9: skillAmount 20 and skillRadius 96; Storm of Comets doubles the amount and makes
/// the meteors skillSize 2 big (L0x2b9-L0x2ba).
const METEORS: f64 = 20.;
const RADIUS: f64 = 96.;
const COMET_METEORS: f64 = 2.;
const COMET_SIZE: f32 = 2.;
/// Controller Step_0 L0x21-L0x3e: two meteors a drop; skillTimer 0.075 s, or 0.2 s with
/// Astroheated Shower, run out a frame after they reach 0.
const PER_DROP: u32 = 2;
const FIRST_DROP: u32 = 1;
const DROP_EVERY: u32 = 6;
const ASTRO_EVERY: u32 = 13;
/// L0x3-L0x11: skillFollowTimer 0.1 s, then 2 × (1 + 15r %) px a frame at the enemy.
const FOLLOW_WAIT: u32 = 6;
const FOLLOW_SPEED: f64 = 2.;
/// L0x16-L0x1d: 6 px under the player; Back into Orbit's controllers 130 px out, 5° a Step.
const BELOW: f32 = 6.;
const ORBIT_OUT: f32 = 130.;
const ORBIT_TURN: f32 = 5.;
/// Meteor Step_0 L0x5-L0x9: deltaSpeed 3 until destroyTimer's 1.5 s run out.
const ROLL_SPEED: f32 = 3.;
const ROLL_LIFE: u32 = 90;
/// Meteor Destroy_0 L0x15-L0x36.
const PIECES: u32 = 5;
const PIECE_OUT: f32 = 8.;
const PIECE_SPEED: f32 = 2.;
const PIECE_LIFT: f32 = 1.;
const PIECE_HEIGHT: f32 = 12.;
const PIECE_RISE: f32 = 4.;
const PIECE_STEP: f32 = 0.5;
const PIECE_STEPS: u32 = 3;
const PIECE_GRAVITY: f32 = 0.15;
/// Ability_Indicator_spr is 91 px across.
const INDICATOR_PX: f32 = 91.;
const FULL_TURN: u32 = 360;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(meteor) = spawns.iter().find(|spawn| spawn.object == METEOR) else {
        return spawns.to_vec();
    };
    if !SHAPING.iter().any(|node| tree.learned(node)) && tree.mods.size_bonus == 0. {
        return spawns.to_vec();
    }
    let cast = Cast::new(meteor, tree);
    let mut made = cast.spawns(&mut Dice::of_cast(tree.cast));
    let indicator = spawns.iter().find(|spawn| spawn.object == INDICATOR);
    made.extend(indicator.filter(|_| cast.marks()).map(|spawn| Spawn {
        scale: Some([2. * cast.radius as f32 / INDICATOR_PX; 2]),
        ..spawn.clone()
    }));
    made
}

/// One drop: the frame and where its controller is.
#[derive(Clone, Copy, Debug)]
struct Drop {
    frame: u32,
    at: [f32; 2],
}

/// One cast: what case 224 hands its controllers.
struct Cast<'a> {
    meteor: &'a Spawn,
    /// skillAmount: meteors the controller drops, two at a time while it is above 0.
    amount: u32,
    /// skillRadius, px; below 0 past Concentrated Shattering's rank 6, played at its size.
    radius: u32,
    /// skillFollow: px a frame toward the enemy.
    follow: Option<f32>,
    astro: bool,
    /// Back into Orbit's controllers, or none.
    orbits: Option<u32>,
    /// skillSize: the meteors' scale.
    size: f32,
    /// [663] and [662]: Rolling Meteorite's and Meteoric Fragmentation's odds.
    rolls: f32,
    breaks: f32,
}

impl<'a> Cast<'a> {
    fn new(meteor: &'a Spawn, tree: &Tree) -> Self {
        let part = |node: &str, key: &str| f64::from(tree.own(node, key)) * PERCENT;
        let comets = tree.learned(COMETS);
        let base = if comets {
            METEORS * COMET_METEORS
        } else {
            METEORS
        };
        let more = part(EXTENDED, "skill_duration") + part(RAIN, "skill_duration");
        let area = part(MASSIVE, "area_of_effect")
            + part(CONCENTRATED, "area_of_effect")
            + part(COMETS, "area_of_effect")
            + f64::from(tree.mods.size_bonus);
        let odds = |node: &str| tree.proc(node, "").map_or(0., |(chance, _)| chance);
        Self {
            meteor,
            amount: (base + base * more).floor() as u32,
            radius: (RADIUS + RADIUS * area).floor().abs() as u32,
            follow: tree.learned(SEEKING).then(|| {
                let speed = FOLLOW_SPEED + FOLLOW_SPEED * part(SEEKING, "movement_speed");
                speed as f32
            }),
            astro: tree.learned(ASTROHEATED),
            orbits: tree
                .learned(ORBIT)
                .then(|| 1 + tree.own(ORBIT, "projectile_count").round().max(0.) as u32),
            size: if comets { COMET_SIZE } else { 1. },
            rolls: odds(ROLLING),
            breaks: odds(FRAGMENTATION),
        }
    }

    /// The controllers case 224 makes.
    fn controllers(&self) -> u32 {
        self.orbits.unwrap_or(1)
    }

    /// L0x2f0: only a controller at the cursor shows its area.
    fn marks(&self) -> bool {
        self.orbits.is_none() && !self.astro
    }

    /// The drops of the `nth` controller, Step by Step from its first: the follow sets its
    /// course and built-in motion moves it after the drop; the player's position overrides it.
    /// Astroheated Shower's never runs out, so the preview plays the drops one cast would make.
    fn drops(&self, nth: u32) -> Vec<Drop> {
        let count = self.amount.div_ceil(PER_DROP) as usize;
        let every = if self.astro { ASTRO_EVERY } else { DROP_EVERY };
        let dummy = [pyro::cursor(SKILL)[0], 0.];
        let start = FULL_TURN as f32 * nth as f32 / self.controllers() as f32;
        let (mut at, mut wait, mut velocity) = (pyro::cursor(SKILL), FOLLOW_WAIT, None);
        let mut drops = Vec::with_capacity(count);
        let mut step = FIRST_DROP;
        while drops.len() < count {
            if let Some(speed) = self.follow {
                wait = wait.saturating_sub(1);
                if wait == 0 || velocity.is_some() {
                    velocity = Some(pyro::lengthdir(speed, pyro::toward(at, dummy)));
                }
            }
            if self.astro {
                at = [0., BELOW];
            }
            if self.orbits.is_some() {
                let turned = start + ORBIT_TURN * (step - FIRST_DROP + 1) as f32;
                let [x, y] = pyro::lengthdir(ORBIT_OUT, turned);
                at = [x, BELOW + y];
            }
            if (step - FIRST_DROP).is_multiple_of(every) {
                drops.push(Drop { frame: step, at });
            }
            if let Some([x, y]) = velocity {
                at = [at[0] + x, at[1] + y];
            }
            step += 1;
        }
        drops
    }

    /// Every controller's meteors, the first controller's first ones where the base use drops
    /// them (stretched to the radius), the rest at their dice's spots and rolls.
    fn spawns(&self, dice: &mut Dice) -> Vec<Spawn> {
        let stretch = self.radius as f32 / RADIUS as f32;
        let laid: Vec<[f32; 2]> = self.meteor.layout.iter().map(|p| p.offset).collect();
        let mut made = Vec::new();
        for nth in 0..self.controllers() {
            let mut dropped = 0;
            for drop in self.drops(nth) {
                for _ in 0..PER_DROP {
                    let spot = match laid.get(dropped).filter(|_| nth == 0) {
                        Some(&[x, y]) => [x * stretch, y * stretch],
                        None => spot(dice, self.radius),
                    };
                    dropped += 1;
                    let rolled = dice.roll(self.rolls);
                    let lucky: Vec<bool> = (0..PIECES).map(|_| dice.roll(self.breaks)).collect();
                    made.push(self.meteor_at(drop, spot, rolled, &lucky));
                }
            }
        }
        made
    }

    /// A meteor dropped `spot` px from its controller: it falls, then rolls if `rolled`, and
    /// ends in its blast and the pieces whose rolls in `lucky` came up.
    fn meteor_at(&self, drop: Drop, spot: [f32; 2], rolled: bool, lucky: &[bool]) -> Spawn {
        let away = if spot == [0., 0.] {
            0.
        } else {
            pyro::toward([0., 0.], spot)
        };
        let mut end = self.meteor.on_end.clone();
        end.extend(pieces(lucky));
        let on_end = if rolled {
            vec![self.rolling(away, end)]
        } else {
            end
        };
        Spawn {
            layout: vec![Placement {
                frame: drop.frame,
                offset: [drop.at[0] + spot[0], drop.at[1] + spot[1]],
            }],
            target: false,
            scale: Some([self.size; 2]),
            on_end,
            ..self.meteor.clone()
        }
    }

    /// The meteor rolling on from where it lands, deadly at once, ending in `end`.
    fn rolling(&self, away: f32, end: Vec<Spawn>) -> Spawn {
        Spawn {
            object: METEOR.into(),
            heading: Some(away),
            faces: Some(0.),
            speed: ROLL_SPEED,
            life: Some(ROLL_LIFE),
            active_from: Some(0),
            scale: Some([self.size; 2]),
            on_end: end,
            ..Spawn::default()
        }
    }
}

/// Controller Step_0 L0x23-L0x25: lengthdir(irandom(radius), irandom(360)).
fn spot(dice: &mut Dice, radius: u32) -> [f32; 2] {
    let heading = pyro::irandom(dice, FULL_TURN);
    pyro::lengthdir(pyro::irandom(dice, radius), heading)
}

/// Destroy_0's pieces whose rolls in `lucky` came up, the i-th at 72 i°.
fn pieces(lucky: &[bool]) -> Vec<Spawn> {
    let made = lucky.iter().enumerate().filter(|(_, lucky)| **lucky);
    let piece_of = |(k, (i, _))| piece(i as u32, k as u32);
    made.enumerate().map(piece_of).collect()
}

/// The piece Destroy_0 makes at the i-th of its five turns as its k-th.
fn piece(i: u32, k: u32) -> Spawn {
    let x = (k % PIECE_STEPS) as f32 * PIECE_STEP;
    Spawn {
        object: SHRAPNEL.into(),
        heading: Some(FULL_TURN as f32 / PIECES as f32 * i as f32),
        faces: Some(0.),
        offset: PIECE_OUT,
        speed: PIECE_SPEED + x,
        fall: Some(Fall {
            height: PIECE_HEIGHT + PIECE_RISE * x,
            height_step: 0.,
            z_speed: PIECE_LIFT + x,
            gravity: PIECE_GRAVITY,
        }),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "meteor_storm_parity_tests.rs"]
mod parity;
