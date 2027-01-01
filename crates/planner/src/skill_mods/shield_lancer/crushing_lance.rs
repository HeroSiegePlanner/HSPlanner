//! Shield Lancer's Crushing Lance: the lance lands on frame 31 (TalentsShieldLancer case 296, Sep 16
//! exe 0x146697070), 0.75 × (1 + Devastating Impact's area, and Dormant Javelin's on every third
//! use) big (L0x1c2, L0x1db, L0x1e0-L0x1e6, L0x207); the AOE and Magnetized Glaive's pulses take
//! its scale. Magnetized Glaive keeps it pulsing a Shield_Lancer_Crushing_Lance_Magnetized_obj
//! 0.1 s after landing and then every 0.5 s × (1 + its 25r %) for 2.5 s × the same (5 pulses).
//! Seismic Perforation sends 3r chains of 3r Shield_Lancer_Crushing_Lance_Seismic_obj from the cast
//! direction + 360/N i, the first 48 px out and each next 60 px on (the lance's Step_0 L0x73-L0x79
//! and the node's Step_0, 0x149e971c0); they run straight, the node's turn starting from dir 0
//! and dirAmount 0 (Create_0), which the lance never sets.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_motion::Trail;
use crate::skill_sim::{self, Fall, Grow, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "crushing_lance";
const LANCE: &str = "Shield_Lancer_Crushing_Lance_obj";
const AOE: &str = "Shield_Lancer_Crushing_Lance_AOE_obj";
const MAGNET: &str = "Shield_Lancer_Crushing_Lance_Magnetized_obj";
const SEISMIC: &str = "Shield_Lancer_Crushing_Lance_Seismic_obj";
pub(super) const JAVELIN: &str = "Shield_Lancer_Lance_Throw_obj";
const MAGNETIZED: &str = "magnetized_glaive";
const PERFORATION: &str = "seismic_perforation";
const DEVASTATING: &str = "devastating_impact";
const DORMANT: &str = "dormant_javelin";
const TWO_FOR_ONE: &str = "two_for_one";
const QUAKE: &str = "scorching_quake";
const MARKED: &str = "marked_for_javelinstrike";
/// playerEffect counts the uses and gives every third Dormant Javelin's area (L0x1e0-L0x1e6).
pub(in crate::skill_mods) const CASTS: u64 = 3;
/// Two for One's projEffect[761] and Scorching Quake's cast roll: irandom(99) < 4r.
const ROLL_PER_RANK: f32 = 0.04;
/// The frame the landing makes the AOE on: the fall (300 px at gravity 0.625) ends on frame 31.
const LAND: u32 = 32;
const FIRST_PULSE: u32 = 6;
const PULSE_EVERY: f32 = 30.;
const PULSE_FOR: f32 = 150.;
const PULSES: u32 = 5;
const PER_RANK: u32 = 3;
const FIRST_NODE: f32 = 48.;
const NODE_STEP: f32 = 60.;
/// shockwaveCascadeTimer: a node shows and hits 0.135 s after it's made.
const SHOWS: u32 = 8;
/// A node makes the next once its image_index reaches 3 (30 fps sprite).
const NEXT: u32 = SHOWS + 6;
const DOWN: f32 = -90.;
/// Shield_Lancer_Lance_Throw_obj (Create_0): 8 px a frame, thrown from 18 px up at 2 px a frame
/// under gravity 0.175, 0.2 wide growing 0.1 a frame to 1 (Step_0), hitting from Alarm_0's frame.
pub(super) const JAVELIN_SPEED: f32 = 8.;
const JAVELIN_FALL: Fall = Fall {
    height: 18.,
    height_step: 0.,
    z_speed: 2.,
    gravity: 0.175,
};
const JAVELIN_SCALE: f32 = 0.2;
const JAVELIN_GROWTH: f32 = 0.1;
const JAVELIN_FROM: u32 = 2;
const PERCENT: f32 = 0.01;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let quakes = Dice::of_cast(tree.cast).roll(roll(tree, QUAKE));
    cast(spawns, tree, quakes)
}

/// The use, Scorching Quake's cast roll having come up or not: its AOE then echoes once, as the
/// roll adds a pulse (L0x1f3-L0x1f5) that the AOE's Other_7 spends replaying itself with its hit
/// list cleared.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, quakes: bool) -> Vec<Spawn> {
    let longer = 1. + tree.own(MAGNETIZED, "skill_duration") * PERCENT;
    let magnetized = tree.learned(MAGNETIZED);
    let stays = if magnetized {
        (PULSE_FOR * longer) as u32
    } else {
        1
    };
    let chains = tree.mods.rank(PERFORATION) * PER_RANK;
    let size = 1. + area(tree) * PERCENT;
    spawns
        .iter()
        .flat_map(|spawn| match spawn.object.as_str() {
            MAGNET => (magnetized.then(|| Spawn {
                scale: sized(spawn.scale, size),
                ..pulses(spawn, longer)
            }))
            .into_iter()
            .collect(),
            SEISMIC => seismic(spawn, chains),
            LANCE => vec![lance(spawn, tree, size, stays, quakes)],
            _ => vec![spawn.clone()],
        })
        .collect()
}

