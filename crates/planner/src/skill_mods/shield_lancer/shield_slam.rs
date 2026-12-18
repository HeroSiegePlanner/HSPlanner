//! Shield Lancer's Shield Slam: TalentsShieldLancer case 299 (Sep 16 exe 0x146697070) throws
//! Captain Tarethiel's shield if it is learned, else Knights Templar's, else makes Groundquake
//! Bulwark's quake, else arms the attack that swings the spear once: only that last branch sets the
//! case's return to swing (L0x290-L0x2dc). The throws and the quake come 32 px out along the aim,
//! 1 + area big (the quake 4 ×), area being Field Coverage's, Captain Tarethiel's and, when its
//! per-use roll irandom(99) < 3r comes up, Violent Bash's (L0x25a-L0x27e, L0x29a, L0x2ae, L0x2bd).
//! Each of them carries Rogue Shield's projEffect[779]: its first hit rolls 3r % for a
//! Shield_Lancer_Shield_Slam_Rogue_Shield_obj dealing 30r % of its damage (ProjectileCollision17
//! L0xe6-L0xf6).
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Fall, Spawn};

const SWING: &str = "Projectile_Player_obj";
const QUAKE: &str = "Shield_Lancer_Shield_Slam_Groundquake_obj";
const CAPTAIN: &str = "Shield_Lancer_Shield_Slam_Captain_Tarethiel_obj";
const TEMPLAR: &str = "Shield_Lancer_Shield_Slam_Knights_Templar_obj";
const ROGUE: &str = "Shield_Lancer_Shield_Slam_Rogue_Shield_obj";
const FIELD: &str = "field_coverage";
const VIOLENT: &str = "violent_bash";
const GROUNDQUAKE: &str = "groundquake_bulwark";
const TARETHIEL: &str = "captain_tarethiel";
const KNIGHTS: &str = "knights_templar";
const ROGUE_SHIELD: &str = "rogue_shield";
const AREA: &str = "area_of_effect";
const SHARE: &str = "of_total_damage";
const PERCENT: f32 = 0.01;
const OUT: f32 = 32.;
const QUAKE_SCALE: f32 = 4.;
/// Captain Tarethiel's shield (Create_0, Step_0, Alarm_0): 7 px a frame, which S11 doubles, for its
/// 0.25 s returningTimer, then 0.125 slower a frame to a stop, where it forgets whom it hit and
/// homes back on the player 0.225 faster a frame up to its first speed.
const CAPTAIN_SPEED: f32 = 2. * 7.;
const CAPTAIN_TIMER: u32 = 15;
const CAPTAIN_SLOW: f32 = 0.125;
const CAPTAIN_SPEED_UP: f32 = 0.225;
/// Knights Templar's shield (Create_0): 4.5 px a frame, lobbed from the ground at zSpeed 4 under
/// gravity 0.225, so its first landing is some 190 px out; the bounces after it (Step_0) land
/// farther on still.
const TEMPLAR_SPEED: f32 = 4.5;
const TEMPLAR_FALL: Fall = Fall {
    height: 0.001,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.225,
};
/// Rogue Shield (Create_0): 64 px round the player at 12° a frame for its 2 s destroyTimer, from
/// its carrier's direction - 45° (ProjectileCollision17 L0xeb-L0xec). Orbit_Parent_obj's Step
/// forgets whom it hit as the unwrapped angle passes 360°, after its parent's hit check, so the
/// first clear comes 405° on and each lap hits the dummy once.
const ROGUE_ORBIT: Orbit = Orbit {
    radius: 64.,
    speed: 12.,
    turns: true,
    resets: true,
    late: true,
    at: -45.,
    ..Orbit::CIRCLE
};
const ROGUE_LIFE: u32 = 120;

#[derive(PartialEq)]
enum Slam {
    Captain,
    Templar,
    Quake,
    Swing,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let chance = tree.proc(VIOLENT, AREA).map_or(0., |(chance, _)| chance);
    slam(spawns, tree, Dice::of_cast(tree.cast).roll(chance))
}

