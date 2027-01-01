//! Bard's Slaying Riffs: TalentsBard case 398 (Sep 16 exe) lobs Bard_Slaying_Riffs_Amplifier_obj
//! at the cursor (the data). Its landing makes the pulse, then salvos of Bard_Slaying_Riffs_obj
//! notes from 6 px below the Bard toward it until the next cast's amplifier lands on it and its
//! Destroy_0 explosion goes off. The 0, +10, -10 sweep moves on a note at a time. A volley holds
//! 1 + Echoing's + Symphony's notes; Bursting drops the volleys but Symphony's. Every object
//! holding [881] (pulse, explosion, notes) leaves Satanic Notes' note on the enemy it first hits;
//! a moving note's hit rolls Splitting Sound. S11 sends Multipicking's and Symphony's volleys and
//! notes out of the amplifier; Echoing fires every cast.
//! The amplifier stands the parity build's 43-frame recast, not the live build's; notes
//! out of the amplifier keep the exe's heading (the S11 sheet says only where they start), a
//! volley Multipicking or Symphony adds leaves it whole, Echoing's notes too, and Symphony's notes
//! take the fan's far end; Other_7's notes, the satanic pull, the bounces and Bursting's burst
//! children (0 damage) are left out; a split's two notes are one note dealing both.
use super::Tree;
use super::charge::BELOW;
use super::demonspawn::explosion;
use crate::skill_effects::{Dice, Proc};
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "slaying_riffs";
const MULTIPICKING: &str = "multipicking";
const SOUNDBARRIER: &str = "breaking_the_soundbarrier";
const SPLITTING: &str = "splitting_sound";
const BURSTING: &str = "bursting_sound";
const ECHOING: &str = "echoing_sound_wall";
const SATANIC: &str = "satanic_notes";
const SYMPHONY: &str = "symphony_of_destruction";
const PERCENT: f32 = 0.01;
/// Uses averaged: one for each place of the sweep a use starts at.
pub(super) const CASTS: u64 = 3;
/// Frames the lob flies (yy 12, zSpeed 5, gravity 0.75) before it lands.
pub(super) const LANDING: u32 = 15;
/// Amplifier Step_0: the first salvo 5 frames after the landing, then one every 6.
const FIRST_SALVO: u32 = 5;
const SALVO_EVERY: u32 = 6;
const SWEEP: [f32; 3] = [0., 10., -10.];
/// irandom(±3)° on each note.
const JITTER: f32 = 3.;
const FAN: f32 = 4.;
const SYMPHONY_FAN: f32 = 12.;
pub(super) const NOTE: &str = "Bard_Slaying_Riffs_obj";
/// px out from where a note starts, along its heading.
const OUT: f32 = 8.;
/// 6.5 × 1.25 px a frame for 0.8 s.
const NOTE_SPEED: f32 = 8.125;
const NOTE_LIFE: u32 = 48;
/// Splitting Sound's two notes, dealt by one.
const SPLITS: f32 = 2.;
pub(super) const SATANIC_NOTE: &str = "Bard_Slaying_Riffs_Satanic_Note_obj";
/// destroyTimer: 2 s on the enemy before it blows up.
const SATANIC_LIFE: u32 = 120;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    cast(spawns, tree, false, || {
        (dice.unit() * (2. * JITTER + 1.)).floor() - JITTER
    })
}

/// The use: the lob with Satanic Notes on what it makes, and its notes, each `jitter()`° off;
/// `aimed` sends the amplifier's notes at the dummy instead.
pub(super) fn cast(
    spawns: &[Spawn],
    tree: &Tree,
    aimed: bool,
    jitter: impl FnMut() -> f32,
) -> Vec<Spawn> {
    let Some(lob) = spawns.first() else {
        return Vec::new();
    };
    std::iter::once(satanic_on(lob, tree))
        .chain(notes(tree, lob, aimed, jitter))
        .collect()
}

/// Where the lob lands: LANDING frames along its heading from the player.
pub(super) fn landing(lob: &Spawn) -> [f32; 2] {
    let (sin, cos) = lob.heading.unwrap_or(0.).to_radians().sin_cos();
    let run = lob.speed * LANDING as f32;
    [cos * run, -sin * run]
}

