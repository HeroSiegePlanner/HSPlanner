//! Butcher's Brutalizing Slash: TalentsButcher case 372 (Sep 16 exe 0x1467f034c) fills the
//! player's projEffect slots, draws the slash and attackClasses swings the weapon (melee::strike),
//! once more on With 2 Hands' lucky cast. Each swing's hit runs ProjectileCollision21Butcher case
//! 837, Gutting Frenzy's ripple, then ProjectileCollision00Skills case 836, the blood ripple: the
//! skill data's share ([836], LoadTalentDamage(372, 4) at rank 20) of the swing's physical part.
//! Pummeling Slashwave sends a slashwave along the aim each cast; Meet Daisy's third cast sends
//! Daisy round the player. No form or Insatiable Hunger buff is read on the way: a form changes the
//! hit's damage, never what lands on the dummy.
use super::flash_freeze::Fate;
use super::jotunn::{along, flight};
use super::pyro::sure;
use super::{Tree, butcher, melee};
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_sim::{Placement, Spawn};

const TWO_HANDS: &str = "with_2_hands";
const SLASHWAVE: &str = "pummeling_slashwave";
const GUTTING: &str = "gutting_frenzy";
const DAISY: &str = "meet_daisy";
/// Casts replayed: two turns of Meet Daisy's counter, With 2 Hands' and Gutting Frenzy's rolls at
/// their odds.
pub(super) const CASTS: u64 = 6;
/// zpm1: the case turns a node's percent into a share.
const PERCENT: f32 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;

/// L0x21f-L0x226: each cast adds 1 to playerEffect[279]; the cast that finds 3 is Daisy's and
/// resets it.
const DAISY_EVERY: u64 = 3;
/// attackClasses (0x1402c23aa-0x1402c2442): swing i turns live at alarm[11] = 2 + 60 × [120] × i,
/// [120] = 0.175 (L0x271); the alarm keeps the whole frames.
const REPEAT_DELAY: f64 = 0.175;

/// L0x23b-L0x248: Butcher_Brutalizing_Slash_Slashwave_obj 8 px out along the aim, turned to it, with
/// damage[0] = [1388] (the swing's physical part, L0x22d). Create_0 (0x1473fe000): deltaSpeed 7,
/// singleHit, invisible and asleep until Alarm_0 (alarm[0] = 1); Step_1 lets the parent's Begin
/// Step set its speed only once awake, so made in the player's Step its hit check at age 2 still
/// sees where it was made. Other_7 ends it with its sprite's 8 frames at 16 fps.
const WAVE: &str = "Butcher_Brutalizing_Slash_Slashwave_obj";
const WAVE_OUT: f32 = 8.;
const WAVE_SPEED: f32 = 7.;
const WAVE_STILL: u32 = 3;
const WAVE_LIFE: u32 = 30;

/// L0x24e-L0x25f: Butcher_Brutalizing_Slash_Daisy_obj 8 px out at the aim − 135°, orbitAngle
/// the same, orbitSpeed 12, orbitRadiusSpeed 1.5, image scale 0.75 + 0.25n × (1 + missing life %)
/// (L0x225), damage[0] = [1388]. Alarm_1 (a frame on) sets orbitRadius = 48 × image_xscale;
/// Step_0 checks its hit first (the parent's Step), then widens 1.5 px, turns 12° about (host.x,
/// host.y + 6), faces its turn − 90° and ends once its turn reaches 270° (23 Steps).
const DAISY_OBJ: &str = "Butcher_Brutalizing_Slash_Daisy_obj";
const DAISY_SIZE: f32 = 0.75;
const DAISY_START: f32 = -135.;
const DAISY_OUT: f32 = 8.;
const DAISY_RADIUS: f32 = 48.;
const DAISY_WIDEN: f32 = 1.5;
const DAISY_TURN: f32 = 12.;
const DAISY_BELOW: f32 = 6.;
const DAISY_FACE: f32 = -90.;
const DAISY_SWEEP: f32 = 270.;
const DAISY_PLACED: u32 = 2;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &mut Dice::of_cast(tree.cast))
}

