//! Shaman's Tectonic Boulder: TalentsShaman case 218 (Sep 16 exe 0x14654e1f0) rolls 1 + Tiny
//! Stones' r Shaman_Boulder_obj 10° apart about the aim, 3 × (1 + Boulder Momentum's 8r % +
//! Stone Slinger's 40r %) px a frame, half as big with Tiny Stones (L0x45), bouncing 2 + Bouncy
//! Boulder's r times (L0x2e) and forgetting whom it hit at each landing. Molten Boulder's
//! lavaTrail (L0x6f) makes its Step_0 (0x149d9b5b0, L0x5-L0x12) leave a
//! Shaman_Boulder_Lava_Trail_obj with the boulder's damage each time it stands more than 32 px
//! from the last one, the first measured from where it was made; the patch (Create_0
//! 0x149d90680) is 0.75 × 1 big, turned along the boulder, hits every 0.5 s and lasts 1 s and
//! keeps that size whatever the boulder's. Chunky Stone's 15r % and Colossal Boulder's 60r % add
//! to the boulder's scale (L0x32, L0x48, L0x55), after Tiny Stones has halved it.
use crate::hitbox;
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "tectonic_boulder";
const LAVA: &str = "Shaman_Boulder_Lava_Trail_obj";
const BOUNCY: &str = "bouncy_boulder";
const MOMENTUM: &str = "boulder_momentum";
const SLINGER: &str = "stone_slinger";
const TINY: &str = "tiny_stones";
const MOLTEN: &str = "molten_boulder";
const CHUNKY: &str = "chunky_stone";
const COLOSSAL: &str = "colossal_boulder";
const PERCENT: f32 = 0.01;
const TINY_SCALE: f32 = 0.5;
const LAVA_GAP: f32 = 32.;
/// The patch's destroyTimer, its alpha's 0.05 a frame fade and tick_frequency 0.5 s.
const LAVA_LIFE: u32 = 60;
const LAVA_FADE: u32 = 20;
const LAVA_TICK: f32 = 30.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let bounces = tree.own(BOUNCY, "projectile_bounces").round().max(0.) as u32;
    let speed =
        tree.own(MOMENTUM, "projectile_speed_pct") + tree.own(SLINGER, "projectile_speed_pct");
    let extra = tree.own(TINY, "projectile_count").round().max(0.) as u32;
    let size = 1.
        + (tree.own(CHUNKY, "projectile_size") + tree.own(COLOSSAL, "projectile_size")) * PERCENT;
    let tiny = if tree.learned(TINY) { TINY_SCALE } else { 1. };
    let grown = tiny * size != 1.;
    let boulder = |spawn: &Spawn| Spawn {
        speed: spawn.speed * (1. + speed * PERCENT),
        extra: spawn.extra + extra,
        scale: grown
            .then(|| {
                spawn
                    .scale
                    .unwrap_or([1.; 2])
                    .map(|axis| axis * tiny * size)
            })
            .or(spawn.scale),
        hops: (spawn.hops.as_deref()).map(|hops| {
            Box::new(Hops {
                count: hops.count + bounces,
                ..hops.clone()
            })
        }),
        ..spawn.clone()
    };
    let boulders: Vec<Spawn> = spawns.iter().map(boulder).collect();
    if !tree.learned(MOLTEN) {
        return boulders;
    }
    let lava: Vec<Spawn> = boulders.iter().flat_map(lava).collect();
    boulders.into_iter().chain(lava).collect()
}

/// The patches each boulder of `spawn`'s volley leaves, from one boulder's way along +x.
fn lava(spawn: &Spawn) -> Vec<Spawn> {
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return Vec::new();
    };
    let lone = Spawn {
        extra: 0,
        ..spawn.clone()
    };
    let way = skill_sim::replay_use(fx, hitbox, &[lone], 1, 0).frames;
    let mut last = spawn.offset;
    let mut drops = Vec::new();
    for (frame, shapes) in way.iter().enumerate() {
        let Some(at) = shapes.first().map(|shape| shape.pos[0]) else {
            break;
        };
        if at - last > LAVA_GAP {
            drops.push((frame as u32, at));
            last = at;
        }
    }
    let count = 1 + spawn.extra;
    (0..count)
        .map(|i| {
            let heading = fx.fanned(i, count);
            let (sin, cos) = heading.to_radians().sin_cos();
            let layout = drops.iter().map(|&(frame, at)| Placement {
                frame,
                offset: [cos * at, -sin * at],
            });
            Spawn {
                object: LAVA.into(),
                layout: layout.collect(),
                heading: Some(heading),
                tick: LAVA_TICK,
                life: Some(LAVA_LIFE),
                fade: LAVA_FADE,
                ..Spawn::default()
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "tectonic_boulder_parity_tests.rs"]
mod parity;
