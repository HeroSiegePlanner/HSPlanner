//! An object circling the player or a moving centre: its turn, its circle widening and narrowing
//! again, and its flight once it breaks out (moved out of skill_effects.rs, which re-exports it).
use crate::skill_attach::Attach;
use crate::skill_centre::{Drift, Path, Swirl, Throw};
use crate::skill_motion::Accel;
use crate::skill_stick::Stick;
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
    /// Forgets whom it hit once the turning it counts reaches 360°, then counts again from 0°, but
    /// counts from the angle it is made at, as the Rogue Chainsaw's spinAngle starts at its
    /// image_angle (Alarm_0 L0x80, Step_0 L0x3a-L0x3c).
    #[serde(default)]
    pub resets: bool,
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
    /// Degrees past its turn an object that turns with the orbit faces; the mask's own angle at
    /// age 0 for one that does not.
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
    /// The turn its own turning stops at, as Blood Line's beams stop square to the aim.
    #[serde(default)]
    pub stop: Option<f32>,
    /// Its radius bounces between two others instead of widening.
    #[serde(default)]
    pub sway: Option<Sway>,
    /// Seeks out the enemy, sticks to it and comes back on a timer (skill_stick.rs).
    #[serde(default)]
    pub stick: Option<Stick>,
    /// Degrees its mask turns a Step of its own from age 1, as Shredder Trap's blades turn 6
    /// (Orbit Step_0 L4) whatever their circle does.
    #[serde(default)]
    pub spin: f32,
    /// Its mask's spin slows by `rate` a Step down to `floor`, the first Step's turn `spin`, as
    /// Flying_Scimitar_obj's spinForce (Step_0 L6-L0xc).
    #[serde(default)]
    pub spindown: Option<Slowdown>,
    /// Its radius swings out and back through its centre, its turn held on the way back.
    #[serde(default)]
    pub spiral: Option<Spiral>,
    /// Spans its centre and its place on the circle, xscale the radius over this many sprite px,
    /// as Pirate_Anchor_Chain_obj spans the player and its anchor (Step_0 L5-L9).
    #[serde(default)]
    pub stretch: Option<f32>,
}

/// Bard_Sacrilegious_Symphony_Note_Insanity_obj's swing (Step_0 L0x6-L0x20): turning, its circle
/// widens `out` px a frame until past `high`; then, its turn held, it narrows `back` px a frame
/// through its centre, growing `grow` a frame, until past `low`, and widens again.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Spiral {
    pub high: f32,
    pub low: f32,
    pub out: f32,
    pub back: f32,
    #[serde(default)]
    pub grow: f32,
}

/// Where a spiral stands before a step: its radius and whether it widens in it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Spun {
    pub radius: f32,
    pub widens: bool,
}

impl Spiral {
    /// Where it stands before the step at `age`, swung from `radius`.
    pub(crate) fn at(self, radius: f32, age: u32) -> Spun {
        (0..age).fold(
            Spun {
                radius,
                widens: true,
            },
            |spun, _| match spun.widens {
                true => Spun {
                    radius: spun.radius + self.out,
                    widens: spun.radius + self.out <= self.high,
                },
                false => Spun {
                    radius: spun.radius - self.back,
                    widens: spun.radius - self.back < self.low,
                },
            },
        )
    }
}

/// From its radius it widens `step` px a frame past `high`, held there, then narrows past `low`
/// and back, a Step behind the game's, as Shredder Trap's blades sway (Orbit Step_0 L0x12-L0x1e:
/// `>` 104, `<` 64, so each bound holds two frames). Made under `low`, it widens into its band
/// first, as Blade Barrier's rings start at 38 px (TalentsSamurai L0x3dc-L0x3dd).
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Sway {
    pub low: f32,
    pub high: f32,
    pub step: f32,
}

