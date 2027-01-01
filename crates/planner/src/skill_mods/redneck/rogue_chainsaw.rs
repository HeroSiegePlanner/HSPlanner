//! Redneck's Rogue Chainsaw (Sep 16 exe, TalentsRedneck case 108): each Redneck_Rogue_Chainsaw_obj
//! is thrown toward a point along its way (L0x442-L0x443) at the distance over 27.5 frames
//! (Alarm_0), so it lands about 14 px short. Its Step runs on landing, then not again through an
//! 8-frame hop (Step_0 L0x5-L0xd). On the ground and not fading it widens 0.075 a frame to
//! maxScale and spins 12 × (1 + Overheating Engine's 15r %)° a frame, counting the spin from its
//! throw's angle and forgetting whom it hit when the count reaches 360° (Alarm_0 L0x80, Step_0
//! L0x2e-L0x3c), until destroyTimer, 150 × (1 + Full Gas Tank's 15r %) frames from the cast, runs
//! out.
//! - Slice Em Up: maxScale 1 + 0.25r and deltaSpeed 1 (L0x410-L0x412), taken on landing (L0xd).
//! - Engine Gone Wild: goneWild 0.15r. When destroyTimer runs out, Alarm_10 clears its hits, turns
//!   it along its spin, gives it Mask_Circle_44x_spr and damage × (1 + goneWild), and Step_0
//!   L0x12-L0x17 speeds it up by (v + 0.25) × 1.1 a frame to 16 px.
//! - Shredding Squad: 1 + 3r saws 10° apart round the aim (L0x439), goneWild + 0.01 and
//!   destroyTimer 1 (L0x456-L0x457): each is launched in the air and flies on along its throw.
//! - Circle of Cutting: 1 + 4r saws (with Shredding Squad's) 360 / n° apart (L0x437) that head back
//!   to the player at 2.5 + d / 128 px a frame on the ground and set alarm[10] within 8 px of it
//!   (Step_0 L0x23-L0x29).
//! - Homing Chainsaws: on the ground, 4 px a frame toward the nearest enemy within
//!   floor(180 × (1 + 0.45r)) px of its bounding box (Step_0 L0x31-L0x36).
//! - Empty The Workbag: 8r % a cast for a second throw along each way, 96 px farther
//!   (L0x407-L0x408).
//! - Chaining Chainsaws: 7r % on a saw's first hit for a Redneck_Rogue_Chainsaw_Chain_obj of 3r
//!   jumps (projEffect[456], ProjectileCollision06Redneck L0x28-L0x44).
//! - Ripping Impact's bleed, Rough Chains' and Ruthless Chainsaws' damage, Handling Skills' cast
//!   rate and Consumed Rupture's burst, scaled on the bleed, leave the saws' hits as they are.
use crate::skill_centre::Drift;
use crate::skill_chain::chain_end;
use crate::skill_effects::{Dice, Proc};
use crate::skill_homing::point_direction;
use crate::skill_mods::Tree;
use crate::skill_motion::Accel;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, DUMMY_RADIUS, Spawn};

const SKILL: &str = "rogue_chainsaw";
const ENGINE: &str = "overheating_engine";
const WILD: &str = "engine_gone_wild";
const CHAINING: &str = "chaining_chainsaws";
const WORKBAG: &str = "empty_the_workbag";
const GAS_TANK: &str = "full_gas_tank";
const SLICE: &str = "slice_em_up";
const SHREDDING: &str = "shredding_squad";
const HOMING: &str = "homing_chainsaws";
const CIRCLE: &str = "circle_of_cutting";
const PERCENT: f32 = 0.01;
pub(super) const CASTS: u64 = 8;
const FLYING: &str = "Redneck_Rogue_Chainsaw_obj";
const CHAIN: &str = "Redneck_Rogue_Chainsaw_Chain_obj";
const PLAYER: [f32; 2] = [0., 0.];
const DESTROY_TIMER: f32 = 150.;
const THROW_FRAMES: f32 = 27.5;
/// Alarm_10 of a saw whose destroyTimer is 1 runs at this age of its throw.
const LAUNCH: u32 = 1;
const WORKBAG_REACH: f32 = 96.;
const ARC_STEP: f32 = 10.;
const FULL_TURN: f32 = 360.;
const SHREDDING_WILD: f32 = 0.01;
const WILD_TOP: f32 = 16.;
const WILD_RAMP: Accel = Accel {
    from: 0.,
    step: 0.275,
    rate: 0.1,
    steer: None,
};
const RETURN_SPEED: f32 = 2.5;
const RETURN_PER_PX: f32 = 1. / 128.;
const RETURN_NEAR: f32 = 8.;
const HOMING_SPEED: f32 = 4.;
const HOMING_RANGE: f32 = 180.;
const SLICE_CREEP: f32 = 1.;
const BOUNCES_PER_RANK: u32 = 3;
const CHAIN_ACTIVE: u32 = 1;
const CHAIN_TICK: f32 = 1.;
/// Redneck_Rogue_Chainsaw_spr's bounding box round its origin: left, top, right, bottom.
const BLADE: [f32; 4] = [13., -11., 72., 9.];

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let extra = tree
        .proc(WORKBAG, "of_total_damage")
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, extra)
}

