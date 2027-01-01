//! Prophet's Thorned Roots (Sep 16 exe): Talents_24_Prophet case 417 grows 1 + Nature's Path's r
//! paths of Prophet_Roots_obj 14° apart (L0xdf-L0xfa); each segment makes the next
//! floor(133 s 0.55) px further along when its image_index reaches 3 (Step_0 L0x6-L0x20), one
//! every 8 frames, the first 64 px out, s = 0.75 × (1 + Magnitude of Roots' 15r %) big.
//! Gigathorn throws one Prophet_Thorned_Roots_Gigathorn_obj from 32 px out instead (L0xcb), at
//! 3.75 px a frame, 24 px up and rising 3.5 px a frame under 0.2 px a frame² (Create_0), its
//! (80 + 20r) % added to the roots' size; landed, it rings itself with 12 such roots 30° apart
//! 48 px out, each growing its path outward (Destroy_0 L0xe-L0x24).
//! Hungering Hive Mind: a root's Create_0 arms projEffect[151], and its first hit makes an
//! Explosion_Item_obj drawn with Prophet_Worm_Hitbox_spr on the enemy, 0.6 (1 + 0.15r) big and
//! dealing (1 + 0.6r) of the hit (ProjectileCollision24Prophet L0x114-L0x12e). The Gigathorn
//! never arms it, and InheritModifiers skips 151, so an explosion doesn't explode again.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::explosion;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_sim::{Fall, Placement, Spawn};

const MAGNITUDE: &str = "magnitude_of_roots";
const PATHS: &str = "natures_path";
const GIGATHORN: &str = "gigathorn";
const HIVE: &str = "hungering_hive_mind";
const SIZE: &str = "projectile_size";
const DAMAGE: &str = "poison_skill_damage";
const THROWN: &str = "Prophet_Thorned_Roots_Gigathorn_obj:Thrown";
const BLAST: &str = "Explosion_Item_obj:Prophet_Worm_Hitbox_spr";
const PERCENT: f32 = 0.01;
const SCALE: f32 = 0.75;
const FIRST: f32 = 64.;
const WIDTH: f32 = 133.;
const SPACING: f32 = 0.55;
const PATH_FAN: f32 = 14.;
const THROW: f32 = 32.;
const THROW_SPEED: f32 = 3.75;
const THROW_FALL: Fall = Fall {
    height: 24.,
    height_step: 0.,
    z_speed: 3.5,
    gravity: 0.2,
};
const RING: u32 = 12;
const RING_OUT: f32 = 48.;
const FULL_TURN: f32 = 360.;
const BLAST_SCALE: f32 = 0.6;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [roots] = spawns else {
        return spawns.to_vec();
    };
    let grown = 1. + tree.own(MAGNITUDE, SIZE) * PERCENT;
    let roots = Spawn {
        procs: hive(tree).into_iter().collect(),
        ..roots.clone()
    };
    if tree.learned(GIGATHORN) {
        let scale = SCALE * (grown + tree.own(GIGATHORN, SIZE) * PERCENT);
        return vec![thrown(&roots, scale)];
    }
    let n = 1 + tree.own(PATHS, "trail_count").round().max(0.) as u32;
    let turn = |i: u32| PATH_FAN * (i as f32 - (n as f32 - 1.) / 2.);
    (0..n)
        .map(|i| path(&roots, SCALE * grown, turn(i)))
        .collect()
}

/// The px between a path's segments `scale` big.
fn apart(scale: f32) -> f32 {
    (WIDTH * scale * SPACING).floor()
}

/// A path of the roots' segments `scale` big, turned `turn`° off the aim.
fn path(roots: &Spawn, scale: f32, turn: f32) -> Spawn {
    let layout = (roots.layout.iter().enumerate())
        .map(|(k, place)| Placement {
            offset: lengthdir(FIRST + apart(scale) * k as f32, turn),
            ..*place
        })
        .collect();
    Spawn {
        layout,
        heading: Some(turn),
        scale: Some([scale; 2]),
        ..roots.clone()
    }
}

/// Gigathorn's throw `scale` big, ringed where it lands with the roots' paths.
fn thrown(roots: &Spawn, scale: f32) -> Spawn {
    let ring = (0..RING).flat_map(|i| {
        let heading = FULL_TURN * i as f32 / RING as f32;
        (roots.layout.iter().enumerate()).map(move |(k, place)| Spawn {
            layout: Vec::new(),
            heading: Some(heading),
            offset: RING_OUT + apart(scale) * k as f32,
            frame: place.frame,
            scale: Some([scale; 2]),
            ..roots.clone()
        })
    });
    Spawn {
        object: THROWN.into(),
        offset: THROW,
        speed: THROW_SPEED,
        scale: Some([scale; 2]),
        fall: Some(THROW_FALL),
        on_end: ring.collect(),
        ..Spawn::default()
    }
}

/// Hungering Hive Mind's explosion on the enemy a root first hits.
fn hive(tree: &Tree) -> Option<Proc> {
    if !tree.learned(HIVE) {
        return None;
    }
    let size = BLAST_SCALE * (1. + tree.own(HIVE, SIZE) * PERCENT);
    let spawn = Spawn {
        object: BLAST.into(),
        at_enemy: true,
        share: Some(1. + tree.own(HIVE, DAMAGE) * PERCENT),
        ..explosion(size)
    };
    Some(Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: true,
    })
}

#[cfg(test)]
#[path = "thorned_roots_parity_tests.rs"]
mod parity;
