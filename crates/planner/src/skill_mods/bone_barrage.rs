//! Demonspawn's Bone Barrage: talent case 208 (Sep 16 exe 0x146524ee6) makes
//! Demonspawn_Bone_Barrage_Controller_obj (L0x2a6-L0x2b8), whose Steps throw 20 + Skeletal Stock's
//! and Barraging Boneswirl's 3r Demonspawn_Bone_Barrage_obj (L0x280), one every 0.075 s, each 16 px
//! out from 6 px under the player along the cursor and the controller's sway. Nova of Bones throws
//! them all in its first Step round a full circle (Step_0 L8-L0x11), Master of Boneology homes them
//! (L0x1f-L0x21) and Barraging Boneswirl circles them round the player (L0x22); Hell on Earth drops
//! Demonspawn_Bone_Barrage_Rain_obj on the enemy instead (L0x286-L0x2a0). Each hit of an object
//! holding [637] runs PC12 case 637: Explosive Density's roll for an explosion on the enemy; of a
//! bone (object 1193) holding [638] PC12 case 638: Bone Pong's roll for a chain there. What either
//! makes holds the carrier's effects but its own (InheritModifiers).
use super::Tree;
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use crate::skill_chain::chain_end;
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_motion::Accel;
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "bone_barrage";
const STOCK: &str = "skeletal_stock";
const GROWTH: &str = "bone_growth";
const SWIFT: &str = "swift_bone";
const DENSITY: &str = "explosive_density";
const PONG: &str = "bone_pong";
const NOVA: &str = "nova_of_bones";
const BONEOLOGY: &str = "master_of_boneology";
const HELL: &str = "hell_on_earth";
const SWIRL: &str = "barraging_boneswirl";
const PERCENT: f32 = 0.01;
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// L0x280: the controller's bones before the nodes add to it.
const BONES: u32 = 20;
/// Controller Step_0 L5-L0x46: a bone from its first Step, a Step after the case makes it, then
/// one every 0.075 s (4.5 frames, counted down to the sixth).
const FIRST: u32 = 1;
const EVERY: u32 = 6;
/// Controller Create_0 L5, Step_0 L0x39-L0x3c: extraDir starts at −12 and grows by 6 after each
/// bone, back to 0 from 12: −12, −6, then 0 and 6 by turns.
const OPENING: [f32; 2] = [-12., -6.];
const SWAY: [f32; 2] = [0., 6.];
/// Step_0 L0x14-L0x16: made 16 px along its direction from 6 px under the player.
const OUT: f32 = 16.;
const BELOW: f32 = 6.;
/// L0x2a9: 6 px a frame × (1 + Swift Bone's and Nova of Bones' %); Barraging Boneswirl's sets
/// 6 × (1 + 0.4r) instead (L0x277). The parent's Begin Step moves it from age 2.
const SPEED: f32 = 6.;
const STILL: u32 = 2;
/// Create_0: destroyTimer 1 s, one hit on each enemy, through them all.
pub(super) const BONE: &str = "Demonspawn_Bone_Barrage_obj";
const BONE_TIMER: f64 = 1.;
/// Master of Boneology's bone: it homes (skill_homing.rs HOMERS) and flies on.
pub(super) const HOMING: &str = "Demonspawn_Bone_Barrage_obj:Homing";
/// Barraging Boneswirl (bone Step_0): from angle 0, deltaSpeed degrees a frame round 6 px under
/// the player, 32 px out and 1.1 px wider a frame, facing 90° past its turn.
const SWIRL_RADIUS: f32 = 32.;
const SWIRL_SPREAD: f32 = 1.1;
const SWIRL_FACE: f32 = 90.;
/// L0x290: Demonspawn_Bone_Barrage_Rain_obj on the enemy, yy 320 + irandom(80), image_angle 270,
/// the case's size; Create_0 pulls it at 0.4 a frame (StepAbilityParentGravity), so it lands 40-45
/// frames in. The preview drops it from the middle height.
pub(super) const RAIN: &str = "Demonspawn_Bone_Barrage_Rain_obj";
const RAIN_HEIGHT: f32 = 360.;
const RAIN_GRAVITY: f32 = 0.4;
const RAIN_ANGLE: f32 = 270.;
/// Rain Step_0 L6-L0x16: landed, r bones 12 px round it, 360 / r apart, flying out at 6, its size
/// and damage; made in its Step, a Step behind in the sim.
const RING_OUT: f32 = 12.;
const SHARD_SPEED: f32 = 6.;
const STEP_MADE: u32 = 1;
/// PC12 638 (0x14520f9d7): a Demonspawn_Bone_Barrage_Chain_obj on the enemy, the bone's size,
/// max_bounces 2r, floor(damage × (1 + 0.15r)): a traveling chain hitting a lone dummy every 3
/// frames until its jumps run out (skill_chain.rs), a Step behind in the sim.
pub(super) const CHAIN: &str = "Demonspawn_Bone_Barrage_Chain_obj";
const CHAIN_ACTIVE: u32 = 1;
const CHAIN_TICK: f32 = 1.;
/// What the case's bones hold (L0x282-L0x283): both procs.
const ALL: Held = Held {
    density: true,
    pong: true,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy` and the bones aimed along +x.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &impl Fate) -> Vec<Spawn> {
    aimed(tree, dummy, AIM, fate)
}

/// The cast with the bones aimed `aim` degrees.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32, fate: &impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim, fate);
    if tree.learned(HELL) {
        vec![cast.rain()]
    } else if tree.learned(NOVA) {
        cast.nova()
    } else {
        cast.barrage()
    }
}

/// Which collision effects a carrier still holds: Explosive Density's [637], Bone Pong's [638].
#[derive(Clone, Copy)]
struct Held {
    density: bool,
    pong: bool,
}

/// One cast: the tree, where it lands and how its bones fly.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    aim: f32,
    count: u32,
    speed: f32,
    scale: f32,
    /// Master of Boneology's 0.5r of the damage (L0x270), 1 without it.
    share: f32,
    homes: bool,
    swirls: bool,
    bounces: u32,
    /// Whether the procs are laid out at their odds, as the engine averages them.
    weighs: bool,
    life: u32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32, fate: &impl Fate) -> Self {
        let extra = tree.own(STOCK, "projectile_count") + tree.own(SWIRL, "projectile_count");
        let swirls = tree.learned(SWIRL);
        let faster = if swirls {
            tree.own(SWIRL, "projectile_speed_pct")
        } else {
            tree.own(SWIFT, "projectile_speed_pct") + tree.own(NOVA, "projectile_speed_pct")
        };
        let share = if tree.learned(BONEOLOGY) {
            tree.own(BONEOLOGY, "of_total_damage") * PERCENT
        } else {
            1.
        };
        let bounces = tree.proc(PONG, "projectile_bounces");
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        Self {
            tree,
            dummy,
            aim,
            count: BONES + extra as u32,
            speed: SPEED * (1. + faster * PERCENT),
            scale: 1. + tree.own(GROWTH, "projectile_size") * PERCENT + tree.mods.size_bonus,
            share,
            homes: tree.learned(BONEOLOGY) && !swirls,
            swirls,
            bounces: bounces.map_or(0, |(_, bounces)| bounces as u32),
            weighs: fate.weighs(),
            life: damage_life(BONE_TIMER * SECOND, stretch),
        }
    }

    /// The controller's bones, one a sway apart every 0.075 s.
    fn barrage(&self) -> Vec<Spawn> {
        let thrown = |i: u32| {
            let sway = OPENING.get(i as usize).copied();
            let sway = sway.unwrap_or(SWAY[i as usize % 2]);
            self.bone(FIRST + EVERY * i, self.aim + sway, self.share)
        };
        (0..self.count).map(thrown).collect()
    }

    /// Nova of Bones: every bone in the controller's first Step, round a full circle from the aim,
    /// dealing 0.35r of the damage each.
    fn nova(&self) -> Vec<Spawn> {
        let share = self.share * self.tree.own(NOVA, "of_total_damage") * PERCENT;
        let turn = FULL_TURN / self.count as f32;
        let thrown = |i: u32| self.bone(FIRST, self.aim + turn * i as f32, share);
        (0..self.count).map(thrown).collect()
    }

    /// A bone made `frame` frames into the cast, heading `heading` from 16 px out, dealing
    /// `share`: flying straight, homing or circling the player.
    fn bone(&self, frame: u32, heading: f32, share: f32) -> Spawn {
        let from = along([0., BELOW], heading, OUT);
        let carrier = self.carrier(share, self.life);
        if self.swirls {
            return Spawn {
                frame,
                orbit: Some(self.swirl()),
                ..carrier
            };
        }
        if self.homes {
            return Spawn {
                object: HOMING.into(),
                layout: vec![Placement {
                    frame,
                    offset: from,
                }],
                heading: Some(heading),
                speed: self.speed,
                accel: Some(Accel {
                    from: 0.,
                    step: self.speed,
                    rate: 0.,
                    steer: None,
                }),
                ..carrier
            };
        }
        Spawn {
            frame,
            orbit: Some(flight(from, heading, self.speed, STILL)),
            ..carrier
        }
    }

    /// Barraging Boneswirl's circle round the player.
    fn swirl(&self) -> Orbit {
        Orbit {
            radius: SWIRL_RADIUS,
            speed: self.speed,
            below: BELOW,
            spread: SWIRL_SPREAD,
            turns: true,
            face: SWIRL_FACE,
            ..Orbit::CIRCLE
        }
    }

    /// What every bone is: its size, share, life and hit effects.
    fn carrier(&self, share: f32, life: u32) -> Spawn {
        Spawn {
            object: BONE.into(),
            life: Some(life),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            share: unless_one(share),
            procs: self.procs(share, ALL),
            ..Spawn::default()
        }
    }

    /// Hell on Earth's rain on the enemy and the ring of bones it breaks into on landing.
    fn rain(&self) -> Spawn {
        let count = self.tree.own(HELL, "projectile_count") as u32;
        let turn = FULL_TURN / count.max(1) as f32;
        let shards = (0..count).map(|i| self.shard(turn * i as f32));
        Spawn {
            object: RAIN.into(),
            layout: vec![Placement {
                frame: 0,
                offset: self.dummy,
            }],
            heading: Some(RAIN_ANGLE),
            ability: true,
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            fall: Some(Fall {
                height: RAIN_HEIGHT,
                gravity: RAIN_GRAVITY,
                ..Fall::default()
            }),
            on_end: shards.collect(),
            ..Spawn::default()
        }
    }

    /// One of the rain's bones, 12 px out from it along `heading`.
    fn shard(&self, heading: f32) -> Spawn {
        let from = along(self.dummy, heading, RING_OUT);
        Spawn {
            orbit: Some(flight(from, heading, SHARD_SPEED, STEP_MADE)),
            active_from: Some(STEP_MADE),
            ..self.carrier(self.share, self.life - STEP_MADE)
        }
    }

    /// What a hit of a carrier dealing `share` and holding `held` makes, 637 before 638.
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if held.density
            && let Some((chance, damage)) = self.tree.proc(DENSITY, "of_total_damage")
        {
            let (chance, part) = odds(self.weighs, chance, share * damage * PERCENT);
            procs.push(rolled(chance, self.explosion(part)));
        }
        if held.pong
            && let Some((chance, damage)) = self.tree.proc(PONG, "arcane_skill_damage")
        {
            let rest = Held {
                pong: false,
                ..held
            };
            let (chance, part) = odds(self.weighs, chance, share * (1. + damage * PERCENT));
            procs.push(rolled(chance, self.chain(part, rest)));
        }
        procs
    }

    /// Explosive Density's explosion on the enemy, its carrier's size, dealing `share`; it holds
    /// neither proc (InheritModifiers skips 637 and 638).
    fn explosion(&self, share: f32) -> Spawn {
        Spawn {
            at_enemy: true,
            share: Some(share),
            ..explosion(self.scale)
        }
    }

    /// Bone Pong's chain on the enemy, dealing `share`.
    fn chain(&self, share: f32, held: Held) -> Spawn {
        Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            tick: CHAIN_TICK,
            active_from: Some(CHAIN_ACTIVE),
            life: Some(chain_end(self.bounces, 0.) - 1),
            share: Some(share),
            procs: self.procs(share, held),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "bone_barrage_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "bone_barrage_tests.rs"]
mod tests;
