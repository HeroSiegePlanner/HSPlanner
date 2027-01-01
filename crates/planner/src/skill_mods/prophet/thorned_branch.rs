//! Prophet's Thorned Branch (Sep 16 exe): TalentsProphet case 421 throws n = 1 + Branched
//! Multitude's 2 + r Prophet_Branch_obj 15° apart from 12 px in front at 3.75 px a frame,
//! spinning 12° a frame down to 2°, forgetting whom it hit every 360° of spin.
//! Thorned Splinters rolls 4r % once a cast (L0x1b7): each branch of the cast then bursts as it
//! lands into 7 Prophet_Branch_Splinter_obj 51.43° apart at 12 px a frame for 0.8 s, one
//! singleHitPackId between them, at (1 + 0.3r) of the hit (Destroy_0 L0xf-L0x22). Falling
//! Branches drops a Prophet_Thorned_Branch_Falling_Branch_obj each time a branch is over 64 px
//! past its last drop, at (1 + 0.5r) and scale 1 + 0.2r (Step_0 L0xf-L0x19); it falls
//! 200 + irandom(200) px at roomSpd² px a frame² and, landed, makes a Hitbox_obj with the
//! 290 × 82 px mask turned to its irandom(360) direction (Create_0, Step_0 L0x10-L0x20). Growth of
//! Death's 12r % roll on a hit of any of these makes a Prophet_Thorned_Branch_Growth_obj on the
//! enemy whose first Step makes such a hitbox at (1 + 0.65r) of that hit
//! (ProjectileCollision24Prophet L0x194-L0x1a3). The growth's own hitbox inherits the roll, so in
//! the game growths chain; the preview makes one, as from rank 3 the chain's expected damage has
//! no bound. The fall is stood in for by 300 px, the directions by steps of 137.5° over the casts.
use crate::skill_centre::Drift;
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_motion::Trail;
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Fall, Spawn};

pub(super) const CASTS: u64 = 8;

const MULTITUDE: &str = "branched_multitude";
const SPLINTERS: &str = "thorned_splinters";
const GROWTH: &str = "growth_of_death";
const FALLING: &str = "falling_branches";
const DAMAGE: &str = "poison_skill_damage";
const AREA: &str = "area_of_effect";
const SPLINTER: &str = "Prophet_Branch_Splinter_obj";
const FALLING_BRANCH: &str = "Prophet_Thorned_Branch_Falling_Branch_obj";
const GROWTH_OBJECT: &str = "Prophet_Thorned_Branch_Growth_obj";
const HITBOX: &str = "Hitbox_obj";
const PERCENT: f32 = 0.01;
const FAN: f32 = 15.;
const FULL_TURN: f32 = 360.;
const SPLINTER_COUNT: u32 = 7;
const SPLINTER_SPEED: f32 = 12.;
const SPLINTER_LIFE: u32 = 48;
const FALL_GAP: f32 = 64.;
const FALL_HEIGHT: f32 = 300.;
const FALL_GRAVITY: f32 = 1.;
const FALL_TURN: f32 = 137.5;
/// Hitbox_obj Create_0 and Alarm_0: deadly from its third frame, gone after its fifth.
const HITBOX_FROM: u32 = 3;
const HITBOX_LIFE: u32 = 5;
/// The growth makes its hitbox in its first Step.
const GROWTH_LIFE: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let splinters = tree
        .proc(SPLINTERS, DAMAGE)
        .is_some_and(|(chance, _)| Dice::of_cast(tree.cast).roll(chance));
    thrown(spawns, tree, splinters)
}