/// The salvos the landed amplifier fires before the next cast's lands on it.
fn notes(tree: &Tree, lob: &Spawn, aimed: bool, mut jitter: impl FnMut() -> f32) -> Vec<Spawn> {
    let symphony = tree.own(SYMPHONY, "projectile_count") as u32;
    let echoes = tree.own(ECHOING, "projectile_count") as u32;
    let per_volley = 1 + echoes + symphony;
    // Bursting zeroes the volleys before Symphony adds its own.
    let bursting = tree.learned(BURSTING);
    let own = 1 + tree.own(MULTIPICKING, "projectile_count") as u32;
    let volleys = if bursting { 0 } else { own } + symphony;
    let salvos = volleys.min(
        stands(lob)
            .saturating_sub(FIRST_SALVO)
            .div_ceil(SALVO_EVERY),
    );
    let fan = if symphony > 0 { SYMPHONY_FAN } else { FAN };
    let land = landing(lob);
    let bard = point_direction([0., BELOW], land);
    let at_amp = if aimed {
        point_direction(land, [dummy(), 0.])
    } else {
        bard
    };
    let note = note(tree);
    // Each use starts the sweep at its cast's place, the three taken evenly; the
    // game's place is whatever the earlier casts left.
    let volley = (0..salvos).flat_map(|k| (0..per_volley).map(move |i| (k, i)));
    volley
        .zip(tree.cast..)
        .map(|((k, i), n)| {
            let from_amp = bursting || k > 0 || i > echoes;
            let (origin, toward) = if from_amp {
                (land, at_amp)
            } else {
                ([0., BELOW], bard)
            };
            let spread = fan * (i as f32 - (per_volley - 1) as f32 / 2.);
            let heading = toward + SWEEP[(n % 3) as usize] + spread + jitter();
            let (sin, cos) = heading.to_radians().sin_cos();
            let start = [origin[0] + cos * OUT, origin[1] - sin * OUT];
            Spawn {
                layout: vec![Placement {
                    frame: LANDING + FIRST_SALVO + SALVO_EVERY * k,
                    offset: start,
                }],
                heading: Some(heading),
                ..note.clone()
            }
        })
        .collect()
}

/// Frames the landed amplifier stands: until the next cast's lands on it.
fn stands(lob: &Spawn) -> u32 {
    let standing = lob.on_end.iter().find(|end| end.object == lob.object);
    standing.and_then(|end| end.life).unwrap_or(0)
}

/// Where the dummy stands along the aim.
fn dummy() -> f32 {
    skill_sim::skill(SKILL).map_or(160., |fx| fx.dummy)
}

/// A note, faster with Breaking the Soundbarrier, rolling Splitting Sound and Satanic Notes.
fn note(tree: &Tree) -> Spawn {
    let speed = NOTE_SPEED * (1. + tree.own(SOUNDBARRIER, "projectile_speed_pct") * PERCENT);
    let flies = Spawn {
        object: NOTE.into(),
        speed,
        life: Some(NOTE_LIFE),
        ends_on_contact: true,
        ..Spawn::default()
    };
    let split = tree.proc(SPLITTING, "").map(|(chance, _)| Proc {
        chance,
        spawn: Spawn {
            at_enemy: true,
            share: Some(SPLITS),
            ..flies.clone()
        },
        pull: None,
        once: true,
    });
    Spawn {
        procs: split.into_iter().chain(satanic(tree, 1.)).collect(),
        ..flies
    }
}

/// `spawn` with Satanic Notes' roll on every object of it that hits.
fn satanic_on(spawn: &Spawn, tree: &Tree) -> Spawn {
    let procs = if spawn.ability {
        Vec::new()
    } else {
        satanic(tree, spawn.share.unwrap_or(1.))
    };
    Spawn {
        procs,
        on_end: spawn
            .on_end
            .iter()
            .map(|end| satanic_on(end, tree))
            .collect(),
        ..spawn.clone()
    }
}

/// Case 881, on its object's first hit: a note on the enemy that blows up 2 s on with the hit's
/// damage, 1 + Satanic Notes' area % big.
fn satanic(tree: &Tree, share: f32) -> Vec<Proc> {
    if !tree.learned(SATANIC) {
        return Vec::new();
    }
    let size = 1. + tree.own(SATANIC, "area_of_effect") * PERCENT;
    let note = Spawn {
        object: SATANIC_NOTE.into(),
        at_enemy: true,
        ability: true,
        life: Some(SATANIC_LIFE),
        on_end: vec![Spawn {
            share: Some(share),
            ..explosion(size)
        }],
        ..Spawn::default()
    };
    vec![Proc {
        chance: 1.,
        spawn: note,
        pull: None,
        once: true,
    }]
}

#[cfg(test)]
#[path = "slaying_riffs_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "slaying_riffs_tests.rs"]
mod tests;