/// The use, Violent Bash's roll having come up or not.
pub(super) fn slam(spawns: &[Spawn], tree: &Tree, violent: bool) -> Vec<Spawn> {
    let slam = if tree.learned(TARETHIEL) {
        Slam::Captain
    } else if tree.learned(KNIGHTS) {
        Slam::Templar
    } else if tree.learned(GROUNDQUAKE) {
        Slam::Quake
    } else {
        Slam::Swing
    };
    let bashed = (tree.proc(VIOLENT, AREA))
        .filter(|_| violent)
        .map_or(0., |(_, area)| area);
    let area = (tree.own(FIELD, AREA) + tree.own(TARETHIEL, AREA) + bashed) * PERCENT;
    let size = 1. + area;
    let procs: Vec<Proc> = rogue(tree).into_iter().collect();
    let made = (spawns.iter()).filter_map(|spawn| match spawn.object.as_str() {
        SWING => (slam == Slam::Swing).then(|| Spawn {
            scale: (size != 1.).then_some([size; 2]),
            procs: procs.clone(),
            ..spawn.clone()
        }),
        QUAKE => (slam == Slam::Quake).then(|| Spawn {
            scale: Some([QUAKE_SCALE * size; 2]),
            procs: procs.clone(),
            ..spawn.clone()
        }),
        _ => Some(spawn.clone()),
    });
    let thrown = match slam {
        Slam::Captain => Some(captain()),
        Slam::Templar => Some(templar()),
        _ => None,
    };
    let thrown = thrown.map(|shield| Spawn {
        scale: Some([size; 2]),
        procs: procs.clone(),
        ..shield
    });
    made.chain(thrown).collect()
}

/// Captain Tarethiel's flight out along the aim and back, as offsets from the player.
fn captain() -> Spawn {
    let (out, back) = boomerang();
    Spawn {
        object: CAPTAIN.into(),
        orbit: Some(Orbit::CIRCLE),
        life: Some(out.len() as u32),
        clears_at: Some(back),
        route: out.into_iter().map(|out| [out, 0.]).collect(),
        ..Spawn::default()
    }
}

/// The shield's distance out at each frame, and the frame it stops and turns back on; it goes on
/// until it is within a step of the player.
fn boomerang() -> (Vec<f32>, u32) {
    let (mut out, mut speed, mut timer) = (OUT, CAPTAIN_SPEED, CAPTAIN_TIMER);
    let mut path = vec![out];
    let mut back = None;
    loop {
        if back.is_none() {
            if timer > 0 {
                timer -= 1;
            } else {
                speed = (speed - CAPTAIN_SLOW).max(0.);
                back = (speed == 0.).then_some(path.len() as u32);
            }
            out += speed;
        } else {
            speed = (speed + CAPTAIN_SPEED_UP).min(CAPTAIN_SPEED);
            if out <= speed {
                break;
            }
            out -= speed;
        }
        path.push(out);
    }
    (path, back.unwrap_or(0))
}

fn templar() -> Spawn {
    Spawn {
        object: TEMPLAR.into(),
        aim: true,
        offset: OUT,
        speed: TEMPLAR_SPEED,
        fall: Some(TEMPLAR_FALL),
        ..Spawn::default()
    }
}

fn rogue(tree: &Tree) -> Option<Proc> {
    let (chance, share) = tree.proc(ROGUE_SHIELD, SHARE)?;
    Some(Proc {
        chance,
        spawn: Spawn {
            object: ROGUE.into(),
            along: true,
            orbit: Some(ROGUE_ORBIT),
            life: Some(ROGUE_LIFE),
            share: Some(share * PERCENT),
            ..Spawn::default()
        },
        pull: None,
        once: true,
    })
}

#[cfg(test)]
#[path = "shield_slam_parity_tests.rs"]
mod parity;