impl Sway {
    /// The radius at `age` of a circle that starts at `from`.
    fn radius(self, from: f32, age: u32) -> f32 {
        let top = (self.high - self.low) / self.step;
        let k = (from - self.low) / self.step + age as f32 - 1.;
        if from < self.low && k < 0. {
            return self.low + self.step * k;
        }
        let k = k.rem_euclid(2. * (top + 1.));
        self.low + self.step * if k <= top { k } else { 2. * top + 1. - k }
    }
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

/// A charge along the aim: `speed` px a frame at most, ramping up as `accel` says. An object made
/// `after` moves into it rides on from there; the charge stands after `until` moves.
#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Ride {
    pub speed: f32,
    pub accel: Option<Accel>,
    #[serde(default)]
    pub after: u32,
    #[serde(default)]
    pub until: Option<u32>,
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
        resets: false,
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
        stop: None,
        sway: None,
        stick: None,
        spin: 0.,
        spindown: None,
        spiral: None,
        stretch: None,
    };

    /// Degrees it turns in the frame at `age`, its slowdown taken off first; a negative rate
    /// speeds it up to `floor` instead. From its spinup on, each turn is the slowdown's speed
    /// multiplied, the multiplied speed carrying on: u(j + 1) = m u(j) − rate, turn m u(j).
    pub(crate) fn speed_at(self, age: u32) -> f32 {
        if (self.spiral).is_some_and(|spiral| !spiral.at(self.radius, age).widens) {
            return 0.;
        }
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

    /// What the frame at `age` adds to its travel toward forgetting whom it hit: its turn, or the
    /// px a spiral widens (orbitReset, Note_Insanity_obj Step_0 L0x10-L0x15).
    pub(crate) fn travel_at(self, age: u32) -> f32 {
        match self.spiral {
            Some(spiral) if spiral.at(self.radius, age).widens => spiral.out,
            Some(_) => 0.,
            None => self.speed_at(age),
        }
    }

    /// `scale` after the frame at `age`: a spiral grows on its way back, a stretch spans its radius.
    pub(crate) fn scaled(self, scale: [f32; 2], age: u32) -> [f32; 2] {
        if let Some(length) = self.stretch {
            return [self.radius_at(age) / length, scale[1]];
        }
        match self.spiral {
            Some(spiral) if !spiral.at(self.radius, age).widens => scale.map(|s| s + spiral.grow),
            _ => scale,
        }
    }

    /// The angle an orbiting object is made with: its throw when it turns with the orbit, else its
    /// mask's own.
    pub(crate) fn facing(self, angle: f32) -> f32 {
        if self.turns { angle } else { self.face }
    }

    /// Degrees its mask turns in the Step at `age` (from 1).
    fn spin_at(self, age: u32) -> f32 {
        let slowed = |down: Slowdown| (self.spin - down.rate * (age - 1) as f32).max(down.floor);
        self.spindown.map_or(self.spin, slowed)
    }

    /// `turn` held at its stop once its turning passes it.
    fn stopped(self, turn: f32) -> f32 {
        match self.stop {
            Some(stop) if self.speed < 0. => turn.max(stop),
            Some(stop) => turn.min(stop),
            None => turn,
        }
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
        let angle = if age > 0 {
            angle + self.spin_at(age)
        } else {
            angle
        };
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
        let radius = self.radius_at(age);
        let (turn, radius) = match self.toward {
            Some(toward) => {
                let [dx, dy] = [toward.at[0] - x, toward.at[1] - y];
                let reach = if toward.reach { dx.hypot(dy) } else { radius };
                ((-dy).atan2(dx).to_degrees(), reach)
            }
            None => (self.stopped(turn + self.speed_at(age)), radius),
        };
        let (sin, cos) = turn.to_radians().sin_cos();
        let pos = match self.stretch {
            Some(_) => [x, y],
            None => [x + cos * radius, y - sin * radius],
        };
        (turn, pos, if self.turns { turn + self.face } else { angle })
    }

    /// Its radius at `age`: widened up to its widest, narrowed, swayed or swung.
    pub(crate) fn radius_at(self, age: u32) -> f32 {
        let radius = self.radius + self.spread * age as f32;
        let radius = self.widest.map_or(radius, |widest| radius.min(widest));
        let radius = self
            .narrow
            .map_or(radius, |narrow| narrow.radius(radius, age));
        let radius = (self.sway).map_or(radius, |sway| sway.radius(self.radius, age));
        (self.spiral).map_or(radius, |spiral| spiral.at(self.radius, age).radius)
    }
}

