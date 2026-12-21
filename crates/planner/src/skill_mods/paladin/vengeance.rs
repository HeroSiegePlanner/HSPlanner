//! Paladin's Vengeance: TalentsPaladin case 146 (Sep 16 exe) swings the weapon (melee::strike)
//! under Paladin_Vengeance_Effect_spr. Without Overclock the swing's hit draws a
//! Paladin_Vengeance_Lightning_obj from the player onto the enemy (hitboxCollisionVengeance); with
//! it the case draws 3 + Uncontrolled Spike's 3r of them at once. Each hit of these, and of all
//! they make, runs ProjectileCollision09Paladin on the enemy with its lightning part d4:
//! Alternative Current (521, on the cast's 3r % roll) makes an object dealing d4, Charge Release
//! (522) one dealing 0.8r d4, Thunderbolt (523, 7r %) one dealing r d4 for 1 + r hits 16 Steps
//! apart, and Electric Pillars (524, 3r %) a pillar 64 px out shooting a bolt of r d4 at Steps 17,
//! 93 and 169 of its 3.5 s. InheritModifiers hands what each makes every handler but its own, so
//! they nest.
//! One pillar alive per number (PC09 L0x92-L0x97) and a carrier's count of r pillars are
//! left off, and a cast's pillars all stand one way from the enemy.
use super::ball_lightning::{BEAM, BEAM_LIFE, BEAM_WIDTH};
use super::divine_storm::{CURRENT, CURRENT_LIFE};
use super::holy_bolt::every_hit;
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::jotunn::ability_last;
use crate::skill_mods::{Tree, melee};
use crate::skill_motion::Trail;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "vengeance";
const SPIKE: &str = "uncontrolled_spike";
const OVERCLOCK: &str = "overclock";
const ALTERNATIVE: &str = "alternative_current";
const CHARGE: &str = "charge_release";
const THUNDERBOLT: &str = "thunderbolt";
const PILLARS: &str = "electric_pillars";
const COUNT: &str = "projectile_count";
const LIGHTNING: &str = "lightning_skill_damage";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Alternative Current's cast roll shows now and then.
pub(super) const CASTS: u64 = 8;
/// Overclock's bolts before Uncontrolled Spike's.
const OVERCLOCK_BOLTS: f32 = 3.;
/// PC09's handlers a hit still runs, as bits.
const CURRENT_RUNS: u8 = 1;
const CHARGE_RUNS: u8 = 2;
const THUNDER_RUNS: u8 = 4;
const PILLAR_RUNS: u8 = 8;
const ALL_RUN: u8 = 15;
pub(super) const CHARGED: &str = "Paladin_Vengeance_Charge_release_obj";
/// Other_7 ends it with Paladin_Vengeance_Charge_Release_spr's 16 frames at 50 fps.
pub(super) const CHARGED_LIFE: u32 = 20;
pub(super) const THUNDER: &str = "Paladin_Vengenace_Thunder_Bolt_obj";
/// Other_7 clears its hit list once Paladin_Vengeance_Thunder_Bolt_spr's 8 frames at 30 fps end,
/// `pulses` times, then ends it.
pub(super) const THUNDER_EVERY: u32 = 16;
const PILLAR: &str = "Paladin_Vengeance_Electric_Pillar_obj";
/// PC09 L0x9d-L0x9f: lengthdir(64, random(360)) from the enemy.
const PILLAR_OUT: f32 = 64.;
/// Create_0's destroyTimer, 3.5 s.
const PILLAR_TIMER: f64 = 210.;
/// Totem Step_0: a shot 17 Steps in, then one each shootFrequency 1.25 s and a Step.
const FIRST_SHOT: u32 = 16;
const SHOT_EVERY: u32 = 76;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let current = (tree.proc(ALTERNATIVE, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let heading = dice.unit() * 360.;
    cast(spawns, tree, current, heading)
}

/// The cast from the skill's `spawns`, Alternative Current's roll come up as `current` and its
/// pillars `heading` degrees from the enemy.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, current: bool, heading: f32) -> Vec<Spawn> {
    let (Some(effect), Some(fx)) = (spawns.first(), skill_sim::skill(SKILL)) else {
        return spawns.to_vec();
    };
    let hits = Hits::new(tree, current, heading);
    let lightning = tree.mods.elemental;
    let main = || bolt(fx.dummy, 1., hits.procs(lightning, ALL_RUN));
    let mut procs = hits.procs(lightning, ALL_RUN);
    let strike = melee::strike(1. + tree.mods.size_bonus);
    if !tree.learned(OVERCLOCK) {
        procs.push(every_hit(main()));
        return vec![effect.clone(), Spawn { procs, ..strike }];
    }
    let count = (OVERCLOCK_BOLTS + tree.own(SPIKE, COUNT)).round() as usize;
    let at = Placement {
        frame: 0,
        offset: [0.; 2],
    };
    let bolts = Spawn {
        layout: vec![at; count],
        ..main()
    };
    vec![effect.clone(), Spawn { procs, ..strike }, bolts]
}