/// A cast whose Empty The Workbag roll comes up `lucky`.
#[cfg(test)]
pub(super) fn apply_rolled(spawns: &[Spawn], tree: &Tree, lucky: bool) -> Vec<Spawn> {
    cast(spawns, tree, lucky && tree.learned(WORKBAG))
}

fn cast(spawns: &[Spawn], tree: &Tree, extra: bool) -> Vec<Spawn> {
    let (Some(fx), [hop, saw]) = (skill_sim::skill(SKILL), spawns) else {
        return spawns.to_vec();
    };
    let Some(saws) = Saws::new(hop, saw, tree, [fx.dummy, 0.]) else {
        return spawns.to_vec();
    };
    let (saws, throws) = (&saws, 1 + u32::from(extra));
    let ways = saws.ways().into_iter().enumerate();
    ways.flat_map(|(i, way)| (0..throws).flat_map(move |throw| saws.thrown(i == 0, way, throw)))
        .collect()
}

/// The cast's saws as case 108 sets them up.
struct Saws<'a> {
    hop: &'a Spawn,
    saw: &'a Spawn,
    orbit: Orbit,
    aim: f32,
    /// How far the first throw lands, and how far its point is.
    reach: f32,
    distance: f32,
    landed: u32,
    /// Frames of its landing hop, with no Step.
    rest: u32,
    count: u32,
    circle: bool,
    wild: f32,
    life: u32,
    max_scale: f32,
    creep: f32,
    homing: f32,
    chain: Option<(f32, u32)>,
    dummy: [f32; 2],
}

impl<'a> Saws<'a> {
    fn new(hop: &'a Spawn, saw: &'a Spawn, tree: &Tree, dummy: [f32; 2]) -> Option<Self> {
        let orbit = saw.orbit?;
        let landing = orbit.drift?.from;
        let landed = saw.layout.first()?.frame;
        let count = |node| tree.own(node, "projectile_count").round().max(0.) as u32;
        let shredding = if tree.learned(SHREDDING) {
            SHREDDING_WILD
        } else {
            0.
        };
        let timer = DESTROY_TIMER * (1. + tree.own(GAS_TANK, "skill_duration") * PERCENT);
        let range = HOMING_RANGE * (1. + tree.own(HOMING, "skill_range") * PERCENT);
        let bounces = BOUNCES_PER_RANK * tree.mods.rank(CHAINING);
        Some(Self {
            hop,
            saw,
            orbit: Orbit {
                speed: orbit.speed * (1. + tree.own(ENGINE, "spin_speed") * PERCENT),
                ..orbit
            },
            aim: hop.heading.unwrap_or(0.),
            reach: landing[0].hypot(landing[1]),
            distance: hop.speed * THROW_FRAMES,
            landed,
            rest: orbit.from,
            count: 1 + count(SHREDDING) + count(CIRCLE),
            circle: tree.learned(CIRCLE),
            wild: tree.own(WILD, "arcane_skill_damage") * PERCENT + shredding,
            life: (timer.floor() as u32).saturating_sub(landed),
            max_scale: 1. + tree.own(SLICE, "projectile_size") * PERCENT,
            creep: if tree.learned(SLICE) { SLICE_CREEP } else { 0. },
            homing: if tree.learned(HOMING) {
                range.floor()
            } else {
                0.
            },
            chain: tree.proc(CHAINING, "").map(|(chance, _)| (chance, bounces)),
            dummy,
        })
    }

    /// Each saw's way: the aim, Circle of Cutting's ring or Shredding Squad's arc.
    fn ways(&self) -> Vec<f32> {
        let n = self.count as f32;
        let way = |i: u32| match (self.count, self.circle) {
            (1, _) => self.aim,
            (_, true) => self.aim + FULL_TURN / n * i as f32,
            _ => self.aim - ARC_STEP * n / 2. + ARC_STEP * i as f32 + ARC_STEP / 2.,
        };
        (0..self.count).map(way).collect()
    }

