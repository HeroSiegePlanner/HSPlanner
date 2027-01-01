//! Samurai's Empire's Slash: TalentsSamurai case 145 makes 1 + Cone of Death's r slashes along
//! the aim (64 px out and 0.8 as big, 22° apart, when more), Unbridled Rage's 2r cuts on the
//! dummy 0.05 s apart, and Muda Muda's slash plays 12 more times, 2.5 as big, forgetting whom it
//! hit after each. Every slash and cut carries Bloodcovered Edge's [513] = 5r (L0x5d6, L0x607,
//! L0x632): each of its hits, while [513] lasts, rebounds a slash as big as it from 12 px toward
//! the second-nearest enemy within 260 px, the lone dummy (ProjectileCollision08Samurai
//! L0x1af-L0x1c4), which carries no [513] of its own.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_sim::{Placement, Spawn};

const CONE: &str = "cone_of_death";
const RAGE: &str = "unbridled_rage";
const MUDA: &str = "muda_muda_muda_muda_muda";
const BLOODCOVERED: &str = "bloodcovered_edge";
/// The rebound starts this far from its slash toward the enemy.
const REBOUND_OUT: f32 = 12.;
const FAN_OFFSET: f32 = 64.;
const FAN_SCALE: f32 = 0.8;
const RAGE_SCALE: f32 = 0.5;
/// Frames between two of Unbridled Rage's cuts: 0.05 s.
const RAGE_EVERY: u32 = 3;
const DUMMY_AT: [f32; 2] = [160., 0.];
const MUDA_REPEATS: u32 = 12;
const MUDA_SCALE: f32 = 2.5;
/// Frames of one Muda Muda slash: 8 frames at 32 fps × image_speed 3.
const MUDA_SLASH: u32 = 5;
/// Its hits stop 4 frames past its last repeat, before the check after the next 5-frame tick.
const MUDA_DEADLY: u32 = 3;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let cone = tree.own(CONE, "projectile_count").round().max(0.) as u32;
    let rage = tree.own(RAGE, "projectile_count").round().max(0.) as u32;
    let muda = tree.learned(MUDA);
    let grow = (if cone > 0 { FAN_SCALE } else { 1. }) * if muda { MUDA_SCALE } else { 1. };
    let slash = |spawn: &Spawn| {
        let repeated = |spawn: Spawn| Spawn {
            life: Some(1 + (1 + MUDA_REPEATS) * MUDA_SLASH),
            tick: (MUDA_SLASH - 1) as f32,
            deadly: Some(MUDA_DEADLY + MUDA_SLASH * MUDA_REPEATS),
            ..spawn
        };
        let fanned = Spawn {
            extra: spawn.extra + cone,
            offset: if cone > 0 { FAN_OFFSET } else { spawn.offset },
            scale: spawn.scale.map(|scale| scale.map(|s| s * grow)),
            ..spawn.clone()
        };
        if muda { repeated(fanned) } else { fanned }
    };
    let cut = |spawn: &Spawn, k: u32| Spawn {
        layout: vec![Placement {
            frame: RAGE_EVERY * k,
            offset: DUMMY_AT,
        }],
        offset: 0.,
        scale: Some([RAGE_SCALE; 2]),
        ..spawn.clone()
    };
    let cuts = spawns
        .iter()
        .flat_map(|spawn| (1..=rage).map(move |k| cut(spawn, k)));
    let rebounds = tree.own(BLOODCOVERED, "max_targets").round().max(0.) as u32;
    let base = spawns.first().cloned().unwrap_or_default();
    let edged = |spawn: Spawn| match rebounds {
        0 => spawn,
        _ => Spawn {
            procs: vec![rebound(&base, &spawn)],
            proc_hits: Some(rebounds),
            ..spawn
        },
    };
    spawns.iter().map(slash).chain(cuts).map(edged).collect()
}

/// Bloodcovered Edge's plain slash off `slash`, as big as it, aimed at the dummy.
fn rebound(base: &Spawn, slash: &Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn: Spawn {
            layout: Vec::new(),
            extra: 0,
            aim: true,
            offset: REBOUND_OUT,
            scale: slash.scale,
            ..base.clone()
        },
        pull: None,
        once: false,
    }
}

#[cfg(test)]
#[path = "empires_slash_parity_tests.rs"]
mod parity;
