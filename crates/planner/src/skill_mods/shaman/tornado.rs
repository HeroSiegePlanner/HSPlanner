//! Shaman's Tornado: TalentsShaman case 222 (Sep 16 exe 0x14654e1f0) makes RESP(1 + Sudden Winds'
//! r when its roll comes up + Orbital Winds' r) tornadoes (L0x20e-L0x221), the i-th turned off_i
//! from the aim, off cycling 0, +15, −15 as Rock Fragments', or 360 i / n with Orbital Winds
//! (L0x247-L0x24a); Afterflow's roll repeats the volley (L0x244). alarm[1] = 1 + 0.125 s × (i + n
//! × volley) sets each at the player's (x, y + 6) (L0x25a, Alarm_1). Cyclone Radius' 10r %,
//! Splitting Cyclone's 25r % and Absolute Tempest's 25r % add to its scale (L0x209, L0x22b,
//! L0x230, L0x236). Orbital Winds' tornadoes stop (Alarm_1 hands deltaSpeed to orbitSpeed) and
//! circle the player from 32 px out, 4.75° and 1.25 px further a Step, the first Step before it
//! shows (Create_0, Step_0).
//! Storm Growth makes Shaman_Tornado_Growth_obj instead (L0x224-L0x228) at the cursor's distance
//! along its turn (L0x238, tupm[6]), still, ticking every 0.25 s for 2.5 s and adding Storm
//! Growth's 10r % to its scale every 0.25 s (Create_0, Step_0). Its Destroy_0 sends Storm Growth's 4r Shaman_Tornado_obj 10 px out, 360 / 4r°
//! apart from its turn, at half its scale, one singleHitPackId between them. Splitting Cyclone's
//! [679] splits a tornado that hits into two halves that keep its hit map and ends it (PC13
//! L0x122-L0x13c), so a Storm Growth tornado bursts on its first hit. Absolute Tempest makes
//! Shaman_Tornado_Tempest_obj instead (L0x22e-L0x231): it flies as a tornado, never orbits (its
//! Step_0 has no orbit) and carries off what it catches.
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "tornado";
const SUDDEN: &str = "sudden_winds";
const AFTERFLOW: &str = "afterflow";
const RADIUS: &str = "cyclone_radius";
const ORBITAL: &str = "orbital_winds";
const GROWTH: &str = "storm_growth";
const SPLITTING: &str = "splitting_cyclone";
const TEMPEST: &str = "absolute_tempest";
const SIZE: &str = "projectile_size";
const COUNT: &str = "projectile_count";
const TURN_STEP: f32 = 15.;
const TURN_WRAP: f32 = -15.;
const FIRST: f32 = 1.;
const STAGGER: f32 = 7.5;
const HELD_DOWN: f32 = 6.;
const FULL_TURN: f32 = 360.;
const ORBIT_OUT: f32 = 32.;
const ORBIT_WIDENS: f32 = 1.25;
const STORM: &str = "Shaman_Tornado_Growth_obj";
const STORM_TICK: f32 = 15.;
const STORM_LIFE: u32 = 150;
const BURST_OUT: f32 = 10.;
const BURST_SCALE: f32 = 0.5;
const TEMPEST_OBJ: &str = "Shaman_Tornado_Tempest_obj";
const PERCENT: f32 = 0.01;