    /// The `throw`-th saw thrown along `way`; the first keeps the data's throw and saw.
    fn thrown(&self, first: bool, way: f32, throw: u32) -> Vec<Spawn> {
        let far = 1. + WORKBAG_REACH * throw as f32 / self.distance;
        if self.count > 1 && !self.circle {
            return vec![self.launched(way, far)];
        }
        let saw = self.landed(lengthdir(self.reach * far, way), way);
        if first && throw == 0 {
            return vec![self.hop.clone(), saw];
        }
        let saw = Spawn {
            layout: Vec::new(),
            ..saw
        };
        vec![Spawn {
            heading: Some(way),
            speed: self.hop.speed * far,
            on_end: vec![saw],
            ..self.hop.clone()
        }]
    }

    /// The saw on the ground at `landing`, thrown along `way`: its landing hop, in which its Step
    /// runs once, then its spinning, both moved as its Step moves it, then Gone Wild's flight.
    fn landed(&self, landing: [f32; 2], way: f32) -> Spawn {
        let (route, speed) = self.path(landing, way);
        let life = route.len() as u32;
        let spin = self.orbit.speed;
        let spun = way + spin;
        let counted = if spun < FULL_TURN { spun } else { 0. };
        let flight = self.flight(way + spin * self.spins(life - 1), speed, self.scale(life));
        let offset = |at: &[f32; 2]| [at[0] - landing[0], at[1] - landing[1]];
        let velocity = route.get(1).map_or([0., 0.], offset);
        let spinning = Spawn {
            layout: Vec::new(),
            life: Some(life.saturating_sub(self.rest)),
            scale: Some([self.scale(self.rest); 2]),
            grow: (self.saw.grow).map(|grow| Grow {
                max: Some(self.max_scale),
                x_only: false,
                ..grow
            }),
            orbit: Some(Orbit {
                at: counted,
                face: spun - counted,
                from: 0,
                resets: true,
                wraps: false,
                late: true,
                drift: Some(Drift {
                    from: landing,
                    step: [0., 0.],
                }),
                ..self.orbit
            }),
            route: route.iter().skip(self.rest as usize).map(offset).collect(),
            active_from: Some(0),
            keeps_hits: true,
            continues: true,
            procs: self.chained(1.),
            on_end: flight.into_iter().collect(),
            ..self.saw.clone()
        };
        Spawn {
            life: Some(self.rest.min(life)),
            scale: Some([self.scale(1); 2]),
            grow: None,
            orbit: Some(Orbit {
                speed: 0.,
                at: spun,
                from: 0,
                wraps: false,
                drift: Some(Drift {
                    from: landing,
                    step: velocity,
                }),
                ..self.orbit
            }),
            procs: self.chained(1.),
            on_end: vec![spinning],
            ..self.saw.clone()
        }
    }

    /// Where the saw stands each frame it lives, and the speed it last had: its Step runs on the
    /// landing frame and from `rest` frames on, the hop between moving it as that Step set it.
    fn path(&self, landing: [f32; 2], way: f32) -> (Vec<[f32; 2]>, f32) {
        let (mut at, mut heading, mut speed) = (landing, way, self.creep);
        let mut route = Vec::new();
        for age in 0..self.life {
            route.push(at);
            if age > 0 && age < self.rest {
                at = moved(at, heading, speed);
                continue;
            }
            if self.circle {
                let gap = distance(at, PLAYER);
                (heading, speed) = (
                    point_direction(at, PLAYER),
                    RETURN_SPEED + gap * RETURN_PER_PX,
                );
                if gap < RETURN_NEAR {
                    break;
                }
            }
            let angle = way + self.orbit.speed * self.spins(age);
            if self.homing > 0. && self.gap(at, angle, self.scale(age)) < self.homing {
                (heading, speed) = (point_direction(at, self.dummy), HOMING_SPEED);
            }
            at = moved(at, heading, speed);
        }
        (route, speed)
    }

    /// Turns of spinSpeed its Step has made by the end of the frame at `age` on the ground: one on
    /// landing, then one a frame from `rest` on.
    fn spins(&self, age: u32) -> f32 {
        (1 + (age + 1).saturating_sub(self.rest)) as f32
    }

