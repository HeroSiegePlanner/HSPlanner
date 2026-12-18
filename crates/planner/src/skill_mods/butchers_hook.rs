//! Butcher's Hook: TalentsButcher case 375 (Sep 16 exe 0x1467f8f7c) makes `amount` (L0x2b9: one)
//! Butcher_Butchers_Hook_obj at the player (L0x302). Each circles the player from orbitAngle =
//! the aim − 90 × (i + 1) (L0x2f8), its circle widening 1.65 px a Step while its life is under
//! its lifetime, then narrowing 8 px a Step until it ends at 16 px (Step_0 L0x47-L0x58). Its mask
//! stays unturned (only Welcome to Hell sets image_angle, Alarm_1 L0x15) while Draw_0 turns the
//! sprite to orbitAngle. A circling hook hits an enemy once a turn, as the user saw it do in the
//! Sep 16 build, though none of its events, Player_Damage_Parent_obj's or the dummy's clear its
//! hit list (Create_0 L0xc singleHit; PDP's m_EnemySingleHitMap, anon@4995 of its Create_0, files
//! every hit in the hook's own singleHitMap; its Step_0 turns resetAngle, L0x24, L0x48-L0x4b,
//! only for the swoosh): modelled as Hookstorm's clear, one forget per 360° of its own turn, read
//! after the next check. Each hit deals damage[0] only (L0x310), the physical part. Hook
//! Discharge adds a hook on a once-a-cast roll (L0x2c8-L0x2c9); Master of Meat Hooks adds r hooks
//! 0.4 big, spread evenly from the aim (L0x2e2-L0x2e5, L0x2ff); Welcome to Hell throws one hook
//! along the aim and back instead, which never turns (L0x2e7-L0x2e9, L0x2fb); Concussive Blow
//! ends the circling after 540° and flies the hook on (Step_0 L0x32-L0x3d). Fresh Meat and Pierce
//! the Torso roll once a cast and make no object. The dummy is never captured (Attack_Dummy_obj
//! sets enemyModifier[26]): no pull, and no Concussive Blow explosion, which needs a captured
//! enemy (Destroy_0).
use super::Tree;
use super::flash_freeze::Fate;
use crate::skill_effects::{Breakout, Dice, Narrow, Orbit};
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "butchers_hook";
const ANGER: &str = "everlasting_anger";
const RAGE: &str = "backed_by_rage";
const DISCHARGE: &str = "hook_discharge";
const CARRIER: &str = "carcass_carrier";
const CONCUSSIVE: &str = "concussive_blow";
const VELOCITY: &str = "critical_velocity";
const MASTER: &str = "master_of_meat_hooks";
const HELL: &str = "welcome_to_hell";
/// Casts replayed, so Hook Discharge's roll shows its odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x2c3-L0x2e8).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
const FULL_TURN: f32 = 360.;

/// Butcher_Butchers_Hook_obj (object 705): L0x2b1 lifetime 1.75 s, L0x2b3 orbit_speed 7° a Step,
/// L0x2b4 1 big; L0x2ed-L0x2ef add the lifetime, turn and size nodes' shares to them.
pub(super) const HOOK: &str = "Butcher_Butchers_Hook_obj";
const LIFETIME: f64 = 1.75;
const TURN: f64 = 7.;
/// L0x2f8: hook i starts 90 × (i + 1) degrees clockwise of the aim.
const QUARTER: f32 = 90.;
/// Create_0 L0x25 orbitRadius 1; Step_0 L0x53 widens it 1.65 px a Step while life < lifetime,
/// then L0x55-L0x58 narrow it 8 px a Step while it is over 16 px, else end the hook.
const RADIUS: f32 = 1.;
const WIDEN: f32 = 1.65;
const NARROW: f32 = 8.;
const NARROWEST: f32 = 16.;
/// Step_0's event_inherited (L1) runs the parent's enemy hit check (Player_Damage_Parent_obj Step_0
/// L0x32-L0x42) before the hook turns and is placed round the player (L0x22, L0x5f-L0x60): a check
/// sees the Step before, the first turn made at age 1.
const PLACED: u32 = 2;
/// Master of Meat Hooks (L0x2e5): 0.4 big.
const SMALL: f32 = 0.4;
/// Concussive Blow (Step_0 L0x34-L0x3d): once its concussiveAngle, turned with orbitAngle, reaches
/// 540° the hook stops circling and flies along the direction it was made with (never updated),
/// at the distance to (xTarget, yTarget) over the time a fall from yy 12 at zSpeed 2 under
/// gravity 0.15 takes. Nothing on its way sets xTarget/yTarget (Create_0 L0x21-L0x22 leave them 0),
/// so that is the room's origin, taken 1000 px off; it would end within 8 px of it (L0x40), which
/// it never reaches.
const SLAM: f64 = 540.;
const SLAM_RISE: f32 = 2.;
const SLAM_GRAVITY: f32 = 0.15;
const SLAM_HEIGHT: f32 = 12.;
const ROOM_ORIGIN: f32 = 1000.;
/// Welcome to Hell: Alarm_1 L0x13-L0x16 sets returningTimer 0.365 s and deltaSpeed 9 and turns the
/// hook to the aim; Step_0 L0x69-L0x6c speeds it to 13 once the timer is out, L0x6f-L0x72 then
/// head it home and end it within 48 px of the player.
const HELL_TIMER: f64 = 0.365;
const HELL_OUT: f32 = 9.;
const HELL_BACK: f32 = 13.;
const HELL_NEAR: f32 = 48.;
const BACK: f32 = 180.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, &mut Dice::of_cast(tree.cast))
}

