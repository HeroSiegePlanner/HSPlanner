//! Bard's Crowd Dive: TalentsBard case 409 charges the player at the cursor through enemies
//! (skillsCharge stops it on one only with iFist, L208) and lands Bard_Crowd_Diver_obj where it
//! stops. Flying Fists' Bard_Flying_Fists_Controller_obj follows the player's (x, y + 6) for 2 s
//! and every 4th Step throws two Bard_Crowd_Diver_Flying_Fist_obj from 128 px behind it: the
//! first fistDir off the aim, fistDir swept 8° a throw from -48° to 48°, the second up to 30° off
//! that. Uppercuts rolls on the landing's hit for a Hitbox_obj on the enemy and its [139] knock-up
//! hits the enemy again as it lands. The controller copies projEffect[888] onto each fist, so a
//! fist's hit rolls Uppercuts' Hitbox_obj too.
//! The knock-up's hit comes with the landing's (when the enemy lands is unread) and a
//! fist's Hitbox_obj has none; Get Out The Way's knockback, Pit Fighters' summons, iFist (only at
//! a wall) and Blinkfist Strike's blink are left out, as is the landing's ring growing out.
use super::Tree;
use super::charge::{self, BELOW, Stops};
use crate::skill_effects::{Dice, Proc};
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "crowd_dive";
const UPPERCUTS: &str = "uppercuts_so_many_uppercuts";
const QUICK: &str = "quick_dive";
const FISTS: &str = "flying_fists";
const PERCENT: f32 = 0.01;
/// Case 409: playerEffect[13] = 20 px a frame × (1 + Quick Dive's %), from [12] = 0.75 of it,
/// for [22] = the cursor's distance, at least 128 px.
const SPEED: f32 = 20.;
const START: f32 = 0.75;
const SHORTEST: f32 = 128.;
pub(super) const PLAYER: &str = "Player_obj";
/// Bard_Crowd_Diver_obj: singleHit on Universal_Charge_Mask_spr's 80 px circle; Step_0 takes
/// 0.1 alpha a Step off it once its ring is out.
pub(super) const LANDING: &str = "Bard_Crowd_Diver_obj";
const LANDING_LIFE: u32 = 10;
const LANDING_FADE: u32 = 10;
/// skill_sim's 2 frames from a destroyTimer running out to the fade.
const FADE_DELAY: u32 = 2;
/// ProjectileCollision23Bard L106-L125: Uppercuts' Hitbox_obj on the enemy, deadly for a frame.
pub(super) const HITBOX: &str = "Hitbox_obj";
const HITBOX_LIFE: u32 = 3;
/// Controller Step_0: a throw on its first Step and every 4th after, 30 in its 2 s.
const THROWS: u32 = 30;
const FIRST_THROW: u32 = 1;
const THROW_EVERY: u32 = 4;
const SWEEP_FROM: f32 = -48.;
const SWEEP_TO: f32 = 48.;
const SWEEP_STEP: f32 = 8.;
/// L0x147260dc9-L0x147260f76: fists 128 px behind the controller, the second irandom(60) - 30°
/// off fistDir, each flying irandom(60) - 30° off the aim.
const BEHIND: f32 = 128.;
pub(super) const SPREAD: f32 = 30.;
/// Fist Create_0: 10 px a frame, destroyTimer 0.8 s, image_angle irandom(360).
pub(super) const FIST: &str = "Bard_Crowd_Diver_Flying_Fist_obj";
pub(super) const FIST_SPEED: f32 = 10.;
const FIST_LIFE: u32 = 48;
pub(super) const TURN: f32 = 360.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let mut mover = charge_of(base, tree);
    let roll: Vec<Proc> = uppercuts(tree).into_iter().take(1).collect();
    let fists = if tree.learned(FISTS) {
        let thrown = thrown(&throws(&mover), &mut Dice::of_cast(tree.cast));
        let rolls = |fist: Spawn| Spawn {
            procs: roll.clone(),
            ..fist
        };
        thrown.into_iter().map(rolls).collect()
    } else {
        Vec::new()
    };
    mover.on_end = ends(tree, &mover, &fists);
    std::iter::once(mover).chain(fists).collect()
}

/// Where the dummy, and the cursor held on it, stand along the aim.
fn dummy() -> f32 {
    skill_sim::skill(SKILL).map_or(160., |fx| fx.dummy)
}

