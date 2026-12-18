//! Jotunn's Orb of Frost: TalentsJotunn case 329 (Sep 16 exe) throws 1 + Orb of Duality orbs 16°
//! apart; Jotunn_Orb_of_Frost_obj's Step_0 grows each orb, lets a salvo of icicles spiral out of
//! it every 19 frames and fades it once its destroyTimer runs out. Each
//! Jotunn_Orb_Of_Frost_Icicle_obj circles the moving orb (OrbOfFrostIcicleOrbit), then flies off
//! along its facing; Glacial Shredder's Alarm_1 rings the orb with icicles instead, and Chaining
//! Frost's icicles leave a Jotunn_Chain_Icicle_obj on the enemy they touch (skill_chain.rs).
use super::{Tree, jotunn};
use crate::skill_chain::Chain;
use crate::skill_effects::{Breakout, Dice, Drift, Orbit, Ramp, Swell};
use crate::skill_sim::{self, Grow, Spawn};

const SKILL: &str = "orb_of_frost";
const ICICLES: &str = "frost_icicles";
const MASS: &str = "frozen_mass";
const WINDS: &str = "icy_winds";
const SINGULARITY: &str = "cold_singularity";
const MULTICICLES: &str = "multicicles";
const SHREDDER: &str = "glacial_shredder";
const ENLARGENING: &str = "enlargening_frost_orb";
const DUALITY: &str = "orb_of_duality";
const CHAINING: &str = "chaining_frost";
/// Casts replayed, so Multicicles' salvo rolls show their odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x12d-L0x148).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;

/// Case 329 L0x117, L0x153: destroyTimer GetTalentInfo(329, 25) = 1.85 s. Create_0 L0x2b-L0x2c
/// and Step_0 L0x47-L0x49: the orb starts 0 big and grows 0.02 × maxScale a frame while under
/// it; once Alarm_10 sets fade, L0x4c-L0x50 take 0.04 × maxScale a frame and destroy it at 0.
const ORB_TIMER: f64 = 1.85;
const ORB_SHRINK: f64 = 0.04;
/// L0x14c-L0x14e: Orb of Duality halves maxScale and icicleRadius and keeps 0.75 of the icicles.
const DUALITY_SCALE: f64 = 0.5;
const DUALITY_ICICLES: f64 = 0.75;

/// L0x115, L0x11a-L0x11b: 5 icicles a salvo, icicleSpeed 7° and icicleRadius 4 px a frame.
/// Create_0 L8-L9 and Step_0 L0x14-L0x43: projTimer starts at 0 and a salvo resets it to 0.3 s,
/// so salvos come at ages 1, 20, 39…; L0x21-L0x22 lay icicle i at direction + 360/n × i.
const ICICLE: &str = "Jotunn_Orb_Of_Frost_Icicle_obj";
const ICICLES_BASE: f64 = 5.;
const ICICLE_TURN: f64 = 7.;
const ICICLE_SPREAD: f64 = 4.;
const SALVO_FIRST: u32 = 1;
const SALVO_EVERY: u32 = 19;
/// Icicle Create_0 L7, L0xf: orbitRadius 8, destroyTimer 0.75 s. The orb hands it orbitTimer
/// 0.35 s (orb Create_0 L0x1b); Step_0 L0x11-L0x15 release it once that runs out: it forgets
/// whom it hit and flies along image_angle (its turn + 90°, OrbOfFrostIcicleOrbit L0xd) at
/// icicleSpeed + 2. Its hit check (PDP Step_0) runs before its Step places it, a frame behind.
const ICICLE_START: f64 = 8.;
const ICICLE_TIMER: f64 = 0.75;
const ICICLE_RELEASE: u32 = 21;
const ICICLE_LAUNCH: f64 = 2.;
const ICICLE_FACE: f32 = 90.;

/// Glacial Shredder, orb Alarm_1 L0x16-L0x25: icicleAmount icicles round the orb at projDir (0)
/// plus 360/n × i, orbitRadius 28 × maxScale that never widens, image_xscale 2 × maxScale (the
/// height keeps Create_0's 0.9), orbitTimer and destroyTimer the orb's; they keep Create_0's
/// orbit_speed 7.5 and face their turn + 50° (OrbOfFrostIcicleOrbit L0xb).
const RING_RADIUS: f64 = 28.;
const RING_TURN: f64 = 7.5;
const RING_FACE: f32 = 50.;
const RING_WIDTH: f32 = 2.;
const RING_HEIGHT: f32 = 0.9;
/// Alarm_1 runs a frame after the orb is made.
const RING_FRAME: u32 = 1;