/// A Paladin_Vengeance_Lightning_obj from where it is made onto the enemy `span` px off, dealing
/// `share` of the skill's hit and letting `procs` out.
fn bolt(span: f32, share: f32, procs: Vec<Proc>) -> Spawn {
    Spawn {
        object: BEAM.into(),
        aim: true,
        scale: Some([span / BEAM_WIDTH, 1.]),
        life: Some(BEAM_LIFE),
        share: unless_one(share),
        procs,
        ..Spawn::default()
    }
}

/// What the nodes make of a hit.
struct Hits {
    current: bool,
    /// [522]: Charge Release's 0.8r.
    charge: f32,
    /// [523]: Thunderbolt's chance, its r and its r pulses.
    thunder: Option<(f32, f32, u32)>,
    /// [526] and [525]: Electric Pillars' chance and r.
    pillar: Option<(f32, f32)>,
    pillar_life: u32,
    heading: f32,
}

impl Hits {
    fn new(tree: &Tree, current: bool, heading: f32) -> Self {
        let pulses = tree
            .proc(THUNDERBOLT, COUNT)
            .map_or(0., |(_, pulses)| pulses);
        let thunder = tree.proc(THUNDERBOLT, LIGHTNING);
        let pillar = tree.proc(PILLARS, LIGHTNING);
        let stretch = f64::from(tree.mods.duration_pct * PERCENT);
        Self {
            current,
            charge: tree.own(CHARGE, LIGHTNING) * PERCENT,
            thunder: thunder.map(|(chance, more)| (chance, more * PERCENT, pulses.round() as u32)),
            pillar: pillar.map(|(chance, more)| (chance, more * PERCENT)),
            pillar_life: ability_last(PILLAR_TIMER, stretch),
            heading,
        }
    }

    /// The handlers in `runs` a hit dealing `lightning` of the skill's hit runs on the enemy.
    fn procs(&self, lightning: f32, runs: u8) -> Vec<Proc> {
        let runs_too = |bit: u8| runs & bit != 0;
        let mut procs = Vec::new();
        if self.current && runs_too(CURRENT_RUNS) {
            let made = self.made(CURRENT, CURRENT_LIFE, lightning, runs & !CURRENT_RUNS);
            procs.push(every_hit(made));
        }
        if self.charge > 0. && runs_too(CHARGE_RUNS) {
            let share = self.charge * lightning;
            procs.push(every_hit(self.made(
                CHARGED,
                CHARGED_LIFE,
                share,
                runs & !CHARGE_RUNS,
            )));
        }
        if let Some((chance, more, pulses)) = self.thunder.filter(|_| runs_too(THUNDER_RUNS)) {
            let life = THUNDER_EVERY * (1 + pulses);
            let made = self.made(THUNDER, life, more * lightning, runs & !THUNDER_RUNS);
            let pulsing = Spawn {
                tick: THUNDER_EVERY as f32,
                ..made
            };
            procs.push(Proc {
                chance,
                ..every_hit(pulsing)
            });
        }
        if let Some((chance, more)) = self.pillar.filter(|_| runs_too(PILLAR_RUNS)) {
            procs.push(Proc {
                chance,
                ..every_hit(self.pillar(more * lightning, runs & !PILLAR_RUNS))
            });
        }
        procs
    }

    /// An object on the enemy for `life` Steps, dealing `share` with hits that run `runs`.
    fn made(&self, object: &str, life: u32, share: f32, runs: u8) -> Spawn {
        Spawn {
            object: object.into(),
            at_enemy: true,
            life: Some(life),
            share: unless_one(share),
            procs: self.procs(share, runs),
            ..Spawn::default()
        }
    }

    /// A pillar 64 px from the enemy, shooting bolts of `share` whose hits run `runs`.
    fn pillar(&self, share: f32, runs: u8) -> Spawn {
        let shot = bolt(PILLAR_OUT, share, self.procs(share, runs));
        Spawn {
            object: PILLAR.into(),
            at_enemy: true,
            ability: true,
            heading: Some(self.heading),
            offset: PILLAR_OUT,
            life: Some(self.pillar_life),
            trail: Some(Box::new(Trail {
                every: SHOT_EVERY,
                first: FIRST_SHOT,
                gap: 0.,
                spawn: shot,
                next: None,
            })),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "vengeance_parity_tests.rs"]
mod parity;
