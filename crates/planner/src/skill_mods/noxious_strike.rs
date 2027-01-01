//! Amazon's Noxious Strike: talent case 164 (Sep 16 exe 0x14648b458) swings the weapon
//! (melee::strike). TalentUseSetSpeed counts the uses in playerEffect[79]: from the third until the
//! count passes 3 + Noxious Sequence's r, an attack holds [241], widened by Noxian Slash's [130] +=
//! 15r. That swing's hit (ProjectileCollision00Skills 241, 0x145150436) makes 3 + Noxious Bolts' r
//! Amazon_Noxious_Strike_obj and Spinning Speartips' [566] = 2r Amazon_Noxious_Strike_Spinning_obj
//! at the player, fanned round the aim from 6 px under it, then spends [241]. Noxious Duality's
//! [117] swings again 0.15 s on with its own copy of the player's effects. Explosive Toxins' [567]
//! (ProjectileCollision10Amazon 567, 0x1451f07c0) makes, on each hit of what holds it, a gas and a
//! pool on the enemy dealing the holder's poison part, and ends the holder two frames on.
//! The pool is 0.5 × (1 + RSS 18 / 100 × [567][1]) big, RSS 18 unread here (the node
//! says Dexterity); a spear that lands a [567] hit still lands and spins.
use super::demonspawn::{explosion, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, damage_timer_out, flight};
use super::pyro::{sure, toward};
use super::{Mods, Tree, melee, spearnage};
use crate::skill_effects::{Dice, Drift, Orbit, Proc};
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "noxious_strike";
const BOLTS: &str = "noxious_bolts";
const NOXIAN: &str = "noxian_slash";
const DUALITY: &str = "noxious_duality";
const SPINNING: &str = "spinning_speartips";
const TOXINS: &str = "explosive_toxins";
const SEQUENCE: &str = "noxious_sequence";
const PERCENT: f32 = 0.01;
/// playerEffect[79]: the uses of a turn that only swing, and the turn before Noxious Sequence.
const PLAIN: u64 = 2;
const TURN: u64 = 3;
/// Casts replayed: two turns, Noxious Duality's roll at its odds.
const TURNS: u64 = 2;
/// Case 164 [120]: Noxious Duality swings again 0.15 s on.
const REPEAT_DELAY: f64 = 0.15;
const SECOND: f64 = 60.;
/// Case 164 [241]: bolts before Noxious Bolts'.
const BOLT_COUNT: u32 = 3;
/// PC00 241: aimed from 6 px under the player at the enemy, bolts 10° apart, spears 12°.
const BELOW: f32 = 6.;
const BOLT_FAN: f32 = 10.;
const SPEAR_FAN: f32 = 12.;
/// Amazon_Noxious_Strike_obj Create_0: singleHit, 1.2 big, deltaSpeed 4, destroyTimer 1.5 s.
const BOLT: &str = "Amazon_Noxious_Strike_obj";
const BOLT_SCALE: f32 = 1.2;
const BOLT_TIMER: f64 = 90.;
const SPEED: f32 = 4.;
/// Made in a Step, a damage object moves and is deadly from the parent's age 2, a sim Step early.
const STEP_MADE: u32 = 1;
const STILL: u32 = 2;
/// Amazon_Noxious_Strike_Spinning_obj: lobbed as Spearnage's spear; where it lands it turns 20° a
/// Step for destroyTimer 2.25 s, hitting every 0.25 s.
const SPEAR: &str = "Amazon_Noxious_Strike_Spinning_obj";
const SPIN: f32 = 20.;
const SPIN_LIFE: u32 = 136;
const SPIN_TICK: f32 = 15.;
/// PC10 567: an Explosion_Item_obj with Amazon_Poison_Gas_spr, gone with its 8 frames at 35 fps ×
/// 0.75, and Amazon_Noxious_Strike_Pool_obj, 0.5 big, destroyTimer 1 s, hitting every 0.5 s and
/// shrinking 0.075 a frame once it runs out.
const GAS: &str = "Explosion_Item_obj:Amazon_Poison_Gas_spr";
const GAS_LIFE: u32 = 18;
const POOL: &str = "Amazon_Noxious_Strike_Pool_obj";
const POOL_SCALE: f32 = 0.5;
const POOL_TIMER: f64 = 60.;
const POOL_TICK: f32 = 30.;
const POOL_FADE: u32 = 7;
const POOL_SHRINK: f32 = 0.075;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, 0, &mut Dice::of_cast(tree.cast))
}

/// Uses replayed: whole turns of playerEffect[79].
pub(super) fn casts(mods: &Mods) -> u64 {
    TURNS * turn(mods)
}

/// Uses in a turn: the counter resets once it reaches 3 + Noxious Sequence's r.
pub(super) fn turn(mods: &Mods) -> u64 {
    TURN + u64::from(mods.rank(SEQUENCE))
}

/// The cast with `extra` bolts from the build, Noxious Duality's roll decided by `fate`.
pub(super) fn cast(tree: &Tree, extra: u32, fate: &mut impl Fate) -> Vec<Spawn> {
    let attack = Attack::new(tree, extra);
    let again = tree
        .proc(DUALITY, "")
        .map_or(0., |(chance, _)| fate.split(chance)[0]);
    let swings = [(0, 1.), (1, again)].into_iter();
    let made = swings.filter(|(_, weight)| *weight > 0.);
    made.map(|(i, weight)| attack.swing(i, weight)).collect()
}

