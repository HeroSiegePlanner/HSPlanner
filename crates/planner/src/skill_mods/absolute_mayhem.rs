//! Demon Slayer's Absolute Mayhem: talent case 190 (Sep 16 exe, L0x241-L0x294) makes a
//! Demon_Slayer_Absolute_Mayhem_Controller_obj that fires n = 3 + RSS391 + XPR + Mayhem Up's r
//! shots, one from its first Step and the next every ceil(0.25 s) + 1 frames (0.125 s with Maniac
//! Mayhem). A shot throws 1 + XPR + Line of Fire's r Demon_Slayer_Absolute_Mayhem_obj fanned 12°
//! about the aim that share one pack (Step_0 L0x2d), so only the first to touch the dummy hits.
//! Its hit runs PC11: Explosive Empowered Rounds (613), Impact Shrapnel (625), Explosion Vacuum
//! (626).
//! RSS391 and the vacuum's pull are left out; the dummy stays where it stands.
use super::Tree;
use super::demon_slayer::{burst, fragments};
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::jotunn::{ability_last, along, damage_life, flight};
use super::pyro::sure;
use crate::hitbox;
use crate::skill_effects::Proc;
use crate::skill_sim::{self, Spawn};
use std::iter;

const SKILL: &str = "absolute_mayhem";
const MAYHEM_UP: &str = "mayhem_up";
const COLOSSAL: &str = "colossal_barrel";
const EXPLOSIVE: &str = "explosive_empowered_rounds";
const SHRAPNEL: &str = "impact_shrapnel";
const LINE: &str = "line_of_fire";
const VACUUM: &str = "explosion_vacuum";
const MANIAC: &str = "maniac_mayhem";
const PERCENT: f32 = 0.01;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// L0x241: n before the nodes and item projectiles.
const SHOTS: u32 = 3;
/// Controller Step_0 L0x5, L0x31-L0x33: Skill_Controller zeroes skillTimer, so the first shot
/// goes on Step 1; then 0.25 s (0.125 s with Maniac Mayhem) run out every ceil(T) + 1 frames.
const FIRST: u32 = 1;
const PERIOD: u32 = 16;
const MANIAC_PERIOD: u32 = 9;
/// L0x13-L0x14: trail i turned 12·(i − (t − 1)/2)° off the aim, made at the player +
/// lengthdir(12, its turn), 6 px down.
const TRAIL_TURN: f32 = 12.;
const OUT: f32 = 12.;
const BELOW: f32 = 6.;
/// L0x245, L0x274: 14 px a frame × (1 + Colossal Barrel's 0.15r); Create's deltaSpeed 14 for
/// what PC11 makes.
const SPEED: f32 = 14.;
/// PDP Step_1 sets its speed from age 1 and it moves after the Step.
const STILL: u32 = 2;
/// Create: destroyTimer 2 s.
const TIMER: f64 = 120.;
pub(super) const SHOT: &str = "Demon_Slayer_Absolute_Mayhem_obj";
/// L0x26f: Maniac Mayhem's projectileSize −0.5 (L0x17: scale 1 + projectileSize).
const MANIAC_SIZE: f32 = -0.5;
/// PC11 613 (L0x77-L0x9b), 3r% a hit: an Explosion_Item_obj on the enemy and three fragments at
/// Bullet_Hell's own deltaSpeed 16, all dealing the damage of what hit.
const EXPLOSIVE_BURST: &str = "ProjectileCollision11DemonSlayer_613";
const FRAGMENT_SPEED: f32 = 16.;
/// PC11 625 (L0x118-L0x130), on the first hit: 2r shots 8 px out of the enemy, fanned 10° about
/// the carrier's direction, at half its scale and damage; then alarm[10] = 1 ends the carrier.
const SHRAPNEL_BURST: &str = "ProjectileCollision11DemonSlayer_625";
const SHRAPNEL_TURN: f32 = 10.;
const SHRAPNEL_OUT: f32 = 8.;
const HALF: f32 = 0.5;
/// PC11 626 (L0x161-L0x183), on the first hit: a Demon_Slayer_Absolute_Mayhem_Vacuum_obj on the
/// enemy, 2.5·(1 + 0.2r) big, destroyTimer 1.15 s; its Destroy_0 leaves an Explosion_Item_obj as
/// big, holding 613. The carrier ends as with 625.
pub(super) const VACUUM_OBJ: &str = "Demon_Slayer_Absolute_Mayhem_Vacuum_obj";
const VACUUM_SCALE: f32 = 2.5;
const VACUUM_TIMER: f64 = 69.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], false)
}

/// The use with the dummy at `dummy` and the aim along +x; `weighs` lays Explosive Empowered
/// Rounds' rolls out at their odds, as the engine averages them.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], weighs: bool) -> Vec<Spawn> {
    armed(tree, dummy, weighs, 0)
}

/// The use with `extra` item projectiles, which add shots (L0x241) and trails (L0x276).
pub(super) fn armed(tree: &Tree, dummy: [f32; 2], weighs: bool, extra: u32) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, weighs, extra);
    let hitter = cast.hitter();
    (0..cast.shots).flat_map(|k| cast.shot(k, hitter)).collect()
}

