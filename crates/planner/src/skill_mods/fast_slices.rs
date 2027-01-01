//! Demon Slayer's Fast Slices: talent case 191 (Sep 16 exe 0x1464d9779) plays a three-use combo
//! counted by playerEffect[83]. Uses 1 and 2 charge [22] = 64 px along the aim at [12] = [13] = 16
//! px a frame (skillsCharge) and use 3 leaps 64 px on (skillsLeap, [146] 32, [144] 16, [155] 1.5,
//! L0x2e6-L0x2fc). A charge's end swings the weapon with Hitbox_Fast_Slices_spr as its mask
//! (projEffect[122], skillsCharge L0x3fa-L0x402); the second charge's also makes two
//! Demon_Slayer_Fast_Slices_02_obj 64 px on, [71] big, 20° either side of the aim (L0x3cc-L0x3e7,
//! the second's yscale -1 overwritten by [71]). The landing makes Demon_Slayer_Fast_Slices_03_obj
//! 48 px on, [71] + 0.5 big, with the leap's [139], [614] and [631] and its own [110] 20, and swings
//! the weapon again (skillsLeap L0x3d3-L0x3ed). Every use sends Flaming Blades' wave from the
//! player (L0x31c) and Shadow Daggers' fan, a ring round the player on the leap (L0x32c-L0x331).
//! The preview plays the first cycle, each use from where the last one left the player, as the
//! engine counts it, and the first charge's swing reaches the dummy.
use super::charge::{self, Stops};
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use super::leap::{Jump, PLAYER};
use super::possessed_bullet::heart;
use super::{Tree, melee};
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_knock::Knock;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "fast_slices";
const WIDE: &str = "wide_slice";
const HEART: &str = "demons_heart";
const FEROCIOUS: &str = "ferocious_slice";
const FLAMING: &str = "flaming_blades";
const DETONATION: &str = "detonation_slice";
const DAGGERS: &str = "shadow_daggers";
const HIGH: &str = "high_strike";
/// Uses replayed: one cycle of the combo.
pub(super) const CASTS: u64 = 3;
const LEAP_STAGE: u64 = 2;
const PERCENT: f32 = 0.01;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
const CHARGE: f32 = 64.;
const CHARGE_SPEED: f32 = 16.;
const LEAP: f32 = 64.;
const JUMP: Jump = Jump {
    takeoff: 32.,
    rise: 64. + 16.,
    gravity: 0.35 + 1.5,
};
/// Other_7 ends a slash with its 8 frames at 21 fps.
pub(super) const SLASH: &str = "Demon_Slayer_Fast_Slices_02_obj";
const SLASH_OUT: f32 = 64.;
const SLASH_TURN: f32 = 20.;
const SLASH_LIFE: u32 = 23;
/// Other_7 ends the ring with its 14 frames at 24 fps; Create_0 sets its projEffect[110] to 20.
pub(super) const RING: &str = "Demon_Slayer_Fast_Slices_03_obj";
const RING_OUT: f32 = 48.;
const RING_GROWN: f32 = 0.5;
const RING_LIFE: u32 = 35;
const RING_LIFT: f32 = 20.;
/// Create_0 deltaSpeed 4; Other_7 ends it with its 8 frames at 20 fps.
const WAVE: &str = "Demon_Slayer_Fast_Slices_Wave_obj";
const WAVE_SPEED: f32 = 4.;
const WAVE_LIFE: u32 = 24;
/// 8 px out, 8° apart round the aim or 360° / n apart on the leap; Create_0 deltaSpeed 6 and
/// destroyTimer 1 s, Step_0 turns each 18° a Step.
const DAGGER: &str = "Demon_Slayer_Fast_Slices_Shadow_Dagger_obj";
const DAGGER_OUT: f32 = 8.;
const DAGGER_FAN: f32 = 8.;
const DAGGER_SPEED: f32 = 6.;
const DAGGER_TIMER: f64 = 60.;
const DAGGER_SPIN: f32 = 18.;
const RING_TURN: f32 = 360.;
/// PDP moves what the case makes from its making; its alarm only shows it.
const STILL: u32 = 2;

pub(super) fn apply(_spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    used(tree, &mut Dice::of_cast(tree.cast))
}