/// Chaining Frost: case 329 L0x143-L0x144 hands the icicles chainBounces (3 + 2r, GetSubTalentInfo
/// slot 10); icicle Step_0 L0x20-L0x2a: once its place meets an enemy it runs
/// OrbOfFrostIcicleChaining (a Jotunn_Chain_Icicle_obj there with its damage, image_xscale and
/// max_bounces = chainBounces, L0x24-L0x36) and sets alarm[10] = 1. The chain's single-hit list
/// is cleared at every jump: a 1-frame tick stands for it, its hits kept 3 frames apart by the
/// collision cooldown.
const CHAIN: &str = "Jotunn_Chain_Icicle_obj";
const CHAIN_TICK: f32 = 1.;

/// Enlargening Frost Orb, Step_0 L5-L0xd: every 0.5 s (Create_0 L0x16) the orb's damage grows by
/// enlargeningDamage and its maxScale by enlargeningSize, before that Step's salvo.
const ENLARGE_EVERY: u32 = 30;

/// What a cast rolls: Multicicles' extra icicles, by orb and salvo (Step_0 L0x18-L0x1c).
pub(super) struct Rolls {
    lucky: Vec<Vec<bool>>,
}

/// The cast's rolls for `orbs` orbs, `roll` deciding each salvo's from Multicicles' chance.
pub(super) fn rolls(tree: &Tree, orbs: u32, mut roll: impl FnMut(u32, u32, f32) -> bool) -> Rolls {
    let chance = tree.proc(MULTICICLES, "").map(|(chance, _)| chance);
    let salvos = salvo_ages(tree).len() as u32;
    let mut lucky = Vec::new();
    for orb in 0..orbs {
        let rolled = (0..salvos).map(|salvo| chance.is_some_and(|c| roll(orb, salvo, c)));
        lucky.push(rolled.collect());
    }
    Rolls { lucky }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let orbs = orb_count(tree);
    let mut dice = Dice::of_cast(tree.cast);
    let rolls = rolls(tree, orbs, |_, _, chance| dice.roll(chance));
    cast(spawns, tree, orbs, &rolls)
}

/// A cast of `orbs` orbs whose Multicicles rolls `lucky` decides, by orb and salvo.
#[cfg(test)]
pub(super) fn apply_rolled(
    spawns: &[Spawn],
    tree: &Tree,
    orbs: u32,
    lucky: impl Fn(u32, u32) -> bool,
) -> Vec<Spawn> {
    cast(
        spawns,
        tree,
        orbs,
        &rolls(tree, orbs, |orb, salvo, _| lucky(orb, salvo)),
    )
}

/// L0x11c, L0x14b, L0x159: 1 + Orb of Duality's orbs (the build's extra spell projectiles are the
/// replay's).
pub(super) fn orb_count(tree: &Tree) -> u32 {
    1 + tree.own(DUALITY, "projectile_count").round() as u32
}

/// The cast's orbs, fanned 16° apart (L0x157-L0x161), and their icicles.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, orbs: u32, rolls: &Rolls) -> Vec<Spawn> {
    let (Some(base), Some(fx)) = (spawns.first(), skill_sim::skill(SKILL)) else {
        return Vec::new();
    };
    let cast = Cast { tree, base };
    let orb = Spawn {
        extra: orbs.saturating_sub(1),
        ..cast.orb()
    };
    let icicles = (0..orbs).flat_map(|i| {
        let angle = fx.fanned(i, orbs);
        if tree.learned(SHREDDER) {
            cast.ring(angle)
        } else {
            let lucky = rolls.lucky.get(i as usize).map_or(&[][..], Vec::as_slice);
            cast.salvos(angle, lucky)
        }
    });
    std::iter::once(orb).chain(icicles).collect()
}

/// The ages of the orb's salvos: from age 1 every 19 frames while it has not started fading.
fn salvo_ages(tree: &Tree) -> Vec<u32> {
    if tree.learned(SHREDDER) {
        return Vec::new();
    }
    let fade = fade_age(tree);
    (0..)
        .map(|n| SALVO_FIRST + SALVO_EVERY * n)
        .take_while(|age| *age < fade)
        .collect()
}

/// The age at which Alarm_10 sets fade: the orb's destroyTimer, stretched by Skill Duration at
/// its Alarm_11.
fn fade_age(tree: &Tree) -> u32 {
    jotunn::damage_life(ORB_TIMER * SECOND, stretch(tree))
}

