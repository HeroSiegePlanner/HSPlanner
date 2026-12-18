//! Bard's Sacrilegious Symphony: TalentsBard case 402 (Sep 16 exe) makes the loader. Its three
//! channel notes (the data) swing out and back until their lob home sets it active (frame 107);
//! until then its salvos throw five notes in random directions. Then it pulses at once, or every
//! 0.1 s for Encore's echoes, each pulse sending Destruction's waves on along the aim. Symphony
//! of Anxiety speeds the swing, so fewer salvos go out. Spiraling to Insanity destroys the loader
//! for a spiral of notes swinging out and back through the player, each hitting on its own (S11).
//! The channel notes' lob home and Destruction's knock-up (symphonyOfAgony) are left
//! out; a pulse hits with its mask, not as its drawn ring grows out.
use super::Tree;
use crate::skill_effects::{Dice, Orbit};
use crate::skill_orbit::Spiral;
use crate::skill_sim::{Placement, Spawn};

const ANXIETY: &str = "symphony_of_anxiety";
const ENCORE: &str = "sacrilegious_encore";
const DESTRUCTION: &str = "symphony_of_destruction";
const SPIRALING: &str = "spiraling_to_insanity";
const PERCENT: f32 = 0.01;
/// Loader Alarm_0 (alarm[0] = 1) makes the orbiting notes a frame into the use.
const ALARM: u32 = 1;
/// Frames a channel note lobs home before it sets the loader's activate.
const LOB: u32 = 18;
/// A swing's frames at most, past any pace Anxiety gives.
const LONGEST_SWING: u32 = 600;
/// riffTimer, 0.33 s = 19.8 frames: a salvo on the 20th step and every 20th after.
const FIRST_SALVO: u32 = 19;
const SALVO_EVERY: usize = 20;
const SALVO: usize = 5;
/// irandom(360): 361 directions, 0° twice.
pub(super) const DIRECTIONS: u32 = 361;
pub(super) const NOTE: &str = "Bard_Slaying_Riffs_obj";
/// px out from the player along its direction.
const OUT: f32 = 8.;
/// Bard_Slaying_Riffs_obj Create_0: 6 px a frame for 0.8 s.
const NOTE_SPEED: f32 = 6.;
const NOTE_LIFE: u32 = 48;
/// echoTimer, 0.1 s.
const ECHO_EVERY: u32 = 6;
/// waveTimer, 0.5 s, and the waves Destruction sets.
const WAVE_EVERY: u32 = 30;
const WAVES: u32 = 5;
/// px a wave moves on for each of the pulse's scale: Bard_Slaying_Riffs_Pulse_spr's reach.
const WAVE_STEP: f32 = 112.;
const INSANITY: &str = "Bard_Sacrilegious_Symphony_Note_Insanity_obj";
/// destroyTimer, 3 s.
const INSANITY_LIFE: u32 = 180;
/// The i-th note's radius: 8 + 16 i.
const INSANITY_RADIUS: f32 = 8.;
const INSANITY_STEP: f32 = 16.;
const INSANITY_SWING: Spiral = Spiral {
    high: 160.,
    low: -160.,
    out: 3.,
    back: 20.,
    grow: 0.05,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    cast(spawns, tree, 0., || {
        (dice.unit() * DIRECTIONS as f32).floor()
    })
}

/// The use: with Spiraling its spiral turned `turn`°, else the channel, its salvos with each
/// note `direction()`° out, and the pulses.
pub(super) fn cast(
    spawns: &[Spawn],
    tree: &Tree,
    turn: f32,
    direction: impl FnMut() -> f32,
) -> Vec<Spawn> {
    let pace = 1. + tree.own(ANXIETY, "rapid_activation_chance") * PERCENT;
    let [channel, pulse] = spawns else {
        return spawns.to_vec();
    };
    if tree.learned(SPIRALING) {
        return spiral(channel, tree, pace, turn);
    }
    let channel = swung(channel, pace);
    let active = ALARM + channel.life.unwrap_or(0) + LOB - 1;
    std::iter::once(channel)
        .chain(salvos(active, direction))
        .chain(pulses(pulse, tree, active))
        .collect()
}

