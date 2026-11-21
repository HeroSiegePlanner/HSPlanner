//! An object circling the player or a moving centre: its turn, its circle widening and narrowing
//! again, and its flight once it breaks out (moved out of skill_effects.rs, which re-exports it).
use crate::skill_attach::Attach;
use crate::skill_centre::{Drift, Path, Swirl, Throw};
use crate::skill_motion::Accel;
use serde::Deserialize;

#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Orbit {
    pub radius: f32,
    /// Degrees per frame, counter-clockwise; the angle turns before the position follows.
    pub speed: f32,
    pub count: u32,
    /// px below the player at which the circle is centred.
    pub below: f32,
    /// Age of its first turn; until then it stays where it was made.
    #[serde(default)]
    pub from: u32,
    /// Points outward along its turn, as an orbiting whip does.
    #[serde(default)]
    pub turns: bool,
    /// Degrees past the angle it is made at where its circling starts.
    #[serde(default)]
    pub at: f32,
    /// Forgets whom it hit after each full turn of its own travel, instead of on a tick.
    #[serde(default)]
    pub clears: bool,
    /// Forgets whom it hit each time its turn passes 360°, as Orbit_Parent_obj's singleHit
    /// objects do (Step_0 L0x16-L0x19), instead of after a full turn of its own travel.
    #[serde(default)]
    pub wraps: bool,
    /// A clear or wrap forgets a frame later: the singleHitListClear its Step sets after
    /// event_inherited is read only after the parent's next hit check (Player_Damage_Parent_obj
    /// Step_0 L0x67-L0x69), as Blender's blades.
    #[serde(default)]
    pub late: bool,
    #[serde(default)]
    pub breakout: Option<Breakout>,
    #[serde(default)]
    pub lunge: Option<Lunge>,
    /// On a hit it may fly off a point past itself and back (skill_attach.rs).
    #[serde(default)]
    pub attach: Option<Attach>,
    /// px its circle widens each frame of its age.
    #[serde(default)]
    pub spread: f32,
    /// The radius its widening stops at.
    #[serde(default)]
    pub widest: Option<f32>,
    /// From an age on its circle narrows again, frame by frame.
    #[serde(default)]
    pub narrow: Option<Narrow>,
    /// Degrees past its turn an object that turns with the orbit faces.
    #[serde(default)]
    pub face: f32,
    /// The circle's centre charges along the aim, as a dashing player carries its orbs.
    #[serde(default)]
    pub ride: Option<Ride>,
    /// Its turn slows down frame by frame.
    #[serde(default)]
    pub slowdown: Option<Slowdown>,
    /// From an age on its turn also compounds, frame by frame.
    #[serde(default)]
    pub spinup: Option<Spinup>,
    /// The circle's centre flies out along the aim and back (skill_centre.rs).
    #[serde(default)]
    pub throw: Option<Throw>,
    /// The circle's centre moves in a straight line instead of staying by the player.
    #[serde(default)]
    pub drift: Option<Drift>,
    /// The circle's centre circles the player instead (skill_centre.rs).
    #[serde(default)]
    pub swirl: Option<Swirl>,
    /// The circle's centre moves with the player's own move in the use, `below` px under it.
    #[serde(default)]
    pub path: Option<Path>,
    /// Its turn is the way from its centre to a point each frame instead of its own turning.
    #[serde(default)]
    pub toward: Option<Toward>,
    /// Degrees past its last turn a broken-out object flies along.
    #[serde(default)]
    pub fly: f32,
}

/// A point its turn points at from the circle's centre, as a hook thrown from a moving player
/// keeps aiming at its enemy; with `reach` it sits on the point itself, facing back.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Toward {
    pub at: [f32; 2],
    #[serde(default)]
    pub reach: bool,
}

/// Before each turn it slows by `rate` degrees a frame while it is faster than `floor`.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Slowdown {
    pub rate: f32,
    pub floor: f32,
}

/// From age `from` on, the turn is multiplied by 1 + `rate` before it is made, compounding with
/// the slowdown's steps, as a returned Blenderang blade's Step_0 L0x1b multiplies spinSpeed by 1.025.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Spinup {
    pub from: u32,
    pub rate: f32,
}

/// A charge along the aim: `speed` px a frame at most, ramping up as `accel` says.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Ride {
    pub speed: f32,
    pub accel: Option<Accel>,
}

/// From `at` frames of age it leaves the circle and flies `speed` px a frame along its last turn.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Breakout {
    pub at: u32,
    pub speed: f32,
}

/// On a hit, with `chance`, it flies `speed` px a frame toward the enemy for `frames`, then back
/// toward its place on the circle until it is within `near` px of it.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Lunge {
    pub chance: f32,
    pub frames: u32,
    pub speed: f32,
    pub near: f32,
}