/// The cast whose With 2 Hands roll `fate` decides: the slash, the swings with the ripples their
/// hits leave, Pummeling Slashwave's slashwave and, on Meet Daisy's cast, Daisy.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let [slash, swing, ..] = spawns else {
        return spawns.to_vec();
    };
    let Some(ripple) = swing.procs.first() else {
        return spawns.to_vec();
    };
    let cast = Cast::new(tree, &ripple.spawn, fate);
    std::iter::once(slash.clone())
        .chain(cast.swings())
        .chain(cast.slashwave())
        .chain(cast.daisy())
        .collect()
}

/// Frames between two swings of a cast.
pub(super) fn repeat_frames() -> u32 {
    (REPEAT_DELAY * SECOND) as u32
}

/// Steps Daisy lives: its turn passes 270° in its 23rd.
pub(super) fn daisy_life() -> u32 {
    (DAISY_SWEEP / DAISY_TURN).ceil() as u32 + 1
}

/// Whether this cast is Meet Daisy's: the third since the counter last went off.
pub(super) fn daisy_cast(tree: &Tree) -> bool {
    tree.learned(DAISY) && (tree.cast + 1).is_multiple_of(DAISY_EVERY)
}

/// What Meet Daisy's cast adds to the physical part: 50n% joins the pool P that scales only the raw
/// weapon bonus B (L0x223, L0x22a: W × (1 + B × (1 + P) / 100)), the weapon bonus's share of it
/// growing by 0.5n / (1 + P).
pub(super) fn boost(tree: &Tree) -> f32 {
    if !daisy_cast(tree) {
        return 0.;
    }
    let bonus = tree.own(DAISY, "third_attack_subtree_damage") * PERCENT;
    let pool = 1. + tree.stat("subtree_damage") * PERCENT;
    tree.mods.weapon_bonus * bonus / pool
}

fn share(value: f32) -> Option<f32> {
    (value != 1.).then_some(value)
}