/// The player charging at the cursor, gone after the move past it.
pub(super) fn charge_of(base: &Spawn, tree: &Tree) -> Spawn {
    let top = SPEED * (1. + tree.own(QUICK, "movement_speed") * PERCENT);
    let (speed, accel) = charge::ramp(START * top, top);
    let mut mover = Spawn {
        object: PLAYER.into(),
        ability: true,
        speed,
        accel: Some(accel),
        ..base.clone()
    };
    let stops = Stops {
        contact: false,
        distance: Some(dummy().max(SHORTEST)),
    };
    mover.life = Some(charge::frames(&mover, dummy(), stops));
    mover
}

/// What the charge leaves where it stops: the landing, with Uppercuts, and the player standing
/// until the landing and the last fist are gone.
fn ends(tree: &Tree, mover: &Spawn, fists: &[Spawn]) -> Vec<Spawn> {
    let charged = mover.life.unwrap_or(0);
    let landed = LANDING_LIFE + FADE_DELAY + LANDING_FADE;
    let last_fist = fists.iter().map(|fist| fist.layout[0].frame + FIST_LIFE);
    let stay = last_fist
        .map(|gone| gone.saturating_sub(charged))
        .fold(landed, u32::max);
    let landing = Spawn {
        object: LANDING.into(),
        life: Some(LANDING_LIFE),
        fade: LANDING_FADE,
        procs: uppercuts(tree),
        ..Spawn::default()
    };
    let player = Spawn {
        object: PLAYER.into(),
        ability: true,
        life: Some(stay),
        ..Spawn::default()
    };
    vec![landing, player]
}

/// Uppercuts: its roll's Hitbox_obj on the enemy dealing the hit, and the knock-up's [139] =
/// floor(damage × its %) as the enemy lands.
fn uppercuts(tree: &Tree) -> Vec<Proc> {
    let Some((chance, knock_up)) = tree.proc(UPPERCUTS, "physical_skill_damage") else {
        return Vec::new();
    };
    let proc = |chance: f32, share: f32| Proc {
        chance,
        spawn: Spawn {
            object: HITBOX.into(),
            at_enemy: true,
            life: Some(HITBOX_LIFE),
            share: Some(share),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    };
    vec![proc(chance, 1.), proc(1., knock_up * PERCENT)]
}

/// One of the controller's throws: its Step, where it stands and fistDir.
pub(super) struct Throw {
    pub frame: u32,
    pub at: [f32; 2],
    pub sweep: f32,
}

/// The controller's throws over its 2 s, following the charging player.
pub(super) fn throws(mover: &Spawn) -> Vec<Throw> {
    let path = charge::path(mover);
    let stopped = mover.life.unwrap_or(1).saturating_sub(1) as usize;
    let mut sweep = SWEEP_FROM;
    let mut throws = Vec::new();
    for n in 0..THROWS {
        let frame = FIRST_THROW + THROW_EVERY * n;
        let ([x, y], _) = path[(frame as usize).min(stopped)];
        throws.push(Throw {
            frame,
            at: [x, y + BELOW],
            sweep,
        });
        sweep += SWEEP_STEP;
        if sweep > SWEEP_TO {
            sweep = SWEEP_FROM;
        }
    }
    throws
}

/// Each throw's two fists, their irandoms rolled with `dice`.
fn thrown(throws: &[Throw], dice: &mut Dice) -> Vec<Spawn> {
    let mut irandom = |n: f32| (dice.unit() * (n + 1.)).floor();
    let mut fists = Vec::new();
    for throw in throws {
        let second = throw.sweep + irandom(2. * SPREAD) - SPREAD;
        for behind in [throw.sweep, second] {
            let heading = irandom(2. * SPREAD) - SPREAD;
            fists.push(fist(throw, behind, heading, irandom(TURN)));
        }
    }
    fists
}

/// A fist made `behind`° off the aim 128 px behind the controller, flying `heading`° off it at
/// 10 px a frame, its mask and sprite turned `faces`°.
pub(super) fn fist(throw: &Throw, behind: f32, heading: f32, faces: f32) -> Spawn {
    let (sin, cos) = behind.to_radians().sin_cos();
    let offset = [throw.at[0] - cos * BEHIND, throw.at[1] + sin * BEHIND];
    Spawn {
        object: FIST.into(),
        layout: vec![Placement {
            frame: throw.frame,
            offset,
        }],
        heading: Some(heading),
        faces: Some(faces),
        speed: FIST_SPEED,
        life: Some(FIST_LIFE),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "crowd_dive_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "crowd_dive_tests.rs"]
mod tests;