/// The use of the combo's stage `tree.cast` mod 3, `fate` deciding Ferocious Slice's roll.
pub(super) fn used(tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let combo = Combo::new(tree, fate);
    let stage = tree.cast % CASTS;
    let (from, mut spawns, stand) = if stage == LEAP_STAGE {
        combo.leap()
    } else {
        combo.charge(stage)
    };
    spawns.extend(combo.wave(from));
    spawns.extend(combo.daggers(from, stage));
    let (at, frame) = stand;
    let gone = spawns.iter().map(|s| made(s) + s.life.unwrap_or(0)).max();
    spawns.push(Spawn {
        object: PLAYER.into(),
        ability: true,
        layout: vec![Placement { frame, offset: at }],
        life: Some(gone.unwrap_or(frame).saturating_sub(frame).max(1)),
        ..Spawn::default()
    });
    spawns
}

/// The frame a spawn is made on.
fn made(spawn: &Spawn) -> u32 {
    spawn
        .layout
        .first()
        .map_or(spawn.frame, |place| place.frame)
}

/// What case 191 reads from the subtree (L0x2a0-L0x2da) and the charge it starts.
struct Combo<'a> {
    tree: &'a Tree<'a>,
    weighs: bool,
    /// [71]: 1 + Wide Slice's area (L0x2b3).
    size: f32,
    /// The leap's [139] in percent: Ferocious Slice's 40r on its once-a-use roll (L0x2be) and
    /// High Strike's 100r (L0x2d2).
    knock_up: f32,
    /// The weapon's swing: 1 + the melee size bonus.
    swing: f32,
    /// The charging player, gone after the move past [22], and how far it ran.
    mover: Spawn,
    run: f32,
}

impl<'a> Combo<'a> {
    fn new(tree: &'a Tree<'a>, fate: &mut impl Fate) -> Self {
        let ferocious = tree.proc(FEROCIOUS, "of_total_damage");
        let [lucky, _] = ferocious.map_or([0., 1.], |(chance, _)| fate.split(chance));
        let fury = ferocious.map_or(0., |(_, share)| share * lucky);
        let (speed, accel) = charge::ramp(CHARGE_SPEED, CHARGE_SPEED);
        let mut mover = Spawn {
            object: PLAYER.into(),
            ability: true,
            speed,
            accel: Some(accel),
            ..Spawn::default()
        };
        let stops = Stops {
            contact: false,
            distance: Some(CHARGE),
        };
        let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
        let life = charge::frames(&mover, dummy, stops);
        mover.life = Some(life);
        let run = charge::path(&mover)[life as usize - 1].0[0];
        Self {
            tree,
            weighs: fate.weighs(),
            size: 1. + tree.own(WIDE, "area_of_effect") * PERCENT,
            knock_up: fury + tree.own(HIGH, "physical_skill_damage"),
            swing: 1. + tree.mods.size_bonus,
            mover,
            run,
        }
    }

