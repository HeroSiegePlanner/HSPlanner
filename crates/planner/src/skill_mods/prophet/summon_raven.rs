//! Prophet's Summon Raven: a Prophet_Raven_obj attacks within 24 px every 1.5 s, a
//! Hitbox_Summon_obj 8 px toward its target once its attack reaches attack_frame. Each attack runs
//! SummonAttackScript (Sep 16 exe). Battle Screech's 4r % (L0x280-L0x28d) leaves a
//! Prophet_Raven_Screech_obj on the raven, turned along the attack, 0.5 + 15r % big and singleHit,
//! at (1 + 20r %) of the attack's damage. Honey Stinger makes the raven a wasp shooter firing from
//! beside the player (attackRangeMin 180 px): each attack sends 2 + r
//! Prophet_Raven_Wasp_Projectile_obj at the dummy from 16 px out, the i-th woken 1 + 9i frames on
//! (burstShot, L0x27b-L0x27d), at 5.2 px a frame, each ending on contact. Tempest of Ravens turns
//! the 3 ravens into Prophet_Raven_Orbit_obj on an 80 px ring round the player
//! (Talents_24_Prophet case 418), widening 6 px and turning 2° a frame and forgetting whom it hit
//! each turn, so none reaches the dummy 160 px out.
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{self, lengthdir, toward};
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "summon_raven";
const SCREECH_NODE: &str = "battle_screech";
const STINGER: &str = "honey_stinger";
const TEMPEST: &str = "tempest_of_ravens";
const SCREECH: &str = "Prophet_Raven_Screech_obj";
const WASP: &str = "Prophet_Raven_Wasp_Projectile_obj";
const ORBIT: &str = "Prophet_Raven_Orbit_obj";
const PERCENT: f32 = 0.01;
const ACTIVE: u32 = 2;
const SCREECH_SIZE: f32 = 0.5;
/// Prophet_Raven_Screech_spr's 8 frames at 40 fps.
const SCREECH_LIFE: u32 = 12;
/// Where a wasp-shooting raven waits, px from the player.
const BESIDE: [f32; 2] = [0., 24.];
const WASP_OUT: f32 = 16.;
const WASP_EVERY: u32 = 9;
const WASP_SPEED: f32 = 5.2;
const WASP_LIFE: u32 = 90;
const RAVENS: u32 = 3;
const RING: f32 = 80.;
const RING_TURN: f32 = 2.;
const RING_WIDENS: f32 = 6.;
/// One turn of the ring, 3 s.
const RING_LIFE: u32 = 180;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [raven, attack] = spawns else {
        return spawns.to_vec();
    };
    let (Some(stand), Some(bite)) = (raven.layout.first(), attack.layout.first()) else {
        return spawns.to_vec();
    };
    if tree.learned(TEMPEST) {
        return vec![ring(raven)];
    }
    let wasps = tree.learned(STINGER).then(|| {
        let count = tree.own(STINGER, "projectile_count").round().max(0.) as u32;
        stinging(raven, bite.frame, count)
    });
    let at = |offset: [f32; 2]| match &wasps {
        Some(_) => BESIDE,
        None => {
            let cursor = pyro::cursor(SKILL);
            [cursor[0] + offset[0], cursor[1] + offset[1]]
        }
    };
    let screech = tree
        .proc(SCREECH_NODE, "area_of_effect")
        .map(|(chance, area)| Spawn {
            object: SCREECH.into(),
            chance: Some(chance),
            layout: vec![Placement {
                frame: bite.frame,
                offset: at(stand.offset),
            }],
            heading: Some(toward(at(stand.offset), [pyro::cursor(SKILL)[0], 0.])),
            scale: Some([SCREECH_SIZE + area * PERCENT; 2]),
            active_from: Some(ACTIVE),
            life: Some(SCREECH_LIFE),
            share: Some(
                1. + tree
                    .proc(SCREECH_NODE, "poison_skill_damage")
                    .map_or(0., |p| p.1)
                    * PERCENT,
            ),
            ..Spawn::default()
        });
    let shot = wasps.unwrap_or_else(|| spawns.to_vec());
    shot.into_iter().chain(screech).collect()
}

/// The raven beside the player and the wasps it fires at the dummy, one burst of `count`.
fn stinging(raven: &Spawn, frame: u32, count: u32) -> Vec<Spawn> {
    let dummy = [pyro::cursor(SKILL)[0], 0.];
    let aim = toward(BESIDE, dummy);
    let out = lengthdir(WASP_OUT, aim);
    let wasp = Spawn {
        object: WASP.into(),
        layout: (0..count)
            .map(|i| Placement {
                frame: frame + 1 + WASP_EVERY * i,
                offset: [BESIDE[0] + out[0], BESIDE[1] + out[1]],
            })
            .collect(),
        heading: Some(aim),
        speed: WASP_SPEED,
        active_from: Some(ACTIVE),
        life: Some(WASP_LIFE),
        ends_on_contact: true,
        ..Spawn::default()
    };
    let beside = Spawn {
        target: false,
        layout: raven
            .layout
            .iter()
            .map(|place| Placement {
                offset: BESIDE,
                ..*place
            })
            .collect(),
        ..raven.clone()
    };
    vec![beside, wasp]
}

/// The ravens circling the player instead of attacking.
fn ring(raven: &Spawn) -> Spawn {
    Spawn {
        object: ORBIT.into(),
        ability: false,
        target: false,
        layout: Vec::new(),
        frame: raven.layout.first().map_or(0, |place| place.frame),
        life: Some(RING_LIFE),
        active_from: Some(ACTIVE),
        orbit: Some(Orbit {
            radius: 0.,
            speed: RING_TURN,
            count: RAVENS,
            spread: RING_WIDENS,
            widest: Some(RING),
            wraps: true,
            ..Orbit::CIRCLE
        }),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "summon_raven_parity_tests.rs"]
mod parity;
