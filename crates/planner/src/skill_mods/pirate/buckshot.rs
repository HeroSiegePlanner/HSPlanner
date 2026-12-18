//! Pirate's Buckshot: TalentsPirate case 56 (Sep 16 exe 0x1462d0ff0, L0x19-L0xa4) fires n0 + XPR
//! Pirate_Buckshot_obj, n0 = 1 + Stack of Slugs' r (L0x39), at 24 px a frame × (1 + Longshot's
//! 18r % + Big Slugs' 35r %) (L0x3b, L0x4e, L0x67), 1 + Colossus Slugs' 0.1r + Big Slugs' 0.5r +
//! One Slug's 0.4r big (L0x3c, L0x4d, L0x57, L0x8a). One Slug to End Them All folds the volley into
//! one pellet dealing 0.85r × n0 (L0x55-L0x58); Circle of Slugs adds 5r pellets and 2r waves
//! (L0x5d, L0x5e). The fan is D + (s/2)(j + 1 - n/2) with s = 6 + n0, each pellet s((n - 1)/2 - j)
//! px across the aim (L0x79-L0x84); more than one wave turns it into a ring, pellet j of wave i
//! heading D + 90 + 360j/n + 8i from 12 px out (L0x7c-L0x80), wave i waking 0.1 s × i later
//! (alarm[1], L0x8c). ProjectileCollision04Pirate case 382 lets Slick Slugs' chain out of the
//! first enemy a pellet hits, [382] = 3r jumps dealing [383] = 0.65r of it, and sets the pellet's
//! alarm[10] so it ends there and its Destroy_0 explosion goes off on the enemy.
//! XPR's extra pellets are left out, and the pellet ends on its hit, not the Step after.
use crate::skill_chain::Chain;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_sim::{Placement, Spawn};

const STACK: &str = "stack_of_slugs";
const LONGSHOT: &str = "longshot";
const COLOSSUS: &str = "colossus_slugs";
const BIG: &str = "big_slugs";
const ONE: &str = "one_slug_to_end_them_all";
const CIRCLE: &str = "circle_of_slugs";
const SLICK: &str = "slick_slugs";
const SIZE: &str = "projectile_size";
const RANGE: &str = "skill_range";
const PERCENT: f32 = 0.01;
/// L0x6c: the fan's spacing is 6 + n0.
const SPACING: f32 = 6.;
const RING: f32 = 360.;
const RING_TURN: f32 = 90.;
/// L0x7e: each wave's ring turns 8° past the one before.
const WAVE_TURN: f32 = 8.;
/// L0x7d, Alarm_1: a ring pellet wakes 12 px out from the player along its heading.
const RING_OUT: f32 = 12.;
/// alarm[1] = 1 + 0.1 s × the wave.
const WAVE_GAP: u32 = 6;
const ACROSS: f32 = -90.;
const CHAIN: &str = "Pirate_Buckshot_Chain_obj";
/// The chain clears its single-hit list at every jump.
const CHAIN_TICK: f32 = 1.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [pellet] = spawns else {
        return spawns.to_vec();
    };
    let pellet = loaded(pellet, tree);
    let stacked = 1 + tree.own(STACK, "trail_count").round().max(0.) as u32;
    let n0 = if tree.learned(ONE) { 1 } else { stacked };
    let n = n0 + tree.own(CIRCLE, "projectile_count").round().max(0.) as u32;
    let waves = 1 + tree.own(CIRCLE, "wave_count").round().max(0.) as u32;
    let spacing = SPACING + n as f32;
    let placed = |(i, j): (u32, u32)| {
        let (heading, at) = if waves > 1 {
            let heading = RING_TURN + RING * j as f32 / n as f32 + WAVE_TURN * i as f32;
            (heading, lengthdir(RING_OUT, heading))
        } else {
            let heading = spacing / 2. * (j as f32 + 1. - n as f32 / 2.);
            let across = spacing * ((n as f32 - 1.) / 2. - j as f32);
            (heading, lengthdir(across, ACROSS))
        };
        Spawn {
            layout: vec![Placement {
                frame: WAVE_GAP * i,
                offset: at,
            }],
            heading: Some(heading),
            ..pellet.clone()
        }
    };
    let share = if tree.learned(ONE) {
        stacked as f32 * tree.own(ONE, "of_total_damage") * PERCENT
    } else {
        1.
    };
    let shot = |spawn: Spawn| shared(spawn, share);
    (0..waves)
        .flat_map(|i| (0..n).map(move |j| (i, j)))
        .map(placed)
        .map(shot)
        .collect()
}

/// The pellet with its speed, size and Slick Slugs' chain.
fn loaded(pellet: &Spawn, tree: &Tree) -> Spawn {
    let faster = tree.own(LONGSHOT, RANGE) + tree.own(BIG, RANGE);
    let bigger = [COLOSSUS, BIG, ONE]
        .map(|node| tree.own(node, SIZE))
        .iter()
        .sum::<f32>();
    let scale = pellet
        .scale
        .unwrap_or([1.; 2])
        .map(|s| s + bigger * PERCENT);
    let jumps = tree.own(SLICK, "projectile_bounces").round().max(0.) as u32;
    let chain = (jumps > 0).then(|| {
        Box::new(Chain {
            bounces: jumps,
            spawn: Spawn {
                object: CHAIN.into(),
                at_enemy: true,
                tick: CHAIN_TICK,
                share: Some(tree.own(SLICK, "splash_of_total_damage") * PERCENT),
                ..Spawn::default()
            },
            snaps: false,
            carrier_hits: false,
        })
    });
    Spawn {
        speed: pellet.speed * (1. + faster * PERCENT),
        scale: (bigger > 0.).then_some(scale),
        ends_on_contact: chain.is_some(),
        chain,
        ..pellet.clone()
    }
}

/// The pellet dealing `share`, its explosion and chain too.
fn shared(spawn: Spawn, share: f32) -> Spawn {
    if share == 1. {
        return spawn;
    }
    let scaled = |s: Option<f32>| unless_one(s.unwrap_or(1.) * share);
    let chain = spawn.chain.map(|chain| {
        Box::new(Chain {
            spawn: Spawn {
                share: scaled(chain.spawn.share),
                ..chain.spawn
            },
            ..*chain
        })
    });
    let on_end = (spawn.on_end.into_iter())
        .map(|end| Spawn {
            share: scaled(end.share),
            ..end
        })
        .collect();
    Spawn {
        share: scaled(spawn.share),
        chain,
        on_end,
        ..spawn
    }
}

#[cfg(test)]
#[path = "buckshot_parity_tests.rs"]
mod parity;
