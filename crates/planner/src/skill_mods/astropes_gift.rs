//! Amazon's Astrope's Gift: talent case 173 swings the weapon (melee::strike), and the swing's hit
//! runs hitboxCollisionAstropesGift (Sep 16 exe 0x143d37410). With Eye of Storm's [588] it only
//! grows the eye kept in playerEffect[273] by 0.025, or makes it at the player. Without it, on the
//! enemy, Thundering Storm's [586] makes a storm dealing floor(d0 + d4) × (1 + [586]) in place of
//! the thunderbolt dealing floor(d0 + d4); Astrope's Revenge's [584] % gives the bolt a pulse, one
//! more strike once its animation ends (Other_7); Surging Stormbolt's [585] adds a pulse dealing
//! the hit's d4 × [585][0].
//! Master of Javelin's [117] needs a throwing weapon, which the preview has none of; each
//! use makes its own eye, where the game keeps one and grows it on later hits.
use super::pyro::sure;
use super::{Tree, melee};
use crate::skill_effects::{Orbit, Proc};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "astropes_gift";
const REVENGE: &str = "astropes_revenge";
const SURGING: &str = "surging_stormbolt";
const THUNDERING: &str = "thundering_storm";
const EYE_NODE: &str = "eye_of_storm";
const PERCENT: f32 = 0.01;
/// Amazon_Astropes_Gift_obj: shown and deadly from alarm[0] 15 Steps on, singleHit, done when its
/// 8 frames at 18 fps end (Other_7).
pub(super) const BOLT: &str = "Amazon_Astropes_Gift_obj";
const BOLT_DELAY: u32 = 15;
const BOLT_LIFE: u32 = 27;
/// Amazon_Astropes_Gift_Storm_obj Create_0: tick_frequency 0.5 s, destroyTimer 2 s, no singleHit;
/// Alarm_10 only starts its 20-Step fade, which keeps hitting.
const STORM: &str = "Amazon_Astropes_Gift_Storm_obj";
const STORM_TIMER: u32 = 120;
const STORM_TICK: f32 = 30.;
const STORM_FADE: u32 = 20;
/// Amazon_Astropes_Gift_Pulse_obj: myRadius 32 grows 6 a Step to floor(148 × (1 + [585][1])), then
/// it fades 0.05 a Step; image_xscale = myRadius × 2 / 64 makes its 64 px mask myRadius wide
/// a side; singleHit.
const PULSE: &str = "Amazon_Astropes_Gift_Pulse_obj";
const PULSE_FROM: f32 = 32.;
const PULSE_STEP: f32 = 6.;
const PULSE_REACH: f32 = 148.;
const PULSE_MASK: f32 = 32.;
const PULSE_FADE: u32 = 20;
/// Amazon_Astropes_Gift_Eye_of_Storm_obj: at the player's (x, y + 6), hitting every
/// 0.5 s × (1 - [588]) and 0.005 smaller a Step (Step_0) until it is gone.
const EYE: &str = "Amazon_Astropes_Gift_Eye_of_Storm_obj";
const EYE_BELOW: f32 = 6.;
const EYE_TICK: f32 = 30.;
const EYE_SHRINK: f32 = 0.005;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    let strike = melee::strike(1. + tree.mods.size_bonus);
    vec![Spawn {
        procs: procs(tree),
        ..strike
    }]
}

/// What the swing's hit makes: the eye alone, or the bolt or storm with the pulse.
fn procs(tree: &Tree) -> Vec<Proc> {
    let lightning = tree.mods.elemental;
    if tree.learned(EYE_NODE) {
        return vec![sure(eye(tree, lightning))];
    }
    let mut procs = Vec::new();
    if tree.learned(THUNDERING) {
        procs.push(sure(storm(tree)));
    } else {
        procs.push(sure(bolt(0)));
        if let Some((chance, _)) = tree.proc(REVENGE, "") {
            procs.push(Proc {
                chance,
                ..sure(bolt(BOLT_LIFE))
            });
        }
    }
    if tree.learned(SURGING) {
        procs.push(sure(pulse(tree, lightning)));
    }
    procs
}

/// The thunderbolt on the enemy, striking `after` Steps past its first.
pub(super) fn bolt(after: u32) -> Spawn {
    Spawn {
        object: BOLT.into(),
        at_enemy: true,
        frame: BOLT_DELAY + after,
        life: Some(BOLT_LIFE),
        ..Spawn::default()
    }
}

fn storm(tree: &Tree) -> Spawn {
    let more = tree.own(THUNDERING, "secondary_damage_increased") * PERCENT;
    Spawn {
        object: STORM.into(),
        at_enemy: true,
        life: Some(STORM_TIMER),
        tick: STORM_TICK,
        fade: STORM_FADE,
        share: Some(1. + more),
        ..Spawn::default()
    }
}

/// The pulse dealing [585][0] of the hit's `lightning` part.
fn pulse(tree: &Tree, lightning: f32) -> Spawn {
    let damage = tree.own(SURGING, "secondary_damage_percent") * PERCENT;
    let wider = tree.own(SURGING, "secondary_area_of_effect") * PERCENT;
    let widest = (PULSE_REACH * (1. + wider)).floor();
    Spawn {
        object: PULSE.into(),
        at_enemy: true,
        scale: Some([PULSE_FROM / PULSE_MASK; 2]),
        grow: Some(Grow {
            step: PULSE_STEP / PULSE_MASK,
            max: Some(widest / PULSE_MASK),
            ..Grow::default()
        }),
        life: Some(((widest - PULSE_FROM) / PULSE_STEP).ceil() as u32),
        fade: PULSE_FADE,
        share: Some(damage * lightning),
        ..Spawn::default()
    }
}

/// The eye at the player, dealing the hit's `lightning` part.
fn eye(tree: &Tree, lightning: f32) -> Spawn {
    let faster = tree.own(EYE_NODE, "secondary_frequency") * PERCENT;
    Spawn {
        object: EYE.into(),
        at_player: true,
        orbit: Some(Orbit {
            below: EYE_BELOW,
            ..Orbit::CIRCLE
        }),
        grow: Some(Grow {
            step: -EYE_SHRINK,
            ..Grow::default()
        }),
        life: Some((1. / EYE_SHRINK).round() as u32),
        tick: EYE_TICK * (1. - faster),
        share: Some(lightning),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "astropes_gift_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "astropes_gift_tests.rs"]
mod tests;