/// A cast's rolls: Sudden Winds' extra tornadoes and Afterflow's second volley.
#[derive(Clone, Copy, Default)]
pub(super) struct Rolls {
    pub sudden: bool,
    pub after: bool,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut comes_up =
        |node: &str| (tree.proc(node, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let sudden = comes_up(SUDDEN);
    let after = comes_up(AFTERFLOW);
    rolled(spawns, tree, Rolls { sudden, after })
}

/// The cast with `rolls`.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, rolls: Rolls) -> Vec<Spawn> {
    let Some(tornado) = spawns.first() else {
        return Vec::new();
    };
    let extra = match tree.proc(SUDDEN, COUNT) {
        Some((_, more)) if rolls.sudden => more.round().max(0.) as u32,
        _ => 0,
    };
    let count = 1 + extra + tree.own(ORBITAL, COUNT).round().max(0.) as u32;
    let cast = Cast::of(tornado, tree);
    let mut made = Vec::new();
    for volley in 0..1 + u32::from(rolls.after) {
        let mut turn = 0_f32;
        for i in 0..count {
            let nth = volley * count + i;
            let frame = (FIRST + STAGGER * nth as f32) as u32;
            let turned = if cast.orbits {
                FULL_TURN * i as f32 / count as f32
            } else {
                turn
            };
            made.push(cast.made(frame, turned, nth));
            turn = if turn > 0. {
                TURN_WRAP
            } else {
                turn + TURN_STEP
            };
        }
    }
    made
}

#[derive(Clone, Copy)]
enum Kind {
    Tornado,
    Growth,
    Tempest,
}

struct Cast<'a> {
    tornado: &'a Spawn,
    kind: Kind,
    scale: f32,
    orbits: bool,
    /// The cursor's distance: the dummy's.
    cursor: f32,
    /// Storm Growth's scale added each tick and its burst's tornadoes.
    growth: f32,
    burst: u32,
    splits: bool,
}

impl<'a> Cast<'a> {
    fn of(tornado: &'a Spawn, tree: &Tree) -> Self {
        let kind = if tree.learned(TEMPEST) {
            Kind::Tempest
        } else if tree.learned(GROWTH) {
            Kind::Growth
        } else {
            Kind::Tornado
        };
        let size = [RADIUS, SPLITTING, TEMPEST].map(|node| tree.own(node, SIZE));
        Self {
            tornado,
            kind,
            scale: 1. + size.iter().sum::<f32>() * PERCENT,
            orbits: tree.learned(ORBITAL),
            cursor: skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy),
            growth: tree.own(GROWTH, SIZE) * PERCENT,
            burst: tree.own(GROWTH, COUNT).round().max(0.) as u32,
            splits: tree.learned(SPLITTING),
        }
    }

    /// The `nth` tornado of the cast, made at `frame` and turned `turn` from the aim.
    fn made(&self, frame: u32, turn: f32, nth: u32) -> Spawn {
        let flying = Spawn {
            layout: vec![Placement {
                frame,
                offset: [0., HELD_DOWN],
            }],
            heading: Some(turn),
            scale: Some([self.scale; 2]),
            ..self.tornado.clone()
        };
        match self.kind {
            Kind::Growth => self.storm(flying, turn, nth),
            Kind::Tempest => Spawn {
                object: TEMPEST_OBJ.into(),
                ..flying
            },
            Kind::Tornado if self.orbits => Spawn {
                speed: 0.,
                accel: None,
                orbit: Some(Orbit {
                    radius: ORBIT_OUT + ORBIT_WIDENS,
                    speed: self.tornado.speed,
                    spread: ORBIT_WIDENS,
                    ..Orbit::CIRCLE
                }),
                ..flying
            },
            Kind::Tornado => flying,
        }
    }

    /// Storm Growth's tornado: still at the cursor's distance, ticking and growing, bursting
    /// into its ring when it ends.
    fn storm(&self, flying: Spawn, turn: f32, nth: u32) -> Spawn {
        let (sin, cos) = turn.to_radians().sin_cos();
        let frame = flying.layout.first().map_or(0, |place| place.frame);
        Spawn {
            object: STORM.into(),
            layout: vec![Placement {
                frame,
                offset: [cos * self.cursor, -sin * self.cursor],
            }],
            speed: 0.,
            accel: None,
            life: Some(STORM_LIFE),
            tick: STORM_TICK,
            grow: Some(Grow {
                step: self.growth,
                every: STORM_TICK as u32,
                ..Grow::default()
            }),
            ends_on_contact: self.splits,
            on_end: self.ring(turn, nth),
            ..flying
        }
    }

    /// The burst: tornadoes 10 px out round the storm's turn, one hit between them.
    fn ring(&self, turn: f32, nth: u32) -> Vec<Spawn> {
        (0..self.burst)
            .map(|j| Spawn {
                layout: Vec::new(),
                heading: Some(turn + FULL_TURN * j as f32 / self.burst as f32),
                offset: BURST_OUT,
                scale: None,
                of_scale: Some(BURST_SCALE),
                pack: Some(nth + 1),
                ..self.tornado.clone()
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tornado_parity_tests.rs"]
mod parity;
