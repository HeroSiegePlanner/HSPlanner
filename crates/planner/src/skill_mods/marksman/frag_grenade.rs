//! Marksman's Frag Grenade: TalentsMarksman case 48 (Sep 16 exe 0x1462abcb8) throws a
//! Marksman_Frag_Grenade_obj, or with Cluster Bomb a Marksman_Frag_Grenade_Cluster_obj, from the
//! player to tupm[6] px out: at the aim point, 6 px above the cursor, or with Grenadier 1 + 2r of
//! them round the world axes, 360/n·j°. Create_0 (0x1488c76e0) throws it from 12 px up at 4 px a
//! frame up and along under case 48's gravityPower 0.25; Alarm_0 (0x1488cb690) sets its speed to
//! reach the aim point as it lands; Step_0 (0x1488cce00) bounces it twice, 5 px up at zSpeed = the
//! bounces it has left and a quarter as fast, and stops it at its third landing with alarm[10] =
//! 15. Destroy_0 (0x1488c7e00) makes an Explosion_Item_obj image_xscale + explosionAOE big and
//! 6 + Shrapnel's r Marksman_Frag_Grenade_Shrapnel_obj its size, 8 px out at 360/n·i°; the
//! cluster's (0x1488b9db0) makes the explosion and Cluster Bomb's 2r grenades 8 px out at
//! 360/n·i°, which explode as the thrown one does. Flames and Explosions: PC03 makes a
//! Marksman_Frag_Grenade_Flames_obj where an explosion or a shard hits.
//! Smart Fuse (a set bonus) and PC03's position_meeting check for a flame already on
//! the spot are left out, so a later hit on a grown flame, as a bomblet's, lights another.
use super::around;
use crate::skill_effects::Proc;
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::pyro::{self, toward};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "frag_grenade";
const SHRAPNEL_NODE: &str = "shrapnel";
const CLUSTER_BOMB: &str = "cluster_bomb";
const GRENADIER: &str = "grenadier";
const FLAMES_NODE: &str = "flames_and_explosions";
const PERCENT: f32 = 0.01;
const GRENADE: &str = "Marksman_Frag_Grenade_obj";
const CLUSTER: &str = "Marksman_Frag_Grenade_Cluster_obj";
/// Create_0: yy 12, zSpeed 4, deltaSpeed 4; the sim takes the grenade over after its first Step.
const THROW: Fall = Fall {
    height: 12.,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.25,
};
const THROW_SPEED: f32 = 4.;
const TAKEN_OVER: u32 = 1;
/// Step_0: zSpeed = bounces left, yy 5, speed × 0.25; then alarm[10] = 15.
const BOUNCES: [f32; 2] = [2., 1.];
const BOUNCE_HEIGHT: f32 = 5.;
const BOUNCE_KEEPS: f32 = 0.25;
const FUSE: u32 = 15;
/// Destroy_0: 6 + r shards 8 px out at 8 px a frame, from yy 12 at zSpeed 1 under 0.15, their
/// Mask_Arrow_spr unturned.
const SHARDS: u32 = 6;
const SHARD: &str = "Marksman_Frag_Grenade_Shrapnel_obj";
const SHARD_OUT: f32 = 8.;
const SHARD_SPEED: f32 = 8.;
const SHARD_FALL: Fall = Fall {
    height: 12.,
    height_step: 0.,
    z_speed: 1.,
    gravity: 0.15,
};
/// Cluster Destroy_0: the i-th grenade 8 px out at 360/n·i deg, with j running 0, 0.5, 1 over
/// and over (L0x3c-L0x3f): 1 + j px a frame from yy 12 + 4j at zSpeed 6 + j (roomSpd 1), under
/// 0.25 − 0.025i; isCluster keeps Alarm_0 off its speed.
const BOMBLET_OUT: f32 = 8.;
const BOMBLET_J: [f32; 3] = [0., 0.5, 1.];
const BOMBLET_SPEED: f32 = 1.;
const BOMBLET_HEIGHT: [f32; 2] = [12., 4.];
const BOMBLET_LIFT: f32 = 6.;
const BOMBLET_GRAVITY: [f32; 2] = [0.25, -0.025];
/// PC03 and Flames Create_0/Step_0: 0.05 big, growing 0.075 a frame to the hitter's size,
/// floor(damage[1] × (1 + [377])) (PC03 L0xe0) every 30 frames for destroyTimer 2.5 s, then fading 20 frames.
const FLAMES: &str = "Marksman_Frag_Grenade_Flames_obj";
const FLAME_START: f32 = 0.05;
const FLAME_GROWTH: f32 = 0.075;
const FLAME_LIFE: u32 = 150;
const FLAME_FADE: u32 = 20;
const FLAME_TICK: f32 = 30.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    let target = pyro::cursor(SKILL);
    let reach = target[0].hypot(target[1]);
    let n = 1 + tree.own(GRENADIER, "projectile_count") as u32;
    let headings: Vec<f32> = match n {
        1 => vec![toward([0., 0.], target)],
        _ => around(n).collect(),
    };
    let grenade = Grenade::new(tree);
    headings
        .into_iter()
        .map(|heading| grenade.thrown(heading, reach))
        .collect()
}