/// The build's Skill Duration as a share.
fn stretch(tree: &Tree) -> f64 {
    f64::from(tree.mods.duration_pct) / 100.
}

/// Steps of 0.04 × `max` a fading orb `max` big takes to reach 0, in GameMaker's doubles.
fn shrink_steps(max: f64) -> u32 {
    let (mut scale, mut steps) = (max, 0);
    while scale > 0. {
        scale -= ORB_SHRINK * max;
        steps += 1;
    }
    steps
}

/// One cast: the learned nodes and the base orb.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    base: &'a Spawn,
}

impl Cast<'_> {
    /// A node's own stat as a share, in the case's doubles.
    fn part(&self, node: &str, key: &str) -> f64 {
        f64::from(self.tree.own(node, key)) * PERCENT
    }

    fn duality(&self) -> bool {
        self.tree.learned(DUALITY)
    }

    /// L0x118, L0x14c, L0x152: maxScale 1, halved by Orb of Duality, + itself × Frozen Mass's and
    /// Glacial Shredder's size, then the build's size bonus (Alarm_11).
    fn max_scale(&self) -> f64 {
        let max = self.base.grow.and_then(|grow| grow.max);
        let mut scale = f64::from(max.unwrap_or(1.));
        if self.duality() {
            scale *= DUALITY_SCALE;
        }
        let size = self.part(MASS, "projectile_size") + self.part(SHREDDER, "projectile_size");
        scale + scale * size + f64::from(self.tree.mods.size_bonus)
    }

    /// Enlargening's damage and size steps, as shares.
    fn enlarging(&self) -> (f64, f64) {
        (
            self.part(ENLARGENING, "cold_skill_damage"),
            self.part(ENLARGENING, "projectile_size"),
        )
    }

    /// The orb's maxScale and its hits' growth after the enlargening steps up to `age`.
    fn grown(&self, age: u32) -> (f64, f64) {
        let (damage, size) = self.enlarging();
        let steps = age / ENLARGE_EVERY;
        (
            self.max_scale() + size * f64::from(steps),
            (1. + damage).powi(steps as i32),
        )
    }

    /// The orb: growing from nothing (or full at once under Glacial Shredder's Alarm_1), deadly
    /// once, fading from Alarm_10 on; Enlargening raises its hits and its cap every 0.5 s.
    fn orb(&self) -> Spawn {
        let max = self.max_scale();
        let fade = fade_age(self.tree);
        let (faded, _) = self.grown(fade);
        let (damage, size) = self.enlarging();
        let enlarges = self.tree.learned(ENLARGENING);
        let start = if self.tree.learned(SHREDDER) { max } else { 0. };
        let grow = self.base.grow.unwrap_or_default();
        Spawn {
            scale: Some([start as f32; 2]),
            grow: Some(Grow {
                max: Some(max as f32),
                ..grow
            }),
            life: Some(fade - FADE_DELAY),
            fade: shrink_steps(faded) + 1,
            shrink: (ORB_SHRINK * faded) as f32,
            swell: enlarges.then_some(Swell {
                every: ENLARGE_EVERY,
                chance: 1.,
                step: size as f32,
                damage: 0.,
                on_hit: false,
            }),
            ramp: enlarges.then_some(Ramp {
                every: ENLARGE_EVERY,
                rate: damage as f32,
                from: 0,
                cap: None,
                linear: false,
                first: None,
            }),
            ..self.base.clone()
        }
    }

    /// L0x14e, L0x12c: 5 + Frost Icicles icicles a salvo, 0.75 of them (floored) with Orb of
    /// Duality.
    fn icicle_amount(&self) -> u32 {
        let amount = ICICLES_BASE + f64::from(self.tree.own(ICICLES, "projectile_count"));
        let amount = if self.duality() {
            (amount * DUALITY_ICICLES).floor()
        } else {
            amount
        };
        amount.max(0.) as u32
    }

    /// The salvos of the orb flying at `angle`, each with Multicicles' extra icicles when its roll
    /// in `lucky` came up.
    fn salvos(&self, angle: f32, lucky: &[bool]) -> Vec<Spawn> {
        let extra = (self.tree.proc(MULTICICLES, "projectile_count"))
            .map_or(0, |(_, extra)| extra.round() as u32);
        let ages = salvo_ages(self.tree);
        let salvo = |(n, age): (usize, u32)| {
            let more = if lucky.get(n).copied().unwrap_or(false) {
                extra
            } else {
                0
            };
            let count = self.icicle_amount() + more;
            (0..count).map(move |i| self.icicle(angle, age, i, count))
        };
        ages.into_iter().enumerate().flat_map(salvo).collect()
    }

    /// The `i`-th of `count` icicles the orb flying at `angle` lets out at `age`: circling the
    /// orb from 8 px, icicleRadius wider and icicleSpeed further a frame, a frame behind.
    fn icicle(&self, angle: f32, age: u32, i: u32, count: u32) -> Spawn {
        let spread = ICICLE_SPREAD
            * if self.duality() { DUALITY_SCALE } else { 1. }
            * (1. - self.part(SINGULARITY, "skill_duration"));
        let turn = ICICLE_TURN + ICICLE_TURN * self.part(WINDS, "projectile_speed_pct");
        let (max, growth) = self.grown(age);
        let at = angle + 360. / count as f32 * i as f32;
        let orbit = Orbit {
            radius: (ICICLE_START - spread) as f32,
            spread: spread as f32,
            speed: turn as f32,
            at: at - 2. * turn as f32,
            turns: true,
            face: ICICLE_FACE,
            fly: ICICLE_FACE,
            drift: Some(self.drift(angle, age)),
            breakout: Some(Breakout {
                at: ICICLE_RELEASE + 3,
                speed: (turn + ICICLE_LAUNCH) as f32,
            }),
            ..Orbit::CIRCLE
        };
        let life = jotunn::damage_life(ICICLE_TIMER * SECOND, stretch(self.tree));
        let share = (growth != 1.).then_some(growth as f32);
        let chain = self.chain(max as f32, share);
        Spawn {
            object: ICICLE.into(),
            frame: age,
            scale: Some([max as f32; 2]),
            orbit: Some(orbit),
            clears_at: Some(ICICLE_RELEASE + 2),
            life: Some(life),
            share,
            ends_on_contact: chain.is_some(),
            chain,
            ..Spawn::default()
        }
    }

    /// Chaining Frost's chain for an icicle `scale` big dealing `share` of the hit.
    fn chain(&self, scale: f32, share: Option<f32>) -> Option<Box<Chain>> {
        if !self.tree.learned(CHAINING) {
            return None;
        }
        let spawn = Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            scale: Some([scale; 2]),
            tick: CHAIN_TICK,
            share,
            ..Spawn::default()
        };
        let bounces = self.tree.own(CHAINING, "max_targets").round().max(0.) as u32;
        Some(Box::new(Chain {
            bounces,
            spawn,
            snaps: false,
            carrier_hits: false,
        }))
    }

    /// The orb's centre as an icicle made at `age` sees it, a frame behind: it starts 16 px out
    /// along `angle` and flies deltaSpeed px a frame.
    fn drift(&self, angle: f32, age: u32) -> Drift {
        let (sin, cos) = angle.to_radians().sin_cos();
        let along = |px: f32| [cos * px, -sin * px];
        let speed = self.base.speed;
        Drift {
            from: along(self.base.offset + speed * (age as f32 - 1.)),
            step: along(speed),
        }
    }

    /// Glacial Shredder's ring round the orb flying at `angle`, made by Alarm_1.
    fn ring(&self, angle: f32) -> Vec<Spawn> {
        let max = self.max_scale() - f64::from(self.tree.mods.size_bonus);
        let count = self.icicle_amount();
        let timer = ORB_TIMER * SECOND;
        let release = timer as u32;
        let life = jotunn::damage_life(timer, stretch(self.tree));
        let icicle = |i: u32| {
            let orbit = Orbit {
                radius: (RING_RADIUS * max) as f32,
                speed: RING_TURN as f32,
                at: 360. / count as f32 * i as f32 - 2. * RING_TURN as f32,
                turns: true,
                face: RING_FACE,
                fly: RING_FACE,
                drift: Some(self.drift(angle, RING_FRAME)),
                breakout: Some(Breakout {
                    at: release + 3,
                    speed: (RING_TURN + ICICLE_LAUNCH) as f32,
                }),
                ..Orbit::CIRCLE
            };
            Spawn {
                object: ICICLE.into(),
                frame: RING_FRAME,
                scale: Some([RING_WIDTH * max as f32, RING_HEIGHT]),
                orbit: Some(orbit),
                clears_at: Some(release + 2),
                life: Some(life),
                ..Spawn::default()
            }
        };
        (0..count).map(icicle).collect()
    }
}

#[cfg(test)]
#[path = "orb_of_frost_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "orb_of_frost_tests.rs"]
mod tests;
