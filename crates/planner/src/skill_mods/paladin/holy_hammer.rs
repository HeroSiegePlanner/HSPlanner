//! Paladin's Holy Hammer: TalentsPaladin case 158 (Sep 16 exe, L0x2fb-L0x366) makes XSP(1 +
//! Returning Lightforge's 3r + Double Forge's r on its 5r % cast roll) objects, object i woken by
//! alarm[1] = 1 + 0.05 s × i, all at orbit_speed 4.75 × (1 + Anvil Smash's 12.5r %) and 1 +
//! Colossus Hammer's 15r % + Orbital Light's and Chaining Mallet's 30r % big. Paladin_Holy_Hammer_obj
//! spirals out from the player for 4.5 s, hammer i from 32 + 18i px and 16i° behind the aim: its
//! Step_0 widens it 1.15 px and turns it orbit_speed° before placing it, and forgets whom it hit
//! after each full turn. Returning Lightforge makes Paladin_Holy_Hammer_Lightforge_obj instead,
//! thrown along the aim from irandom(64) − 32 px across it and back after 0.7 s as Flying
//! Scimitar's blade; Chaining Mallet, before it, Paladin_Holy_Hammer_Chaining_Mallet_obj, flying
//! along the aim from 25 px up and falling at 0.175 a Step² through the enemy. Every hit rolls
//! ProjectileCollision09Paladin's Smite (556: a mallet at 6 px a Step at the enemy), Thor's Revenge
//! (557: a hammer falling 320 px onto it into an explosion of 0.3r), Slamming Mallet (558: a
//! Holynova 0.66 big of 0.4r), Divine Lightning (559: a Paladin_Lightning_Fury_obj of 1 + 0.75r)
//! and Chaining Mallet's chain (560: Paladin_Holy_Hammer_Chain_obj, max_bounces 3r, rolling
//! 556-559).
//! What a proc makes rolls nothing but the chain's 556-559, as the engine counts them
//! (InheritModifiers hands 556-560 on in the game).
use super::holy_bolt::{every_hit, nova};
use crate::skill_centre::Throw;
use crate::skill_chain::chain_end;
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_mods::jotunn::{along, damage_life};
use crate::skill_mods::nomad::{FIRST_MOVE, spun, way_home};
use crate::skill_mods::pyro::irandom;
use crate::skill_sim::{Fall, Spawn};

