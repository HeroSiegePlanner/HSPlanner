//! Prophet's Leaping Charge (Sep 16 exe): Talents_24_Prophet case 428 leaps at least 128 px toward
//! the cursor (L0x374), and skillsLeap leaves an Explosion_Item_obj drawn with
//! Prophet_Leaping_Charge_Slices_spr each time the leap has flown 32 px past the last
//! (L0x18f-L0x199), 1 + Wide Slashing's 15r % big (L0x319, L0x34c, L0x380).
//! Skipping Claws throws 1 + r Prophet_Leaping_Charge_Claw_obj 12° apart, 8 px out, at 14 px a
//! frame for 2 s, each dealing (1 + 0.18r) of the hit (L0x390-L0x39e), on every run of the case.
//! Trail of Agony leaves a Prophet_Leaping_Charge_Trail_obj where the player is at each burst
//! (skillsLeap L0x1a9-L0x1b8): 1 s, a hit each 0.5 s, then 0.075 a frame smaller; nothing reads
//! its ranks (InheritModifiers skips 905).
//! Shuriken of Claws throws a Prophet_Leaping_Charge_Shuriken_obj instead of leaping (L0x33c,
//! L0x35c): 8 px out at 10 px a frame, 1 + 0.2r bigger and (1 + 0.45r) the hit, as are the claws
//! thrown with it (L0x34b). It passes through the enemy (projType 0), and when its destroyTimer
//! runs out its Alarm_10 runs the case again toward it: the leap, its bursts, trails and claws.
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_sim::{Placement, Spawn};

const WIDE: &str = "wide_slashing";
const CLAWS: &str = "skipping_claws";
const TRAIL: &str = "trail_of_agony";
const SHURIKEN: &str = "shuriken_of_claws";
const DAMAGE: &str = "physical_skill_damage";
const AREA: &str = "area_of_effect";
const SIZE: &str = "projectile_size";
const COUNT: &str = "projectile_count";
const CLAW: &str = "Prophet_Leaping_Charge_Claw_obj";
const THROWN: &str = "Prophet_Leaping_Charge_Shuriken_obj";
const MARK: &str = "Prophet_Leaping_Charge_Trail_obj";
const PERCENT: f32 = 0.01;
const OUT: f32 = 8.;
const BURST_DROP: f32 = 6.;
const LEAP_FLOOR: f32 = 128.;
const TRIGGER: f32 = 32.;
/// Frames the leap is in the air: the cast's flies its 160.1 px at 19.45 px a frame.
const FLIGHT: f32 = 8.23;
const CLAW_FAN: f32 = 12.;
const CLAW_SPEED: f32 = 14.;
const CLAW_LIFE: u32 = 120;
const THROW_SPEED: f32 = 10.;
/// Frames from the throw to the pull: 60 on the destroyTimer, one to set alarm[10], one to ring.
const PULL: u32 = 62;
const MARK_LIFE: u32 = 60;
const MARK_TICK: f32 = 30.;
const MARK_SHRINK: f32 = 0.075;
const MARK_FADE: u32 = 14;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [bursts] = spawns else {
        return spawns.to_vec();
    };
    let wide = tree.own(WIDE, AREA) * PERCENT;
    let bursts = Spawn {
        scale: Some([1. + wide; 2]),
        ..bursts.clone()
    };
    if !tree.learned(SHURIKEN) {
        let mut out = leap(&bursts, tree);
        out.extend(claws(tree, 1., 0));
        return out;
    }
    let bonus = 1. + tree.own(SHURIKEN, DAMAGE) * PERCENT;
    let size = 1. + wide + tree.own(SHURIKEN, SIZE) * PERCENT;
    let pulled = Spawn {
        layout: flight(pulled_length(), PULL),
        ..bursts
    };
    let mut out = vec![thrown(size, bonus)];
    out.extend(claws(tree, bonus, 0));
    out.extend(leap(&pulled, tree));
    out.extend(claws(tree, 1., PULL));
    out
}

/// The px the shuriken has flown when its Alarm_10 pulls the player after it.
pub(super) fn pulled_length() -> f32 {
    OUT + THROW_SPEED * (PULL - 1) as f32
}

/// The bursts a leap `length` px long leaves, the first flying from `from`.
pub(super) fn flight(length: f32, from: u32) -> Vec<Placement> {
    let speed = length.max(LEAP_FLOOR) / FLIGHT;
    let mut flown = 0.;
    (1..=FLIGHT as u32)
        .filter_map(|f| {
            flown += speed;
            (flown >= TRIGGER).then(|| {
                flown = 0.;
                Placement {
                    frame: from + f,
                    offset: [speed * f as f32 + OUT, BURST_DROP],
                }
            })
        })
        .collect()
}

/// A leap's bursts and, with Trail of Agony, the trails left where the player is at each.
fn leap(bursts: &Spawn, tree: &Tree) -> Vec<Spawn> {
    if !tree.learned(TRAIL) {
        return vec![bursts.clone()];
    }
    let layout = (bursts.layout.iter())
        .map(|place| Placement {
            offset: [place.offset[0] - OUT, place.offset[1] - BURST_DROP],
            ..*place
        })
        .collect();
    let trails = Spawn {
        object: MARK.into(),
        layout,
        life: Some(MARK_LIFE),
        fade: MARK_FADE,
        shrink: MARK_SHRINK,
        tick: MARK_TICK,
        ..Spawn::default()
    };
    vec![bursts.clone(), trails]
}

/// Skipping Claws' volley at `frame`, each claw dealing `share` of the hit more.
fn claws(tree: &Tree, share: f32, frame: u32) -> Vec<Spawn> {
    let n = tree.own(CLAWS, COUNT).round().max(0.) as u32;
    let share = share * (1. + tree.own(CLAWS, DAMAGE) * PERCENT);
    (0..n)
        .map(|i| {
            let turn = CLAW_FAN * (i as f32 - (n as f32 - 1.) / 2.);
            Spawn {
                object: CLAW.into(),
                layout: vec![Placement {
                    frame,
                    offset: lengthdir(OUT, turn),
                }],
                heading: Some(turn),
                speed: CLAW_SPEED,
                life: Some(CLAW_LIFE),
                share: Some(share),
                ..Spawn::default()
            }
        })
        .collect()
}

/// Shuriken of Claws' throw, `size` big and dealing `share` of the hit.
fn thrown(size: f32, share: f32) -> Spawn {
    Spawn {
        object: THROWN.into(),
        layout: vec![Placement {
            frame: 0,
            offset: [OUT, 0.],
        }],
        speed: THROW_SPEED,
        life: Some(PULL),
        scale: Some([size; 2]),
        share: Some(share),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "leaping_charge_parity_tests.rs"]
mod parity;
