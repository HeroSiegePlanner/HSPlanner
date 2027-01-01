//! Paladin's Lightning Fury: TalentsPaladin case 148 (Sep 16 exe) swings the weapon
//! (melee::strike) with the cast's lightning V1' on the player's collision list. The swing's hit
//! runs ProjectileCollision00Skills 201: a Paladin_Lightning_Fury_obj on the enemy dealing V1', on
//! a lone dummy one strike 3 Steps in, which InheritModifiers hands every handler but 201. Before it
//! on the list ProjectileCollision09Paladin's Electro Pulse (548, 4r %), Forking Bolt (549, 4r %)
//! and Double Conduit (550, 3r %) make a Paladin_Vengeance_Charge_release_obj, another chain or a
//! one-hit Paladin_Vengenace_Thunder_Bolt_obj dealing the hit's lightning part, handing on every
//! handler but their own: made from the swing, they keep 201 and let a chain out too. Fury Within
//! leaves 201 unset and lets a chain out from the player at the enemy instead. Storm Surge's
//! Paladin_Lightning_Fury_Augment_obj sweeps out from the player along the aim; Concentrated
//! Fury's Paladin_Lightning_Fury_Concentration_obj circles the player 64 px out, 8° a Step,
//! touching the dummy as it passes and letting three chains of V1' (1 + 0.2r) out every 31 Steps
//! of its 1.4 s. All these roll 548-550. Ionizing Fury's 15r % cast roll halves V1.
//! The beam's width stops at maxScale, Forking Bolt's [549] stays set after a fork and
//! the swing's chains show no bolt.
use super::ball_lightning::drawn;
use super::holy_bolt::every_hit;
use super::holy_hammer::{FURY, FURY_ACTIVE, FURY_LIFE};
use super::vengeance::{CHARGED, CHARGED_LIFE, THUNDER, THUNDER_EVERY};
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::{Tree, melee};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, FADE_DELAY, Placement, Spawn};

const SKILL: &str = "lightning_fury";
const ELECTRO: &str = "electro_pulse";
const FORKING: &str = "forking_bolt";
const CONDUIT: &str = "double_conduit";
const SURGE: &str = "storm_surge";
const CONCENTRATED: &str = "concentrated_fury";
const IONIZING: &str = "ionizing_fury";
const WITHIN: &str = "fury_within";
const AREA: &str = "area_of_effect";
const LIGHTNING: &str = "lightning_skill_damage";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Ionizing Fury's cast roll shows now and then.
pub(super) const CASTS: u64 = 8;
/// The collision list's handlers a hit still runs, as bits: 548, 549, 550 and 201.
const PULSE_RUNS: u8 = 1;
const FORK_RUNS: u8 = 2;
const CONDUIT_RUNS: u8 = 4;
const CHAIN_RUNS: u8 = 8;
const PROCS_RUN: u8 = 7;
const ROLLED: [(u8, &str); 3] = [
    (PULSE_RUNS, ELECTRO),
    (FORK_RUNS, FORKING),
    (CONDUIT_RUNS, CONDUIT),
];
/// L0x169: Ionizing Fury's roll halves V1.
const IONIZED: f32 = 0.5;
const AUGMENT: &str = "Paladin_Lightning_Fury_Augment_obj";
/// Step_0 holds it lengthdir(8, image_angle) from the player.
const AUGMENT_OUT: f32 = 8.;
/// Create_0's scales. Step_0 adds 0.185 and 0.145 maxScale a Step while the width is under
/// maxScale, then takes 0.1 a Step off the height until none is left.
const AUGMENT_START: [f32; 2] = [0.05, 1.85];
const AUGMENT_WIDEN: f32 = 0.185;
const AUGMENT_THICKEN: f32 = 0.145;
const AUGMENT_THIN: f32 = 0.1;
/// Create_0's alarm[1] = 0.75 s clears its singleHit list.
const AUGMENT_CLEAR: u32 = 45;
const SPHERE: &str = "Paladin_Lightning_Fury_Concentration_obj";
const SPHERE_RADIUS: f32 = 64.;
const SPHERE_TURN: f32 = 8.;
/// destroyTimer 1.4 s; projTimer lets chains out on the first Step, then every projTimerValue
/// 0.5 s and a Step.
const SPHERE_LIFE: u32 = 84;
const SERIES_EVERY: u32 = 31;
const SERIES_CHAINS: usize = 3;
/// Create_0's 0.1 grown 0.01 a Step to maxScale 0.6, which its fade takes 0.02 a Step off.
const SPHERE_START: f32 = 0.1;
const SPHERE_GROW: f32 = 0.01;
const SPHERE_MAX: f32 = 0.6;
const SPHERE_SHRINK: f32 = 0.02;
const SPHERE_FADE: u32 = 30;
/// Step_0 L0x15: its chains are half as thick.
const SPHERE_BOLT: f32 = 0.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let ionized = (tree.proc(IONIZING, "")).is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, ionized)
}

