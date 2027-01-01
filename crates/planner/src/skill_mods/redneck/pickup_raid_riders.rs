//! Pickup Raid's motorcycles and planes (Sep 16 exe).
//! - A motorcycle falls from 180 px behind the player 45° off the aim (L0x249) and, from its
//!   landing, fires 1 + Billy Little Bob's r Redneck_Buckshot_obj every 31 frames, 4° apart at the
//!   nearest enemy within 500 px of its bounding box (Step L0x2b-L0x47): 8 px a frame for 39
//!   frames through every enemy, then an Explosion_Item_obj (Destroy_0).
//! - A plane flies in from 280 px behind the player (L0x269) and every 31 frames drops 1 +
//!   Moonshine Miles' r bombs on the nearest enemy within 160 px of its bounding box, else under
//!   itself (Step L0x1a-L0x36). A bomb, a Player_Ability_Parent_obj, hits only through the
//!   Explosion_Item_obj and Redneck_Fire_obj its landing makes.
//! - A plane's body hits what it flies over: the damage parent reads no height. When its life
//!   ends it spins down at gravity 0.05 and crashes into an Explosion_Item_obj of 3 × the hit
//!   (Step L0x4b-L0x55). Suicide Squad stops it within 8 px of the cursor and drops it at 0.25
//!   from 10 frames later (Step L0x5-L0x9, Alarm_10).
use super::{CURSOR, ENDS, Kit, LANDS, Raid, blast, fan, path, placed};
use crate::skill_homing::point_direction;
use crate::skill_mods::retiarius_net::{landing, thrown};
use crate::skill_scale::Grow;
use crate::skill_sim::{DUMMY_RADIUS, Fall, Spawn};
use std::iter::once;

const MOTORCYCLE: &str = "Redneck_Pickup_Motorcycle_obj";
const PLANE: &str = "Redneck_Pickup_Plane_obj";
const BUCKSHOT: &str = "Redneck_Buckshot_obj";
const BOMB: &str = "Redneck_Plane_Bomb_obj";
const FIRE: &str = "Redneck_Fire_obj";
const RIDER_START: [f32; 2] = [-127.279_22, 127.279_22];
const PLANE_START: f32 = -280.;
const SALVO: u32 = 31;
const BUCKSHOT_FAN: f32 = 4.;
const BUCKSHOT_REACH: f32 = 500.;
const BUCKSHOT_SPEED: f32 = 8.;
const BUCKSHOT_LIFE: u32 = 39;
/// Bounding boxes round x and y: left, top, right, bottom.
const RIDER_BOX: [f32; 4] = [-51., -34., 51., 34.];
const PLANE_BOX: [f32; 4] = [-50., -62., 55., 53.];
const BOMB_REACH: f32 = 160.;
const BOMB_ALARM: u32 = 10;
const BOMB_FALL: Fall = Fall {
    height: 10.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.35,
};
const FIRE_SIZE: f32 = 0.1;
const FIRE_GROWTH: f32 = 0.075;
const FIRE_FROM: u32 = 2;
const FIRE_LIFE: u32 = 120;
const FIRE_FADE: u32 = 14;
const FIRE_TICK: f32 = 36.;
const FLIES_AT: f32 = 160.;
const SPINS_DOWN: f32 = 0.05;
const DROPPED: f32 = 0.25;
const HOVERS: u32 = 10;
const CRASH_SHARE: f32 = 3.;

/// The motorcycle in `lane`: its fall, landing, ride and salvos.
pub(super) fn motorcycle(kit: &Kit, raid: &Raid, lane: f32) -> Vec<Spawn> {
    let start = [RIDER_START[0], RIDER_START[1] + lane];
    let stop = raid
        .stop(path(start, LANDS, raid.top))
        .map(|(frame, _)| frame);
    let ride = Spawn {
        on_end: raid.wreck(false),
        ..kit.driving(MOTORCYCLE, start, LANDS, raid.top, stop)
    };
    let shots = raid.buckshots;
    let salvo = move |(frame, at): (u32, [f32; 2])| {
        let aim = if gap(at, RIDER_BOX) <= BUCKSHOT_REACH {
            point_direction(at, CURSOR)
        } else {
            0.
        };
        (0..shots).map(move |i| buckshot(frame, at, aim + fan(i, shots, BUCKSHOT_FAN)))
    };
    let salvos = path(start, LANDS, raid.top)
        .take_while(|&(frame, _)| frame < stop.map_or(ENDS, |frame| frame + 1))
        .step_by(SALVO as usize)
        .flat_map(salvo);
    [kit.fallen(MOTORCYCLE, start), ride, kit.landed(start)]
        .into_iter()
        .chain(salvos)
        .collect()
}

