//! Bard's Progenies of the Great Cataclysm: TalentsBard case 406 (Sep 16 exe) puts the amplifier
//! on the cursor for 20 s. Its first salvo goes out on its 6th Step, then one every second: 5 +
//! Black Metal's notes from the amplifier at the dummy, which instance_nth_nearest keeps finding.
//! Crushing halves the salvo into chains of shockwaves 112 px out, Overheated may leave a row of
//! small burning amplifiers on each throw, Increasing's small amplifiers land round it and pulse,
//! Tripping Cord ties it to the player, and Orbital circles it round the player with shorter
//! salvos. Black Metal adds its value (2 a rank), and Overheated rolls its second value (the
//! tooltip's trails, 2 % a rank) as the chance (amplifier Step L0x5c reads projEffect[887][1]).
//! The amplifier's drop, the small amplifiers chasing an orbiting one, the burning
//! row's ±3° wobble and Electric Soundwaves' chains are left out.
use super::Tree;
use crate::skill_effects::{Dice, Orbit};
use crate::skill_homing::point_direction;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "progenies_of_the_great_cataclysm";
const BLACK_METAL: &str = "black_metals_reach";
const LONGER_CORD: &str = "longer_cord";
const OVERHEATED: &str = "overheated_amplifier";
const INCREASING: &str = "increasing_sound_levels";
const CRUSHING: &str = "crushing_sound_levels";
const ORBITAL: &str = "orbital_soundwaves";
const TRIPPING: &str = "tripping_electric_cord";
const PERCENT: f32 = 0.01;
/// destroyTimer 20 s, amplifierRange and the notes a salvo throws before Black Metal's one a rank.
const LIFE: f32 = 1200.;
const RANGE: f32 = 400.;
const NOTES: u32 = 5;
/// amplifierTimer 0.1 s: the first salvo on the 6th Step, then one every amplifierFrequency, 1 s,
/// or Orbital's shorter one, 0.1 s at least.
const FIRST_SALVO: u32 = 5;
const FREQUENCY: f32 = 60.;
const SHORTEST: f32 = 6.;
/// Orbital turns the amplifier 4 × (1 + its spin) degrees a Step, floor(range / 2) px out.
const ORBIT_SPEED: f32 = 4.;
/// Crushing's Bard_Progenies_Shockwave_obj 112 px toward the dummy and its 5 waves 84 px and 9
/// frames on, each living as long as its sprite's 14 frames at 24 fps.
const SHOCKWAVE: &str = "Bard_Progenies_Shockwave_obj";
const SHOCK_OUT: f32 = 112.;
const SHOCK_STEP: f32 = 84.;
const SHOCK_WAIT: u32 = 9;
const SHOCK_WAVES: u32 = 5;
const PULSE_LIFE: u32 = 35;
/// Overheated's Bard_Progenies_Overheated_obj 48 px out at irandom(360) and its 10 waves 48 px and
/// 6 frames on; each grows 0.1 a Step from 0.1 to 1, hits every 0.5 s for 2.5 s and shrinks 0.1 a
/// Step once it fades.
pub(super) const BURNING: &str = "Bard_Progenies_Overheated_obj";
const HEAT_OUT: f32 = 48.;
const HEAT_WAIT: u32 = 6;
const HEAT_WAVES: u32 = 10;
const HEAT_LIFE: u32 = 150;
const HEAT_TICK: f32 = 30.;
const HEAT_SCALE: f32 = 0.1;
const HEAT_FADE: u32 = 10;
/// irandom(360): 361 directions, 0° twice.
pub(super) const DIRECTIONS: u32 = 361;
/// Increasing's small amplifiers range × 0.33 out at 360 i / n° once the amplifier lands (yy 200
/// falling 0.5 a Step more each Step: the 28th), each pulsing a Bard_Sonar_Pulse_obj of its own
/// scale on its 6th Step and every amplifierFrequency after, while the amplifier lives.
const SMALL: &str = "Bard_Progenies_Amplifier_Small_obj";
const PULSE: &str = "Bard_Sonar_Pulse_obj";
const LANDS: u32 = 27;
const SMALL_OUT: f32 = 0.33;
/// Tripping Cord's Bard_Progenies_Tripping_Electric_Cord_obj, made by Alarm_1 (frame 1), runs from
/// the amplifier to 6 px above the player, its 39 px sprite stretched over the gap, and forgets
/// its hits every 0.5 s × (1 − its %): never from rank 4 on.
const CORD: &str = "Bard_Progenies_Tripping_Electric_Cord_obj";
const CORD_FRAME: u32 = 1;
const CORD_LENGTH: f32 = 39.;
const PLAYER_TOP: f32 = 6.;
const CORD_TICK: f32 = 30.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let mut dice = Dice::of_cast(tree.cast);
    cast(spawns, tree, fx.dummy, || {
        (dice.unit() * DIRECTIONS as f32).floor()
    })
}

