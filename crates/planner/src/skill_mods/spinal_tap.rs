//! Demonspawn's Spinal Tap: talent case 207 (Sep 16 exe 0x146519fd9) makes its taps at the cursor
//! (L0x217), 5 × (1 + area) big (L0x204, L0x21b-L0x21c); Bringer of Pain's once-a-cast roll adds
//! a second one 9 frames later (L0x1de-L0x1df, L0x21d). Each hit of an object holding [221] runs
//! PC00 case 221: the spine burst on the enemy and Spinal Explosion's roll for an explosion there.
//! Each hit of one holding [647] runs PC12 case 647: Eternal Suffering's bone from the player.
//! What either makes holds the carrier's effects but its own (InheritModifiers): two deep at most.
use super::Tree;
use super::demonspawn::{explosion, odds, rolled};
use super::flash_freeze::Fate;
use super::jotunn::{damage_life, flight};
use super::pyro::toward;
use crate::skill_effects::{Dice, Proc};
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "spinal_tap";
const CARNAGE: &str = "inevitable_carnage";
const TORTURE: &str = "healing_torture";
const BRINGER: &str = "bringer_of_pain";
const SPINAL: &str = "spinal_explosion";
const SUFFERING: &str = "eternal_suffering";
/// Casts replayed, so Bringer of Pain's once-a-cast roll shows its odds.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
const SECOND: f64 = 60.;
/// L0x204: the taps' scale before the size bonus, 5 × (1 + area).
const TAP_SCALE: f32 = 5.;
/// Demonspawn_Spinal_Tap_obj (1203) waits for alarm[0] (L0x21d: 1 + 9i), which sets destroyTimer
/// 0.1 s: the first tap's runs out 7 frames in and Alarm_11 stretches it at age 2; a later tap's
/// is set after Alarm_11, so it lasts 8 frames from the Step before it wakes.
pub(super) const TAP: &str = "Demonspawn_Spinal_Tap_obj";
const TAP_TIMER: f64 = 7.;
const TAP_APART: u32 = 9;
const LATE_ACTIVE: u32 = 1;
const LATE_LIFE: u32 = 8;
/// L0x206: CreateAoeIndicator at the cursor, floor(32 × scale) px across (Ability_Indicator_spr
/// is 91 px), fade true: Skill_Ground_Effect_obj's Step_0 takes 0.05 alpha a frame off.
pub(super) const GROUND: &str = "Skill_Ground_Effect_obj";
const GROUND_PX: f32 = 32.;
const GROUND_WIDTH: f32 = 91.;
const GROUND_FADE: u32 = 20;
/// PC00 221: a Visual_Effect_obj on the enemy, Demonspawn_Spinal_Tap_Burst_spr's 9 frames at
/// 24 fps.
pub(super) const BURST: &str = "Visual_Effect_obj";
const BURST_LIFE: u32 = 23;
/// PC00 221: an Explosion_Item_obj (1492) on the enemy, 1.75 big, Enemy_Explosion_spr's 9 frames
/// at 30 fps × 0.75; made in its carrier's Step, deadly from sim age 4.
const EXPLOSION_SCALE: f32 = 1.75;
/// PC12 647: a Demonspawn_Bone_Barrage_obj (1193) at the player, turned to the enemy. Create_0:
/// deltaSpeed 9, destroyTimer 1 s, one hit each. Made in its carrier's Step: a Step behind.
pub(super) const BONE: &str = "Demonspawn_Bone_Barrage_obj";
const BONE_SPEED: f32 = 9.;
const BONE_TIMER: f64 = 1.;
const STEP_MADE: u32 = 1;
/// What the case's taps hold (L0x21f-L0x229): both effects.
const ALL: Held = Held {
    spine: true,
    suffering: true,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy` and the cursor above it, its rolls decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, fate);
    let mut spawns = vec![cast.ground(), cast.tap(0, 1.)];
    if cast.second > 0. {
        spawns.push(cast.tap(TAP_APART, cast.second));
    }
    spawns
}

/// Which collision effects a carrier still holds: the spine's [221], Eternal Suffering's [647].
#[derive(Clone, Copy)]
struct Held {
    spine: bool,
    suffering: bool,
}

/// One cast: the tree, where it lands, its roll and how big its taps are.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    cursor: [f32; 2],
    /// Weight of Bringer of Pain's second tap: 1 or 0 rolled, its chance at its odds.
    second: f32,
    /// Whether the procs are laid out at their odds, as the engine averages them.
    weighs: bool,
    /// The case's scale, which the indicator is drawn by, and with the size bonus.
    drawn: f32,
    scale: f32,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], fate: &mut impl Fate) -> Self {
        let second = match tree.proc(BRINGER, "") {
            Some((chance, _)) => fate.split(chance)[0],
            None => 0.,
        };
        let area = tree.own(CARNAGE, "area_of_effect") + tree.own(TORTURE, "area_of_effect");
        let drawn = TAP_SCALE * (1. + area * PERCENT);
        Self {
            tree,
            dummy,
            cursor: [dummy[0], -TARGET_ABOVE],
            second,
            weighs: fate.weighs(),
            drawn,
            scale: drawn + tree.mods.size_bonus,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The case's ground indicator at the cursor (L0x206).
    fn ground(&self) -> Spawn {
        let width = (GROUND_PX * self.drawn).floor();
        Spawn {
            object: GROUND.into(),
            layout: at(0, self.cursor),
            ability: true,
            scale: Some([width / GROUND_WIDTH; 2]),
            life: Some(0),
            fade: GROUND_FADE,
            ..Spawn::default()
        }
    }

    /// A tap made `frame` frames into the cast, dealing `share`.
    fn tap(&self, frame: u32, share: f32) -> Spawn {
        let (active_from, life) = match frame {
            0 => (None, damage_life(TAP_TIMER, self.stretch)),
            _ => (Some(LATE_ACTIVE), LATE_LIFE),
        };
        Spawn {
            object: TAP.into(),
            layout: at(frame, self.cursor),
            active_from,
            life: Some(life),
            scale: Some([self.scale; 2]),
            share: (share != 1.).then_some(share),
            procs: self.procs(share, ALL),
            ..Spawn::default()
        }
    }

    /// What a hit of a carrier dealing `share` and holding `held` makes, in collision order
    /// (L0x208-L0x214: 221 before 647).
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if held.spine {
            procs.push(rolled(1., burst()));
            if let Some((chance, damage)) = self.tree.proc(SPINAL, "of_total_damage") {
                let rest = Held {
                    spine: false,
                    ..held
                };
                let (chance, part) = odds(self.weighs, chance, share * damage * PERCENT);
                procs.push(rolled(chance, self.explosion(part, rest)));
            }
        }
        if held.suffering && self.tree.learned(SUFFERING) {
            let rest = Held {
                suffering: false,
                ..held
            };
            let grown = 1. + self.tree.own(SUFFERING, "of_total_damage") * PERCENT;
            procs.push(rolled(1., self.bone(share * grown, rest)));
        }
        procs
    }

    /// Spinal Explosion's explosion on the enemy, dealing `share`.
    fn explosion(&self, share: f32, held: Held) -> Spawn {
        Spawn {
            at_enemy: true,
            share: Some(share),
            procs: self.procs(share, held),
            ..explosion(EXPLOSION_SCALE)
        }
    }

    /// Eternal Suffering's bone from the player at the dummy, dealing `share`.
    fn bone(&self, share: f32, held: Held) -> Spawn {
        let life = damage_life(BONE_TIMER * SECOND, self.stretch) - 1;
        Spawn {
            object: BONE.into(),
            at_player: true,
            orbit: Some(flight(
                [0.; 2],
                toward([0.; 2], self.dummy),
                BONE_SPEED,
                STEP_MADE,
            )),
            active_from: Some(STEP_MADE),
            life: Some(life),
            share: Some(share),
            procs: self.procs(share, held),
            ..Spawn::default()
        }
    }
}

/// The spine burst on the enemy, drawn only.
fn burst() -> Spawn {
    Spawn {
        object: BURST.into(),
        at_enemy: true,
        ability: true,
        life: Some(BURST_LIFE),
        ..Spawn::default()
    }
}

/// One instance made `frame` frames into the cast at `offset`.
fn at(frame: u32, offset: [f32; 2]) -> Vec<Placement> {
    vec![Placement { frame, offset }]
}

#[cfg(test)]
#[path = "spinal_tap_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "spinal_tap_tests.rs"]
mod tests;