    /// Its scale in the frame at `age` on the ground, grown by its Step on landing and from `rest`
    /// frames on.
    fn scale(&self, age: u32) -> f32 {
        let grow = self.saw.grow.map_or(0., |grow| grow.step);
        let start = self.saw.scale.map_or(1., |scale| scale[0]);
        let steps = u32::from(age > 0) + age.saturating_sub(self.rest);
        (start + grow * steps as f32).min(self.max_scale)
    }

    /// GameMaker's distance_to_object from the saw's bounding box, its blade turned `angle`° at
    /// `scale`, to the dummy's.
    fn gap(&self, at: [f32; 2], angle: f32, scale: f32) -> f32 {
        let (sin, cos) = angle.to_radians().sin_cos();
        let [left, top, right, bottom] = BLADE.map(|side| side * scale);
        let corners = [[left, top], [right, top], [left, bottom], [right, bottom]];
        let turned = corners.map(|[x, y]| [at[0] + x * cos + y * sin, at[1] - x * sin + y * cos]);
        let span = |axis: usize| {
            let sides = turned.map(|corner| corner[axis]);
            let low = sides.iter().copied().fold(f32::INFINITY, f32::min);
            let high = sides.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            let reach = DUMMY_RADIUS as f32;
            (low - self.dummy[axis] - reach)
                .max(self.dummy[axis] - reach - high)
                .max(0.)
        };
        span(0).hypot(span(1))
    }

    /// Engine Gone Wild's flight once its saw's time or way back runs out: from where it stands,
    /// along its blade, speeding up from the speed it had.
    fn flight(&self, angle: f32, speed: f32, scale: f32) -> Option<Spawn> {
        (self.wild > 0.).then(|| Spawn {
            object: FLYING.into(),
            heading: Some(angle),
            speed: WILD_TOP,
            accel: Some(Accel {
                from: ramped(speed),
                ..WILD_RAMP
            }),
            scale: Some([scale; 2]),
            life: Some(DESTROY_TIMER as u32),
            share: Some(1. + self.wild),
            continues: true,
            procs: self.chained(1. + self.wild),
            ..Spawn::default()
        })
    }

    /// A Shredding Squad saw: launched in the air, it lands, creeps on through its landing hop
    /// and then speeds up to 16 px a frame along its throw, one hit in all.
    fn launched(&self, way: f32, far: f32) -> Spawn {
        let share = 1. + self.wild;
        let crept = ramped(self.creep);
        let thrown = self.hop.layout.first().map_or(0, |place| place.frame);
        let flies =
            (DESTROY_TIMER as u32 + thrown + LAUNCH).saturating_sub(self.landed + self.rest);
        let piece = |speed, life, accel, on_end| Spawn {
            object: FLYING.into(),
            heading: Some(way),
            speed,
            accel,
            life: Some(life),
            keeps_hits: true,
            continues: true,
            scale: self.hop.scale,
            share: Some(share),
            procs: self.chained(share),
            on_end,
            ..Spawn::default()
        };
        let ramp = Accel {
            from: ramped(crept),
            ..WILD_RAMP
        };
        let flight = piece(WILD_TOP, flies, Some(ramp), Vec::new());
        Spawn {
            ability: false,
            heading: Some(way),
            speed: self.hop.speed * far,
            share: Some(share),
            procs: self.chained(share),
            on_end: vec![piece(crept, self.rest, None, vec![flight])],
            ..self.hop.clone()
        }
    }

    /// Chaining Chainsaws on a saw's first hit: its chain on the enemy, dealing `share`.
    fn chained(&self, share: f32) -> Vec<Proc> {
        let chain = |(chance, bounces): (f32, u32)| Proc {
            chance,
            spawn: Spawn {
                object: CHAIN.into(),
                at_enemy: true,
                tick: CHAIN_TICK,
                active_from: Some(CHAIN_ACTIVE),
                life: Some(chain_end(bounces, 0.) - 1),
                share: Some(share),
                ..Spawn::default()
            },
            pull: None,
            once: true,
        };
        self.chain.map(chain).into_iter().collect()
    }
}

/// Step_0 L0x12-L0x14's speed-up on `speed`.
fn ramped(speed: f32) -> f32 {
    WILD_RAMP.next(speed, WILD_TOP)
}

fn lengthdir(length: f32, angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [cos * length, -sin * length]
}

fn moved(at: [f32; 2], angle: f32, speed: f32) -> [f32; 2] {
    let [x, y] = lengthdir(speed, angle);
    [at[0] + x, at[1] + y]
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
#[path = "rogue_chainsaw_parity_tests.rs"]
mod parity;