fn area(tree: &Tree) -> f32 {
    let third = tree.learned(DORMANT) && (tree.cast + 1).is_multiple_of(CASTS);
    let dormant = if third {
        tree.own(DORMANT, "area_of_effect")
    } else {
        0.
    };
    tree.own(DEVASTATING, "area_of_effect") + dormant
}

fn roll(tree: &Tree, node: &str) -> f32 {
    tree.mods.rank(node) as f32 * ROLL_PER_RANK
}

fn sized(scale: Option<[f32; 2]>, size: f32) -> Option<[f32; 2]> {
    scale.map(|scale| scale.map(|side| side * size))
}

/// The falling lance and what its landing makes. Two for One rolls there and drops a second lance
/// on instance_nth_nearest(2), the dummy (n stops at the one enemy), within 240 px; it takes the
/// lance's scale, pulses and projEffects but not [761], Magnetized Glaive's duration nor Seismic
/// Perforation (the lance's Step_0 L0x44-L0x57).
fn lance(spawn: &Spawn, tree: &Tree, size: f32, stays: u32, quakes: bool) -> Spawn {
    let ends = |stays: u32| -> Vec<Spawn> {
        (spawn.on_end.iter())
            .map(|end| match end.object.as_str() {
                LANCE => Spawn {
                    life: Some(stays),
                    scale: sized(end.scale, size),
                    ..end.clone()
                },
                AOE => aoe(end, tree, size, quakes),
                _ => end.clone(),
            })
            .collect()
    };
    let mut on_end = ends(stays);
    let chance = roll(tree, TWO_FOR_ONE);
    if chance > 0. {
        on_end.push(Spawn {
            chance: Some(chance),
            heading: Some(DOWN),
            offset: TARGET_ABOVE,
            scale: sized(spawn.scale, size),
            on_end: ends(1),
            ..spawn.clone()
        });
    }
    Spawn {
        scale: sized(spawn.scale, size),
        on_end,
        ..spawn.clone()
    }
}

/// The landing's AOE: Marked for Javelinstrike's projEffect[770] throws a javelin from it at the
/// enemy on each of its hits (ProjectileCollision17 L0x84-L0x92), the pulses not carrying [770].
fn aoe(end: &Spawn, tree: &Tree, size: f32, quakes: bool) -> Spawn {
    let life = end.life.unwrap_or(0);
    let share = tree.own(MARKED, "of_total_damage") * PERCENT;
    let procs = (share > 0.).then(|| Proc {
        chance: 1.,
        spawn: Spawn {
            share: Some(share),
            ..javelin(JAVELIN_SPEED)
        },
        pull: None,
        once: false,
    });
    Spawn {
        scale: sized(end.scale, size),
        life: Some(if quakes { 2 * life } else { life }),
        clears_at: quakes.then_some(life),
        procs: procs.into_iter().collect(),
        ..end.clone()
    }
}

fn pulses(spawn: &Spawn, longer: f32) -> Spawn {
    let every = PULSE_EVERY * longer;
    Spawn {
        layout: (0..PULSES)
            .map(|k| Placement {
                frame: LAND + FIRST_PULSE + (every * k as f32) as u32,
                offset: [0., 0.],
            })
            .collect(),
        ..spawn.clone()
    }
}

/// A Shield_Lancer_Lance_Throw_obj thrown at the enemy `speed` px a frame.
pub(super) fn javelin(speed: f32) -> Spawn {
    Spawn {
        object: JAVELIN.into(),
        aim: true,
        speed,
        fall: Some(JAVELIN_FALL),
        scale: Some([JAVELIN_SCALE; 2]),
        grow: Some(Grow {
            step: JAVELIN_GROWTH,
            max: Some(1.),
            ..Grow::default()
        }),
        active_from: Some(JAVELIN_FROM),
        ..Spawn::default()
    }
}

/// Each chain's first node, 48 px out along its direction, then each node making the next 60 px
/// on as its image_index reaches 3, so that the chains hold a few nodes at a time.
fn seismic(spawn: &Spawn, chains: u32) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let cast = TARGET_ABOVE.atan2(dummy).to_degrees();
    (0..chains)
        .map(|i| {
            let heading = cast + 360. * i as f32 / chains as f32;
            let (sin, cos) = heading.to_radians().sin_cos();
            Spawn {
                layout: vec![Placement {
                    frame: LAND + SHOWS,
                    offset: [cos * FIRST_NODE, -sin * FIRST_NODE],
                }],
                ..node(spawn, heading, chains)
            }
        })
        .collect()
}

/// A node of a chain `left` nodes long from it on: the lance sets its direction, never its
/// image_angle (L0x7b).
pub(in crate::skill_mods) fn node(spawn: &Spawn, heading: f32, left: u32) -> Spawn {
    let next = (left > 1).then(|| {
        Box::new(Trail {
            every: u32::MAX,
            first: NEXT - 1,
            gap: 0.,
            spawn: Spawn {
                layout: Vec::new(),
                along: true,
                offset: NODE_STEP,
                ..node(spawn, heading, left - 1)
            },
            next: None,
        })
    });
    Spawn {
        heading: Some(heading),
        faces: Some(0.),
        trail: next,
        ..spawn.clone()
    }
}

#[cfg(test)]
#[path = "crushing_lance_parity_tests.rs"]
mod parity;
