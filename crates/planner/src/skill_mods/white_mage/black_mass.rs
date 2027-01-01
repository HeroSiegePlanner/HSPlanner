//! White Mage's Black Mass: TalentsWhiteMage#244 (Sep 16 exe) runs its loop once, or twice when
//! Eternal Corruption's 2r % comes up (L0x2a2-L0x2a3), and each run makes one of three things:
//! - Cult Bishops (L0x2d5-L0x2e1): one cultist from the player, twice as big (L0x2b9) and 1.3
//!   times as fast, walking the aim.
//! - Loyal Followers (L0x2e4-L0x2fa): a standing grid of floor(A/2) × floor(A/2) cultists
//!   floor(28 sk) × floor(44 sk) px apart, from the cursor point less 0.225 A and 0.125 A of those
//!   steps; Eternal Corruption multiplies A instead of running the loop again (L0x2b1-L0x2b3).
//! - Otherwise a controller on the cursor point (L0x300) with skillTimer 1 + 0.25 s × k, whose
//!   Step_0 (0x14b2bc3b0) lets out a wave every 16 frames: a row of floor(skillRadius / 48)
//!   cultists skillRadius / 2 - 48 i px across the aim, shifted 0, 24, 0, -24 px in turn, made
//!   128 px back along it (L0x14-L0x16, L0x22). With Protective Circle they stand 224 px out,
//!   360° / n apart, and walk in through the point (L0x1a-L0x1f); the node adds 0.25 px a rank
//!   to skillRadius (L0x2ab, × zpm1), which never adds a cultist.
//!
//! Each cultist faces one of GetDirection8's eighths and takes that sprite (Alarm_0). The Devil
//! Within's projEffect[683] rolls 3r % on each cultist hit for a White_Mage_Black_Mass_Blood_Ripple_obj
//! of floor(0.15r × the damage) on the enemy (ProjectileCollision14WhiteMage L0xf7-L0x104).
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{cursor, lengthdir, toward};
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "black_mass";
const GATHERING: &str = "dark_gathering";
const BLOATED: &str = "bloated_followers";
const MIGRATION: &str = "cults_migration";
const DEVIL: &str = "the_devil_within";
const CORRUPTION: &str = "eternal_corruption";
const CIRCLE: &str = "protective_circle";
const FOLLOWERS: &str = "loyal_followers_13";
const BISHOPS: &str = "cult_bishops";
const CULTIST: &str = "White_Mage_Black_Mass_Cultist_obj";
const RIPPLE: &str = "White_Mage_Black_Mass_Blood_Ripple_obj";
/// skillAmount 10 and skillRadius 400 (L0x284, L0x286).
const WAVES: f32 = 10.;
const RADIUS: f32 = 400.;
/// Controller Step_0 L0x8: px between the cultists of a row.
const SPACING: f32 = 48.;
/// L0xd-L0x10: each row's shift, by skillDivide.
const SHIFTS: [f32; 4] = [0., 24., 0., -24.];
/// skillTimer 1 puts the first wave on the controller's second Step, 0.25 s between waves; a
/// second controller starts 0.25 s later.
const FIRST_WAVE: u32 = 2;
const WAVE_EVERY: u32 = 16;
const AGAIN_AFTER: u32 = 15;
const ACROSS: f32 = 90.;
/// How far back along its walk each cultist is made, and Protective Circle's ring.
const BEHIND: f32 = 128.;
const RING: f32 = 224.;
const FULL_TURN: f32 = 360.;
/// Loyal Followers' grid steps and how many of them it starts back from the cursor point.
const GRID_STEP: [f32; 2] = [28., 44.];
const GRID_BACK: [f32; 2] = [0.225, 0.125];
const HALF: f32 = 0.5;
/// Cult Bishops' size and speed against a cultist's.
const BISHOP_SIZE: f32 = 2.;
const BISHOP_SPEED: f32 = 1.3;
/// The ripple: deadly 0.25 s, gone once White_Mage_Blood_Ripple_spr's 16 frames have played.
const RIPPLE_DEADLY: u32 = 15;
const RIPPLE_LIFE: u32 = 16;
/// GetDirection8's eighths from east, counter-clockwise, and the cultist sprite each takes.
const FACINGS: [&str; 8] = [
    ":Left",
    ":Up_Left",
    ":Up",
    ":Up_Left",
    ":Left",
    ":Down_Left",
    "",
    ":Down_Left",
];
const EIGHTH: f32 = 45.;
const PERCENT: f32 = 0.01;

/// What a cast rolls before its objects exist: Eternal Corruption's second run.
pub(super) struct Rolls {
    again: bool,
}

/// The cast's rolls, `roll` deciding Eternal Corruption's from its chance.
pub(super) fn rolls(tree: &Tree, mut roll: impl FnMut(f32) -> bool) -> Rolls {
    let again = tree
        .proc(CORRUPTION, "")
        .is_some_and(|(chance, _)| roll(chance));
    Rolls { again }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    cast(spawns, tree, &rolls(tree, |chance| dice.roll(chance)))
}

