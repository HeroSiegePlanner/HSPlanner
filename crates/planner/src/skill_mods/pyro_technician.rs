//! Bard's Pyro Technician: talent case 412 (Sep 16 exe, Talents_23_Bard) picks the enemy nearest
//! a point of the aim within 160 px, no further than abilityLength 440 px, and blinks the player
//! lengthdir(8, random(360)) from it ([129], [130]). skillsBlink case 412, a frame later, makes
//! Bard_Pyrotechnician_Nova_obj where it lands with maxScale 1 + [71], [71] = 0.25 + Covering the
//! Stage's area %, and what the nodes add ([893]-[895]): Circle of Burning's novas, Traveling
//! Pyre's pyres and Burning Surface's scorched ground.
//! The player lands 8 px short of the dummy, not at a random angle round it, and the
//! pyres fly straight out at i × 360 / n: their weave (±3° a Step, Pyre Step_0) and the random
//! first angle, speed and size leave the pack's one hit alone, which the first takes as it is made.
use super::Tree;
use super::storm_dash::{BLINK, blink_marks, gone, placed};
use crate::skill_motion::Accel;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "pyro_technician";
const STAGE: &str = "covering_the_stage";
const PYRES: &str = "traveling_pyre";
const CIRCLE: &str = "circle_of_burning";
const SURFACE: &str = "burning_surface";
const PERCENT: f32 = 0.01;
/// L0x42f-L0x433: the player lands this many px from the enemy.
const LANDING: f32 = 8.;
/// Nova Create_0 and Step_0: 0.1 big, lerped 0.075 a Step toward maxScale, singleHit, destroyed
/// 40 Steps in once its dissolve runs out.
pub(super) const NOVA: &str = "Bard_Pyrotechnician_Nova_obj";
const NOVA_SCALE: f32 = 0.1;
const NOVA_LERP: f32 = 0.075;
const NOVA_LIFE: u32 = 40;
const NOVA_BIGGER: f32 = 0.25;
/// skillsBlink: [893]'s pyres 12 px out round the landing on one singleHitPackId. Pyre Create_0
/// and Step_0: 0.625 big and deltaSpeed 0.375 on average, up 0.1 a Step to 2, tripled since
/// Season 11; destroyTimer 1.5 s, then its Alarm_10 fades it.
pub(super) const PYRE: &str = "Bard_Pyro_Technician_Pyre_obj";
const PYRE_OUT: f32 = 12.;
const PYRE_SCALE: f32 = 0.625;
const PYRE_SPEED: f32 = 6.;
const PYRE_ACCEL: Accel = Accel {
    from: 1.125,
    step: 0.3,
    rate: 0.,
    steer: None,
};
const PYRE_LIFE: u32 = 90;
const PYRE_FADE: u32 = 7;
/// skillsBlink: [895]'s scorched ground where the player lands, destroyTimer 1 s × (1 + [895][1]);
/// Create_0's tick_frequency 0.33 s. PDP Step_0 sets alarm[10] a Step after the timer runs out and
/// Alarm_10 destroys it the Step after.
pub(super) const SCORCHED: &str = "Bard_Pyro_Technician_Scorched_obj";
const SCORCHED_TIMER: f32 = 60.;
const SCORCHED_TICK: f32 = 19.8;
const ALARM_DELAY: u32 = 2;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let at = [fx.dummy - LANDING, 0.];
    let grown = 1. + NOVA_BIGGER + tree.own(STAGE, "area_of_effect") * PERCENT;
    let mut made = vec![nova(grown, vec![landing(at)])];
    made.extend(circle(tree, grown, [fx.dummy, 0.]));
    made.extend(pyres(tree, at));
    made.extend(scorched(tree, at));
    let stay = made.iter().map(gone).max().unwrap_or(BLINK) - BLINK;
    let mut spawns = blink_marks(at, stay);
    spawns.extend(made);
    spawns
}

fn landing(offset: [f32; 2]) -> Placement {
    Placement {
        frame: BLINK,
        offset,
    }
}

/// A nova at each of `layout`, grown 0.075 of the way to `grown` a Step.
fn nova(grown: f32, layout: Vec<Placement>) -> Spawn {
    Spawn {
        object: NOVA.into(),
        layout,
        scale: Some([NOVA_SCALE; 2]),
        grow: Some(Grow {
            lerp: NOVA_LERP,
            max: Some(grown),
            ..Grow::default()
        }),
        life: Some(NOVA_LIFE),
        ..Spawn::default()
    }
}

/// Circle of Burning: on one roll, [894][1] = 2r novas on the nearest enemies, which
/// instance_nth_nearest clamps to the lone dummy, each dealing 1 + 33r %.
fn circle(tree: &Tree, grown: f32, enemy: [f32; 2]) -> Option<Spawn> {
    let (chance, count) = tree.proc(CIRCLE, "max_targets")?;
    let (_, damage) = tree.proc(CIRCLE, "fire_skill_damage")?;
    let count = count.round() as usize;
    (count > 0).then(|| Spawn {
        chance: Some(chance.min(1.)),
        share: Some(1. + damage * PERCENT),
        ..nova(grown, vec![landing(enemy); count])
    })
}

/// Traveling Pyre: [893][1] = 2r pyres, each dealing 1 + 50r %; the pack hits an enemy once.
fn pyres(tree: &Tree, at: [f32; 2]) -> Vec<Spawn> {
    let count = tree.own(PYRES, "projectile_count").round() as u32;
    let share = 1. + tree.own(PYRES, "fire_skill_damage") * PERCENT;
    let pyre = |i: u32| {
        let angle = 360. * i as f32 / count as f32;
        let (sin, cos) = angle.to_radians().sin_cos();
        let out = [at[0] + cos * PYRE_OUT, at[1] - sin * PYRE_OUT];
        Spawn {
            ability: i > 0,
            heading: Some(angle),
            speed: PYRE_SPEED,
            accel: Some(PYRE_ACCEL),
            scale: Some([PYRE_SCALE; 2]),
            life: Some(PYRE_LIFE),
            fade: PYRE_FADE,
            share: Some(share),
            ..placed(PYRE, BLINK, out)
        }
    };
    (0..count).map(pyre).collect()
}

/// Burning Surface: the scorched ground, each of its ticks dealing [895][0] = 40r %.
fn scorched(tree: &Tree, at: [f32; 2]) -> Option<Spawn> {
    let longer = tree.own(SURFACE, "skill_duration") * PERCENT;
    tree.learned(SURFACE).then(|| Spawn {
        life: Some((SCORCHED_TIMER * (1. + longer)).round() as u32 + ALARM_DELAY),
        tick: SCORCHED_TICK,
        share: Some(tree.own(SURFACE, "of_total_damage") * PERCENT),
        ..placed(SCORCHED, BLINK, at)
    })
}

#[cfg(test)]
#[path = "pyro_technician_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "pyro_technician_tests.rs"]
mod tests;