/// The cast aimed along +x, Hook Discharge's roll decided by `fate`.
pub(super) fn cast(tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    aimed(tree, AIM, fate)
}

/// The cast aimed `aim` degrees: Welcome to Hell's one hook, or the circling hooks with Hook
/// Discharge's one more where its roll comes up (each layout at its weight).
pub(super) fn aimed(tree: &Tree, aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, aim);
    if tree.learned(HELL) {
        return vec![cast.hell()];
    }
    let chance = tree.proc(DISCHARGE, "").map_or(0., |(chance, _)| chance);
    let [lucky, unlucky] = fate.split(chance);
    let layouts = [(cast.amount() + 1, lucky), (cast.amount(), unlucky)];
    let kept = layouts.into_iter().filter(|(_, weight)| *weight > 0.);
    kept.flat_map(|(amount, weight)| cast.hooks(amount, weight))
        .collect()
}

/// Steps a hook widens its circle: one a Step while its life, counted up from 0, is under its
/// lifetime of `frames` (Step_0 L0x47, L0x52).
pub(super) fn widening(frames: f64) -> u32 {
    frames.max(0.).ceil() as u32
}

/// The Step, before the one at age `within`, whose turn takes a hook turning `turn` degrees a
/// Step to 540° (Step_0 L0x25, L0x34), the turns added up as the game adds them.
pub(super) fn slam_age(turn: f64, within: u32) -> Option<u32> {
    let mut turned = 0.;
    (1..within).find(|_| {
        turned += turn;
        turned >= SLAM
    })
}

/// Frames a Concussive Blow hook takes to its target (Step_0 L0x3c): the fall from yy 12.
fn slam_frames() -> f32 {
    let rise = SLAM_RISE;
    (rise + (rise * rise + 2. * SLAM_GRAVITY * SLAM_HEIGHT).sqrt()) / SLAM_GRAVITY
}