/// `spiral` at Anxiety's `pace` (activationTime).
fn paced(spiral: Spiral, pace: f32) -> Spiral {
    Spiral {
        out: spiral.out * pace,
        back: spiral.back * pace,
        ..spiral
    }
}

/// The channel's notes at Anxiety's pace, living until they are back past their low.
fn swung(channel: &Spawn, pace: f32) -> Spawn {
    let Some((orbit, spiral)) = channel.orbit.and_then(|o| Some((o, o.spiral?))) else {
        return channel.clone();
    };
    let spiral = paced(spiral, pace);
    let back = (1..LONGEST_SWING).find(|&age| {
        let at = spiral.at(orbit.radius, age);
        at.widens && at.radius < 0.
    });
    Spawn {
        life: back.or(channel.life),
        orbit: Some(Orbit {
            spiral: Some(spiral),
            ..orbit
        }),
        ..channel.clone()
    }
}

/// The loader's salvos before it is active: five notes each, 8 px out along their direction.
fn salvos(active: u32, mut direction: impl FnMut() -> f32) -> Vec<Spawn> {
    let frames = (FIRST_SALVO..=active).step_by(SALVO_EVERY);
    let notes = frames.flat_map(|frame| std::iter::repeat_n(frame, SALVO));
    notes
        .map(|frame| {
            let heading = direction();
            let (sin, cos) = heading.to_radians().sin_cos();
            Spawn {
                object: NOTE.into(),
                layout: vec![Placement {
                    frame,
                    offset: [cos * OUT, -sin * OUT],
                }],
                heading: Some(heading),
                speed: NOTE_SPEED,
                life: Some(NOTE_LIFE),
                ends_on_contact: true,
                ..Spawn::default()
            }
        })
        .collect()
}

/// Once active: one pulse at once, or Encore's echoes every 0.1 s, at the loader's scale, each
/// sending Destruction's waves on along the aim every 0.5 s.
fn pulses(pulse: &Spawn, tree: &Tree, active: u32) -> Vec<Spawn> {
    let echoes = tree.own(ENCORE, "projectile_count") as u32;
    let frames: Vec<u32> = match echoes {
        0 => vec![active + 1],
        _ => (1..=echoes).map(|k| active + ECHO_EVERY * k).collect(),
    };
    let size = 1. + tree.stat("area_of_effect") * PERCENT + tree.mods.size_bonus;
    let scale = pulse.scale.unwrap_or([1.; 2]).map(|s| s * size);
    let waves = if tree.learned(DESTRUCTION) { WAVES } else { 0 };
    let step = WAVE_STEP * scale[0];
    let layout = frames
        .iter()
        .flat_map(|&frame| {
            (0..=waves).map(move |j| Placement {
                frame: frame + WAVE_EVERY * j,
                offset: [step * j as f32, 0.],
            })
        })
        .collect();
    vec![Spawn {
        layout,
        scale: Some(scale),
        ..pulse.clone()
    }]
}

/// Spiraling to Insanity: the loader gone, 10 + 5 a rank notes swinging out and back through the
/// player, the i-th 8 + 16 i px out at 360 i / n° + `turn`, each forgetting its hits every 360 px
/// it widens.
fn spiral(channel: &Spawn, tree: &Tree, pace: f32, turn: f32) -> Vec<Spawn> {
    let Some(orbit) = channel.orbit else {
        return Vec::new();
    };
    let count = tree.own(SPIRALING, "projectile_count") as u32;
    let swing = paced(INSANITY_SWING, pace);
    (0..count)
        .map(|i| Spawn {
            object: INSANITY.into(),
            frame: ALARM,
            life: Some(INSANITY_LIFE),
            orbit: Some(Orbit {
                radius: INSANITY_RADIUS + INSANITY_STEP * i as f32,
                count: 1,
                at: 360. * i as f32 / count as f32 + turn,
                clears: true,
                late: true,
                spiral: Some(swing),
                ..orbit
            }),
            ..Spawn::default()
        })
        .collect()
}

#[cfg(test)]
#[path = "sacrilegious_symphony_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "sacrilegious_symphony_tests.rs"]
mod tests;
