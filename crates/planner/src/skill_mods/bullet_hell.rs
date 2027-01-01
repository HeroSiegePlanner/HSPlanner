//! Demon Slayer's Bullet Hell: talent case 185 (Sep 16 exe 0x1464c762d, L0xb6-L0x147) makes an
//! unseen Demon_Slayer_Bullet_Hell_Controller_obj at the player whose Step fires skillAmount = 2
//! salvos 0.1 s apart, Slipping Triggerfinger's once-a-use roll adding a third (L0xdc-L0xdd). A
//! salvo is n = 3 + More Bullets' r + Nowhere to Hide's 2r + Bullet Storm's 3r + Demon's
//! Hurricane's 1 + r Demon_Slayer_Bullet_Hell_obj (item projectiles once, L0x11), fanned
//! floor(8·(1 + Nowhere's 0.2r))° apart round the aim and as many px out of the player, on one
//! pack: its first pellet to touch lands its hit. Bullet Storm flies the controller along the aim
//! and circles every salvo round it on the one pack; Demon's Hurricane throws rings of pellets
//! from the player at random turns instead of the controller (L0x106), each pellet on its own.
//! RSS391 is left out, and the unseen controller is not drawn.
use super::Tree;
use super::demon_slayer::{FRAGMENT as PELLET, FRAGMENT_STILL, FRAGMENT_TIMER};
use super::demonspawn::unless_one;
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use super::pyro::irandom;
use crate::hitbox;
use crate::skill_centre::Drift;
use crate::skill_effects::{Dice, Orbit};
use crate::skill_sim::{self, Spawn};
use std::slice;

const SKILL: &str = "bullet_hell";
const MORE: &str = "more_bullets";
const SLIPPING: &str = "slipping_triggerfinger";
const BARREL: &str = "barrel_maintenance";
const CALIBER: &str = "higher_caliber";
const STORM: &str = "bullet_storm";
const NOWHERE: &str = "nowhere_to_hide";
const HURRICANE: &str = "demons_hurricane";
/// Casts replayed, so Slipping Triggerfinger's once-a-use roll and the rings' turns show.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
/// L0xb8: skillAmount; L0xbc: n before the nodes.
const SALVOS: u32 = 2;
const PELLETS: u32 = 3;
/// Controller Step_0 L0x48-L0x4b: a salvo on its first Step, then every skillTimer 0.1 s, which
/// counts the Step it is set in: frames 1, 8 and 15.
const FIRST: u32 = 1;
const PERIOD: u32 = 7;
/// Controller Step_0 L0xa-L0x1a: floor(8·(1 + bulletAOE))° apart and as many px out of the
/// player, host.y + 6.
const FAN: f32 = 8.;
const BELOW: f32 = 6.;
/// L0xbd: 15 px a frame; the storm's controller and the hurricane's rings fly 0.75 of it
/// (L0x13d-L0x13f, L0x10e).
const SPEED: f32 = 15.;
const SLOW: f32 = 0.75;
/// Bullet Storm: the controller's Step_0 L3-L5 ends it past 500 px from its start. A pellet
/// (Step_0 L6-L0x19) circles it from orbitAngle 360/n·i at the speed in degrees a Step, 32 px out
/// and 3 px wider a Step until floor(256·xscale), facing 60° past its turn; a full turn of its own
/// clears its hit list a Step late. Its deltaSpeed pushes it the speed along its heading after
/// each placing, which its next hit check sees.
const STORM_REACH: f32 = 500.;
const STORM_RADIUS: f32 = 32.;
const STORM_SPREAD: f32 = 3.;
const STORM_WIDEST: f32 = 256.;
const STORM_FACE: f32 = 60.;
/// Demon's Hurricane (L0x108-L0x124): ring i wakes at alarm[0] = 1 + 3.9i, Alarm_0 putting it
/// 8 px out along its heading, 6 px below; destroyTimer 0.4 s. Pellet j heads s + 360/n·j − 5 +
/// irandom(10), s = irandom(360) and 5 + irandom(5) less for each next ring.
const WAKE: f64 = 1.;
const WAKE_EVERY: f64 = 3.9;
const WHIRL_OUT: f32 = 8.;
const WHIRL_TIMER: f64 = 24.;
const JITTER: u32 = 10;
const JITTER_BACK: f32 = 5.;
const RING_BACK: f32 = 5.;
const RING_JITTER: u32 = 5;

