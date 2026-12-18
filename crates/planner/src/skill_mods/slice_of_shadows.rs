//! Demon Slayer's Slice of Shadows: talent case 198 (Sep 16 exe 0x1464f1066) arms an attack and
//! sends n = 1 + Shadow's Arc's r Demon_Slayer_Slice_of_Shadows_obj 24° apart round the aim, 8 px
//! out (L0x400, L0x418-L0x433); Scorching Shadow sends n + 1 + r
//! Demon_Slayer_Slice_of_Shadows_Ball_obj instead (L0x40e-L0x40f). Shadow Duality's roll, once a
//! use, sends the fan again on alarm[0] 10 (L0x3ee-L0x3ef, L0x431). A wave waits for its Alarm_0
//! to move and to grow by Looming Mist (L0x3e9) and ends with its animation; a ball flies at once.
//! Shadow Extraction's PC11 632 makes 2r small waves on the enemy at 0.6r of the carrier's hit.
//! The attack's weapon swing reaches ~76 px, short of the dummy, so the preview leaves
//! it out; Lingering Shadows' bigger use every 20 hits waits for buff 78's value (N).
use super::Tree;
use super::demon_slayer::burst;
use super::demonspawn::{rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use crate::skill_effects::{Dice, Proc};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "slice_of_shadows";
const FLOATING: &str = "floating_shadow";
const DUALITY: &str = "shadow_duality";
const LOOMING: &str = "looming_mist";
const EXTRACTION: &str = "shadow_extraction";
const ARC: &str = "shadows_arc";
const SCORCHING: &str = "scorching_shadow";
/// Casts replayed, so Shadow Duality's once-a-use roll shows.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
/// L0x418-L0x42c: 24° apart round the aim, made 8 px out at 8 px a frame (L0x3d4).
const FAN: f32 = 24.;
const OUT: f32 = 8.;
const SPEED: f32 = 8.;
pub(super) const WAVE: &str = "Demon_Slayer_Slice_of_Shadows_obj";
/// Its 8 frames at 16 fps from its making; Other_7 ends it.
const WAVE_LIFE: u32 = 30;
/// Alarm_0 activates it at age 1 and PDP's Begin Step moves it from the next.
const WAVE_STILL: u32 = 3;
/// Step_0: once activated, x and y grow 0.0125 and 0.025 × scalingMult a frame.
const X_SCALING: f32 = 0.0125;
const Y_SCALING: f32 = 0.025;
/// L0x431: the second salvo's alarm[0] 1 + 0.15 s; the sim makes its waves when it rings.
/// So they can't hit while they wait 8 px out, harmless past 75 px.
const LATE: u32 = 9;
pub(super) const BALL: &str = "Demon_Slayer_Slice_of_Shadows_Ball_obj";
/// Create_0: destroyTimer 0.6 s; PDP moves it from its making, its alarm only shows it.
const BALL_TIMER: f64 = 36.;
const BALL_STILL: u32 = 2;
/// PC11 632: 2r small waves 8 px out of the enemy, 12° apart round the carrier's direction, at
/// deltaSpeed 4 and scalingMult −0.25, without 632; once per carrier, as the case zeroes it.
const BURST: &str = "ProjectileCollision11DemonSlayer_632";
const SMALL_FAN: f32 = 12.;
const SMALL_SPEED: f32 = 4.;
const SMALL_SCALING: f32 = -0.25;

pub(super) fn apply(_spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    armed(tree, [dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The use with the dummy at `dummy` and the aim along +x; `fate` decides Shadow Duality's roll.
pub(super) fn armed(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    let [twice, _] = tree
        .proc(DUALITY, "")
        .map_or([0., 1.], |(chance, _)| fate.split(chance));
    let cast = Cast::new(tree, dummy);
    let mut spawns: Vec<Spawn> = cast.salvo(0, 1.).collect();
    if twice > 0. {
        spawns.extend(cast.salvo(LATE, twice));
    }
    spawns
}

/// One use: the tree, where the dummy stands, how many objects and how they fly and grow.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    n: u32,
    balls: bool,
    speed: f32,
    grow: f32,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let n = 1. + tree.own(ARC, "projectile_count") + tree.own(SCORCHING, "projectile_count");
        Self {
            tree,
            dummy,
            n: n as u32,
            balls: tree.learned(SCORCHING),
            speed: SPEED * (1. + tree.own(FLOATING, "projectile_speed_pct") * PERCENT),
            grow: tree.own(LOOMING, "projectile_size") * PERCENT,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The fan, its waves made `late` frames into the use, each object dealing `weight` of the hit.
    fn salvo(&self, late: u32, weight: f32) -> impl Iterator<Item = Spawn> + '_ {
        let first = AIM - FAN * (self.n - 1) as f32 / 2.;
        (0..self.n).map(move |i| {
            let heading = first + FAN * i as f32;
            if self.balls {
                self.ball(heading, weight)
            } else {
                self.wave(late, heading, weight)
            }
        })
    }

    fn wave(&self, late: u32, heading: f32, weight: f32) -> Spawn {
        Spawn {
            object: WAVE.into(),
            frame: late,
            orbit: Some(flight(
                along([0., 0.], heading, OUT),
                heading,
                self.speed,
                WAVE_STILL,
            )),
            grow: (self.grow > 0.).then(|| scaling(self.grow)),
            life: Some(WAVE_LIFE - late),
            share: unless_one(weight),
            procs: self.extraction(heading, weight),
            ..Spawn::default()
        }
    }

    fn ball(&self, heading: f32, weight: f32) -> Spawn {
        Spawn {
            object: BALL.into(),
            orbit: Some(flight(
                along([0., 0.], heading, OUT),
                heading,
                self.speed,
                BALL_STILL,
            )),
            life: Some(damage_life(BALL_TIMER, self.stretch)),
            share: unless_one(weight),
            procs: self.extraction(heading, weight),
            ..Spawn::default()
        }
    }

    /// Shadow Extraction's small waves on the hit of a carrier heading `heading` that deals
    /// `weight` of the hit.
    fn extraction(&self, heading: f32, weight: f32) -> Vec<Proc> {
        let count = self.tree.own(EXTRACTION, "projectile_count") as u32;
        if count == 0 {
            return Vec::new();
        }
        let share = weight * self.tree.own(EXTRACTION, "of_total_damage") * PERCENT;
        let first = heading - SMALL_FAN * (count - 1) as f32 / 2.;
        let small = (0..count).map(|k| {
            let turn = first + SMALL_FAN * k as f32;
            Spawn {
                object: WAVE.into(),
                orbit: Some(flight(
                    along(self.dummy, turn, OUT),
                    turn,
                    SMALL_SPEED,
                    WAVE_STILL,
                )),
                grow: Some(scaling(SMALL_SCALING)),
                life: Some(WAVE_LIFE),
                share: unless_one(share),
                ..Spawn::default()
            }
        });
        vec![rolled(1., burst(BURST, small.collect()))]
    }
}

/// A wave's growth a frame under `mult`.
fn scaling(mult: f32) -> Grow {
    Grow {
        step: X_SCALING * mult,
        y_step: Some(Y_SCALING * mult),
        ..Grow::default()
    }
}

#[cfg(test)]
#[path = "slice_of_shadows_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "slice_of_shadows_tests.rs"]
mod tests;
