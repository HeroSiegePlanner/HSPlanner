//! Amazon's Rebound: talent case 175 (Sep 16 exe) fires one weapon arrow dealing the hit's physical
//! part. Its hit runs hitboxCollisionRebound (PC00Skills L0x349, while [210] > 0): an
//! Amazon_Rebound_obj chain on the enemy dealing the lightning part, max_bounces [210] = 2 +
//! Jumping Spear's r, or with Orbital Rebound's [591] an orbital circling the player 64 px out,
//! which never reaches the dummy; either holds all but [210], spent on the arrow. Every hit then
//! runs ProjectileCollision10 in collision order: 215 throws Multi Rebound's spears off a 198's
//! hit, 213 splits a chain of no bounces copying the carrier's damage, 589 strikes an Astrope bolt
//! dealing d4 × (1 + [589][0]); each holds the carrier's effects but its own. A 198's Destroy_0
//! explodes with Rebomb's [590] dealing d0 + d4 and leaves Kickback's still spear dealing
//! d4 × (1 + [592]), both holding everything. The hit splits as the planner's reference: base − 1
//! of it is the chain's lightning, the rest the arrow's.
use super::astropes_gift;
use super::demon_slayer::burst;
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::jotunn::{along, flight};
use super::pyro::sure;
use super::trigger_finger::volley_bullet;
use super::{Tree, spearnage};
use crate::skill_chain::chain_end;
use crate::skill_effects::{Orbit, Proc, Ramp};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};
use hsplanner_engine::calc::data;

const SKILL: &str = "rebound";
const CLASS: &str = "amazon";
const JUMPING: &str = "jumping_spear";
const SPLITTING: &str = "splitting_speartip";
const MULTI_NODE: &str = "multi_rebound";
const RAPID: &str = "rapidfly";
const ELECTRO: &str = "electrocharged_rebound";
const REBOMB: &str = "rebomb";
const KICKBACK: &str = "kickback_projectile";
const ORBITAL_NODE: &str = "orbital_rebound";
const PERCENT: f32 = 0.01;
/// hitboxCollisionRebound: max_bounces before Jumping Spear's.
const BOUNCES: u32 = 2;
/// A weapon arrow's 12 px a frame × (1 + Rapidfly's [1085]).
const SPEED: f32 = 12.;
/// Amazon_Rebound_obj, made 0.75 big; StepChainLightningTravelingNew L0xfe-L0x104 grows its
/// damage by [590][0] and its scale by [590][1] each time it takes a target.
const CHAIN: &str = "Amazon_Rebound_obj";
const CHAIN_SCALE: f32 = 0.75;
const CHAIN_ACTIVE: u32 = 1;
const CHAIN_TICK: f32 = 1.;
/// PC10 215 (0x1451eea74) on a 198's hit: [215] Amazon_Rebound_Multi_obj 12 px out of it, 11°
/// apart round its direction, 0.66 of its scale, at min(max(spd 16, deltaSpeed 7), 12), lobbed
/// from age 2 and dealing floor([212] × (1 + [215][1])).
const SPEARS: &str = "ProjectileCollision10Amazon_215";
const MULTI: &str = "Amazon_Rebound_Multi_obj";
const MULTI_OUT: f32 = 12.;
const MULTI_STEP: f32 = 11.;
const MULTI_SCALE: f32 = 0.66;
const MULTI_SPEED: f32 = 12.;
const MULTI_STILL: u32 = 2;
/// Amazon_Rebound_Orbital_obj: orbitRadius 64, orbit_speed the arrow's deltaSpeed, destroyTimer
/// 5 s.
const ORBITAL: &str = "Amazon_Rebound_Orbital_obj";
const ORBIT_RADIUS: f32 = 64.;
const ORBITAL_LIFE: u32 = 300;
/// Destroy_0: Rebomb's Explosion_Item_obj at the chain's scale; Kickback's Amazon_Spearnage_obj
/// turned to the player at deltaSpeed 0.
const BLAST: &str = "Explosion_Item_obj:Amazon_Explosion_spr";
const TO_PLAYER: f32 = 180.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    vec![Rebound::new(tree, false).arrow()]
}

/// The use with every roll laid out at its odds and each fan of spears as one.
#[cfg(test)]
pub(super) fn weighed(tree: &Tree) -> Vec<Spawn> {
    vec![Rebound::new(tree, true).arrow()]
}

/// The share of the hit a chain hit deals: base − 1 of the planner's reference split.
fn lightning() -> f32 {
    let skills = data::get_skills_by_class(CLASS);
    let skill = skills.iter().find(|skill| skill.id == SKILL);
    skill
        .and_then(|skill| skill.dummy_hits.as_ref())
        .map_or(0., |hits| (hits.base - 1.) as f32)
}

