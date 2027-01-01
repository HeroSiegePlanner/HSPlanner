//! Nomad's Sand Vortex: TalentsNomad case 82 (Sep 16 exe) makes 1 + [p11 10] Sand_Vortex_obj
//! (4254) at the cursor, the first on it and the rest on two rings round it (L0x355-L0x362). Each
//! grows from 0.1 by 0.05 a Step to vortexSize, hits every tick_frequency while destroyTimer lasts
//! and fades out 0.05 alpha a Step, still hitting; with Cycloning Kraken its Step_0 sends
//! Orbiting_Tornado_obj that circle it and hit once.
use super::sand_carver::{VORTEX, VORTEX_FADE, VORTEX_FROM, VORTEX_GROW, VORTEX_SHRINK};
use super::sand_tremors::{TORNADO, TORNADO_TIMER};
use crate::skill_effects::{Drift, Orbit};
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::damage_life;
use crate::skill_sim::{self, Grow, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "sand_vortex";
const DESERT_MASS: &str = "desert_mass";
const LASTING: &str = "lasting_whirlpool";
const SUNKEN: &str = "sunken_field";
const ACCELERATED: &str = "accelerated_sand";
const KRAKEN: &str = "cycloning_kraken";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// L0x310-L0x311: destroyTimer 4 s and tick_frequency 0.33 s; L0x369 keeps the tick at 0.1 s at
/// least.
const TIMER: f64 = 240.;
const TICK: f32 = 19.8;
const TICK_FLOOR: f32 = 6.;
/// L0x33a: Accelerated Sand cuts destroyTimer to 0.33 of it.
const ACCELERATED_TIMER: f64 = 0.33;
/// L0x335: Sunken Field's vortices are 0.4 big before the area nodes.
const SUNKEN_SIZE: f32 = 0.4;
/// L0x358-L0x35e: vortex i up to OUTER stands RING_OUT × vortexSize out, 360 (i − 1) / (n − 1)°
/// round the cursor, the later ones RING_IN × vortexSize out, 360 (i − 6) / (n − 6)°.
const RING_OUT: f32 = 300.;
const RING_IN: f32 = 150.;
const OUTER: u32 = 5;
/// Sand_Vortex_obj Step_0 L0x18-L0x2d: a tornado the Step its timer runs out, 0.25 s in and then
/// 1 s × (1 − cycloningKrakenFreq) apart for as long as the vortex is there, its fade included;
/// vortexSize + 1 big, it circles the vortex from 8 px out, widening 0.75 px and turning 4° a Step,
/// and deals the vortex's damage × (1 + cycloningKraken).
const KRAKEN_FIRST: u32 = 15;
const KRAKEN_EVERY: f64 = 60.;
const TORNADO_RADIUS: f32 = 8.;
const TORNADO_SPREAD: f32 = 0.75;
const TORNADO_SPEED: f32 = 4.;
/// Made in its vortex's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;
/// The vortex and its tornadoes fade 0.05 alpha a Step from Alarm_10 on; the Step that takes it
/// to 0 destroys them before they can hit.
const FADING: u32 = VORTEX_FADE - 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let field = Field::of(tree);
    let cursor = [fx.dummy, -TARGET_ABOVE];
    let places: Vec<[f32; 2]> = (0..field.count).map(|i| field.place(i)).collect();
    let kraken = if field.kraken > 0. { &places[..] } else { &[] };
    let tornadoes = kraken.iter().map(|&at| field.tornadoes(cursor, at));
    std::iter::once(field.vortices(&places))
        .chain(tornadoes)
        .collect()
}

/// What a cast's nodes make of its vortices.
struct Field {
    size: f32,
    tick: f32,
    life: u32,
    count: u32,
    kraken: f32,
    every: usize,
    stretch: f64,
}

impl Field {
    fn of(tree: &Tree) -> Self {
        let own = |node, key| tree.own(node, key) * PERCENT;
        let share = |node, key| f64::from(tree.own(node, key)) / 100.;
        let sunken = if tree.learned(SUNKEN) {
            SUNKEN_SIZE
        } else {
            1.
        };
        let area = own(DESERT_MASS, "area_of_effect") + own(ACCELERATED, "area_of_effect");
        let cut = if tree.learned(ACCELERATED) {
            ACCELERATED_TIMER
        } else {
            1.
        };
        let timer = TIMER * cut * (1. + share(LASTING, "skill_duration"));
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        let every = KRAKEN_EVERY - KRAKEN_EVERY * share(KRAKEN, "faster_cast_rate");
        Self {
            size: sunken * (1. + area),
            tick: (TICK * (1. - own(ACCELERATED, "faster_cast_rate"))).max(TICK_FLOOR),
            life: damage_life(timer, stretch),
            count: 1 + tree.own(SUNKEN, "projectile_count") as u32,
            kraken: own(KRAKEN, "arcane_skill_damage"),
            every: every.ceil().max(1.) as usize,
            stretch,
        }
    }

    /// Where vortex `i` stands from the cursor.
    fn place(&self, i: u32) -> [f32; 2] {
        if i == 0 {
            return [0.; 2];
        }
        let (out, first) = if i > OUTER {
            (RING_IN, OUTER + 1)
        } else {
            (RING_OUT, 1)
        };
        let angle = FULL_TURN * (i - first) as f32 / (self.count - first) as f32;
        let (sin, cos) = angle.to_radians().sin_cos();
        let reach = out * self.size;
        [reach * cos, -reach * sin]
    }

    /// The cast's vortices, at `places` from the cursor.
    fn vortices(&self, places: &[[f32; 2]]) -> Spawn {
        let at = |&offset: &[f32; 2]| Placement { frame: 0, offset };
        Spawn {
            object: VORTEX.into(),
            target: true,
            layout: places.iter().map(at).collect(),
            scale: Some([VORTEX_FROM; 2]),
            grow: Some(Grow {
                step: VORTEX_GROW,
                max: Some(self.size),
                ..Grow::default()
            }),
            tick: self.tick,
            life: Some(self.life - FADE_DELAY),
            fade: FADING,
            shrink: VORTEX_SHRINK,
            ..Spawn::default()
        }
    }

    /// Cycloning Kraken's tornadoes of the vortex `at` from the cursor, circling it.
    fn tornadoes(&self, cursor: [f32; 2], at: [f32; 2]) -> Spawn {
        let last = self.life + FADING;
        let sends = (KRAKEN_FIRST..=last).step_by(self.every);
        Spawn {
            object: TORNADO.into(),
            target: true,
            layout: sends.map(|frame| Placement { frame, offset: at }).collect(),
            scale: Some([self.size + 1.; 2]),
            orbit: Some(Orbit {
                radius: TORNADO_RADIUS,
                speed: TORNADO_SPEED,
                spread: TORNADO_SPREAD,
                drift: Some(Drift {
                    from: [cursor[0] + at[0], cursor[1] + at[1]],
                    step: [0.; 2],
                }),
                ..Orbit::CIRCLE
            }),
            active_from: Some(STEP_MADE),
            life: Some(damage_life(TORNADO_TIMER, self.stretch) - STEP_MADE - FADE_DELAY),
            fade: FADING,
            share: Some(1. + self.kraken),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "sand_vortex_parity_tests.rs"]
mod parity_tests;