pub(super) fn apply(_spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let cast = Cast::new(tree, &mut dice, 0);
    cast.spawns(&mut dice)
}

/// The use with `extra` item projectiles, Slipping Triggerfinger's roll decided by `fate` and the
/// hurricane's turns by `dice`.
#[cfg(test)]
pub(super) fn armed(tree: &Tree, fate: &mut impl Fate, dice: &mut Dice, extra: u32) -> Vec<Spawn> {
    Cast::new(tree, fate, extra).spawns(dice)
}

/// One use: its pellets a salvo, how they fan out and fly, and the weight of its third salvo.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    n: u32,
    /// Degrees between pellets, and px out of the player.
    step: f32,
    speed: f32,
    scale: f32,
    stretch: f64,
    /// Weight of Slipping Triggerfinger's third salvo or ring.
    third: f32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, fate: &mut impl Fate, extra: u32) -> Self {
        let added: f32 = [MORE, NOWHERE, STORM, HURRICANE]
            .iter()
            .map(|node| tree.own(node, "projectile_count"))
            .sum();
        let aoe = tree.own(NOWHERE, "area_of_effect") * PERCENT;
        Self {
            tree,
            n: PELLETS + extra + added as u32,
            step: (FAN * (1. + aoe)).floor(),
            speed: SPEED * (1. + tree.own(BARREL, "projectile_speed_pct") * PERCENT),
            scale: 1. + tree.own(CALIBER, "projectile_size") * PERCENT + tree.mods.size_bonus,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
            third: tree
                .proc(SLIPPING, "")
                .map_or(0., |(chance, _)| fate.split(chance)[0]),
        }
    }

    fn spawns(&self, dice: &mut Dice) -> Vec<Spawn> {
        if self.tree.learned(HURRICANE) {
            self.rings(dice)
        } else if self.tree.learned(STORM) {
            self.storm()
        } else {
            self.salvos()
        }
    }

    /// The salvos and the weight of each: two, and the third at its roll's.
    fn weights(&self) -> impl Iterator<Item = (u32, f32)> {
        let third = (self.third > 0.).then_some((SALVOS, self.third));
        (0..SALVOS).map(|k| (k, 1.)).chain(third)
    }

    fn heading(&self, i: u32) -> f32 {
        AIM + (i as f32 - (self.n - 1) as f32 / 2.) * self.step
    }

    fn sized(&self, share: f32) -> Spawn {
        Spawn {
            object: PELLET.into(),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            share: unless_one(share),
            ..Spawn::default()
        }
    }

    /// Each salvo on its own pack: the pellet that touches the dummy first lands its hit.
    fn salvos(&self) -> Vec<Spawn> {
        let lone: Vec<Spawn> = (0..self.n).map(|i| self.pellet(0, i, 1.)).collect();
        let hitter = first_touch(SKILL, &lone);
        let salvo = |(k, share): (u32, f32)| {
            (0..self.n).map(move |i| Spawn {
                ability: Some(i as usize) != hitter,
                ..self.pellet(k, i, share)
            })
        };
        self.weights().flat_map(salvo).collect()
    }

    /// Pellet `i` of salvo `k`, dealing `share`.
    fn pellet(&self, k: u32, i: u32, share: f32) -> Spawn {
        let heading = self.heading(i);
        let start = along([0., BELOW], heading, self.step);
        Spawn {
            frame: FIRST + PERIOD * k,
            orbit: Some(flight(start, heading, self.speed, FRAGMENT_STILL)),
            life: Some(damage_life(FRAGMENT_TIMER, self.stretch)),
            ..self.sized(share)
        }
    }

    /// Bullet Storm: every salvo circles the flying controller on one pack, so the first of all
    /// its pellets to touch the dummy lands the use's hit.
    fn storm(&self) -> Vec<Spawn> {
        let salvo = |(k, share): (u32, f32)| (0..self.n).map(move |i| self.circling(k, i, share));
        let pellets: Vec<Spawn> = self.weights().flat_map(salvo).collect();
        let hitter = first_touch(SKILL, &pellets);
        let pellets = pellets.into_iter().enumerate();
        let pellet = |(j, pellet): (usize, Spawn)| Spawn {
            ability: Some(j) != hitter,
            ..pellet
        };
        pellets.map(pellet).collect()
    }

    /// Pellet `i` of salvo `k` circling the controller. A hit check at age a sees the placing of
    /// age a − 1 pushed along its heading: one turn and two widenings back.
    fn circling(&self, k: u32, i: u32, share: f32) -> Spawn {
        let frame = FIRST + PERIOD * k;
        let host = self.speed * SLOW;
        let push = along([0., 0.], self.heading(i), self.speed);
        let widest = (STORM_WIDEST * self.scale).floor();
        let gone = (STORM_REACH / host).floor() as u32 + 2;
        let wide = ((widest - STORM_RADIUS) / STORM_SPREAD).ceil() as u32 + 1;
        let life = damage_life(FRAGMENT_TIMER, self.stretch)
            .min(gone.saturating_sub(frame))
            .min(wide);
        Spawn {
            frame,
            orbit: Some(Orbit {
                radius: STORM_RADIUS - 2. * STORM_SPREAD,
                speed: self.speed,
                at: FULL_TURN * i as f32 / self.n as f32 - self.speed,
                from: 1,
                turns: true,
                face: STORM_FACE,
                clears: true,
                late: true,
                spread: STORM_SPREAD,
                drift: Some(Drift {
                    from: [host * frame as f32 - host + push[0], push[1]],
                    step: [host, 0.],
                }),
                ..Orbit::CIRCLE
            }),
            life: Some(life),
            ..self.sized(share)
        }
    }

    /// Demon's Hurricane: rings of n from the player at the dice's turns, each pellet on its own.
    fn rings(&self, dice: &mut Dice) -> Vec<Spawn> {
        let mut start = irandom(dice, FULL_TURN as u32);
        let mut pellets = Vec::new();
        for (ring, share) in self.weights() {
            for j in 0..self.n {
                let jitter = irandom(dice, JITTER) - JITTER_BACK;
                let heading = start + FULL_TURN * j as f32 / self.n as f32 + jitter;
                pellets.push(self.whirled(ring, heading, share));
            }
            start -= RING_BACK + irandom(dice, RING_JITTER);
        }
        pellets
    }

    /// Ring `ring`'s pellet heading `heading`, dealing `share`, made the Step before it wakes.
    fn whirled(&self, ring: u32, heading: f32, share: f32) -> Spawn {
        let wake = (WAKE + WAKE_EVERY * f64::from(ring)).ceil() as u32;
        let start = along([0., BELOW], heading, WHIRL_OUT);
        Spawn {
            frame: wake - 1,
            orbit: Some(flight(start, heading, self.speed * SLOW, FRAGMENT_STILL)),
            life: Some(damage_life(WHIRL_TIMER, self.stretch)),
            ..self.sized(share)
        }
    }
}

/// Of `pellets`, the one that touches `skill`'s own dummy first when replayed alone.
pub(super) fn first_touch(skill: &str, pellets: &[Spawn]) -> Option<usize> {
    let (fx, hitbox) = (skill_sim::skill(skill)?, hitbox::skill(skill)?);
    let touch = |pellet: &Spawn| {
        let lone = skill_sim::replay_use(fx, hitbox, slice::from_ref(pellet), 1, 0);
        lone.hits.first().copied()
    };
    let touches: Vec<Option<u32>> = pellets.iter().map(touch).collect();
    let first = touches.iter().flatten().min().copied()?;
    touches.iter().position(|&at| at == Some(first))
}

#[cfg(test)]
#[path = "bullet_hell_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "bullet_hell_tests.rs"]
mod tests;