/// The collision effects a carrier still holds: Splitting Speartip's [213], Multi Rebound's [215]
/// and Electrocharged Rebound's [589].
#[derive(Clone, Copy)]
struct Held {
    split: bool,
    spears: bool,
    bolt: bool,
}

/// What a carrier deals, d0 and d4 of the hit, its odds when weighed and what it holds.
#[derive(Clone, Copy)]
struct Carrier {
    damage: [f32; 2],
    weight: f32,
    held: Held,
}

impl Carrier {
    fn share(self) -> f32 {
        (self.damage[0] + self.damage[1]) * self.weight
    }
}

struct Rebound<'a> {
    tree: &'a Tree<'a>,
    weighs: bool,
    dummy: [f32; 2],
    lightning: f32,
    bounces: u32,
    speed: f32,
    growth: f32,
    widening: f32,
    kick: Option<f32>,
}

impl<'a> Rebound<'a> {
    fn new(tree: &'a Tree<'a>, weighs: bool) -> Self {
        let rebomb = |key: &str| tree.own(REBOMB, key) * PERCENT;
        let kick = tree.own(KICKBACK, "secondary_damage_increased") * PERCENT;
        Self {
            tree,
            weighs,
            dummy: [skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy), 0.],
            lightning: lightning(),
            bounces: BOUNCES + tree.own(JUMPING, "projectile_bounces").round().max(0.) as u32,
            speed: SPEED * (1. + tree.own(RAPID, "projectile_speed_pct") * PERCENT),
            growth: rebomb("secondary_damage_increase_per_bounce"),
            widening: rebomb("secondary_area_of_effect_per_bounce"),
            kick: tree.learned(KICKBACK).then_some(1. + kick),
        }
    }

    fn arrow(&self) -> Spawn {
        let held = Held {
            split: self.tree.learned(SPLITTING),
            spears: self.tree.learned(MULTI_NODE),
            bolt: self.tree.learned(ELECTRO),
        };
        let arrow = Carrier {
            damage: [1. - self.lightning, 0.],
            weight: 1.,
            held,
        };
        let made = if self.tree.learned(ORBITAL_NODE) {
            self.orbital()
        } else {
            self.chain(held)
        };
        let procs = std::iter::once(sure(made)).chain(self.procs(arrow, false));
        let scale = 1. + self.tree.mods.size_bonus;
        Spawn {
            scale: unless_one(scale).map(|scale| [scale; 2]),
            share: unless_one(arrow.share()),
            procs: procs.collect(),
            ..volley_bullet(0, 0, 0., self.speed)
        }
    }

    /// The chain on the enemy, its hits grown by [590][0] each time it takes a target: the sim's
    /// hits land a Step after the game's takes, so a hit's growth counts its own take.
    fn chain(&self, held: Held) -> Spawn {
        let chain = Carrier {
            damage: [0., self.lightning],
            weight: 1.,
            held,
        };
        let widest = CHAIN_SCALE + self.widening * self.bounces as f32;
        let ramp = Ramp {
            every: 1,
            rate: self.growth,
            from: 0,
            cap: Some(self.bounces),
            linear: false,
            first: None,
        };
        let grow = Grow {
            step: self.widening,
            max: Some(widest),
            ..Grow::default()
        };
        Spawn {
            ramp: (self.growth > 0.).then_some(ramp),
            grow: (self.widening > 0.).then_some(grow),
            on_end: self.ends(chain, widest),
            ..self.bouncing(chain, self.bounces)
        }
    }

    /// Splitting Speartip's chain of no bounces, holding all but [213].
    fn split(&self, carrier: Carrier) -> Spawn {
        let split = Carrier {
            held: Held {
                split: false,
                ..carrier.held
            },
            ..carrier
        };
        Spawn {
            on_end: self.ends(split, CHAIN_SCALE),
            ..self.bouncing(split, 0)
        }
    }

    /// An Amazon_Rebound_obj on the enemy taking it as its target `bounces` times more.
    fn bouncing(&self, carrier: Carrier, bounces: u32) -> Spawn {
        Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            scale: Some([CHAIN_SCALE; 2]),
            tick: CHAIN_TICK,
            active_from: Some(CHAIN_ACTIVE),
            life: Some(chain_end(bounces, 0.) - 1),
            share: Some(carrier.share()),
            procs: self.procs(carrier, true),
            ..Spawn::default()
        }
    }

    /// What a hit of `carrier` rolls in collision order: a 198's spears, the split, the bolt.
    fn procs(&self, carrier: Carrier, chain: bool) -> Vec<Proc> {
        let held = carrier.held;
        let spears = (chain && held.spears).then(|| self.spears(carrier));
        let split = held.split.then(|| self.tree.proc(SPLITTING, "")).flatten();
        let split = split.map(|(chance, _)| {
            let (chance, weight) = odds(self.weighs, chance, carrier.weight);
            rolled(chance, self.split(Carrier { weight, ..carrier }))
        });
        let bolt = held.bolt.then(|| self.bolt(carrier));
        let procs = spears.flatten().into_iter().chain(split);
        procs.chain(bolt.flatten()).collect()
    }

    /// Multi Rebound's fan off a 198's hit, its spears dealing their own share and holding all
    /// but [215].
    fn spears(&self, carrier: Carrier) -> Option<Proc> {
        let (chance, count) = self.tree.proc(MULTI_NODE, "secondary_projectile_count")?;
        let (_, modifier) = self.tree.proc(MULTI_NODE, "secondary_damage_modifier")?;
        let count = count.round().max(0.) as u32;
        let (chance, weight) = odds(self.weighs, chance, carrier.weight);
        let spear = Carrier {
            damage: [0., self.lightning * (1. + modifier * PERCENT)],
            weight,
            held: Held {
                spears: false,
                ..carrier.held
            },
        };
        let centre = count.saturating_sub(1) as f32 / 2.;
        let fan = if self.weighs {
            let all = count as f32 * weight;
            vec![self.spear(
                Carrier {
                    weight: all,
                    ..spear
                },
                0.,
            )]
        } else {
            let heading = |i: u32| MULTI_STEP * (i as f32 - centre);
            (0..count).map(|i| self.spear(spear, heading(i))).collect()
        };
        (count > 0).then(|| rolled(chance, burst(SPEARS, fan)))
    }

    fn spear(&self, carrier: Carrier, heading: f32) -> Spawn {
        let from = along(self.dummy, heading, MULTI_OUT);
        Spawn {
            object: MULTI.into(),
            orbit: Some(flight(from, heading, MULTI_SPEED, MULTI_STILL)),
            scale: Some([CHAIN_SCALE * MULTI_SCALE; 2]),
            share: Some(carrier.share()),
            fixed: true,
            procs: self.procs(carrier, false),
            ..spearnage::lobbed(from, heading, MULTI_SPEED)
        }
    }

    /// Electrocharged Rebound's bolt on the enemy, holding all but [589].
    fn bolt(&self, carrier: Carrier) -> Option<Proc> {
        let (chance, more) = self.tree.proc(ELECTRO, "secondary_damage_increased")?;
        let (chance, weight) = odds(self.weighs, chance, carrier.weight);
        let bolt = Carrier {
            damage: [0., carrier.damage[1] * (1. + more * PERCENT)],
            weight,
            held: Held {
                bolt: false,
                ..carrier.held
            },
        };
        let strike = Spawn {
            share: Some(bolt.share()),
            procs: self.procs(bolt, false),
            ..astropes_gift::bolt(0)
        };
        Some(rolled(chance, strike))
    }

    /// What a 198's Destroy_0 makes of its last damage: Rebomb's explosion `scale` big and
    /// Kickback's spear, both holding all it held.
    fn ends(&self, carrier: Carrier, scale: f32) -> Vec<Spawn> {
        let [d0, d4] = carrier.damage;
        let blast = self.tree.learned(REBOMB).then(|| {
            let blast = Carrier {
                damage: [0., d0 + d4],
                ..carrier
            };
            Spawn {
                object: BLAST.into(),
                at_enemy: true,
                share: Some(blast.share()),
                procs: self.procs(blast, false),
                ..explosion(scale)
            }
        });
        let kick = self.kick.map(|more| {
            let kick = Carrier {
                damage: [0., d4 * more],
                ..carrier
            };
            Spawn {
                share: Some(kick.share()),
                procs: self.procs(kick, false),
                ..spearnage::lobbed(self.dummy, TO_PLAYER, 0.)
            }
        });
        blast.into_iter().chain(kick).collect()
    }

    /// Orbital Rebound's orbital round the player, out of the dummy's reach.
    fn orbital(&self) -> Spawn {
        Spawn {
            object: ORBITAL.into(),
            at_player: true,
            orbit: Some(Orbit {
                radius: ORBIT_RADIUS,
                speed: self.speed,
                wraps: true,
                ..Orbit::CIRCLE
            }),
            life: Some(ORBITAL_LIFE),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "rebound_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "rebound_tests.rs"]
mod tests;