/// What case 48 reads from the subtree for every grenade of a use.
struct Grenade<'a> {
    tree: &'a Tree<'a>,
    /// image_xscale: 1 + the subtree's size and area %, which its shards keep.
    scale: f32,
    /// explosionAOE: the subtree's area %.
    aoe: f32,
}

impl<'a> Grenade<'a> {
    fn new(tree: &'a Tree<'a>) -> Self {
        let aoe = tree.stat("area_of_effect") * PERCENT;
        let size = tree.stat("projectile_size") * PERCENT;
        Self {
            tree,
            scale: 1. + size + aoe + tree.mods.size_bonus,
            aoe,
        }
    }

    /// A grenade thrown along `heading` to land `reach` px out, as its Step after Alarm_0 sees
    /// it: 4 px out, a Step's fall into the throw.
    fn thrown(&self, heading: f32, reach: f32) -> Spawn {
        let z = THROW.z_speed - THROW.gravity;
        let fall = Fall {
            height: THROW.height + z,
            z_speed: z,
            ..THROW
        };
        let flight = (z + (z * z + 2. * THROW.gravity * fall.height).sqrt()) / THROW.gravity;
        let clustered = self.tree.learned(CLUSTER_BOMB);
        let made: Vec<Spawn> = if clustered {
            self.bomblets().collect()
        } else {
            self.shards().collect()
        };
        Spawn {
            object: (if clustered { CLUSTER } else { GRENADE }).into(),
            layout: vec![Placement {
                frame: TAKEN_OVER,
                offset: along([0., 0.], heading, THROW_SPEED),
            }],
            heading: Some(heading),
            speed: (reach - THROW_SPEED) / flight,
            on_end: std::iter::once(self.blast()).chain(made).collect(),
            ..self.bouncing(fall)
        }
    }

    /// A grenade falling `fall` that bounces twice and explodes FUSE frames after it stops.
    fn bouncing(&self, fall: Fall) -> Spawn {
        Spawn {
            object: GRENADE.into(),
            fall: Some(fall),
            ability: true,
            scale: Some([self.scale; 2]),
            hops: Some(Box::new(Hops {
                count: BOUNCES.len() as u32,
                height: BOUNCE_HEIGHT,
                lifts: BOUNCES.to_vec(),
                keeps: Some(BOUNCE_KEEPS),
                halts: true,
                linger: FUSE,
                ..Hops::default()
            })),
            ..Spawn::default()
        }
    }

    /// The Explosion_Item_obj image_xscale + explosionAOE big.
    fn blast(&self) -> Spawn {
        let scale = self.scale + self.aoe;
        Spawn {
            procs: self.flames(scale),
            ..pyro::blast(scale)
        }
    }

    /// Destroy_0's shards round where the grenade explodes.
    fn shards(&self) -> impl Iterator<Item = Spawn> + '_ {
        let n = SHARDS + self.tree.own(SHRAPNEL_NODE, "projectile_count") as u32;
        around(n).map(|heading| Spawn {
            object: SHARD.into(),
            heading: Some(heading),
            offset: SHARD_OUT,
            faces: Some(0.),
            speed: SHARD_SPEED,
            fall: Some(SHARD_FALL),
            scale: Some([self.scale; 2]),
            procs: self.flames(self.scale),
            ..Spawn::default()
        })
    }

    /// The cluster's Destroy_0: Cluster Bomb's 2r grenades round it, each exploding as one.
    fn bomblets(&self) -> impl Iterator<Item = Spawn> + '_ {
        let n = self.tree.own(CLUSTER_BOMB, "projectile_count") as u32;
        around(n).enumerate().filter_map(move |(i, heading)| {
            let j = BOMBLET_J[i % BOMBLET_J.len()];
            let [height, height_per] = BOMBLET_HEIGHT;
            let [gravity, gravity_per] = BOMBLET_GRAVITY;
            let fall = Fall {
                height: height + height_per * j,
                height_step: 0.,
                z_speed: BOMBLET_LIFT + j,
                gravity: gravity + gravity_per * i as f32,
            };
            // From the 11th on gravity is ≤ 0, so it rises for good and never explodes.
            (fall.gravity > 0.).then(|| Spawn {
                heading: Some(heading),
                offset: BOMBLET_OUT,
                speed: BOMBLET_SPEED + j,
                on_end: std::iter::once(self.blast()).chain(self.shards()).collect(),
                ..self.bouncing(fall)
            })
        })
    }

    /// Flames and Explosions: the flame a hit of an object `size` big lights where it is.
    fn flames(&self, size: f32) -> Vec<Proc> {
        let more = self.tree.own(FLAMES_NODE, "fire_skill_damage") * PERCENT;
        let flame = Spawn {
            object: FLAMES.into(),
            scale: Some([FLAME_START; 2]),
            grow: Some(Grow {
                step: FLAME_GROWTH,
                max: Some(size),
                ..Grow::default()
            }),
            life: Some(FLAME_LIFE),
            fade: FLAME_FADE,
            tick: FLAME_TICK,
            share: Some(1. + more),
            ..Spawn::default()
        };
        (more > 0.).then(|| pyro::sure(flame)).into_iter().collect()
    }
}

#[cfg(test)]
#[path = "frag_grenade_parity_tests.rs"]
mod parity;