/// The cast's branches, each bursting into splinters as it lands when `splinters`.
pub(super) fn thrown(spawns: &[Spawn], tree: &Tree, splinters: bool) -> Vec<Spawn> {
    let [branch] = spawns else {
        return spawns.to_vec();
    };
    let Some(
        orbit @ Orbit {
            drift: Some(drift), ..
        },
    ) = branch.orbit
    else {
        return spawns.to_vec();
    };
    let n = 1 + tree.own(MULTITUDE, "projectile_count").round().max(0.) as u32;
    let every = (FALL_GAP / drift.step[0]).floor() as u32 + 1;
    let life = branch.life.unwrap_or(0);
    let thrown = |k: u32| {
        let heading = FAN * (k as f32 - (n as f32 - 1.) / 2.);
        let slot = tree.cast * u64::from(n) + u64::from(k);
        Spawn {
            orbit: Some(Orbit {
                drift: Some(Drift {
                    from: lengthdir(drift.from[0], heading),
                    step: lengthdir(drift.step[0], heading),
                }),
                ..orbit
            }),
            procs: growth(tree, 1.).into_iter().collect(),
            trail: drops(tree, life, every, slot),
            on_end: if splinters {
                burst(tree, k)
            } else {
                Vec::new()
            },
            ..branch.clone()
        }
    };
    (0..n).map(thrown).collect()
}

/// Thorned Splinters' burst where branch `k` lands: one hit between its splinters.
fn burst(tree: &Tree, k: u32) -> Vec<Spawn> {
    let share = 1. + tree.proc(SPLINTERS, DAMAGE).map_or(0., |(_, d)| d) * PERCENT;
    let splinter = |i: u32| Spawn {
        object: SPLINTER.into(),
        heading: Some(FULL_TURN * i as f32 / SPLINTER_COUNT as f32),
        speed: SPLINTER_SPEED,
        life: Some(SPLINTER_LIFE),
        pack: Some(k),
        share: Some(share),
        procs: growth(tree, share).into_iter().collect(),
        ..Spawn::default()
    };
    (0..SPLINTER_COUNT).map(splinter).collect()
}

/// Falling Branches' drops of a branch living `life` frames, one every `every` moves, the
/// directions of the `slot`-th branch of the turn.
fn drops(tree: &Tree, life: u32, every: u32, slot: u64) -> Option<Box<Trail>> {
    if !tree.learned(FALLING) {
        return None;
    }
    let share = 1. + tree.own(FALLING, DAMAGE) * PERCENT;
    let size = 1. + tree.own(FALLING, AREA) * PERCENT;
    let moves: Vec<u32> = (1..).map(|d| d * every).take_while(|&m| m < life).collect();
    let first = slot * moves.len() as u64;
    moves.iter().enumerate().rev().fold(None, |next, (d, &at)| {
        let turned = FALL_TURN * (first + d as u64) as f32 % FULL_TURN;
        Some(Box::new(Trail {
            every: life,
            first: at,
            gap: 0.,
            spawn: falling(hitbox(tree, turned, share, size)),
            next,
        }))
    })
}

fn falling(lands: Spawn) -> Spawn {
    Spawn {
        object: FALLING_BRANCH.into(),
        ability: true,
        fall: Some(Fall {
            height: FALL_HEIGHT,
            gravity: FALL_GRAVITY,
            ..Fall::default()
        }),
        on_end: vec![lands],
        ..Spawn::default()
    }
}

/// A Hitbox_obj turned `turned`° at `size` dealing `share`, rolling Growth of Death.
fn hitbox(tree: &Tree, turned: f32, share: f32, size: f32) -> Spawn {
    Spawn {
        procs: growth(tree, share).into_iter().collect(),
        ..strike(turned, share, size)
    }
}

fn strike(turned: f32, share: f32, size: f32) -> Spawn {
    Spawn {
        object: HITBOX.into(),
        faces: Some(turned),
        scale: Some([size; 2]),
        active_from: Some(HITBOX_FROM),
        life: Some(HITBOX_LIFE),
        share: Some(share),
        ..Spawn::default()
    }
}

/// Growth of Death's roll on a hit dealing `share`: a growth on the enemy, turned to it.
fn growth(tree: &Tree, share: f32) -> Option<Proc> {
    let (chance, damage) = tree.proc(GROWTH, DAMAGE)?;
    let spawn = Spawn {
        object: GROWTH_OBJECT.into(),
        at_enemy: true,
        ability: true,
        life: Some(GROWTH_LIFE),
        on_end: vec![strike(0., share * (1. + damage * PERCENT), 1.)],
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "thorned_branch_parity_tests.rs"]
mod parity;