/// One cast: the tree, the aim, the share of the skill's hit a hook deals and its size.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    aim: f32,
    /// damage[0], the physical part.
    share: f32,
    scale: f32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, aim: f32) -> Self {
        let small = if tree.learned(MASTER) { SMALL } else { 1. };
        let carrier = tree.own(CARRIER, "projectile_size") * PERCENT as f32;
        Self {
            tree,
            aim,
            share: 1. - tree.mods.elemental,
            scale: small * (1. + carrier) + tree.mods.size_bonus,
        }
    }

    /// A node's share as the case takes it: its percent × zpm1 (L0x2c3-L0x2e0).
    fn part(&self, node: &str, key: &str) -> f64 {
        f64::from(self.tree.own(node, key)) * PERCENT
    }

    /// Hooks before Hook Discharge's: one, and Master of Meat Hooks' r (L0x2b9, L0x2e3).
    fn amount(&self) -> u32 {
        1 + self.tree.own(MASTER, "projectile_count").round().max(0.) as u32
    }

    /// Frames of a hook's lifetime: 1.75 s and the shares of Everlasting Anger and Critical
    /// Velocity's second value (L0x2c3, L0x2e0, L0x2ed). The build's Skill Duration never
    /// reaches it: Player_Damage_Parent_obj Alarm_11 stretches only destroyTimer.
    fn lifetime(&self) -> f64 {
        let frames = LIFETIME * SECOND;
        let pool = self.part(ANGER, "skill_duration") + self.part(VELOCITY, "skill_duration");
        frames + frames * pool
    }

    /// Degrees a hook turns a Step: 7 and Backed by Rage's share (L0x2c4, L0x2ee).
    fn turn(&self) -> f64 {
        TURN + TURN * self.part(RAGE, "projectile_speed_pct")
    }

    /// Where hook `i` of `amount` starts round the player: spread evenly from the aim with Master
    /// of Meat Hooks (L0x2ff), else 90 × (i + 1) degrees clockwise of it (L0x2f8).
    fn start(&self, i: u32, amount: u32) -> f32 {
        if self.tree.learned(MASTER) {
            self.aim + FULL_TURN * i as f32 / amount as f32
        } else {
            self.aim - QUARTER * (i + 1) as f32
        }
    }

    fn hooks(&self, amount: u32, weight: f32) -> impl Iterator<Item = Spawn> + '_ {
        (0..amount).map(move |i| self.hook(self.start(i, amount), weight))
    }

    /// A hook circling out from `at` degrees, dealing `weight` of its share.
    fn hook(&self, at: f32, weight: f32) -> Spawn {
        let turn = self.turn();
        let grows = widening(self.lifetime());
        let widest = RADIUS + WIDEN * grows as f32;
        let reeled = ((widest - NARROWEST) / NARROW).ceil().max(0.) as u32;
        let orbit = Orbit {
            radius: RADIUS - WIDEN,
            spread: WIDEN,
            widest: Some(widest),
            narrow: Some(Narrow {
                from: grows + 1,
                step: NARROW,
            }),
            speed: turn as f32,
            at,
            from: PLACED,
            clears: true,
            late: true,
            ..Orbit::CIRCLE
        };
        let life = grows + reeled + 2;
        let slammed = self.tree.learned(CONCUSSIVE).then(|| slam_age(turn, life));
        let (orbit, life) = match slammed.flatten() {
            Some(switch) => {
                let flight = slam_frames();
                let slam = Orbit {
                    breakout: Some(Breakout {
                        at: switch + 1,
                        speed: ROOM_ORIGIN / flight,
                    }),
                    fly: -(turn as f32) * (switch - 1) as f32,
                    ..orbit
                };
                (slam, switch + 1 + flight.ceil() as u32)
            }
            None => (orbit, life),
        };
        Spawn {
            orbit: Some(orbit),
            life: Some(life),
            ..self.object(weight)
        }
    }

    /// Welcome to Hell's hook: out 9 px a Step along the aim from its second Step to the Step its
    /// returningTimer runs out, then back 13 px a Step until within 48 px of the player.
    fn hell(&self) -> Spawn {
        let switch = (HELL_TIMER * SECOND).ceil() as u32;
        let out = HELL_OUT * (switch - 1) as f32;
        let home = ((out - HELL_NEAR) / HELL_BACK).floor() as u32 + 1;
        Spawn {
            orbit: Some(Orbit {
                radius: -(PLACED as f32) * HELL_OUT,
                spread: HELL_OUT,
                widest: Some(out),
                at: self.aim,
                turns: true,
                from: PLACED,
                breakout: Some(Breakout {
                    at: switch + 2,
                    speed: HELL_BACK,
                }),
                fly: BACK,
                ..Orbit::CIRCLE
            }),
            life: Some(switch + 2 + home),
            ..self.object(1.)
        }
    }

    /// A hook of the cast's size dealing `weight` of its share.
    fn object(&self, weight: f32) -> Spawn {
        let share = self.share * weight;
        Spawn {
            object: HOOK.into(),
            scale: (self.scale != 1.).then_some([self.scale; 2]),
            share: (share != 1.).then_some(share),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "butchers_hook_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "butchers_hook_tests.rs"]
mod tests;
