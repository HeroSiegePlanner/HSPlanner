//! Samurai's Battle Glance: TalentsSamurai case 129 arms the player's attack ([117] = 1 + Quick
//! Strike's r) and attackClasses swings the katana 1 + [117] times, each swing its own hit pack
//! 0.035 s after the one before, with a Visual_Effect_obj slash on the player; the swings' 10-12°
//! fan keeps each on the dummy in reach.
//! Spinning Katanas rolls 3 %/r a use (L0xdc) for one Samurai_Blade_Barrier_obj round the player,
//! made at aim − 45° and gone a second on (L0x12d-L0x139). Shadow From Within rolls 8 %/r (L0xe2)
//! for a Samurai_Battle_Glance_Shadow_Within_obj from the player along the aim, (1 + 0.33r) big
//! (L0x150-L0x160): 5 px a frame for 2 s, singleHit (Create_0). Its hit clones the enemy into a
//! 3 s Shadow_Within_obj minion swinging with that enemy's attack sprites ([486],
//! ProjectileCollision08Samurai L0x1f-L0x47); the dummy has none, so the clone stays the engine's.
//! Evasive Prodigy's blades wait for playerEffect[268], charged by a dodge (L0xef-L0xf4), and the
//! dummy never attacks.
use crate::skill_mods::Tree;
use crate::skill_orbit::{Orbit, Sway};
use crate::skill_sim::Spawn;

const QUICK_STRIKE: &str = "quick_strike";
const KATANAS: &str = "spinning_katanas";
const SHADOW: &str = "shadow_from_within";
const STRIKE: &str = "Projectile_Player_obj";
const BLADE: &str = "Samurai_Blade_Barrier_obj";
const BALL: &str = "Samurai_Battle_Glance_Shadow_Within_obj";
const SALVOS: u32 = 2;
/// 0.035 s at 60 frames a second.
const STAGGER: f32 = 2.1;
const PERCENT: f32 = 0.01;
/// The blade's Create: 64 px out, 7° a frame, swaying 1 px a frame within 64-104 px, its mask
/// turning 6° a frame. Its orbitAngle starts at aim − 45°, under 0°, so Orbit_Parent_obj first
/// forgets whom it hit once it has turned 405° (Step_0 L0x20).
const KATANA: Orbit = Orbit {
    radius: 64.,
    speed: 7.,
    at: -45.,
    resets: true,
    spin: -6.,
    sway: Some(Sway {
        low: 64.,
        high: 104.,
        step: 1.,
    }),
    ..Orbit::CIRCLE
};
const KATANA_LIFE: u32 = 60;
const BALL_SPEED: f32 = 5.;
const BALL_LIFE: u32 = 120;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let extra = tree.own(QUICK_STRIKE, "projectile_count").round().max(0.) as u32;
    let salvo = |spawn: &Spawn, k: u32| Spawn {
        frame: spawn.frame + (STAGGER * k as f32).ceil() as u32,
        ..spawn.clone()
    };
    let salvos = |spawn: &Spawn| {
        let n = if spawn.object == STRIKE {
            SALVOS + extra
        } else {
            1
        };
        (0..n).map(|k| salvo(spawn, k)).collect::<Vec<_>>()
    };
    let katana = tree.proc(KATANAS, "").map(|(chance, _)| Spawn {
        object: BLADE.into(),
        chance: Some(chance),
        orbit: Some(KATANA),
        life: Some(KATANA_LIFE),
        ..Spawn::default()
    });
    let shadow = tree.proc(SHADOW, "area_of_effect").map(|(chance, area)| {
        let size = 1. + area * PERCENT;
        Spawn {
            object: BALL.into(),
            chance: Some(chance),
            speed: BALL_SPEED,
            scale: Some([size, size]),
            life: Some(BALL_LIFE),
            ..Spawn::default()
        }
    });
    let made = spawns.iter().flat_map(salvos);
    made.chain(katana).chain(shadow).collect()
}

#[cfg(test)]
#[path = "battle_glance_parity_tests.rs"]
mod parity;