    /// A charge from where the last one ended: the player, the weapon's swing where it stops and,
    /// on the second, the two slashes; where it starts and where the player then stands.
    fn charge(&self, stage: u64) -> ([f32; 2], Vec<Spawn>, ([f32; 2], u32)) {
        let from = [self.run * stage as f32, 0.];
        let end = along(from, AIM, self.run);
        let ended = self.mover.life.unwrap_or(1) - 1;
        let mover = Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: from,
            }],
            ..self.mover.clone()
        };
        let mut spawns = vec![mover, melee::strike_at(end, ended, self.swing)];
        if stage == 1 {
            let slashes = [SLASH_TURN, -SLASH_TURN].map(|turn| self.slash(end, ended, turn));
            spawns.extend(slashes);
        }
        (from, spawns, (end, ended + 1))
    }

    /// The leap 64 px on from where the charges left the player, the ring and the swing as it
    /// lands; where it starts and where the player then stands.
    fn leap(&self) -> ([f32; 2], Vec<Spawn>, ([f32; 2], u32)) {
        let from = [self.run * LEAP_STAGE as f32, 0.];
        let to = along(from, AIM, LEAP);
        let landed = JUMP.landing() + 1;
        let spawns = vec![
            JUMP.mover(1, from, to),
            self.ring(to, landed),
            melee::strike_at(to, landed, self.swing),
        ];
        (from, spawns, (to, landed))
    }

    /// One of the second charge's slashes, turned `turn` off the aim.
    fn slash(&self, end: [f32; 2], frame: u32, turn: f32) -> Spawn {
        Spawn {
            object: SLASH.into(),
            layout: vec![Placement {
                frame,
                offset: along(end, AIM, SLASH_OUT),
            }],
            faces: Some(AIM + turn),
            scale: Some([self.size; 2]),
            life: Some(SLASH_LIFE),
            procs: self.hearts().into_iter().collect(),
            ..Spawn::default()
        }
    }

    /// The landing's ring, its hit throwing the dummy up with the leap's [139].
    fn ring(&self, to: [f32; 2], frame: u32) -> Spawn {
        let scale = self.size + RING_GROWN + self.tree.mods.size_bonus;
        let procs = self.hearts().into_iter().chain(self.detonation()).collect();
        Spawn {
            object: RING.into(),
            layout: vec![Placement {
                frame,
                offset: along(to, AIM, RING_OUT),
            }],
            scale: Some([scale; 2]),
            life: Some(RING_LIFE),
            knock: Knock {
                lift: RING_LIFT,
                landing: self.knock_up * PERCENT,
            },
            procs,
            ..Spawn::default()
        }
    }

    /// Demon's Heart: PC11 614 (L0xa7-L0xb0) rolls [614][1] a hit for a heart on the enemy
    /// dealing [614][0] of it.
    fn hearts(&self) -> Option<Proc> {
        let (chance, share) = self.tree.proc(HEART, "of_total_damage")?;
        let (chance, share) = odds(self.weighs, chance, share * PERCENT);
        Some(rolled(chance, heart(1., share)))
    }

    /// Detonation Slice: PC11 631 (L0x103-L0x10f) makes an Explosion_Item_obj on the enemy every
    /// hit, 1 + [631][1] big, dealing (1 + [631][0]) of it.
    fn detonation(&self) -> Option<Proc> {
        let tree = self.tree;
        tree.learned(DETONATION).then(|| {
            let damage = 1. + tree.own(DETONATION, "physical_skill_damage") * PERCENT;
            let scale = 1. + tree.own(DETONATION, "area_of_effect") * PERCENT;
            let blast = Spawn {
                at_enemy: true,
                share: unless_one(damage),
                ..explosion(scale)
            };
            rolled(1., blast)
        })
    }

    /// Flaming Blades' wave from the player along the aim, dealing [0x2d58] of the hit.
    fn wave(&self, from: [f32; 2]) -> Option<Spawn> {
        let share = self.tree.own(FLAMING, "of_total_damage") * PERCENT;
        self.tree.learned(FLAMING).then(|| Spawn {
            object: WAVE.into(),
            orbit: Some(flight(from, AIM, WAVE_SPEED, STILL)),
            life: Some(WAVE_LIFE),
            share: unless_one(share),
            ..Spawn::default()
        })
    }

    /// Shadow Daggers: a fan round the aim on a charge, a ring on the leap.
    fn daggers(&self, from: [f32; 2], stage: u64) -> Vec<Spawn> {
        let n = self.tree.own(DAGGERS, "projectile_count").round().max(0.) as u32;
        if n == 0 {
            return Vec::new();
        }
        let (first, apart) = if stage == LEAP_STAGE {
            (AIM, RING_TURN / n as f32)
        } else {
            (AIM - DAGGER_FAN * (n - 1) as f32 / 2., DAGGER_FAN)
        };
        let stretch = f64::from(self.tree.mods.duration_pct) / 100.;
        let dagger = |i: u32| {
            let angle = first + apart * i as f32;
            let flies = flight(along(from, angle, DAGGER_OUT), angle, DAGGER_SPEED, STILL);
            Spawn {
                object: DAGGER.into(),
                orbit: Some(Orbit {
                    spin: DAGGER_SPIN,
                    ..flies
                }),
                life: Some(damage_life(DAGGER_TIMER, stretch)),
                ..Spawn::default()
            }
        };
        (0..n).map(dagger).collect()
    }
}

#[cfg(test)]
#[path = "fast_slices_parity_tests.rs"]
mod parity;