/// The cast, Ionizing Fury's roll come up as `ionized`.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, ionized: bool) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let fury = Fury::new(tree, ionized, fx.dummy);
    let within = tree.learned(WITHIN);
    let runs = if within {
        PROCS_RUN
    } else {
        PROCS_RUN | CHAIN_RUNS
    };
    let strike = Spawn {
        share: unless_one(1. - tree.mods.elemental + fury.lightning),
        procs: fury.procs(fury.lightning, runs),
        ..melee::strike(1. + tree.mods.size_bonus)
    };
    let mut made = vec![strike];
    if within {
        made.extend(fury.chains(0, [0.; 2], 1., fury.lightning, 1));
    }
    if tree.learned(SURGE) {
        made.push(fury.augment(tree.own(SURGE, AREA) * PERCENT));
    }
    if tree.learned(CONCENTRATED) {
        made.extend(fury.sphere(1. + tree.own(CONCENTRATED, LIGHTNING) * PERCENT));
    }
    made
}

struct Fury {
    /// V1' as a share of the skill's hit, halved on an ionized cast.
    lightning: f32,
    /// The chances of 548, 549 and 550, as `ROLLED` lists them.
    chances: [f32; 3],
    dummy: [f32; 2],
}

impl Fury {
    fn new(tree: &Tree, ionized: bool, dummy: f32) -> Self {
        let chance = |(_, node): (u8, &str)| tree.proc(node, "").map_or(0., |(chance, _)| chance);
        let ionize = if ionized { IONIZED } else { 1. };
        Self {
            lightning: tree.mods.elemental * ionize,
            chances: ROLLED.map(chance),
            dummy: [dummy, 0.],
        }
    }

    /// The handlers in `runs` a hit with `lightning` of the skill's hit runs on the enemy.
    fn procs(&self, lightning: f32, runs: u8) -> Vec<Proc> {
        let rolls = ROLLED.iter().zip(self.chances);
        let rolled = rolls.filter(|&(&(bit, _), chance)| runs & bit != 0 && chance > 0.);
        let mut procs: Vec<Proc> = rolled
            .map(|(&(bit, _), chance)| Proc {
                chance,
                ..every_hit(self.made(bit, lightning, runs & !bit))
            })
            .collect();
        if runs & CHAIN_RUNS != 0 {
            procs.push(every_hit(self.chain(self.lightning, runs & !CHAIN_RUNS)));
        }
        procs
    }

    /// What handler `bit` makes on the enemy, dealing `share`, its hit running `runs`.
    fn made(&self, bit: u8, share: f32, runs: u8) -> Spawn {
        let (object, life) = match bit {
            PULSE_RUNS => (CHARGED, CHARGED_LIFE),
            CONDUIT_RUNS => (THUNDER, THUNDER_EVERY),
            _ => return self.chain(share, runs),
        };
        Spawn {
            object: object.into(),
            at_enemy: true,
            life: Some(life),
            share: unless_one(share),
            procs: self.procs(share, runs),
            ..Spawn::default()
        }
    }

