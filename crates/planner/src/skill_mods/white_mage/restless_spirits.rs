//! White Mage's Restless Spirits: TalentsWhiteMage#237 (Sep 16 exe) lets out n = RESP(3 + Wraith's
//! Call + Spirit Circle) spirits 5° apart, leaning 2.5°, at deltaSpeed 4 + 2/n and turnRate 5 - 2/n
//! (L0x157-L0x158), which home on the dummy (skill_homing.rs) and end where they meet it.
//! - Soul Termination [709]: a spirit's hit makes an Explosion_Item_obj on the enemy, 1 + the
//!   spirit's scale big, of floor(0.75r × its damage) (ProjectileCollision14WhiteMage L0x8e-L0x98).
//! - Spirit Circle (L0x131-L0x13e): the spirits circle the player at 2° a Step, the first nine
//!   64 px out 45° apart, the rest 128 px out from 45°: the chain checks i > 8 first, so its 192
//!   and 256 px rings are never reached. They live 2.5 s × (1 + 0.33r) and never reach a dummy at
//!   160 px.
//! - Master of Spirits (L0x10f-L0x121) makes 3r White_Mage_Restless_Spirits_Master_obj instead,
//!   64 px out and 360°/m apart, living 2.5 s × (1 + 0.5r + Spirit Circle's 0.33r); each shoots a
//!   White_Mage_Shadow_Bolt_obj 0.75 × its 0.8 scale big, 6 px out at the nearest enemy, 0.1 s in
//!   and every 1.35 s after (Master Step_0 L0x1d-L0x3e).
use crate::skill_effects::{Orbit, Proc};
use crate::skill_mods::Tree;
use crate::skill_motion::{Accel, Trail};
use crate::skill_sim::{Placement, Spawn};

const CALL: &str = "wraiths_call";
const CIRCLE: &str = "spirit_circle";
const MASTERS: &str = "master_of_spirits";
const TERMINATION: &str = "soul_termination";
const EXPANSION: &str = "spiritual_expansion";
const SPIRIT: &str = "White_Mage_Restless_Spirit_obj";
const MASTER: &str = "White_Mage_Restless_Spirits_Master_obj";
const BOLT: &str = "White_Mage_Shadow_Bolt_obj";
const BLAST: &str = "Explosion_Item_obj";
const PERCENT: f32 = 0.01;
/// RESP(3) spirits a use, their deltaSpeed 4 + 2/n and turnRate 5 - 2/n.
const VOLLEY: f32 = 3.;
const SPEED: f32 = 4.;
const TURN: f32 = 5.;
const SHARED: f32 = 2.;
/// The spirits' image scale 0.8 × (1 + Spiritual Expansion's %) (L0x104, L0x145), which the
/// masters take too (L0x113).
const SPIRIT_SCALE: f32 = 0.8;
/// Spirit Circle's rings: nine spirits 64 px out, the rest 128 px out, 45° apart, 2° a Step.
const RING: f32 = 64.;
const OUTER_RING: f32 = 128.;
const RING_HOLDS: u32 = 9;
const RING_TURN: f32 = 45.;
const ORBIT_SPEED: f32 = 2.;
/// Masters stand 64 px out; each bolt leaves 6 px out at 0.75 of the master's scale, 0.1 s in
/// and every attackTimerMax 1.35 s after.
const MASTER_OUT: f32 = 64.;
const FULL_TURN: f32 = 360.;
const BOLT_OUT: f32 = 6.;
const BOLT_SCALE: f32 = 0.75;
const FIRST_BOLT: u32 = 6;
const BOLT_EVERY: u32 = 81;
/// White_Mage_Shadow_Bolt_obj's own Create_0 and Step_0: deltaSpeed 4, braking 0.1 a Step to 2
/// once it meets an enemy, 2 s, forgetting whom it hit every 15 frames.
const BOLT_SPEED: f32 = 4.;
const BOLT_BRAKE: f32 = -0.1;
const BOLT_FLOOR: f32 = 2.;
const BOLT_LIFE: u32 = 120;
const BOLT_TICK: f32 = 15.;
/// Explosion_Item_obj: deadly from its 4-frame alarm, gone once Explosion_Fire_spr's 9 frames
/// have played at 0.5.
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 22;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let duration = tree.own(CIRCLE, "skill_duration") + tree.own(MASTERS, "skill_duration");
    let longer = |spawn: &Spawn| {
        let life = spawn
            .life
            .map(|life| life as f32 * (1. + duration * PERCENT));
        life.map(|life| life.round() as u32)
    };
    let masters = tree.own(MASTERS, "summon_max_amount").round() as u32;
    let bigger = 1. + tree.own(EXPANSION, "projectile_size") * PERCENT;
    let made = |spawn: &Spawn| match (spawn.object == SPIRIT, masters) {
        (false, _) => vec![spawn.clone()],
        (true, 0) => spirits(spawn, tree, longer(spawn), bigger),
        (true, count) => vec![self::masters(spawn, count, longer(spawn), bigger)],
    };
    spawns.iter().flat_map(made).collect()
}