/// From `from` frames of age its circle narrows `step` px a frame below where its widening left
/// it, as Butcher_Butchers_Hook_obj reels in once its lifetime is up (Step_0 L0x55-L0x56).
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Narrow {
    pub from: u32,
    pub step: f32,
}

impl Narrow {
    /// The radius `radius` narrowed by the frame at `age`.
    pub(crate) fn radius(self, radius: f32, age: u32) -> f32 {
        radius - self.step * age.saturating_sub(self.from) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::{Narrow, Orbit, Spiral, Sway};

    #[test]
    fn a_spiral_widens_turning_then_swings_back_through_its_centre_held_and_growing() {
        let spiral = Spiral {
            high: 10.,
            low: -6.,
            out: 3.,
            back: 8.,
            grow: 0.05,
        };
        let orbit = Orbit {
            radius: 1.,
            speed: 8.,
            spiral: Some(spiral),
            ..Orbit::CIRCLE
        };
        let radii: Vec<f32> = (0..9).map(|age| spiral.at(1., age).radius).collect();
        assert_eq!(radii, [1., 4., 7., 10., 13., 5., -3., -11., -8.]);
        let speeds: Vec<f32> = (0..9).map(|age| orbit.speed_at(age)).collect();
        assert_eq!(speeds, [8., 8., 8., 8., 0., 0., 0., 8., 8.]);
        assert_eq!(orbit.scaled([1., 1.], 4), [1.05, 1.05]);
        assert_eq!(orbit.scaled([1., 1.], 7), [1., 1.]);
        assert_eq!((orbit.travel_at(5), orbit.travel_at(7)), (0., 3.));
    }

    #[test]
    fn a_swaying_orbit_bounces_between_its_bounds_a_step_behind() {
        let sway = Sway {
            low: 64.,
            high: 104.,
            step: 1.,
        };
        let radius = |age| sway.radius(96., age);
        let radii: Vec<f32> = [0, 1, 2, 9, 10, 11, 50, 51, 52, 92].map(radius).to_vec();
        assert_eq!(
            radii,
            [95., 96., 97., 104., 104., 103., 64., 64., 65., 104.]
        );
    }

    #[test]
    fn a_swaying_orbit_made_under_its_band_widens_into_it_without_holding_its_low() {
        let sway = Sway {
            low: 64.,
            high: 104.,
            step: 1.,
        };
        let radius = |age| sway.radius(38., age);
        let radii: Vec<f32> = [0, 1, 26, 27, 28, 67, 68, 69].map(radius).to_vec();
        assert_eq!(radii, [37., 38., 63., 64., 65., 104., 104., 103.]);
    }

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

    #[test]
    fn a_stretched_orbit_spans_its_centre_and_its_place_on_the_circle() {
        let orbit = Orbit {
            radius: 1.,
            speed: 90.,
            spread: 2.,
            turns: true,
            stretch: Some(84.),
            ..Orbit::CIRCLE
        };
        let (turn, pos, angle) = orbit.step(4, 0., [0.; 2], 0.);
        assert_eq!((turn, pos, angle), (90., [0., 0.], 90.));
        assert_eq!(orbit.scaled([1., 1.5], 4), [9. / 84., 1.5]);
    }

    #[test]
    fn a_stopping_orbit_turns_until_its_stop_either_way() {
        let turns = |speed: f32, stop: f32| {
            let orbit = Orbit {
                speed,
                stop: Some(stop),
                ..Orbit::CIRCLE
            };
            (0..4).fold(vec![0.], |mut turns: Vec<f32>, age| {
                let (turn, ..) = orbit.step(age, turns[turns.len() - 1], [0.; 2], 0.);
                turns.push(turn);
                turns
            })
        };
        assert_eq!(turns(3., 7.), [0., 3., 6., 7., 7.]);
        assert_eq!(turns(-3., -7.), [0., -3., -6., -7., -7.]);
    }
}