/// The cast's cultists: a bishop, a grid or a controller's waves for each run of its loop.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: &Rolls) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let mass = Mass::new(base, tree, rolls);
    let run = |k: u32| match (tree.learned(BISHOPS), tree.learned(FOLLOWERS)) {
        (true, _) => vec![mass.bishop()],
        (false, true) => vec![mass.grid()],
        (false, false) if tree.learned(CIRCLE) => mass.ring(k, tree),
        (false, false) => vec![mass.rows(k)],
    };
    (0..mass.runs).flat_map(run).collect()
}

struct Mass {
    cultist: Spawn,
    aim: f32,
    size: f32,
    amount: f32,
    runs: u32,
}

impl Mass {
    fn new(base: &Spawn, tree: &Tree, rolls: &Rolls) -> Self {
        let size = 1. + tree.own(BLOATED, "projectile_size") * PERCENT;
        let faster = 1. + tree.own(MIGRATION, "movement_speed") * PERCENT;
        let amount = WAVES + tree.own(GATHERING, "summon_max_amount");
        let runs = 1 + u32::from(rolls.again);
        let (amount, runs) = match tree.learned(FOLLOWERS) {
            true => (amount * runs as f32, 1),
            false => (amount, runs),
        };
        let cultist = Spawn {
            scale: Some([size; 2]),
            speed: base.speed * faster,
            procs: devil(tree).into_iter().collect(),
            ..base.clone()
        };
        Self {
            cultist,
            aim: toward([0.; 2], cursor(SKILL)),
            size,
            amount,
            runs,
        }
    }

    /// The cultist walking `heading`, its sprite and mask the eighth it faces.
    fn walking(&self, heading: f32) -> Spawn {
        let eighth = ((heading + EIGHTH / 2.).rem_euclid(FULL_TURN) / EIGHTH) as usize;
        Spawn {
            object: format!("{CULTIST}{}", FACINGS[eighth % FACINGS.len()]),
            heading: Some(heading),
            faces: Some(0.),
            ..self.cultist.clone()
        }
    }

    /// Cult Bishops' bishop, from the player.
    fn bishop(&self) -> Spawn {
        Spawn {
            target: false,
            scale: Some([BISHOP_SIZE * self.size; 2]),
            speed: self.cultist.speed * BISHOP_SPEED,
            ..self.walking(self.aim)
        }
    }

    /// Loyal Followers' standing grid round the cursor point.
    fn grid(&self) -> Spawn {
        let side = (self.amount * HALF).floor() as u32;
        let [step_x, step_y] = GRID_STEP.map(|step| (step * self.size).floor());
        let [back_x, back_y] = GRID_BACK.map(|back| back * self.amount);
        let place = |cell: u32| Placement {
            frame: self.cultist.frame,
            offset: [
                step_x * ((cell / side) as f32 - back_x),
                step_y * ((cell % side) as f32 - back_y),
            ],
        };
        Spawn {
            layout: (0..side * side).map(place).collect(),
            speed: 0.,
            ..self.walking(self.aim)
        }
    }

    /// The `k`-th controller's rows across the aim.
    fn rows(&self, k: u32) -> Spawn {
        let per_wave = (RADIUS / SPACING).floor() as u32;
        let back = lengthdir(BEHIND, self.aim);
        let row = |wave: u32| {
            let shift = SHIFTS[wave as usize % SHIFTS.len()];
            (0..per_wave).map(move |i| {
                let [x, y] = lengthdir(RADIUS / 2. - SPACING * i as f32 + shift, self.aim + ACROSS);
                Placement {
                    frame: self.wave(k, wave),
                    offset: [x - back[0], y - back[1]],
                }
            })
        };
        Spawn {
            layout: (0..self.waves()).flat_map(row).collect(),
            ..self.walking(self.aim)
        }
    }

    /// The `k`-th controller's ring under Protective Circle: each cultist walks in through the
    /// cursor point, every wave from the same spot.
    fn ring(&self, k: u32, tree: &Tree) -> Vec<Spawn> {
        let radius = RADIUS + tree.own(CIRCLE, "of_total_damage") * PERCENT;
        let count = (radius / SPACING).floor() as u32;
        let walker = |i: u32| {
            let heading = FULL_TURN / count as f32 * i as f32;
            let [x, y] = lengthdir(RING, heading);
            let place = |wave: u32| Placement {
                frame: self.wave(k, wave),
                offset: [-x, -y],
            };
            Spawn {
                layout: (0..self.waves()).map(place).collect(),
                ..self.walking(heading)
            }
        };
        (0..count).map(walker).collect()
    }

    fn waves(&self) -> u32 {
        self.amount.round() as u32
    }

    fn wave(&self, k: u32, wave: u32) -> u32 {
        FIRST_WAVE + AGAIN_AFTER * k + WAVE_EVERY * wave
    }
}

/// The Devil Within's ripple on the enemy a cultist hits.
fn devil(tree: &Tree) -> Option<Proc> {
    let (chance, share) = tree.proc(DEVIL, "of_total_damage")?;
    Some(Proc {
        chance,
        spawn: Spawn {
            object: RIPPLE.into(),
            at_enemy: true,
            deadly: Some(RIPPLE_DEADLY),
            life: Some(RIPPLE_LIFE),
            share: Some(share * PERCENT),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "black_mass_parity_tests.rs"]
mod parity;