/// The volley of spirits, or with Spirit Circle the spirits circling the player.
fn spirits(spirit: &Spawn, tree: &Tree, life: Option<u32>, bigger: f32) -> Vec<Spawn> {
    let count = VOLLEY + tree.own(CALL, "projectile_count") + tree.own(CIRCLE, "projectile_count");
    let spirit = Spawn {
        speed: SPEED + SHARED / count,
        turn_rate: Some(TURN - SHARED / count),
        procs: termination(tree).into_iter().collect(),
        scale: spirit.scale.map(|scale| scale.map(|s| s * bigger)),
        ..spirit.clone()
    };
    let count = count.round() as u32;
    if !tree.learned(CIRCLE) {
        let extra = count - 1;
        return vec![Spawn { extra, ..spirit }];
    }
    let circling = |i: u32| {
        let (radius, turn) = match i < RING_HOLDS {
            true => (RING, i),
            false => (OUTER_RING, i + 1 - RING_HOLDS),
        };
        let orbit = Orbit {
            radius,
            speed: ORBIT_SPEED,
            at: RING_TURN * turn as f32,
            ..Orbit::CIRCLE
        };
        Spawn {
            orbit: Some(orbit),
            life,
            ..spirit.clone()
        }
    };
    (0..count).map(circling).collect()
}

/// Soul Termination's explosion on the enemy the spirit hits.
fn termination(tree: &Tree) -> Option<Proc> {
    let share = tree.own(TERMINATION, "of_total_damage") * PERCENT;
    (share > 0.).then(|| Proc {
        chance: 1.,
        spawn: Spawn {
            object: BLAST.into(),
            at_enemy: true,
            active_from: Some(BLAST_ACTIVE),
            life: Some(BLAST_LIFE),
            share: Some(share),
            ..Spawn::default()
        },
        pull: None,
        once: true,
    })
}

/// Master of Spirits' masters around the player, each shooting its bolts at the dummy.
fn masters(spirit: &Spawn, count: u32, life: Option<u32>, bigger: f32) -> Spawn {
    let bolt = Spawn {
        object: BOLT.into(),
        aim: true,
        offset: BOLT_OUT,
        scale: Some([BOLT_SCALE * SPIRIT_SCALE * bigger; 2]),
        speed: BOLT_FLOOR,
        accel: Some(Accel {
            from: BOLT_SPEED,
            step: BOLT_BRAKE,
            rate: 0.,
            steer: None,
        }),
        life: Some(BOLT_LIFE),
        tick: BOLT_TICK,
        ..Spawn::default()
    };
    let place = |i: u32| {
        let turn = FULL_TURN * i as f32 / count as f32;
        let (sin, cos) = turn.to_radians().sin_cos();
        Placement {
            frame: spirit.frame,
            offset: [cos * MASTER_OUT, -sin * MASTER_OUT],
        }
    };
    let shoots = Trail {
        every: BOLT_EVERY,
        first: FIRST_BOLT,
        gap: 0.,
        spawn: bolt,
        next: None,
    };
    Spawn {
        object: MASTER.into(),
        ability: true,
        layout: (0..count).map(place).collect(),
        life,
        trail: Some(Box::new(shoots)),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "restless_spirits_parity_tests.rs"]
mod parity;
