//! Viking's Ymir's Champion: TalentsViking case 14 (Sep 16 exe 0x1461f0b90) swings the weapon and
//! sends 1 + Power of Multitude's r Viking_Ymirs_Champion_obj axes round the player, spaced by
//! OrbitArrange, the axe hit split between them (L0x361-L0x370). Raging Sustain lengthens their 60
//! frames, Slashing Cleavers grows them, Expanding Territory widens their 32 px circle and its
//! 64 px bound but not its 16 px floor, and Rapid Spinning turns them faster (L0x32a-L0x32e).
//! Their hits run ProjectileCollision01Viking (L0x84-L0x136): Frosted Blow, rolled once a use
//! (L0x317), makes a Viking_Frosted_Blow_obj on the enemy at each axe's first hit; Collateral
//! Damage throws a flying axe from the player at the enemy; Chainslicing Tomahawk ends the axe on
//! its hit (projType 1, L0x321) for a chaining axe on the enemy that flies back to the player
//! once its jumps run out (Destroy_0). Shattering Axes leaves ten shards where an axe ends
//! (Destroy_0). Scattering Battlegear throws the axes 128-256 px out within 15° of the aim
//! instead (L0x34c-L0x354), harmless until they land and spin there.
use crate::skill_chain::chain_end;
use crate::skill_effects::{Orbit, Proc};
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_orbit::Sway;
use crate::skill_sim::{Fall, Placement, Spawn};

const RAGING: &str = "raging_sustain";
const CLEAVERS: &str = "slashing_cleavers";
const TERRITORY: &str = "expanding_territory";
const SPINNING: &str = "rapid_spinning";
const FROSTED: &str = "frosted_blow";
const MULTITUDE: &str = "power_of_multitude";
const COLLATERAL: &str = "collateral_damage";
const CHAINSLICING: &str = "chainslicing_tomahawk";
const SCATTERING: &str = "scattering_battlegear";
const SHATTERING: &str = "shattering_axes";
const DURATION: &str = "skill_duration";
const AREA: &str = "area_of_effect";
const RANGE: &str = "skill_range";
const TURN: &str = "projectile_speed_pct";
const COUNT: &str = "projectile_count";
const COLD: &str = "cold_skill_damage";
const BOUNCES: &str = "projectile_bounces";
const AXE: &str = "Viking_Ymirs_Champion_obj";
const FROST: &str = "Viking_Frosted_Blow_obj";
const FLYING: &str = "Viking_Ymirs_Champion_Flying_Axe_obj";
const CHAINING: &str = "Viking_Ymirs_Champion_Chaining_Axe_obj";
const SHARD: &str = "Viking_Ymirs_Champion_Shrapnel_obj";
const THROWN: &str = "Viking_Ymirs_Champion_Spinning_obj";
const PERCENT: f32 = 0.01;
/// Viking_Frosted_Blow_obj wakes at alarm[0] = 1 and stays deadly 0.25 s.
const FROST_ACTIVE: u32 = 1;
const FROST_LIFE: u32 = 16;
/// The flying axe's deltaSpeed and 1.25 s destroyTimer; its image_angle starts at 0 and spins
/// apart from its flight.
const FLYING_SPEED: f32 = 12.;
const FLYING_LIFE: u32 = 75;
const FLYING_FACES: f32 = 0.;
/// collateralCooldown: an axe throws one at most every 0.5 s.
const COLLATERAL_COOLDOWN: u32 = 30;
/// Seeking the player 64 px back, the returning axe is gone within 8 px of it (Step_0 L0x7-L0xb).
const BACK: f32 = 180.;
const BACK_LIFE: u32 = 5;
const CHAIN_ACTIVE: u32 = 1;
const CHAIN_TICK: f32 = 1.;
/// Ten shards 36° apart, 8 px out (Destroy_0), 3 px a frame from 16 px up at zSpeed 2 under 0.075
/// gravity (Create_0); landed, they stop and shrink away in 20 frames (Step_0).
const SHARDS: u32 = 10;
const SHARD_TURN: f32 = 36.;
const SHARD_OUT: f32 = 8.;
const SHARD_SPEED: f32 = 3.;
const SHARD_FALL: Fall = Fall {
    height: 16.,
    height_step: 0.,
    z_speed: 2.,
    gravity: 0.075,
};
const SHARD_SHRINK: u32 = 20;
/// Thrown aim - 15 + irandom(30)° to 128 + irandom(128) px, zSpeed 4 from 10 px up under 0.35
/// gravity; deadly once it lands, its spin clearing its hits every 20 frames (Spinning Create_0,
/// Step_0).
const CONE: f32 = 30.;
const THROW_REACH: f32 = 192.;
const THROW_FALL: Fall = Fall {
    height: 10.,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.35,
};
const LANDS: u32 = 25;
const SPIN_CLEAR: f32 = 20.;

struct Ymir {
    count: u32,
    lasts: f32,
    scale: f32,
    reach: f32,
    turn: f32,
    frosted: Option<(f32, f32)>,
    collateral: f32,
    bounces: Option<u32>,
    scattering: bool,
    shattering: Option<f32>,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let ymir = Ymir::new(tree);
    let axes = |spawn: &Spawn| match spawn.object == AXE {
        true => ymir.axes(spawn),
        false => vec![spawn.clone()],
    };
    spawns.iter().flat_map(axes).collect()
}

