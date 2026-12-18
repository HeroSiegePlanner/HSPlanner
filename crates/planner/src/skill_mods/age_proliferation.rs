//! Illusionist's Age Proliferation: TalentsIllusionist#317 (Sep 16 exe 0x14671924c) lays an
//! Illusionist_Age_Proliferation_obj beam on the nearest enemy. Its Step_0 (0x14826c0fe) makes an
//! Illusionist_Age_Proliferation_Hitbox_obj pulse there 0.25 s in and then every hitTimer 0.35 s
//! × (1 − Centuries Within Seconds' 8r %), at least 0.2 s, while destroyTimer 2.5 s × (1 + Skill
//! Duration) lasts. Scorching Magic rolls 12r % a pulse for 2r fire balls 16 px round the target,
//! spread over a full turn (0x14826f37e); Additional Faith rolls 12.5r % a cast for a second beam;
//! Arcane Echo swaps the beam for two echoes at the player that shoot one every 3 s × (1 − 7.5r %)
//! for 5 s, each beam pulsing until the next.
//! Growing Old's growing pulses and Age Multiliferation's beams splitting the damage keep
//! each pulse one hit of the skill, as the engine counts them; the second beam draws only its pulses,
//! and the fire balls come with the pulse's hit, a few frames after the game makes them.
use super::Tree;
use super::demon_slayer::burst;
use super::jotunn::ability_last;
use crate::skill_effects::Proc;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "age_proliferation";
const CENTURIES: &str = "centuries_within_seconds";
const FAITH: &str = "additional_faith";
const SCORCHING: &str = "scorching_magic";
const ECHO: &str = "arcane_echo";
const PERCENT: f32 = 0.01;
const BEAM: &str = "Illusionist_Age_Proliferation_obj";
const PULSE: &str = "Illusionist_Age_Proliferation_Hitbox_obj";
const ECHO_OBJ: &str = "Illusionist_Age_Proliferation_Arcane_Echo_obj";
const BALL: &str = "Illusionist_Age_Proliferation_Fire_Ball_obj";
const BALLS: &str = "Illusionist_Age_Proliferation_Fire_Ball_obj:Burst";
/// 0x14671d55e: destroyTimer 2.5 s, the first pulse 0.25 s in, then a pulse every 0.35 s, at
/// least 0.2 s apart.
const BEAM_TIMER: f64 = 150.;
const FIRST: f32 = 15.;
const EVERY: f32 = 21.;
const EVERY_MIN: f32 = 12.;
/// The pulse's 8 frames at 15 fps.
const PULSE_LIFE: u32 = 32;
/// 0x14671c400: ageTimer 5 s, shootFrequency 3 s; two echoes since Season 11.
const ECHO_TIMER: f64 = 300.;
const SHOOT: f32 = 180.;
const ECHOES: usize = 2;
/// Fire_Ball Create_0: 10 px a frame, destroyTimer 1.25 s.
const BALL_OUT: f32 = 16.;
const BALL_SPEED: f32 = 10.;
const BALL_LIFE: u32 = 75;
const FULL_TURN: f32 = 360.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let cast = Cast::new(tree, [fx.dummy, 0.]);
    if tree.learned(ECHO) {
        cast.echoes()
    } else {
        cast.beams()
    }
}

/// One cast: the tree, the target, the frames between pulses and the Skill Duration as a share.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    target: [f32; 2],
    every: f32,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, target: [f32; 2]) -> Self {
        let faster = 1. - tree.own(CENTURIES, "faster_cast_rate") * PERCENT;
        Self {
            tree,
            target,
            every: (EVERY * faster).max(EVERY_MIN),
            stretch: f64::from(tree.stat("skill_duration") + tree.mods.duration_pct) / 100.,
        }
    }

    /// The cast's beam and, when Additional Faith's roll comes up, the second beam's pulses.
    fn beams(&self) -> Vec<Spawn> {
        let [beam, pulses] = self.beam(0., ability_last(BEAM_TIMER, self.stretch) as f32);
        let second = (self.tree.proc(FAITH, "")).map(|(chance, _)| Spawn {
            chance: Some(chance),
            ..pulses.clone()
        });
        [beam, pulses].into_iter().chain(second).collect()
    }

    /// The two echoes at the player and the beams they shoot, each pulsing until the next.
    fn echoes(&self) -> Vec<Spawn> {
        let shoot = SHOOT * (1. - self.tree.own(ECHO, "faster_cast_rate") * PERCENT);
        let age = ability_last(ECHO_TIMER, self.stretch);
        let until = shoot.min(ability_last(BEAM_TIMER, self.stretch) as f32);
        let echo = Spawn {
            object: ECHO_OBJ.into(),
            layout: vec![at(0., [0., 0.]); ECHOES],
            ability: true,
            life: Some(age),
            ..Spawn::default()
        };
        let starts = (0..).map(|j| FIRST + j as f32 * shoot);
        let beams = starts.take_while(|start| *start < age as f32);
        let shots: Vec<Spawn> = beams.flat_map(|start| self.beam(start, until)).collect();
        let twice = (0..ECHOES).flat_map(|_| shots.iter().cloned());
        std::iter::once(echo).chain(twice).collect()
    }

    /// A beam on the target from `start` and its pulses until it is `until` frames old.
    fn beam(&self, start: f32, until: f32) -> [Spawn; 2] {
        let ages = (0..).map(|k| FIRST + k as f32 * self.every);
        let pulses = ages.take_while(|age| *age <= until);
        let beam = Spawn {
            object: BEAM.into(),
            layout: vec![at(start, self.target)],
            ability: true,
            life: Some(until.round() as u32),
            ..Spawn::default()
        };
        let pulses = Spawn {
            object: PULSE.into(),
            layout: pulses.map(|age| at(start + age, self.target)).collect(),
            life: Some(PULSE_LIFE),
            procs: self.fire_balls().into_iter().collect(),
            ..Spawn::default()
        };
        [beam, pulses]
    }

    /// Scorching Magic's roll on a pulse: 2r fire balls out of the target, a full turn apart.
    fn fire_balls(&self) -> Option<Proc> {
        let (chance, count) = self.tree.proc(SCORCHING, "projectile_count")?;
        let count = count as u32;
        let ball = |i: u32| Spawn {
            object: BALL.into(),
            turn: Some(FULL_TURN * i as f32 / count as f32),
            offset: BALL_OUT,
            speed: BALL_SPEED,
            life: Some(BALL_LIFE),
            ..Spawn::default()
        };
        Some(Proc {
            chance,
            spawn: burst(BALLS, (0..count).map(ball).collect()),
            pull: None,
            once: false,
        })
    }
}

fn at(frame: f32, offset: [f32; 2]) -> Placement {
    Placement {
        frame: frame.round() as u32,
        offset,
    }
}

#[cfg(test)]
#[path = "age_proliferation_parity_tests.rs"]
mod parity;
