//! Nomad's Chainslice: TalentsNomad case 89 (Sep 16 exe) swings the weapon (melee::strike) with
//! [1058] = 4 + 4r bounces, [1060] = 10 (1 + 0.15r) px a frame and the node effects in its
//! projEffect list. Each hit of a carrier runs that list on the enemy (enemyCollisionDamageParent,
//! ProjectileCollision, PC05), and what an effect makes keeps the list without that effect
//! (InheritModifiers), so every path of the cascade uses each effect once at most.
use crate::skill_effects::{Orbit, Proc};
use crate::skill_mods::jotunn::flight;
use crate::skill_mods::pyro::landing;
use crate::skill_mods::{Tree, melee};
use crate::skill_motion::Trail;
use crate::skill_sim::{self, Fall, Spawn};

const SKILL: &str = "chainslice";
const BOUNCES_NODE: &str = "slice_and_dice";
const SPEED_NODE: &str = "vagabond_quickblades";
const SIZE_NODE: &str = "extended_blade";
const BURN_NODE: &str = "bloodburn";
const GHOST_NODE: &str = "ghost_blade";
const SHRED_NODE: &str = "critical_shred";
const CEPTION_NODE: &str = "chainception";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// The effects of a carrier's list, a bit each: [1058], [433], [435], [437] and [875].
const CHAINS: u8 = 1;
const BURNS: u8 = 2;
const GHOSTS: u8 = 4;
const SHREDS: u8 = 8;
const CEPTIONS: u8 = 16;
const EVERY_EFFECT: u8 = CHAINS | BURNS | GHOSTS | SHREDS | CEPTIONS;
/// hitboxCollisionChainSlice: a traveling Chainslice_obj from the carrier to the enemy. On the
/// lone dummy each of its max_bounces jumps lands on it again and clears its hit map, so it hits
/// every 3 frames from frame 2 and is gone n + 4 frames on.
const CHAIN: &str = "Chainslice_obj";
const BOUNCES: f32 = 4.;
const CHAIN_SPEED: f32 = 10.;
const CHAIN_TAIL: u32 = 4;
/// PC05 433 (L0x138-L0x144): a Nomad_Chainslice_Bloodburn_obj on the enemy, 0.5 (1 + [434]) big,
/// singleHit, deadly 15 frames and gone with its 16 frames at 60 fps.
const BURN: &str = "Nomad_Chainslice_Bloodburn_obj";
const BURN_SCALE: f32 = 0.5;
const BURN_DEADLY: u32 = 15;
const BURN_LIFE: u32 = 16;
/// PC05 435 (L0x14c-L0x157): a Nomad_Chainslice_Ghostblade_obj thrown, spinning, from the enemy to
/// 64 px along the enemy's direction; where it lands a Phantom_Blade_obj swings once, a Hitbox_obj
/// 8 px toward the enemy at age 42, and is gone at 2 s.
const GHOST: &str = "Nomad_Chainslice_Ghostblade_obj";
const GHOST_OUT: f32 = 64.;
const GHOST_HEADING: f32 = 0.;
const GHOST_FALL: Fall = Fall {
    height: 10.,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.125,
};
const GHOST_STILL: u32 = 1;
const GHOST_SPIN: f32 = 18.;
const PHANTOM: &str = "Phantom_Blade_obj";
const PHANTOM_LIFE: u32 = 120;
const SWING_MOVES: u32 = 41;
const HITBOX: &str = "Hitbox_obj";
const HITBOX_OUT: f32 = 8.;
const HITBOX_ACTIVE: u32 = 3;
const HITBOX_LIFE: u32 = 6;
/// PC05 437 on a critical hit (L0x15e-L0x16e): [436] Flying_Scimitar_obj 8 px round the enemy,
/// 360/n° apart, flying out at 12 px a frame without returning; singleHit, gone when its 0.7 s
/// returnTimer runs out.
const SHRED: &str = "Flying_Scimitar_obj";
const SHRED_OUT: f32 = 8.;
const SHRED_SPEED: f32 = 12.;
const SHRED_LIFE: u32 = 42;
/// Made by a hit in its creator's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.])
}

/// The swing and the cascade its hit starts on the enemy at `dummy`.
fn cast(tree: &Tree, dummy: [f32; 2]) -> Vec<Spawn> {
    let cascade = Cascade::of(tree, dummy);
    vec![Spawn {
        procs: cascade.procs(EVERY_EFFECT, 1.),
        ..melee::strike(1. + tree.mods.size_bonus)
    }]
}

/// What the learned nodes make each effect create.
struct Cascade {
    dummy: [f32; 2],
    bounces: u32,
    speed: f32,
    size: f32,
    burn: f32,
    burn_size: f32,
    ghost: f32,
    shreds: u32,
    shred: f32,
    ception: f32,
}