impl Ymir {
    fn new(tree: &Tree) -> Self {
        let more = |node, key| 1. + tree.own(node, key) * PERCENT;
        let frosted = tree.proc(FROSTED, COLD);
        Self {
            count: 1 + tree.own(MULTITUDE, COUNT).round() as u32,
            lasts: more(RAGING, DURATION),
            scale: more(CLEAVERS, AREA),
            reach: more(TERRITORY, RANGE),
            turn: more(SPINNING, TURN),
            frosted: frosted.map(|(chance, damage)| (chance, damage * PERCENT)),
            collateral: tree.own(COLLATERAL, COLD) * PERCENT,
            bounces: (tree.learned(CHAINSLICING))
                .then(|| tree.own(CHAINSLICING, BOUNCES).round() as u32),
            scattering: tree.learned(SCATTERING),
            shattering: (tree.learned(SHATTERING)).then(|| tree.own(SHATTERING, COLD) * PERCENT),
        }
    }

    fn axes(&self, axe: &Spawn) -> Vec<Spawn> {
        let share = axe.share.unwrap_or(1.) / self.count as f32;
        let life = axe
            .life
            .map(|life| (life as f32 * self.lasts).ceil() as u32);
        if self.scattering {
            let thrown = |i| self.thrown(axe.frame, i, share, life);
            return (0..self.count).map(thrown).collect();
        }
        let orbit = axe.orbit.map(|orbit| Orbit {
            radius: (orbit.radius * self.reach).floor(),
            speed: orbit.speed * self.turn,
            count: self.count,
            sway: (orbit.sway).map(|sway| Sway {
                high: (sway.high * self.reach).floor(),
                ..sway
            }),
            ..orbit
        });
        vec![Spawn {
            life,
            scale: Some([self.scale; 2]),
            orbit,
            share: Some(share),
            ends_on_contact: self.bounces.is_some(),
            procs: self.procs(share),
            proc_cooldown: if self.collateral > 0. {
                COLLATERAL_COOLDOWN
            } else {
                0
            },
            on_end: self.shards(share),
            ..axe.clone()
        }]
    }

    fn procs(&self, share: f32) -> Vec<Proc> {
        let proc = |chance, once, spawn| Proc {
            chance,
            spawn,
            pull: None,
            once,
        };
        let frosted = self.frosted.map(|(chance, damage)| {
            let blow = Spawn {
                object: FROST.into(),
                at_enemy: true,
                active_from: Some(FROST_ACTIVE),
                life: Some(FROST_LIFE),
                share: Some(share * damage),
                ..Spawn::default()
            };
            proc(chance, true, blow)
        });
        let thrown = Spawn {
            object: FLYING.into(),
            at_player: true,
            aim: true,
            faces: Some(FLYING_FACES),
            speed: FLYING_SPEED,
            life: Some(FLYING_LIFE),
            share: Some(share * self.collateral),
            ..Spawn::default()
        };
        let collateral = (self.collateral > 0.).then(|| proc(1., false, thrown));
        let chain = (self.bounces).map(|bounces| proc(1., true, chaining(bounces, share)));
        [frosted, collateral, chain].into_iter().flatten().collect()
    }

    fn shards(&self, share: f32) -> Vec<Spawn> {
        let Some(growth) = self.shattering else {
            return Vec::new();
        };
        let landing = Hops {
            halts: true,
            linger: SHARD_SHRINK,
            ..Hops::default()
        };
        let shard = |i: u32| Spawn {
            object: SHARD.into(),
            heading: Some(SHARD_TURN * i as f32),
            offset: SHARD_OUT,
            speed: SHARD_SPEED,
            fall: Some(SHARD_FALL),
            hops: Some(Box::new(landing.clone())),
            share: Some(share * (1. + growth)),
            ..Spawn::default()
        };
        (0..SHARDS).map(shard).collect()
    }

    fn thrown(&self, frame: u32, i: u32, share: f32, life: Option<u32>) -> Spawn {
        let spread = CONE * ((i as f32 + 0.5) / self.count as f32 - 0.5);
        let landing = Hops {
            halts: true,
            linger: life.unwrap_or(0),
            ..Hops::default()
        };
        Spawn {
            object: THROWN.into(),
            layout: vec![Placement {
                frame,
                offset: [0., 0.],
            }],
            heading: Some(spread),
            speed: THROW_REACH / LANDS as f32,
            fall: Some(THROW_FALL),
            hops: Some(Box::new(landing)),
            active_from: Some(LANDS),
            tick: SPIN_CLEAR,
            life,
            scale: Some([self.scale; 2]),
            share: Some(share),
            ..Spawn::default()
        }
    }
}

/// A chaining axe on the enemy, hitting as it jumps, that flies back to the player at its end.
fn chaining(bounces: u32, share: f32) -> Spawn {
    let back = Spawn {
        object: FLYING.into(),
        heading: Some(BACK),
        faces: Some(FLYING_FACES),
        speed: FLYING_SPEED,
        life: Some(BACK_LIFE),
        share: Some(share),
        ..Spawn::default()
    };
    Spawn {
        object: CHAINING.into(),
        at_enemy: true,
        tick: CHAIN_TICK,
        active_from: Some(CHAIN_ACTIVE),
        life: Some(chain_end(bounces, 0.) - 1),
        share: Some(share),
        on_end: vec![back],
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "ymirs_champion_parity_tests.rs"]
mod parity;