/// The use with the dummy `dummy` px out and each burning row `direction()`° out.
pub(super) fn cast(
    spawns: &[Spawn],
    tree: &Tree,
    dummy: f32,
    mut direction: impl FnMut() -> f32,
) -> Vec<Spawn> {
    let [amp, note] = spawns else {
        return spawns.to_vec();
    };
    let at = Amplifier::of(tree, dummy);
    let salvos: Vec<Spawn> = at
        .salvos()
        .flat_map(|frame| at.salvo(tree, note, frame, &mut direction))
        .collect();
    std::iter::once(at.placed(amp))
        .chain(salvos)
        .chain(at.small(tree))
        .chain(at.cord(tree))
        .collect()
}

/// The amplifier of one use: where the dummy is, where it stands and how often it fires.
struct Amplifier {
    dummy: [f32; 2],
    cursor: [f32; 2],
    life: u32,
    range: f32,
    frequency: u32,
    orbit: Option<Orbit>,
}

impl Amplifier {
    fn of(tree: &Tree, dummy: f32) -> Self {
        let range = RANGE * (1. + tree.own(LONGER_CORD, "skill_range") * PERCENT);
        let shorter = 1. - tree.own(ORBITAL, "faster_cast_rate") * PERCENT;
        let spin = 1. + tree.own(ORBITAL, "spin_speed") * PERCENT;
        let orbit = tree.learned(ORBITAL).then_some(Orbit {
            radius: (range * 0.5).floor(),
            speed: ORBIT_SPEED * spin,
            ..Orbit::CIRCLE
        });
        Amplifier {
            dummy: [dummy, 0.],
            cursor: [dummy, -TARGET_ABOVE],
            life: (LIFE * (1. + tree.mods.duration_pct * PERCENT)).round() as u32,
            range,
            frequency: (FREQUENCY * shorter).max(SHORTEST).round() as u32,
            orbit,
        }
    }

    /// Where it stands after the Step of `frame`: on the cursor, or turned round the player.
    fn at(&self, frame: u32) -> [f32; 2] {
        match self.orbit {
            Some(orbit) => along([0.; 2], orbit.speed * (frame + 1) as f32, orbit.radius),
            None => self.cursor,
        }
    }

    fn placed(&self, amp: &Spawn) -> Spawn {
        let placed = match self.orbit {
            Some(orbit) => Spawn {
                target: false,
                layout: Vec::new(),
                orbit: Some(orbit),
                ..amp.clone()
            },
            None => amp.clone(),
        };
        Spawn {
            life: Some(self.life),
            ..placed
        }
    }

    fn salvos(&self) -> impl Iterator<Item = u32> {
        (FIRST_SALVO..self.life).step_by(self.frequency as usize)
    }

    /// One salvo's throws: its notes, or Crushing's chains, each after Overheated's roll.
    fn salvo(
        &self,
        tree: &Tree,
        note: &Spawn,
        frame: u32,
        direction: &mut impl FnMut() -> f32,
    ) -> Vec<Spawn> {
        let notes = NOTES + tree.own(BLACK_METAL, "max_targets") as u32;
        let crushing = tree.learned(CRUSHING);
        let throws = if crushing { notes / 2 } else { notes };
        let from = self.at(frame);
        let aim = point_direction(from, self.dummy);
        let odds = tree
            .proc(OVERHEATED, "trail_count")
            .map(|(_, odds)| odds * PERCENT);
        let share = tree
            .proc(OVERHEATED, "of_total_damage")
            .map(|(_, share)| share * PERCENT);
        let rows = (odds.zip(share).into_iter()).flat_map(|heat| (0..throws).map(move |_| heat));
        let rows: Vec<Spawn> = rows
            .map(|(chance, share)| burning(from, frame, direction(), chance, share))
            .collect();
        let thrown = match crushing {
            true => shockwaves(from, frame, aim, throws),
            false => notes_at(note, from, frame, aim, throws),
        };
        rows.into_iter().chain(std::iter::once(thrown)).collect()
    }