const ANVIL: &str = "anvil_smash";
const SMITE: &str = "smite";
const DOUBLE: &str = "double_forge";
const THOR: &str = "thors_revenge";
const COLOSSUS: &str = "colossus_hammer";
const SLAMMING: &str = "slamming_mallet";
const LIGHTNING: &str = "divine_lightning";
const LIGHTFORGE: &str = "returning_lightforge";
const ORBITAL: &str = "orbital_light";
const CHAINING: &str = "chaining_mallet";
const SIZE: &str = "projectile_size";
const COUNT: &str = "projectile_count";
const ARCANE: &str = "arcane_skill_damage";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Double Forge's hammers and the Lightforge's offsets show now and then.
pub(super) const CASTS: u64 = 8;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// alarm[1] = 1 + 0.05 s × i wakes object i (Player_Damage_Parent_obj Alarm_1).
const WAKE_GAP: u32 = 3;
const HAMMER: &str = "Paladin_Holy_Hammer_obj";
const RADIUS: f32 = 32.;
const RADIUS_STEP: f32 = 18.;
const ANGLE_STEP: f32 = 16.;
const WIDEN: f32 = 1.15;
const SPEED: f32 = 4.75;
const HAMMER_SPIN: f32 = -8.;
/// destroyTimer: effectDuration 4.5 s.
const TIMER: f64 = 4.5 * SECOND;
const LIGHTFORGE_OBJ: &str = "Paladin_Holy_Hammer_Lightforge_obj";
/// Alarm_1 places it at (x, y + 6) + lengthdir(irandom(64) − 32, aim + 90), its way home's end.
const HOME: [f32; 2] = [0., 6.];
const ACROSS: u32 = 64;
const ACROSS_HALF: f32 = 32.;
/// returnTimer 0.7 s.
const RETURN_TIMER: f32 = 42.;
const MALLET: &str = "Paladin_Holy_Hammer_Chaining_Mallet_obj";
/// Create_0: yy 25, zSpeed 3, gravityPower 0.175, deltaSpeed 6 (the cast's own get orbit_speed).
const MALLET_FALL: Fall = Fall {
    height: 25.,
    height_step: 0.,
    z_speed: 3.,
    gravity: 0.175,
};
const SMITE_SPEED: f32 = 6.;
const CHAIN: &str = "Paladin_Holy_Hammer_Chain_obj";
const CHAIN_TICK: f32 = 1.;
const CHAIN_ACTIVE: u32 = 1;
const THUNDER: &str = "Paladin_Holy_Hammer_Thors_Revenge_obj";
/// Create_0: yy 320, gravityPower 0.5; its Step_0 explodes it on the ground.
const THUNDER_FALL: Fall = Fall {
    height: 320.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.5,
};
const BLAST: &str = "Explosion_Item_obj:Paladin_Explosion_spr";
/// Chain_Lightning_Parent_obj Create_0: alarm[0] = 3 strikes its first target, on a lone dummy its
/// only one.
pub(super) const FURY: &str = "Paladin_Lightning_Fury_obj:Hit";
pub(super) const FURY_ACTIVE: u32 = 3;
pub(super) const FURY_LIFE: u32 = 4;
const NOVA_SIZE: f32 = 0.66;

pub(super) fn apply(_: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let forged = tree
        .proc(DOUBLE, COUNT)
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(tree, forged, || irandom(&mut dice, ACROSS) - ACROSS_HALF)
}

/// The cast, Double Forge's roll come up when `forged`, each Lightforge `across()` px off the aim.
pub(super) fn cast(tree: &Tree, forged: bool, mut across: impl FnMut() -> f32) -> Vec<Spawn> {
    let cast = Cast::new(tree);
    let forge = tree.proc(DOUBLE, COUNT).filter(|_| forged);
    let extra = forge.map_or(0., |(_, count)| count) + tree.own(LIGHTFORGE, COUNT);
    let objects = 1 + extra.round().max(0.) as u32;
    let made = |i: u32| {
        if tree.learned(CHAINING) {
            cast.mallet(i)
        } else if tree.learned(LIGHTFORGE) {
            cast.lightforge(i, across())
        } else {
            cast.hammer(i)
        }
    };
    (0..objects).map(made).collect()
}

/// What the case sets for every object of the cast and what their hits roll.
struct Cast {
    /// orbit_speed: a hammer's degrees and a thrown object's px a Step.
    speed: f32,
    scale: f32,
    life: u32,
    procs: Vec<Proc>,
}

impl Cast {
    fn new(tree: &Tree) -> Self {
        let size = tree.own(COLOSSUS, SIZE) + tree.own(ORBITAL, SIZE) + tree.own(CHAINING, SIZE);
        let scale = 1. + size * PERCENT + tree.mods.size_bonus;
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        let rolled = rolled(tree, scale);
        let chain = tree.learned(CHAINING).then(|| {
            let bounces = tree.own(CHAINING, "projectile_bounces").round().max(0.) as u32;
            every_hit(Spawn {
                object: CHAIN.into(),
                at_enemy: true,
                tick: CHAIN_TICK,
                active_from: Some(CHAIN_ACTIVE),
                life: Some(chain_end(bounces, 0.) - 1),
                procs: rolled.clone(),
                ..Spawn::default()
            })
        });
        Self {
            speed: SPEED * (1. + tree.own(ANVIL, "projectile_speed_pct") * PERCENT),
            scale,
            life: damage_life(TIMER, stretch),
            procs: rolled.into_iter().chain(chain).collect(),
        }
    }