/// One cast: the tree, the data's blood ripple and what the case rolled and read for it.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    /// The blood ripple as the skill's data makes it: its share of a physical hit.
    ripple: &'a Spawn,
    /// The odds of each swing: the first, then With 2 Hands' (L0x205-L0x206, [117]).
    swings: Vec<f32>,
    /// Share of the hit in the swing's physical part, damage[0].
    physical: f32,
    /// Meet Daisy's growth of the physical part on its cast.
    boost: f32,
    /// Gutting Frenzy's chance on each hit of a carrier of [837] (PC21 case 837 L0x1c6-L0x1c8).
    frenzy: Option<f32>,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, ripple: &'a Spawn, fate: &mut impl Fate) -> Self {
        let extra = tree.proc(TWO_HANDS, "secondary_projectile_count");
        let more = extra.map_or(Vec::new(), |(chance, count)| {
            let odds = fate.split(chance)[0];
            vec![odds; count.round().max(0.) as usize]
        });
        Self {
            tree,
            ripple,
            swings: std::iter::once(1.).chain(more).collect(),
            physical: 1. - tree.mods.elemental,
            boost: boost(tree),
            frenzy: tree.proc(GUTTING, "").map(|(chance, _)| chance),
        }
    }

    /// The weapon's swings, the `i`-th turning live `i` × 10 frames after the first.
    fn swings(&self) -> impl Iterator<Item = Spawn> + '_ {
        let swings = self.swings.iter().enumerate();
        let made = swings.filter(|(_, weight)| **weight > 0.);
        made.map(|(i, &weight)| self.swing(i as u32, weight))
    }

    /// The `i`-th swing at odds `weight`: Furious Strike's melee swing with its own copy of the
    /// player's projEffect (attackClasses 0x1402c2d82-0x1402c2ddf), so each leaves its ripple.
    fn swing(&self, i: u32, weight: f32) -> Spawn {
        let full = weight * (1. + self.physical * self.boost);
        let physical = weight * self.physical * (1. + self.boost);
        let frenzy = self.frenzy(full, physical, true);
        let blood = sure(self.blood(physical, true));
        let strike = melee::strike(1. + self.tree.mods.size_bonus);
        Spawn {
            frame: strike.frame + repeat_frames() * i,
            share: share(full),
            procs: frenzy.into_iter().chain(std::iter::once(blood)).collect(),
            ..strike
        }
    }

    /// The blood ripple a carrier still holding [836] leaves on its first hit, dealing its share of
    /// the carrier's `physical` part; InheritModifiers skips 836 (L0x6b4), so it rolls Gutting Frenzy
    /// when its carrier held [837].
    fn blood(&self, physical: f32, rolls: bool) -> Spawn {
        let part = self.ripple.share.unwrap_or(1.) * physical;
        let frenzy = self.frenzy(part, part, false).filter(|_| rolls);
        Spawn {
            procs: frenzy.into_iter().collect(),
            ..butcher::blood_ripple(1., Some(part))
        }
    }

    /// Gutting Frenzy's ripple on the enemy (PC21 case 837 L0x1ca-L0x1d3): a copy of its carrier's
    /// damage, `full` of the hit and `physical` of it in damage[0]. The swing's still holds [836]
    /// (837 comes first in its list), so it leaves a blood ripple when it `bleeds`.
    fn frenzy(&self, full: f32, physical: f32, bleeds: bool) -> Option<Proc> {
        let chance = self.frenzy?;
        let blood = bleeds.then(|| sure(self.blood(physical, false)));
        let spawn = Spawn {
            procs: blood.into_iter().collect(),
            ..butcher::blood_ripple(1., Some(full))
        };
        Some(Proc {
            chance,
            spawn,
            pull: None,
            once: false,
        })
    }

    /// Pummeling Slashwave's slashwave, dealing the swing's physical part once.
    fn slashwave(&self) -> Option<Spawn> {
        let from = along([0., 0.], 0., WAVE_OUT);
        self.tree.learned(SLASHWAVE).then(|| Spawn {
            object: WAVE.into(),
            scale: Some([1. + self.tree.mods.size_bonus; 2]),
            orbit: Some(flight(from, 0., WAVE_SPEED, WAVE_STILL)),
            life: Some(WAVE_LIFE),
            share: share(self.physical * (1. + self.boost)),
            ..Spawn::default()
        })
    }

    /// Daisy on Meet Daisy's cast at full life, its circle widening from 48 × its size; its hit check
    /// sees the placement a Step behind.
    fn daisy(&self) -> Option<Spawn> {
        if !daisy_cast(self.tree) {
            return None;
        }
        let size = DAISY_SIZE + self.tree.own(DAISY, "daisy_size_scaling") * PERCENT;
        let from = along([0., 0.], DAISY_START, DAISY_OUT);
        Some(Spawn {
            object: DAISY_OBJ.into(),
            layout: vec![Placement {
                frame: 0,
                offset: from,
            }],
            scale: Some([size + self.tree.mods.size_bonus; 2]),
            orbit: Some(Orbit {
                radius: DAISY_RADIUS * size - DAISY_WIDEN,
                spread: DAISY_WIDEN,
                speed: DAISY_TURN,
                at: DAISY_START,
                from: DAISY_PLACED,
                below: DAISY_BELOW,
                turns: true,
                face: DAISY_FACE,
                ..Orbit::CIRCLE
            }),
            life: Some(daisy_life()),
            share: share(self.physical * (1. + self.boost)),
            ..Spawn::default()
        })
    }
}

#[cfg(test)]
#[path = "brutalizing_slash_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "brutalizing_slash_tests.rs"]
mod tests;