    /// Increasing's small amplifiers where the amplifier lands, and their pulses.
    fn small(&self, tree: &Tree) -> Vec<Spawn> {
        let count = tree.own(INCREASING, "summon_max_amount") as u32;
        let landed = self.at(LANDS);
        let pulses: Vec<u32> = (LANDS + FIRST_SALVO..self.life)
            .step_by(self.frequency as usize)
            .collect();
        (0..count)
            .flat_map(|i| {
                let turn = 360. * i as f32 / count as f32;
                let at = along(landed, turn, self.range * SMALL_OUT);
                let amp = Spawn {
                    object: SMALL.into(),
                    ability: true,
                    layout: vec![Placement {
                        frame: LANDS,
                        offset: at,
                    }],
                    life: Some(self.life - LANDS),
                    ..Spawn::default()
                };
                let pulse = Spawn {
                    object: PULSE.into(),
                    layout: (pulses.iter())
                        .map(|&frame| Placement { frame, offset: at })
                        .collect(),
                    scale: Some([1.; 2]),
                    life: Some(PULSE_LIFE),
                    ..Spawn::default()
                };
                [amp, pulse]
            })
            .collect()
    }

    /// Tripping Cord from the amplifier to the player's top: on the cursor, or turning with it.
    fn cord(&self, tree: &Tree) -> Option<Spawn> {
        if !tree.learned(TRIPPING) {
            return None;
        }
        let tick = CORD_TICK * (1. - tree.own(TRIPPING, "faster_cast_rate") * PERCENT);
        let top = [0., -PLAYER_TOP];
        let from = self.at(CORD_FRAME);
        let length = (top[0] - from[0]).hypot(top[1] - from[1]);
        let cord = Spawn {
            object: CORD.into(),
            scale: Some([length / CORD_LENGTH, 1.]),
            life: Some(self.life - CORD_FRAME),
            tick,
            ..Spawn::default()
        };
        Some(match self.orbit {
            // Turning with the amplifier it points at the player's feet, not 6 px up.
            Some(orbit) => Spawn {
                frame: CORD_FRAME,
                orbit: Some(Orbit {
                    at: orbit.speed,
                    turns: true,
                    face: 180.,
                    ..orbit
                }),
                ..cord
            },
            None => Spawn {
                layout: vec![Placement {
                    frame: CORD_FRAME,
                    offset: from,
                }],
                faces: Some(point_direction(from, top)),
                ..cord
            },
        })
    }
}

/// `distance` px from `from` along `turn`°.
fn along(from: [f32; 2], turn: f32, distance: f32) -> [f32; 2] {
    let (sin, cos) = turn.to_radians().sin_cos();
    [from[0] + cos * distance, from[1] - sin * distance]
}

/// A salvo's `count` notes leaving `from` along `aim` at `frame`.
fn notes_at(note: &Spawn, from: [f32; 2], frame: u32, aim: f32, count: u32) -> Spawn {
    Spawn {
        layout: (0..count)
            .map(|_| Placement {
                frame,
                offset: from,
            })
            .collect(),
        heading: Some(aim),
        ..note.clone()
    }
}

/// Crushing's `count` chains of shockwaves from `from` along `aim`.
fn shockwaves(from: [f32; 2], frame: u32, aim: f32, count: u32) -> Spawn {
    let waves = (0..count).flat_map(|_| 0..=SHOCK_WAVES).map(|k| Placement {
        frame: frame + SHOCK_WAIT * k,
        offset: along(from, aim, SHOCK_OUT + SHOCK_STEP * k as f32),
    });
    Spawn {
        object: SHOCKWAVE.into(),
        layout: waves.collect(),
        life: Some(PULSE_LIFE),
        ..Spawn::default()
    }
}

/// Overheated's row of burning amplifiers from `from` along `turn`°, made with `chance` and
/// dealing `share` of the hit.
pub(super) fn burning(from: [f32; 2], frame: u32, turn: f32, chance: f32, share: f32) -> Spawn {
    let row = (0..=HEAT_WAVES).map(|k| Placement {
        frame: frame + HEAT_WAIT * k,
        offset: along(from, turn, HEAT_OUT * (k + 1) as f32),
    });
    Spawn {
        object: BURNING.into(),
        chance: Some(chance),
        layout: row.collect(),
        share: Some(share),
        scale: Some([HEAT_SCALE; 2]),
        grow: Some(Grow {
            step: HEAT_SCALE,
            max: Some(1.),
            ..Grow::default()
        }),
        life: Some(HEAT_LIFE),
        fade: HEAT_FADE,
        shrink: HEAT_SCALE,
        tick: HEAT_TICK,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "progenies_of_the_great_cataclysm_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "progenies_of_the_great_cataclysm_tests.rs"]
mod tests;