/// One use: the tree, where the dummy stands, its shots and how they fly.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    weighs: bool,
    shots: u32,
    trails: u32,
    period: u32,
    speed: f32,
    scale: f32,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], weighs: bool, extra: u32) -> Self {
        let mayhem = SHOTS + extra + tree.own(MAYHEM_UP, "projectile_count") as u32;
        let aimed = if tree.learned(VACUUM) { 1 } else { mayhem };
        let maniac = tree.own(MANIAC, "of_total_damage") * PERCENT;
        let faster = tree.own(COLOSSAL, "projectile_speed_pct") * PERCENT;
        let size = if tree.learned(MANIAC) {
            MANIAC_SIZE
        } else {
            0.
        };
        Self {
            tree,
            dummy,
            weighs,
            shots: (aimed as f32 * (1. + maniac)).floor() as u32,
            trails: 1 + extra + tree.own(LINE, "trail_count") as u32,
            period: if tree.learned(MANIAC) {
                MANIAC_PERIOD
            } else {
                PERIOD
            },
            speed: SPEED * (1. + faster),
            scale: 1. + size + tree.mods.size_bonus,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The turns of a shot's trails off the aim.
    fn turns(&self) -> Vec<f32> {
        let middle = (self.trails - 1) as f32 / 2.;
        (0..self.trails)
            .map(|i| TRAIL_TURN * (i as f32 - middle))
            .collect()
    }

    /// Shot `k`: its trail `hitter`, the first to touch the dummy, lands the pack's hit and rolls
    /// PC11; the others fly through.
    fn shot(&self, k: u32, hitter: Option<usize>) -> Vec<Spawn> {
        let turns = self.turns();
        let frame = FIRST + self.period * k;
        let trail = |(i, &turn): (usize, &f32)| {
            let trail = self.trail(frame, turn);
            if Some(i) != hitter {
                return Spawn {
                    ability: true,
                    ..trail
                };
            }
            let procs: Vec<Proc> = (self.explosive(AIM + turn, 1.).into_iter())
                .chain(self.shrapnel(AIM + turn))
                .chain(self.vacuum())
                .collect();
            Spawn {
                ends_on_contact: self.tree.learned(SHRAPNEL) || self.tree.learned(VACUUM),
                procs,
                ..trail
            }
        };
        turns.iter().enumerate().map(trail).collect()
    }

    /// The trail turned `turn` off the aim, made `frame` frames into the use.
    fn trail(&self, frame: u32, turn: f32) -> Spawn {
        let heading = AIM + turn;
        let [x, y] = along([0., 0.], heading, OUT);
        Spawn {
            object: SHOT.into(),
            frame,
            orbit: Some(flight([x, y + BELOW], heading, self.speed, STILL)),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            life: Some(damage_life(TIMER, self.stretch)),
            ..Spawn::default()
        }
    }

    /// Of a shot's trails, the first to touch the dummy alone.
    fn hitter(&self) -> Option<usize> {
        let turns = self.turns();
        if turns.len() == 1 {
            return Some(0);
        }
        let contacts: Vec<Option<u32>> = turns.iter().map(|&turn| self.contact(turn)).collect();
        let first = contacts.iter().flatten().min().copied();
        contacts.iter().position(|&at| at.is_some() && at == first)
    }

    /// The frame on which a lone trail turned `turn` first hits the skill's own dummy.
    fn contact(&self, turn: f32) -> Option<u32> {
        let fx = skill_sim::skill(SKILL)?;
        let hitbox = hitbox::skill(SKILL)?;
        let lone = self.trail(0, turn);
        let hits = skill_sim::replay_use(fx, hitbox, &[lone], 1, 0).hits;
        hits.first().copied()
    }

    /// Explosive Empowered Rounds' roll on a hit dealing `share` from what heads `heading`.
    fn explosive(&self, heading: f32, share: f32) -> Option<Proc> {
        let (chance, _) = self.tree.proc(EXPLOSIVE, "")?;
        let (chance, share) = odds(self.weighs, chance, share);
        let blast = Spawn {
            share: unless_one(share),
            ..explosion(1.)
        };
        let pieces = fragments(self.dummy, heading, FRAGMENT_SPEED, share, self.stretch);
        let then = iter::once(blast).chain(pieces).collect();
        Some(rolled(chance, burst(EXPLOSIVE_BURST, then)))
    }

    /// Impact Shrapnel on the first hit of a shot heading `heading`; each piece rolls 613.
    fn shrapnel(&self, heading: f32) -> Option<Proc> {
        let count = self.tree.own(SHRAPNEL, "projectile_count") as u32;
        if count == 0 {
            return None;
        }
        let middle = (count - 1) as f32 / 2.;
        let scale = self.scale * HALF;
        let piece = |i: u32| {
            let turn = heading + SHRAPNEL_TURN * (i as f32 - middle);
            Spawn {
                object: SHOT.into(),
                orbit: Some(flight(
                    along(self.dummy, turn, SHRAPNEL_OUT),
                    turn,
                    SPEED,
                    STILL,
                )),
                scale: Some([scale; 2]),
                life: Some(damage_life(TIMER, self.stretch)),
                share: Some(HALF),
                procs: self.explosive(turn, HALF).into_iter().collect(),
                ..Spawn::default()
            }
        };
        let pieces = (0..count).map(piece).collect();
        Some(sure(burst(SHRAPNEL_BURST, pieces)))
    }

    /// Explosion Vacuum on a shot's first hit.
    fn vacuum(&self) -> Option<Proc> {
        if !self.tree.learned(VACUUM) {
            return None;
        }
        let scale = VACUUM_SCALE * (1. + self.tree.own(VACUUM, "area_of_effect") * PERCENT);
        let blast = Spawn {
            procs: self.explosive(AIM, 1.).into_iter().collect(),
            ..explosion(scale)
        };
        Some(sure(Spawn {
            object: VACUUM_OBJ.into(),
            at_enemy: true,
            ability: true,
            scale: Some([scale; 2]),
            life: Some(ability_last(VACUUM_TIMER, self.stretch)),
            on_end: vec![blast],
            ..Spawn::default()
        }))
    }
}

#[cfg(test)]
#[path = "absolute_mayhem_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "absolute_mayhem_tests.rs"]
mod tests;
