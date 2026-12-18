//! Demonspawn's Bone Fragments: talent case 200 (Sep 16 exe 0x1464ffbc6) throws 3 + Heterotopic
//! Ossification's 2r Demonspawn_Bone_Fragment_obj, Bone Frenzy's once-a-cast roll 2r more
//! (L0x28, L0x2c-L0x2d), 8° apart about the aim from 8 px out (L0x6d-L0x72), at 9 × (1 + Demon's
//! Fury's 0.1r) px a frame (L0x2a, L0x76); Bone Cannonade's roll throws the volley twice in the
//! same frame (L0x34-L0x35, alarm[0] unused). Each lobs from 12 px up and lands ~37 frames in; one
//! whose centre meets the enemy stops there (projType 1, StepDamageParentCheckCollisions
//! L0x62-L0x70) unless Sharp Bonerangs or Demon's Grip make it fly on (L0x43, L0x47); Smart Bone
//! homes them (L0x4e, L0x78-L0x7a). Each hit of an object holding [639] runs PC12 case 639:
//! Exoskeletal's roll for an Impale hitbox on the enemy; of one holding [640] PC12 case 640:
//! Bloodshed's ripple on the bleeding enemy. What either makes holds the carrier's effects but its
//! own (InheritModifiers). Bone Altar replaces the volleys with an altar shooting them (L0x5d-L0x6b).
use super::Tree;
use super::demonspawn::{odds, rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use crate::skill_centre::Drift;
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_motion::Accel;
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "bone_fragments";
const HETEROTOPIC: &str = "heterotopic_ossification";
const FRENZY: &str = "bone_frenzy";
const CANNONADE: &str = "bone_cannonade";
const FURY: &str = "demons_fury";
const DIPPED: &str = "blood_dipped_fragments";
const EXOSKELETAL: &str = "exoskeletal";
const BLOODSHED: &str = "bloodshed";
const BONERANGS: &str = "sharp_bonerangs";
const GRIP: &str = "demons_grip";
const ALTAR: &str = "bone_altar";
const SMART: &str = "smart_bone";
/// Casts replayed, so the case's once-a-cast rolls show their odds.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
const SECOND: f32 = 60.;
const FULL_TURN: f32 = 360.;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// L0x28: the volley before the nodes add to it.
const FRAGMENTS: u32 = 3;
/// L0x6d-L0x72: fragment j of n turns 8 × (j − (n − 1) / 2)° off the aim, made 8 px out along it.
const FAN: f32 = 8.;
const OUT: f32 = 8.;
/// L0x76: 9 px a frame before Demon's Fury; the parent's Begin Step moves it from age 2.
const SPEED: f32 = 9.;
const STILL: u32 = 2;
/// Create_0: yy 12 rising 1.5 a frame against gravity 0.1, pulled from Alarm_11 on
/// (StepDamageParentGravity); Step_0 L4-L5 ends it once yy is spent.
pub(super) const FALL: Fall = Fall {
    height: 12.,
    height_step: 0.,
    z_speed: 1.5,
    gravity: 0.1,
};
/// projType 1 (Create_0): its centre meeting the enemy stops it (skill_homing.rs HOMERS), which
/// also homes it with Smart Bone.
pub(super) const FRAGMENT: &str = "Demonspawn_Bone_Fragment_obj";
/// projType 0 (Sharp Bonerangs, Demon's Grip): it flies on through the enemy.
pub(super) const PIERCING: &str = "Demonspawn_Bone_Fragment_obj:Pierce";
/// projType 0 with Smart Bone: homes, then flies on through the enemy.
pub(super) const SEEKING: &str = "Demonspawn_Bone_Fragment_obj:Smart";
/// PC12 639 (0x1452110c5) L0x88-L0x92: a Demonspawn_Impale_Hitbox_obj (1201) on the enemy,
/// 1 big, floor(damage × 0.3r); Create_0: destroyTimer 15, singleHit. Its Alarm_0 rings it with
/// one ring of spikes (Visual_Effect_obj, Demonspawn_Impale_spr's 11 frames at 15 fps).
pub(super) const HITBOX: &str = "Demonspawn_Impale_Hitbox_obj";
const HITBOX_TIMER: f64 = 15.;
pub(super) const SPIKES: &str = "Visual_Effect_obj";
const SPIKES_LIFE: u32 = 44;
/// PC12 640 (0x1452119ef) L0x9b-L0xa7: on a bleeding enemy (EnemyGetBuff 3) a
/// Demonspawn_Bone_Fragment_Bloodshed_obj (1195) there, 1 + 0.08r big, floor(damage × (1 + 0.08r));
/// Demonspawn_Bone_Fragment_Ripple_spr's 16 frames at 60 fps, gone with its animation (Other_7).
pub(super) const RIPPLE: &str = "Demonspawn_Bone_Fragment_Bloodshed_obj";
const RIPPLE_FRAMES: u32 = 16;
/// PC12 642 (0x14521287d) on its first hit: attachTarget the enemy, attachSpeed its deltaSpeed,
/// deltaSpeed 0, no gravity, destroyTimer [642] = 0.5 s × (1 + 0.35r). Step_0 L0xa-L0x1b circles
/// it from 8 px east of the enemy, attachSpeed degrees and 1.25 px wider a frame up to 54; each
/// 360° it forgets whom it hit, read a Step late.
const GRIP_SECONDS: f32 = 0.5;
const GRIP_RADIUS: f32 = 8.;
const GRIP_SPREAD: f32 = 1.25;
const GRIP_WIDEST: f32 = 54.;
const LATE: u32 = 1;
/// L0x4a, L0x5d-L0x6b: Demonspawn_Bone_Altar_obj (1190) at the cursor for 3 s × (1 + 0.25r),
/// stretched by Skill Duration (Sentry Alarm_8); Totem Step_0 fires its Alarm_1 every 31 frames
/// from frame 17 at an enemy within 200 px: the volley 10° apart toward it from 8 px out.
pub(super) const ALTAR_OBJ: &str = "Demonspawn_Bone_Altar_obj";
const ALTAR_SECONDS: f32 = 3.;
const ALTAR_FIRST: u32 = 17;
const ALTAR_EVERY: u32 = 31;
const ALTAR_FAN: f32 = 10.;
/// Made in another object's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// What the case's fragments hold (L0x56-L0x5b): both procs.
const ALL: Held = Held {
    exoskeletal: true,
    bloodshed: true,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy`, the cursor above it and the volleys aimed along +x; the
/// dummy bleeds when Blood Dipped Fragments' roll comes up (always, laid out at its odds, as the
/// engine's Bloodshed row counts it).
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    aimed(tree, dummy, AIM, fate)
}

/// The cast with the volleys aimed `aim` degrees; Smart Bone's fragments fan out about +x.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim, fate);
    if tree.learned(ALTAR) {
        return cast.altar();
    }
    let volleys = cast.thrown().flat_map(|(count, weight)| {
        let second = (cast.second > 0.).then(|| cast.volley(count, weight * cast.second));
        cast.volley(count, weight)
            .into_iter()
            .chain(second.into_iter().flatten())
    });
    volleys.collect()
}

/// Which collision effects a carrier still holds: Exoskeletal's [639], Bloodshed's [640].
#[derive(Clone, Copy)]
struct Held {
    exoskeletal: bool,
    bloodshed: bool,
}

/// One cast: the tree, where it lands, its rolls and how its fragments fly.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    aim: f32,
    /// The volley with Bone Frenzy's fragments and without, by the weight of its roll: 1 or 0
    /// rolled, its odds laid out.
    frenzy: [(u32, f32); 2],
    /// Weight of Bone Cannonade's second volley.
    second: f32,
    speed: f32,
    scale: f32,
    pierces: bool,
    homes: bool,
    grips: bool,
    bleeds: bool,
    /// Whether the procs are laid out at their odds, as the engine averages them.
    weighs: bool,
    stretch: f32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Self {
        let base = FRAGMENTS + tree.own(HETEROTOPIC, "projectile_count") as u32;
        let frenzy = tree.proc(FRENZY, "projectile_count");
        let [more, fewer] = frenzy.map_or([0., 1.], |(chance, _)| fate.split(chance));
        let extra = frenzy.map_or(0, |(_, count)| count as u32);
        let bleeds = tree
            .proc(DIPPED, "")
            .is_some_and(|(chance, _)| fate.split(chance)[0] > 0.);
        let second = tree
            .proc(CANNONADE, "")
            .map_or(0., |(chance, _)| fate.split(chance)[0]);
        Self {
            tree,
            dummy,
            aim,
            frenzy: [(base + extra, more), (base, fewer)],
            second,
            speed: SPEED * (1. + tree.own(FURY, "projectile_speed_pct") * PERCENT),
            scale: 1. + tree.mods.size_bonus,
            pierces: tree.learned(BONERANGS) || tree.learned(GRIP),
            homes: tree.learned(SMART),
            grips: tree.learned(GRIP),
            bleeds,
            weighs: fate.weighs(),
            stretch: tree.mods.duration_pct * PERCENT,
        }
    }

    /// The volleys Bone Frenzy's roll may throw and their weights, the unlikely left out.
    fn thrown(&self) -> impl Iterator<Item = (u32, f32)> + '_ {
        self.frenzy.into_iter().filter(|&(_, weight)| weight > 0.)
    }

    /// One volley of `count` fragments dealing `share`: fanned about the aim, or homing.
    fn volley(&self, count: u32, share: f32) -> Vec<Spawn> {
        if self.homes {
            return vec![self.seekers(count, share)];
        }
        let object = if self.pierces { PIERCING } else { FRAGMENT };
        let middle = (count as f32 - 1.) / 2.;
        let heading = |j: u32| self.aim + FAN * (j as f32 - middle);
        let thrown = |heading: f32| {
            let from = along([0.; 2], heading, OUT);
            self.fragment(object, from, heading, share, true)
        };
        (0..count).map(heading).map(thrown).collect()
    }

    /// Smart Bone's `count` fragments, fanned by the skill's motion data about +x: they home on
    /// the enemy from their Step at age 2 (PDP Alarm_11 pushes StepDamageParentHoming).
    fn seekers(&self, count: u32, share: f32) -> Spawn {
        let object = if self.pierces { SEEKING } else { FRAGMENT };
        Spawn {
            extra: count.saturating_sub(1),
            offset: OUT,
            speed: self.speed,
            accel: Some(Accel {
                from: 0.,
                step: self.speed,
                rate: 0.,
                steer: None,
            }),
            ..self.carrier(object, share, true)
        }
    }

    /// A fragment `object` flying from `from` along `heading`, dealing `share`; one the case
    /// throws holds Demon's Grip's [642].
    fn fragment(
        &self,
        object: &str,
        from: [f32; 2],
        heading: f32,
        share: f32,
        thrown: bool,
    ) -> Spawn {
        Spawn {
            orbit: Some(flight(from, heading, self.speed, STILL)),
            ..self.carrier(object, share, thrown)
        }
    }

    /// What every fragment is: its lob, size, share and hit effects.
    fn carrier(&self, object: &str, share: f32, thrown: bool) -> Spawn {
        let grips = thrown && self.grips;
        let mut procs = self.procs(share, ALL);
        if grips {
            procs.push(Proc {
                once: true,
                ..rolled(1., self.gripped(share))
            });
        }
        Spawn {
            object: object.into(),
            fall: Some(FALL),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            share: unless_one(share),
            procs,
            ends_on_contact: grips,
            ..Spawn::default()
        }
    }

    /// Demon's Grip's fragment circling the enemy it hit, harmless until its first wrap makes it
    /// forget the hit.
    fn gripped(&self, share: f32) -> Spawn {
        let wrap = (FULL_TURN / self.speed).ceil() as u32;
        let grown = 1. + self.tree.own(GRIP, "skill_duration") * PERCENT;
        let timer = GRIP_SECONDS * SECOND * grown;
        Spawn {
            object: PIERCING.into(),
            orbit: Some(Orbit {
                radius: GRIP_RADIUS,
                speed: self.speed,
                spread: GRIP_SPREAD,
                widest: Some(GRIP_WIDEST),
                wraps: true,
                late: true,
                drift: Some(Drift {
                    from: self.dummy,
                    step: [0., 0.],
                }),
                ..Orbit::CIRCLE
            }),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            active_from: Some(wrap + LATE),
            life: Some(timer.ceil() as u32),
            share: unless_one(share),
            procs: self.procs(share, ALL),
            ..Spawn::default()
        }
    }

    /// Bone Altar at the cursor and its shots: each the volley with Bone Frenzy's roll, flying on
    /// with Sharp Bonerangs or Demon's Grip (projType 0) but without Cannonade's second volley,
    /// Smart Bone's homing or Demon's Grip's hold (no 641/642/1033 on the altar).
    fn altar(&self) -> Vec<Spawn> {
        let cursor = [self.dummy[0], -TARGET_ABOVE];
        let grown = 1. + self.tree.own(ALTAR, "skill_duration") * PERCENT;
        let timer = ALTAR_SECONDS * SECOND * grown * (1. + self.stretch);
        let life = timer.ceil() as u32;
        let stand = Spawn {
            object: ALTAR_OBJ.into(),
            layout: vec![Placement {
                frame: 0,
                offset: cursor,
            }],
            ability: true,
            life: Some(life),
            ..Spawn::default()
        };
        let shots = (0..).map(|k| ALTAR_FIRST + ALTAR_EVERY * k);
        let shots: Vec<u32> = shots.take_while(|&frame| frame < life).collect();
        let fired = self.thrown().flat_map(|(count, weight)| {
            let shots = shots.iter();
            shots.flat_map(move |&frame| self.shot(cursor, frame, count, weight))
        });
        std::iter::once(stand).chain(fired).collect()
    }

    /// One of the altar's shots at `frame`: `count` fragments from `from` toward the enemy.
    fn shot(&self, from: [f32; 2], frame: u32, count: u32, share: f32) -> Vec<Spawn> {
        let object = if self.pierces { PIERCING } else { FRAGMENT };
        let toward = (from[1] - self.dummy[1])
            .atan2(self.dummy[0] - from[0])
            .to_degrees();
        let middle = (count as f32 - 1.) / 2.;
        let heading = |j: u32| toward + ALTAR_FAN * (j as f32 - middle);
        let made = |heading: f32| Spawn {
            frame,
            ..self.fragment(object, along(from, heading, OUT), heading, share, false)
        };
        (0..count).map(heading).map(made).collect()
    }

    /// What a hit of an object dealing `share` and holding `held` makes, 639 before 640.
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if let Some((chance, damage)) = self.tree.proc(EXOSKELETAL, "arcane_skill_damage")
            && held.exoskeletal
        {
            let rest = Held {
                exoskeletal: false,
                ..held
            };
            let (chance, part) = odds(self.weighs, chance, share * damage * PERCENT);
            procs.push(rolled(chance, self.impale(part, rest)));
        }
        if self.bleeds && held.bloodshed && self.tree.learned(BLOODSHED) {
            let rest = Held {
                bloodshed: false,
                ..held
            };
            let grown = 1. + self.tree.own(BLOODSHED, "arcane_skill_damage") * PERCENT;
            procs.push(rolled(1., self.ripple(share * grown, rest)));
        }
        procs
    }

    /// Exoskeletal's Impale hitbox on the enemy, dealing `share`, its spikes one ring.
    fn impale(&self, share: f32, held: Held) -> Spawn {
        let mut procs = vec![rolled(1., spikes())];
        procs.extend(self.procs(share, held));
        Spawn {
            object: HITBOX.into(),
            at_enemy: true,
            active_from: Some(STEP_MADE),
            life: Some(damage_life(HITBOX_TIMER, f64::from(self.stretch)) - STEP_MADE),
            share: Some(share),
            procs,
            ..Spawn::default()
        }
    }

    /// Bloodshed's ripple on the enemy, dealing `share`.
    fn ripple(&self, share: f32, held: Held) -> Spawn {
        let scale = 1. + self.tree.own(BLOODSHED, "area_of_effect") * PERCENT;
        Spawn {
            object: RIPPLE.into(),
            at_enemy: true,
            scale: Some([scale; 2]),
            active_from: Some(STEP_MADE),
            life: Some(RIPPLE_FRAMES - STEP_MADE),
            share: Some(share),
            procs: self.procs(share, held),
            ..Spawn::default()
        }
    }
}

/// The one ring of spikes round Exoskeletal's hitbox on the enemy.
fn spikes() -> Spawn {
    Spawn {
        object: SPIKES.into(),
        at_enemy: true,
        ability: true,
        life: Some(SPIKES_LIFE),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "bone_fragments_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "bone_fragments_tests.rs"]
mod tests;