/// What every swing of a cast carries.
struct Attack {
    dummy: [f32; 2],
    throws: bool,
    bolts: u32,
    spears: u32,
    scale: f32,
    toxins: bool,
    elemental: f32,
    stretch: f64,
}

impl Attack {
    fn new(tree: &Tree, extra: u32) -> Self {
        let throws = tree.cast % turn(tree.mods) >= PLAIN;
        let noxian = tree.own(NOXIAN, "secondary_area_of_effect") * PERCENT;
        let count = |node: &str, stat: &str| tree.own(node, stat).round() as u32;
        Self {
            dummy: [skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy), 0.],
            throws,
            bolts: BOLT_COUNT + extra + count(BOLTS, "projectile_count"),
            spears: count(SPINNING, "secondary_projectile_count"),
            scale: 1. + tree.mods.size_bonus + if throws { noxian } else { 0. },
            toxins: tree.learned(TOXINS),
            elemental: tree.mods.elemental,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The `i`-th swing at odds `weight`: on a throwing use its hit makes the bolts and the spears.
    fn swing(&self, i: u32, weight: f32) -> Spawn {
        let strike = melee::strike(self.scale);
        let throw = self
            .throws
            .then(|| self.throw(weight))
            .into_iter()
            .flatten();
        Spawn {
            frame: strike.frame + (REPEAT_DELAY * SECOND) as u32 * i,
            share: unless_one(weight),
            procs: self.toxic(weight).into_iter().chain(throw).collect(),
            ..strike
        }
    }

    /// PC00 241: the bolts, then the spears, each its own proc of the swing's first hit.
    fn throw(&self, weight: f32) -> Vec<Proc> {
        let aim = toward([0., BELOW], self.dummy);
        let fan = |count: u32, step: f32| {
            (0..count).map(move |k| aim + step * (k as f32 - (count as f32 - 1.) / 2.))
        };
        let bolts = fan(self.bolts, BOLT_FAN).map(|heading| sure(self.bolt(heading, weight)));
        let spears = fan(self.spears, SPEAR_FAN).map(|heading| sure(self.spear(heading, weight)));
        bolts.chain(spears).collect()
    }

    /// A bolt heading `heading`, dealing damage[5] alone: the poison part.
    fn bolt(&self, heading: f32, weight: f32) -> Spawn {
        Spawn {
            object: BOLT.into(),
            at_player: true,
            orbit: Some(flight([0.; 2], heading, SPEED, STEP_MADE)),
            active_from: Some(STEP_MADE),
            life: Some(damage_life(BOLT_TIMER, self.stretch) - STEP_MADE),
            scale: Some([BOLT_SCALE; 2]),
            ends_on_contact: self.toxins,
            share: Some(weight * self.elemental),
            procs: self.toxic(weight),
            ..Spawn::default()
        }
    }

    /// A spear heading `heading`, dealing damage[0] and [5], lobbed as Spearnage's and spinning
    /// where it lands.
    fn spear(&self, heading: f32, weight: f32) -> Spawn {
        let landing = spearnage::landing_age();
        let at = along([0.; 2], heading, SPEED * (landing - (STILL - 1)) as f32);
        let spinning = Spawn {
            object: SPEAR.into(),
            turn: Some(spearnage::image_angle(heading) - heading),
            orbit: Some(Orbit {
                drift: Some(Drift {
                    from: at,
                    step: [0.; 2],
                }),
                spin: SPIN,
                ..Orbit::CIRCLE
            }),
            life: Some(SPIN_LIFE),
            tick: SPIN_TICK,
            share: unless_one(weight),
            procs: self.toxic(weight),
            ..Spawn::default()
        };
        let flying = flight([0.; 2], heading, SPEED, STILL - STEP_MADE);
        Spawn {
            object: SPEAR.into(),
            at_player: true,
            orbit: Some(spearnage::leaning(flying, heading)),
            active_from: Some(STILL - STEP_MADE),
            fall: Some(spearnage::LOB),
            life: Some(landing),
            share: unless_one(weight),
            procs: self.toxic(weight),
            on_end: vec![spinning],
            ..Spawn::default()
        }
    }

    /// PC10 567 on a hit of what holds [567]: the gas and the pool on the enemy, each dealing the
    /// holder's damage[5].
    fn toxic(&self, weight: f32) -> Vec<Proc> {
        if !self.toxins {
            return Vec::new();
        }
        let share = Some(weight * self.elemental);
        let gas = Spawn {
            object: GAS.into(),
            at_enemy: true,
            life: Some(GAS_LIFE),
            share,
            ..explosion(1.)
        };
        let pool = Spawn {
            object: POOL.into(),
            at_enemy: true,
            scale: Some([POOL_SCALE; 2]),
            active_from: Some(STEP_MADE),
            life: Some(damage_timer_out(POOL_TIMER, self.stretch) - STEP_MADE),
            tick: POOL_TICK,
            fade: POOL_FADE,
            shrink: POOL_SHRINK,
            share,
            ..Spawn::default()
        };
        vec![sure(gas), sure(pool)]
    }
}

#[cfg(test)]
#[path = "noxious_strike_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "noxious_strike_tests.rs"]
mod tests;