    fn base(&self, i: u32) -> Spawn {
        Spawn {
            active_from: Some(1 + WAKE_GAP * i),
            scale: Some([self.scale; 2]),
            procs: self.procs.clone(),
            ..Spawn::default()
        }
    }

    /// Hammer i spiralling out, moving asleep until its alarm wakes it.
    fn hammer(&self, i: u32) -> Spawn {
        Spawn {
            object: HAMMER.into(),
            life: Some(self.life),
            orbit: Some(Orbit {
                radius: RADIUS + RADIUS_STEP * i as f32 + WIDEN,
                speed: self.speed,
                spread: WIDEN,
                at: -ANGLE_STEP * i as f32,
                clears: true,
                late: true,
                spin: HAMMER_SPIN,
                ..Orbit::CIRCLE
            }),
            ..self.base(i)
        }
    }

    /// Lightforge i, made where its alarm places it `across` px off the aim, out and back home.
    fn lightforge(&self, i: u32, across: f32) -> Spawn {
        let from = [HOME[0], HOME[1] - across];
        let switch = RETURN_TIMER.ceil() as u32 + 1;
        let out = Throw {
            from,
            aim: 0.,
            out: self.speed,
            reach: self.speed * (switch as f32 - 0.5),
            back: self.speed,
            home: HOME,
            near: 0.,
            first: FIRST_MOVE,
        };
        let turned = along(from, 0., self.speed * switch as f32);
        Spawn {
            object: LIGHTFORGE_OBJ.into(),
            frame: WAKE_GAP * i,
            orbit: Some(Orbit {
                throw: Some(out),
                ..spun(0)
            }),
            clears_at: Some(switch + 2),
            life: Some(switch + 2 + way_home(turned, HOME, self.speed)),
            ..self.base(0)
        }
    }

    /// Mallet i flying along the aim until it lands, asleep until its alarm wakes it.
    fn mallet(&self, i: u32) -> Spawn {
        Spawn {
            object: MALLET.into(),
            speed: self.speed,
            fall: Some(MALLET_FALL),
            ..self.base(i)
        }
    }
}

/// PC09 556-559 on a hit of an object `scale` big, what they make rolling nothing.
fn rolled(tree: &Tree, scale: f32) -> Vec<Proc> {
    let smite = tree.proc(SMITE, "").map(|(chance, _)| Proc {
        chance,
        ..every_hit(Spawn {
            object: MALLET.into(),
            aim: true,
            speed: SMITE_SPEED,
            fall: Some(MALLET_FALL),
            active_from: Some(1),
            ..Spawn::default()
        })
    });
    let thunder = tree.proc(THOR, ARCANE).map(|(chance, part)| {
        let blast = Spawn {
            object: BLAST.into(),
            share: unless_one(part * PERCENT),
            ..explosion(scale)
        };
        Proc {
            chance,
            ..every_hit(Spawn {
                object: THUNDER.into(),
                at_enemy: true,
                ability: true,
                fall: Some(THUNDER_FALL),
                on_end: vec![blast],
                ..Spawn::default()
            })
        }
    });
    let slam = tree.own(SLAMMING, "of_total_damage") * PERCENT;
    let slammed = (slam > 0.)
        .then(|| nova(NOVA_SIZE, slam))
        .flatten()
        .map(|spawn| {
            every_hit(Spawn {
                at_enemy: true,
                ..spawn
            })
        });
    let lightning = tree.proc(LIGHTNING, ARCANE).map(|(chance, part)| Proc {
        chance,
        ..every_hit(Spawn {
            object: FURY.into(),
            at_enemy: true,
            active_from: Some(FURY_ACTIVE),
            life: Some(FURY_LIFE),
            share: unless_one(1. + part * PERCENT),
            ..Spawn::default()
        })
    });
    smite
        .into_iter()
        .chain(thunder)
        .chain(slammed)
        .chain(lightning)
        .collect()
}

#[cfg(test)]
#[path = "holy_hammer_parity_tests.rs"]
mod parity;
