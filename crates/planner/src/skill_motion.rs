//! How a simulated object moves besides flying straight: its speed ramp, the turns that send it
//! back at the enemy, its lunges off an orbit, and what it leaves along its way.
use crate::skill_attach::Attaching;
use crate::skill_effects::{Dice, Lunge, Orbit, Ride};
use crate::skill_homing::Seeker;
use crate::skill_sim::Spawn;
use crate::skill_steer::{Steering, Turn, travel};
use crate::skill_stick::Sticking;
use serde::Deserialize;

const FULL_TURN: f32 = 360.;

/// GameMaker's deltaSpeed ramp: the object starts at `from` px a frame and after each move its
/// speed grows by `rate` of itself plus `step`, until it reaches its spawn's speed; a negative
/// `rate` slows it down instead, to its spawn's speed at the least. A brake, a negative `step`
/// with no `rate`, starts with the object's first hit, as Shadow Bolt's Step_0 slows it once
/// place_meeting finds an enemy.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Accel {
    pub from: f32,
    pub step: f32,
    pub rate: f32,
    /// Turns it before each move: toward a point, as a charge with no distance turns, or one way
    /// and back.
    #[serde(default)]
    pub steer: Option<Turn>,
}

impl Accel {
    /// The speed of the next move after one at `speed`, capped at `max`, or kept above it.
    pub(crate) fn next(self, speed: f32, max: f32) -> f32 {
        let next = speed * (1. + self.rate) + self.step;
        if self.rate < 0. || self.brakes() {
            return next.max(max);
        }
        if speed >= max {
            return speed;
        }
        next.min(max)
    }

    /// Whether it changes the speed of an object that has landed `hits`.
    pub(crate) fn ramps(self, hits: u32) -> bool {
        !self.brakes() || hits > 0
    }

    fn brakes(self) -> bool {
        self.step < 0. && self.rate.abs() < f32::EPSILON
    }
}

/// Bounces between enemies: every `every` frames, from its first, it turns to the nearest enemy
/// within `reach` px and forgets whom it hit, `count` times; a lone enemy is its own next one.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Rebound {
    pub count: u32,
    pub every: u32,
    pub reach: f32,
}

/// What steers an object besides its spawn: its turn around the player and the degrees turned
/// since it last forgot whom it hit, its rebounds left with the frames until it looks for an
/// enemy again, a lunge off its orbit under way, the homing of its own object and the hits it
/// has landed.
pub(crate) struct Course {
    /// Degrees around the player of an orbiting object.
    turn: f32,
    turned: f32,
    /// A late orbit's clear or wrap, forgotten in the next frame.
    held: bool,
    attaching: Attaching,
    sticking: Sticking,
    left: u32,
    wait: u32,
    lunge: Option<Lunging>,
    seeker: Option<Seeker>,
    steering: Option<Steering>,
    /// The way it keeps facing once its homing points it straight at the enemy without turning it.
    facing: Option<f32>,
    /// Frames it has homed through, the age of its object.
    age: u32,
    hits: u32,
}

/// A lunge: frames left flying toward the enemy hit and the direction, then the way back.
#[derive(Clone, Copy)]
enum Lunging {
    Out { left: u32, toward: f32 },
    Back,
}

