//! Samurai's Blade Barrier (Sep 16 exe). TalentsSamurai case 137 makes rings of 5 + Infinite
//! Potential's r Samurai_Blade_Barrier_obj (L0x376, L0x3e0-L0x41d), turning 7 deg a frame × (1 +
//! Rotational Force's %) (L0x377) for GetTalentInfo(137, 25) = 6 s × (1 + Barrier Extension's %)
//! (L0x374): one ring, three with Twin Barriers (L0x3bb), Spinning Armory adding its r (L0x3d7).
//! Ring i starts its blades 360/n deg apart and 12i deg on (L0x3f5), at 64 px, or 38 px when there
//! is more than one ring (L0x3da-L0x3dd), and sways between 64 + 28i and 104 + 28i px
//! (orbit_radius_max 28i, L0x3f8; Step_0 L0xb-L0x17). Twin Barriers raises the inner ring's damage
//! 30 %/r (L0x40f-L0x411), which the engine counts as hits, and makes the third ring's cursed
//! blades certain (projEffect[501] = [500], L0x417-L0x418).
//!
//! Cursed Blades: a blade's hit rolls projEffect[500] = 3r % for a Samurai_Blade_Barrier_Cursed_
//! Blade_obj at the enemy dealing 12r % of the hit (ProjectileCollision08Samurai L0x134-L0x139). It
//! holds on to the enemy for returnTimer 0.7 s, then forgets whom it hit and flies home at its
//! deltaSpeed 12 px, gone within 12 px of the player (Step_0 L0x10-L0x35), so it hits twice.
//!
//! Body and Soul sends every blade on its round of seeking, sticking and coming back at its orbit
//! speed in px (L0x3c5, L0x3f4; skill_stick.rs).
//!
//! Forgotten Arts lengthens by 0.05r s the blades under 3 s from their end, once, on the first hit
//! (Collision L0x16d-L0x175): with the dummy in reach from the start, that hit comes with 6 s left
//! and spends it. Spinning Armory's −10 %/r and Body and Soul's +20 %/r are damage, not hits.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_orbit::{Orbit, Sway};
use crate::skill_sim::Spawn;
use crate::skill_stick::Stick;

const POTENTIAL: &str = "infinite_potential";
const ROTATIONAL: &str = "rotational_force";
const EXTENSION: &str = "barrier_extension";
const TWIN: &str = "twin_barriers";
const ARMORY: &str = "spinning_armory";
const CURSED: &str = "cursed_blades";
const BODY: &str = "body_and_soul";
const PERCENT: f32 = 0.01;
const TWIN_RINGS: u32 = 3;
const RING_WIDER: f32 = 28.;
const RING_TURN: f32 = 12.;
const RINGED_START: f32 = 38.;
const INNER_BONUS: f32 = 0.3;
const CERTAIN_RING: u32 = 2;
const CURSED_BLADE: &str = "Samurai_Blade_Barrier_Cursed_Blade_obj";
/// returnTimer 0.7 s runs out in its 43rd Step; the next one forgets whom it hit.
const CURSED_HOLD: u32 = 43;
const CURSED_SPEED: f32 = 12.;
/// Steps home from the dummy 84 px off.
const CURSED_HOME: u32 = 7;
const BODY_AND_SOUL: Stick = Stick {
    first: 30.,
    rest: 180.,
    seek: 128.,
    near: 8.,
    stays: 120.,
    tick: 19.8,
    speed: 0.,
    half: 29.,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let extra = tree.own(POTENTIAL, "projectile_count").round().max(0.) as u32;
    let faster = 1. + tree.own(ROTATIONAL, "projectile_speed_pct") * PERCENT;
    let longer = 1. + tree.own(EXTENSION, "skill_duration") * PERCENT;
    let twin = tree.mods.rank(TWIN);
    let rings = if twin > 0 { TWIN_RINGS } else { 1 } + tree.mods.rank(ARMORY);
    let cursed = tree.proc(CURSED, "of_total_damage");
    let body = tree.mods.rank(BODY) > 0;
    let ring = |spawn: &Spawn, i: u32| {
        let wider = RING_WIDER * i as f32;
        let orbit = spawn.orbit.map(|orbit| Orbit {
            count: orbit.count + extra,
            speed: orbit.speed * faster,
            radius: if rings > 1 {
                RINGED_START
            } else {
                orbit.radius
            },
            at: RING_TURN * i as f32,
            sway: (orbit.sway).map(|sway| Sway {
                low: sway.low + wider,
                high: sway.high + wider,
                ..sway
            }),
            stick: body.then_some(Stick {
                speed: orbit.speed * faster,
                ..BODY_AND_SOUL
            }),
            ..orbit
        });
        let share = if i == 0 && twin > 0 {
            1. + INNER_BONUS * twin as f32
        } else {
            1.
        };
        let curse = |(chance, damage): (f32, f32)| {
            let share = Some(share * damage * PERCENT);
            let home = Spawn {
                object: CURSED_BLADE.into(),
                turn: Some(180.),
                speed: CURSED_SPEED,
                life: Some(CURSED_HOME),
                active_from: Some(0),
                share,
                ..Spawn::default()
            };
            Proc {
                chance: if twin > 0 && i == CERTAIN_RING {
                    1.
                } else {
                    chance
                },
                spawn: Spawn {
                    object: CURSED_BLADE.into(),
                    at_enemy: true,
                    life: Some(CURSED_HOLD),
                    share,
                    on_end: vec![home],
                    ..Spawn::default()
                },
                pull: None,
                once: false,
            }
        };
        Spawn {
            orbit,
            life: spawn.life.map(|life| (life as f32 * longer).round() as u32),
            share: (share > 1.).then_some(share).or(spawn.share),
            procs: cursed.map(curse).into_iter().collect(),
            ..spawn.clone()
        }
    };
    spawns
        .iter()
        .flat_map(|spawn| (0..rings).map(move |i| ring(spawn, i)))
        .collect()
}

#[cfg(test)]
#[path = "blade_barrier_parity_tests.rs"]
mod parity;