/// The plane in `lane`: its flight, bombs and crash.
pub(super) fn plane(kit: &Kit, raid: &Raid, lane: f32) -> Vec<Spawn> {
    let start = [PLANE_START, lane];
    let stop = raid.stop(path(start, 0, raid.top));
    let crash = once(blast(1., CRASH_SHARE)).chain(raid.wreck(false));
    let flown = kit.driving(PLANE, start, 0, raid.top, stop.map(|(frame, _)| frame));
    let flights = match stop {
        Some((frame, at)) => vec![
            flown,
            Spawn {
                object: PLANE.into(),
                ability: true,
                layout: placed(frame + 1, at),
                life: Some(HOVERS + falls(DROPPED)),
                on_end: crash.collect(),
                ..Spawn::default()
            },
        ],
        None => vec![Spawn {
            fade: falls(SPINS_DOWN),
            shrink: 0.,
            on_end: crash.collect(),
            ..flown
        }],
    };
    let ends = stop.map_or(ENDS, |(frame, _)| frame + HOVERS);
    let spots: Vec<[f32; 2]> = path(start, 0, raid.top)
        .take((ends + BOMB_ALARM) as usize)
        .map(|(frame, at)| match stop {
            Some((stopped, there)) if frame >= stopped => there,
            _ => at,
        })
        .collect();
    let bombs = (0..ends).step_by(SALVO as usize).flat_map(|frame| {
        let at = spots[frame as usize];
        let target = if gap(at, PLANE_BOX) <= BOMB_REACH {
            CURSOR
        } else {
            at
        };
        let from = spots[(frame + BOMB_ALARM) as usize];
        (0..raid.bombs).map(move |_| Spawn {
            frame: frame + BOMB_ALARM,
            ..thrown(&bomb(), from, target)
        })
    });
    flights.into_iter().chain(bombs).collect()
}

fn buckshot(frame: u32, at: [f32; 2], heading: f32) -> Spawn {
    Spawn {
        object: BUCKSHOT.into(),
        layout: placed(frame, at),
        heading: Some(heading),
        speed: BUCKSHOT_SPEED,
        life: Some(BUCKSHOT_LIFE),
        on_end: vec![blast(1., 1.)],
        ..Spawn::default()
    }
}

fn bomb() -> Spawn {
    Spawn {
        object: BOMB.into(),
        ability: true,
        fall: Some(BOMB_FALL),
        on_end: vec![blast(1., 1.), fire()],
        ..Spawn::default()
    }
}

/// Redneck_Fire_obj as its Create leaves it: 0.1 big growing to 1, 2 s, a tick every 0.6 s.
fn fire() -> Spawn {
    Spawn {
        object: FIRE.into(),
        scale: Some([FIRE_SIZE; 2]),
        grow: Some(Grow {
            step: FIRE_GROWTH,
            max: Some(1.),
            ..Grow::default()
        }),
        active_from: Some(FIRE_FROM),
        life: Some(FIRE_LIFE),
        fade: FIRE_FADE,
        shrink: FIRE_GROWTH,
        tick: FIRE_TICK,
        ..Spawn::default()
    }
}

/// Frames a plane flying at 160 px takes to fall at `gravity`.
fn falls(gravity: f32) -> u32 {
    let fall = Fall {
        height: FLIES_AT,
        height_step: 0.,
        z_speed: 0.,
        gravity,
    };
    landing(fall, 1)
}

/// GameMaker's distance_to_object from a vehicle at `at` with box `bounds` to the dummy's box.
fn gap(at: [f32; 2], [left, top, right, bottom]: [f32; 4]) -> f32 {
    let reach = DUMMY_RADIUS as f32;
    let apart = |low: f32, high: f32, centre: f32| {
        (low - centre - reach).max(centre - reach - high).max(0.)
    };
    let across = apart(at[0] + left, at[0] + right, CURSOR[0]);
    across.hypot(apart(at[1] + top, at[1] + bottom, CURSOR[1]))
}