impl Cascade {
    fn of(tree: &Tree, dummy: [f32; 2]) -> Self {
        let own = |node, stat| tree.own(node, stat) * PERCENT;
        let ception = tree.proc(CEPTION_NODE, "physical_skill_damage");
        Self {
            dummy,
            bounces: (BOUNCES + tree.own(BOUNCES_NODE, "projectile_bounces")).round() as u32,
            speed: CHAIN_SPEED * (1. + own(SPEED_NODE, "projectile_speed_pct")),
            size: 1. + own(SIZE_NODE, "projectile_size"),
            burn: own(BURN_NODE, "of_total_damage"),
            burn_size: 1. + own(BURN_NODE, "area_of_effect"),
            ghost: own(GHOST_NODE, "of_total_damage"),
            shreds: tree.own(SHRED_NODE, "projectile_count").round() as u32,
            shred: own(SHRED_NODE, "of_total_damage"),
            ception: ception.map_or(0., |(chance, _)| chance),
        }
    }

    /// What each hit of a carrier dealing `share` makes with the effects of `list`.
    fn procs(&self, list: u8, share: f32) -> Vec<Proc> {
        let holds = |effect: u8| list & effect != 0;
        let rest = |effect: u8| list & !effect;
        let mut procs = Vec::new();
        if holds(CHAINS) {
            procs.push(every(self.flier(rest(CHAINS), share)));
        }
        if holds(BURNS) && self.burn > 0. {
            procs.push(every(self.burn(rest(BURNS), share * self.burn)));
        }
        if holds(GHOSTS) && self.ghost > 0. {
            procs.push(every(self.ghost(rest(GHOSTS), share * self.ghost)));
        }
        if holds(SHREDS) {
            // Every hit crits; the sim has no crit chance, roll it here once it does.
            let shred = |i| every(self.shred(i, rest(SHREDS), share * self.shred));
            procs.extend((0..self.shreds).map(shred));
        }
        if holds(CEPTIONS) && self.ception > 0. {
            // [875] -= 1 after each success is left out, a point off a 12r % roll.
            let chain = self.chain(rest(CEPTIONS), share);
            procs.push(Proc {
                chance: self.ception,
                ..every(chain)
            });
        }
        procs
    }

    /// [1058]: a Chainslice_obj flying from the carrier to the enemy, its chain on it once there.
    fn flier(&self, list: u8, share: f32) -> Spawn {
        Spawn {
            object: CHAIN.into(),
            aim: true,
            speed: self.speed,
            scale: Some([self.size; 2]),
            ability: true,
            ends_on_contact: true,
            active_from: Some(0),
            on_end: vec![self.chain(list, share)],
            ..Spawn::default()
        }
    }

    /// A chain on the enemy, as Chainception makes it there too.
    fn chain(&self, list: u8, share: f32) -> Spawn {
        Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            tick: 1.,
            scale: Some([self.size; 2]),
            life: Some(self.bounces + CHAIN_TAIL),
            share: Some(share),
            procs: self.procs(list, share),
            ..Spawn::default()
        }
    }

    /// [433]: Bloodburn's burst on the enemy.
    fn burn(&self, list: u8, share: f32) -> Spawn {
        Spawn {
            object: BURN.into(),
            at_enemy: true,
            scale: Some([BURN_SCALE * self.burn_size; 2]),
            deadly: Some(BURN_DEADLY),
            life: Some(BURN_LIFE),
            share: Some(share),
            procs: self.procs(list, share),
            ..Spawn::default()
        }
    }

    /// [435]: Ghost Blade's blade thrown off the enemy, its phantom where it lands.
    fn ghost(&self, list: u8, share: f32) -> Spawn {
        let moves = landing(GHOST_FALL) + 1 - GHOST_STILL;
        let thrown = flight(
            self.dummy,
            GHOST_HEADING,
            GHOST_OUT / moves as f32,
            GHOST_STILL,
        );
        Spawn {
            object: GHOST.into(),
            ability: true,
            orbit: Some(Orbit {
                spin: GHOST_SPIN,
                ..thrown
            }),
            fall: Some(GHOST_FALL),
            on_end: vec![phantom(self.procs(list, share), share)],
            ..Spawn::default()
        }
    }

    /// [437]: Critical Shred's `i`-th scimitar flying out of the enemy.
    fn shred(&self, i: u32, list: u8, share: f32) -> Spawn {
        Spawn {
            object: SHRED.into(),
            at_enemy: true,
            heading: Some(FULL_TURN * i as f32 / self.shreds as f32),
            offset: SHRED_OUT,
            speed: SHRED_SPEED,
            active_from: Some(STEP_MADE),
            life: Some(SHRED_LIFE),
            share: Some(share),
            procs: self.procs(list, share),
            ..Spawn::default()
        }
    }
}

/// A phantom whose one swing deals `share` and makes `procs`.
fn phantom(procs: Vec<Proc>, share: f32) -> Spawn {
    let swing = Spawn {
        object: HITBOX.into(),
        aim: true,
        offset: HITBOX_OUT,
        active_from: Some(HITBOX_ACTIVE),
        life: Some(HITBOX_LIFE),
        share: Some(share),
        procs,
        ..Spawn::default()
    };
    Spawn {
        object: PHANTOM.into(),
        ability: true,
        life: Some(PHANTOM_LIFE),
        trail: Some(Box::new(Trail {
            every: PHANTOM_LIFE,
            first: SWING_MOVES,
            gap: 0.,
            spawn: swing,
            next: None,
        })),
        ..Spawn::default()
    }
}

/// `spawn` made by every hit.
fn every(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: false,
    }
}

#[cfg(test)]
#[path = "chainslice_parity_tests.rs"]
mod parity;