impl Orbit {
    /// One unturned object circling the player from its first frame, which others build on.
    pub(crate) const CIRCLE: Orbit = Orbit {
        radius: 0.,
        speed: 0.,
        count: 1,
        below: 0.,
        from: 0,
        turns: false,
        at: 0.,
        clears: false,
        wraps: false,
        late: false,
        breakout: None,
        lunge: None,
        attach: None,
        spread: 0.,
        widest: None,
        narrow: None,
        face: 0.,
        ride: None,
        slowdown: None,
        spinup: None,
        throw: None,
        drift: None,
        swirl: None,
        path: None,
        toward: None,
        fly: 0.,
    };

    /// Degrees it turns in the frame at `age`, its slowdown taken off first; a negative rate
    /// speeds it up to `floor` instead. From its spinup on, each turn is the slowdown's speed
    /// multiplied, the multiplied speed carrying on: u(j + 1) = m u(j) − rate, turn m u(j).
    pub(crate) fn speed_at(self, age: u32) -> f32 {
        let Some(up) = self.spinup.filter(|up| age >= up.from) else {
            return self.linear_speed(age);
        };
        let m = 1. + up.rate;
        let added = self.slowdown.map_or(0., |slow| -slow.rate);
        let rest = added / up.rate;
        let first = self.linear_speed(up.from);
        let speed = (first + rest) * m.powi((age - up.from) as i32) - rest;
        m * speed
    }

    fn linear_speed(self, age: u32) -> f32 {
        let Some(slow) = self
            .slowdown
            .filter(|s| (self.speed - s.floor) * s.rate > 0.)
        else {
            return self.speed;
        };
        let slowing = ((self.speed - slow.floor) / slow.rate).ceil() as u32;
        self.speed - slow.rate * (age + 1).min(slowing) as f32
    }

    /// The angle an orbiting object is made with: its throw when it turns with the orbit.
    pub(crate) fn facing(self, angle: f32) -> f32 {
        if self.turns { angle } else { 0. }
    }

    /// Whether at `age` it has broken out of the circle.
    pub(crate) fn broken(self, age: u32) -> bool {
        self.breakout.is_some_and(|breakout| age >= breakout.at)
    }

    /// Its turn, position and angle after the frame at `age`: GameMaker's lengthdir around the
    /// player, recomputed every frame from its start, or its flight once broken out.
    pub(crate) fn step(
        self,
        age: u32,
        turn: f32,
        pos: [f32; 2],
        angle: f32,
    ) -> (f32, [f32; 2], f32) {
        if age < self.from {
            return (turn, pos, angle);
        }
        if let Some(breakout) = self.breakout.filter(|_| self.broken(age)) {
            let (sin, cos) = (turn + self.fly).to_radians().sin_cos();
            let flown = [pos[0] + cos * breakout.speed, pos[1] - sin * breakout.speed];
            return (turn, flown, angle);
        }
        let [x, y] = match (self.path, self.throw) {
            (Some(path), _) => {
                let [x, y] = path.at(age);
                [x, y + self.below]
            }
            (None, Some(throw)) => throw.at(age),
            (None, None) => crate::skill_centre::centre(self.drift, self.swirl, self.below, age),
        };
        let radius = self.radius + self.spread * age as f32;
        let radius = self.widest.map_or(radius, |widest| radius.min(widest));
        let radius = self
            .narrow
            .map_or(radius, |narrow| narrow.radius(radius, age));
        let (turn, radius) = match self.toward {
            Some(toward) => {
                let [dx, dy] = [toward.at[0] - x, toward.at[1] - y];
                let reach = if toward.reach { dx.hypot(dy) } else { radius };
                ((-dy).atan2(dx).to_degrees(), reach)
            }
            None => (turn + self.speed_at(age), radius),
        };
        let (sin, cos) = turn.to_radians().sin_cos();
        let pos = [x + cos * radius, y - sin * radius];
        (turn, pos, if self.turns { turn + self.face } else { angle })
    }
}

/// From `from` frames of age its circle narrows `step` px a frame below where its widening left
/// it, as Butcher_Butchers_Hook_obj reels in once its lifetime is up (Step_0 L0x55-L0x56).
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Narrow {
    pub from: u32,
    pub step: f32,
}

impl Narrow {
    /// The radius `radius` narrowed by the frame at `age`.
    fn radius(self, radius: f32, age: u32) -> f32 {
        radius - self.step * age.saturating_sub(self.from) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::{Narrow, Orbit};

    #[test]
    fn a_narrowing_orbit_reels_in_from_its_age_after_widening_to_its_widest() {
        let orbit = Orbit {
            radius: 1.,
            spread: 2.,
            widest: Some(7.),
            narrow: Some(Narrow { from: 4, step: 3. }),
            ..Orbit::CIRCLE
        };
        let radius = |age: u32| {
            let (_, [x, y], _) = orbit.step(age, 0., [0.; 2], 0.);
            x.hypot(y)
        };
        let radii: Vec<f32> = (0..7).map(radius).collect();
        assert_eq!(radii, [1., 3., 5., 7., 7., 4., 1.]);
    }
}