/// GameMaker's point_direction from `from` to `to`.
fn toward(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

fn moved(pos: [f32; 2], degrees: f32, speed: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [pos[0] + cos * speed, pos[1] - sin * speed]
}

impl Course {
    /// The course of an object made at `angle`: an orbiting one circles from there past its `at`;
    /// one that wraps counts its turn from 0°.
    pub(crate) fn new(spawn: &Spawn, angle: f32) -> Self {
        let turn = spawn.orbit.map_or(0., |orbit| angle + orbit.at);
        Self {
            turn,
            turned: match spawn.orbit {
                Some(orbit) if orbit.resets => turn,
                Some(orbit) if orbit.wraps => turn.rem_euclid(FULL_TURN),
                _ => 0.,
            },
            held: false,
            attaching: Attaching::default(),
            sticking: Sticking::of(spawn.orbit.and_then(|orbit| orbit.stick)),
            left: spawn.rebound.map_or(0, |rebound| rebound.count),
            wait: 0,
            lunge: None,
            seeker: Seeker::of(spawn),
            steering: Steering::of(spawn),
            facing: None,
            age: 0,
            hits: 0,
        }
    }

    /// Frames between its hit-list clears this Step: a stuck blade's, else its spawn's.
    pub(crate) fn tick(&self, spawn: &Spawn) -> f32 {
        let stick = spawn.orbit.and_then(|orbit| orbit.stick);
        (stick.and_then(|stick| self.sticking.tick(stick))).unwrap_or(spawn.tick)
    }

    /// Hits its object has landed so far.
    pub(crate) fn hits(&self) -> u32 {
        self.hits
    }

    /// Counts on from `hits` its object landed before it was re-armed as this one.
    pub(crate) fn go_on_from(&mut self, hits: u32) {
        self.hits = hits;
    }

    /// The way it faces apart from its flight, once its homing left it so.
    pub(crate) fn facing(&self) -> Option<f32> {
        self.facing
    }

    /// Its own Step after moving to `pos`, once a frame: a homing object's angle turned toward the
    /// enemy, ending it once its centre meets it, from its first Step (Alarm_0 sets the target);
    /// before that it takes the direction its object starts from, if any. One that passes only
    /// stops homing there.
    pub(crate) fn home(
        &mut self,
        pos: [f32; 2],
        enemy: [f32; 2],
        angle: f32,
        end: &mut u32,
    ) -> f32 {
        let age = self.age;
        self.age += 1;
        if let Some(steering) = self.steering.as_mut() {
            return steering.turn(pos, angle);
        }
        let Some(seeker) = self.seeker else {
            return angle;
        };
        if age == 0 {
            return seeker.start().unwrap_or(angle);
        }
        if seeker.freezes(age) {
            self.facing = self.facing.or(Some(angle));
        }
        let (turned, meets) = seeker.step(age, pos, enemy, angle);
        match (meets, seeker.passes()) {
            (true, true) => self.seeker = None,
            (true, false) => *end = (*end).min(age + 1),
            _ => {}
        }
        turned
    }

    /// The orbit's step at `age`, moving the object on the circle or off it lunging; true when an
    /// orbit that clears completes a full turn of its own (Exo_Lunar_Orbit_obj Step_0
    /// L0x17-L0x33), or one that wraps turns past 360° (Orbit_Parent_obj Step_0 L0x17-L0x19), so
    /// it forgets whom it hit before the frame's hit check.
    pub(crate) fn orbit(
        &mut self,
        orbit: Orbit,
        age: u32,
        pos: &mut [f32; 2],
        angle: &mut f32,
    ) -> bool {
        let before = *pos;
        if orbit.stick.is_some() && age > 0 {
            *pos = self.sticking.moved(*pos);
        }
        if orbit.stick.is_some() && self.sticking.away() {
            *angle = orbit.step(age, self.turn, *pos, *angle).2;
            return std::mem::take(&mut self.held);
        }
        let (turn, slot, facing) = orbit.step(age, self.turn, *pos, *angle);
        let slot = match orbit.ride {
            Some(ride) if age >= orbit.from && !orbit.broken(age) => ride.carry(slot, age),
            _ => slot,
        };
        self.turn = turn;
        *angle = facing;
        *pos = match (self.lunge, orbit.lunge) {
            (Some(state), Some(lunge)) if !orbit.broken(age) => {
                self.lunged(state, lunge, *pos, slot)
            }
            _ => slot,
        };
        if let Some(attach) = orbit.attach.filter(|_| age >= orbit.from) {
            *pos = self.attaching.place(attach, before, *pos, turn);
        }
        // Broken out, it turns no more, but its last turn's clear still empties this check's list.
        if !(orbit.clears || orbit.wraps || orbit.resets) || age < orbit.from || orbit.broken(age) {
            return std::mem::take(&mut self.held);
        }
        self.turned += orbit.travel_at(age);
        let forgets = if orbit.wraps {
            let past = self.turned > FULL_TURN;
            if past {
                self.turned -= FULL_TURN;
            }
            past
        } else {
            let full = self.turned >= FULL_TURN;
            if full {
                self.turned = 0.;
            }
            full
        };
        if orbit.late {
            return std::mem::replace(&mut self.held, forgets);
        }
        forgets
    }

    /// Exo_Lunar_Orbit_obj Step_0 L0x1b-L0x23: out along the lunge, then toward its moving place
    /// on the circle, rejoining it once near.
    fn lunged(&mut self, state: Lunging, lunge: Lunge, pos: [f32; 2], slot: [f32; 2]) -> [f32; 2] {
        let heading = match state {
            Lunging::Out { left, toward } => {
                let rest = (left > 1).then_some(Lunging::Out {
                    left: left - 1,
                    toward,
                });
                self.lunge = rest.or(Some(Lunging::Back));
                toward
            }
            Lunging::Back if (slot[0] - pos[0]).hypot(slot[1] - pos[1]) < lunge.near => {
                self.lunge = None;
                return pos;
            }
            Lunging::Back => toward(pos, slot),
        };
        moved(pos, heading, lunge.speed)
    }

    /// After its hit check at `pos`: a hit may send it lunging at the enemy; true when it turns to
    /// the enemy to rebound.
    pub(crate) fn react(
        &mut self,
        spawn: &Spawn,
        pos: [f32; 2],
        enemy: [f32; 2],
        hit: bool,
        dice: &mut Dice,
    ) -> bool {
        self.hits += u32::from(hit);
        if let Some(attach) = spawn.orbit.and_then(|orbit| orbit.attach) {
            self.attaching.react(attach, pos, hit, dice);
        }
        if let Some(stick) = spawn.orbit.and_then(|orbit| orbit.stick) {
            self.sticking.act(stick, pos, enemy);
        }
        let lunge = spawn.orbit.and_then(|orbit| orbit.lunge);
        if let Some(lunge) = lunge.filter(|_| hit && self.lunge.is_none())
            && dice.roll(lunge.chance)
        {
            self.lunge = Some(Lunging::Out {
                left: lunge.frames,
                toward: toward(pos, enemy),
            });
        }
        self.turns(spawn.rebound, pos, enemy)
    }

    /// Whether the object at `pos` turns to the enemy at `enemy` in this frame.
    pub(crate) fn turns(
        &mut self,
        rebound: Option<Rebound>,
        pos: [f32; 2],
        enemy: [f32; 2],
    ) -> bool {
        let Some(rebound) = rebound.filter(|_| self.left > 0) else {
            return false;
        };
        if self.wait > 0 {
            self.wait -= 1;
            return false;
        }
        self.wait = rebound.every.saturating_sub(1);
        let turns = (enemy[0] - pos[0]).hypot(enemy[1] - pos[1]) < rebound.reach;
        self.left -= u32::from(turns);
        turns
    }
}

/// px gone after each move, from none: `speed` px a frame, or ramping up to it as `accel` says.
pub(crate) fn gone(speed: f32, accel: Option<Accel>) -> impl Iterator<Item = f32> {
    let mut step = accel.map_or(speed, |accel| accel.from);
    std::iter::successors(Some(0.), move |gone| {
        let next = gone + step;
        if let Some(accel) = accel {
            step = accel.next(step, speed);
        }
        Some(next)
    })
}

impl Ride {
    /// `at` moved as the charge moves in the rider's `moves` moves, along the aim or steered.
    pub(crate) fn carry(self, at: [f32; 2], moves: u32) -> [f32; 2] {
        let moves = self.after + moves;
        let moves = self.until.map_or(moves, |until| moves.min(until));
        let gone = travel(self.speed, self.accel, 0.).nth(moves as usize);
        let [x, y] = gone.map_or([0., 0.], |(to, _)| to);
        [at[0] + x, at[1] + y]
    }
}

/// Leaves `spawn` where it is after every `every` moves, as a trail drops flames on its way, or,
/// with a `gap`, once it is that many px past its last drop, as skillsCharge drops Solar Dash's.
#[derive(Deserialize, Clone)]
pub(crate) struct Trail {
    pub every: u32,
    /// Moves before its first drop, when it comes sooner than `every`; 0 waits a full period.
    #[serde(default)]
    pub first: u32,
    #[serde(default)]
    pub gap: f32,
    pub spawn: Spawn,
    /// A further trail on its own schedule; when two are due on one move, the first drops.
    #[serde(default)]
    pub next: Option<Box<Trail>>,
}

impl Trail {
    /// What `mover`'s trails drop after `moves` moves, if they drop anything then.
    pub(crate) fn dropped(mover: &Spawn, moves: u32) -> Option<&Spawn> {
        let mut trails =
            std::iter::successors(mover.trail.as_deref(), |trail| trail.next.as_deref());
        trails
            .find(|trail| trail.due(mover, moves))
            .map(|trail| &trail.spawn)
    }

    /// Whether `mover` drops its spawn after `moves` moves; a trail by moves needs no walk.
    pub(crate) fn due(&self, mover: &Spawn, moves: u32) -> bool {
        if self.gap <= 0. {
            let (first, every) = self.schedule();
            return moves >= first && (moves - first).is_multiple_of(every);
        }
        self.drops(mover, moves)
            .last()
            .is_some_and(|(at, _)| at == moves)
    }

    /// The first move that drops by moves and the moves between drops.
    fn schedule(&self) -> (u32, u32) {
        let every = self.every.max(1);
        (if self.first == 0 { every } else { self.first }, every)
    }

    /// The moves, up to `until`, after which `mover` drops its spawn, and the px it has gone then.
    /// A charge checks its trail before moving and stops instead, so its last frame drops nothing.
    pub(crate) fn drops(&self, mover: &Spawn, until: u32) -> impl Iterator<Item = (u32, f32)> {
        let ((first, every), gap) = (self.schedule(), self.gap);
        let stops = mover
            .life
            .filter(|_| gap > 0.)
            .map(|life| life.saturating_sub(1));
        let until = stops.map_or(until, |stops| until.min(stops.saturating_sub(1)));
        let mut last = 0.;
        let path = gone(mover.speed, mover.accel).take(until as usize + 1);
        path.zip(0..).skip(1).filter_map(move |(at, moves)| {
            let due = if gap > 0. {
                at - last >= gap
            } else {
                moves >= first && (moves - first).is_multiple_of(every)
            };
            last = if due { at } else { last };
            due.then_some((moves, at))
        })
    }
}

#[cfg(test)]
#[path = "skill_motion_tests.rs"]
mod tests;