    /// A Paladin_Lightning_Fury_obj striking the enemy it is made on, dealing `share`.
    fn chain(&self, share: f32, runs: u8) -> Spawn {
        Spawn {
            object: FURY.into(),
            at_enemy: true,
            active_from: Some(FURY_ACTIVE),
            life: Some(FURY_LIFE),
            share: unless_one(share),
            procs: self.procs(share, runs),
            ..Spawn::default()
        }
    }

    /// `count` chains let out at `from` on `frame`, striking the dummy with `share`: one bolt
    /// drawn `thick` times as thick and their hits.
    fn chains(
        &self,
        frame: u32,
        from: [f32; 2],
        thick: f32,
        share: f32,
        count: usize,
    ) -> [Spawn; 2] {
        let at = Placement {
            frame,
            offset: self.dummy,
        };
        let hits = Spawn {
            object: FURY.into(),
            layout: vec![at; count],
            active_from: Some(FURY_ACTIVE),
            life: Some(FURY_LIFE),
            share: unless_one(share),
            procs: self.procs(share, PROCS_RUN),
            ..Spawn::default()
        };
        [drawn(frame, from, self.dummy, thick), hits]
    }

    /// Storm Surge's beam, its maxScale 1 + `wider`. Its hit check comes before its Step scales
    /// it, so it fades a Step late.
    fn augment(&self, wider: f32) -> Spawn {
        let max = 1. + wider;
        let widening = ((max - AUGMENT_START[0]) / (AUGMENT_WIDEN * max)).ceil();
        let height = AUGMENT_START[1] + widening * AUGMENT_THICKEN * max;
        Spawn {
            object: AUGMENT.into(),
            aim: true,
            offset: AUGMENT_OUT,
            scale: Some(AUGMENT_START),
            grow: Some(Grow {
                step: AUGMENT_WIDEN,
                per_max: true,
                max: Some(max),
                y_step: Some(AUGMENT_THICKEN * max),
                fade_y: true,
                ..Grow::default()
            }),
            life: Some(widening as u32 + 2 - FADE_DELAY),
            fade: (height / AUGMENT_THIN).ceil() as u32,
            shrink: AUGMENT_THIN,
            clears_at: Some(AUGMENT_CLEAR),
            share: unless_one(self.lightning),
            procs: self.procs(self.lightning, PROCS_RUN),
            ..Spawn::default()
        }
    }

    /// Concentrated Fury's sphere and its chains, dealing `more` V1'. Its hit check comes before
    /// its Step turns it, so it sits a Step behind the game's turn.
    fn sphere(&self, more: f32) -> Vec<Spawn> {
        let share = self.lightning * more;
        let sphere = Spawn {
            object: SPHERE.into(),
            orbit: Some(Orbit {
                radius: SPHERE_RADIUS,
                speed: SPHERE_TURN,
                at: -SPHERE_TURN,
                ..Orbit::CIRCLE
            }),
            scale: Some([SPHERE_START; 2]),
            grow: Some(Grow {
                step: SPHERE_GROW,
                max: Some(SPHERE_MAX),
                ..Grow::default()
            }),
            life: Some(SPHERE_LIFE),
            fade: SPHERE_FADE,
            shrink: SPHERE_SHRINK,
            share: unless_one(share),
            procs: self.procs(share, PROCS_RUN),
            ..Spawn::default()
        };
        let steps = (0..).map(|i| 1 + i * SERIES_EVERY);
        let chains = steps
            .take_while(|&step| step <= SPHERE_LIFE)
            .flat_map(|step| {
                let turn = (SPHERE_TURN * step as f32).to_radians();
                let from = [SPHERE_RADIUS * turn.cos(), -SPHERE_RADIUS * turn.sin()];
                self.chains(step, from, SPHERE_BOLT, share, SERIES_CHAINS)
            });
        std::iter::once(sphere).chain(chains).collect()
    }
}

#[cfg(test)]
#[path = "lightning_fury_parity_tests.rs"]
mod parity;
