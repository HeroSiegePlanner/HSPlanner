//! Where an orbit's circle is centred when not by the player: a centre moving in a straight line
//! (Orb of Frost's flying orb) or circling the player (Flash Freeze's Swirling Wintershard orb).
use crate::skill_orbit::Narrow;
use serde::Deserialize;

/// A centre at `from` at age 0 that moves `step` px a frame, as Orb of Frost carries its
/// icicles' circle along its flight.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Drift {
    pub from: [f32; 2],
    pub step: [f32; 2],
}

impl Drift {
    pub(crate) fn at(self, age: u32) -> [f32; 2] {
        let frames = age as f32;
        [
            self.from[0] + self.step[0] * frames,
            self.from[1] + self.step[1] * frames,
        ]
    }
}

/// A centre circling the player `radius` px out, `at` degrees round at age 0 and `speed` degrees
/// further each frame, as Swirling Wintershard's orb carries its icicles round the player; it may
/// widen `spread` px a frame up to `widest` and narrow again, as Extended Weight's anchors ride
/// the anchor swinging out.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Swirl {
    pub radius: f32,
    pub speed: f32,
    pub at: f32,
    #[serde(default)]
    pub spread: f32,
    #[serde(default)]
    pub widest: Option<f32>,
    #[serde(default)]
    pub narrow: Option<Narrow>,
}

impl Swirl {
    pub(crate) fn at(self, age: u32) -> [f32; 2] {
        let radius = self.radius + self.spread * age as f32;
        let radius = self.widest.map_or(radius, |widest| radius.min(widest));
        let radius = self
            .narrow
            .map_or(radius, |narrow| narrow.radius(radius, age));
        let (sin, cos) = (self.at + self.speed * age as f32).to_radians().sin_cos();
        [cos * radius, -sin * radius]
    }
}

/// The player's own move in a use, as skillsLeap carries it (Sep 16 exe 0x1460e9110): it stands
/// at `from` until `wait` steps in, may first circle a point (`spin`), then steps `speed` px toward
/// `to` while farther than that, else onto it (L0x202-L0x20a), for `moves` steps at most.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Path {
    pub from: [f32; 2],
    pub wait: u32,
    #[serde(default)]
    pub spin: Option<Spin>,
    pub to: [f32; 2],
    pub speed: f32,
    pub moves: u32,
}

/// `steps` steps turning `speed` degrees a step about `about`, counter-clockwise with y down, as
/// skillsLeap L0x111-L0x118 turns the player round Centrifugal Force's hook.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Spin {
    pub about: [f32; 2],
    pub speed: f32,
    pub steps: u32,
}

impl Path {
    /// Where it stands after `age` steps of its use.
    pub(crate) fn at(self, age: u32) -> [f32; 2] {
        let steps = age.saturating_sub(self.wait);
        let (start, steps) = match self.spin {
            Some(spin) if steps <= spin.steps => return spin.turned(self.from, steps),
            Some(spin) => (spin.turned(self.from, spin.steps), steps - spin.steps),
            None => (self.from, steps),
        };
        let [dx, dy] = [self.to[0] - start[0], self.to[1] - start[1]];
        let gap = dx.hypot(dy);
        if gap <= 0. {
            return start;
        }
        let gone = (self.speed * steps.min(self.moves) as f32).min(gap) / gap;
        [start[0] + dx * gone, start[1] + dy * gone]
    }
}

impl Spin {
    /// `from` turned round the spin's point for `steps` steps.
    fn turned(self, from: [f32; 2], steps: u32) -> [f32; 2] {
        let (sin, cos) = (self.speed * steps as f32).to_radians().sin_cos();
        let [dx, dy] = [from[0] - self.about[0], from[1] - self.about[1]];
        [
            self.about[0] + dx * cos + dy * sin,
            self.about[1] - dx * sin + dy * cos,
        ]
    }
}

/// Blenderang's centre (Butcher_Blender_obj Step_0 L9-L0x20): from `from` it moves `out` px a
/// step along `aim` while it is no farther than `reach` from `from`, then `back` px a step toward
/// `home`; the step that finds it within `near` of home still moves, the later ones stand. The
/// check at age `first` sees its first move.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Throw {
    pub from: [f32; 2],
    pub aim: f32,
    pub out: f32,
    pub reach: f32,
    pub back: f32,
    pub home: [f32; 2],
    pub near: f32,
    pub first: u32,
}

impl Throw {
    /// Where it is after `moves` moves, and the move that found it home, if one did.
    pub(crate) fn walk(self, moves: u32) -> ([f32; 2], Option<u32>) {
        let gap = |a: [f32; 2], b: [f32; 2]| (b[0] - a[0]).hypot(b[1] - a[1]);
        let step = |at: [f32; 2], angle: f32, px: f32| {
            let (sin, cos) = angle.to_radians().sin_cos();
            [at[0] + cos * px, at[1] - sin * px]
        };
        let (mut pos, mut back, mut home) = (self.from, false, None);
        for k in 1..=moves {
            if home.is_some() {
                break;
            }
            back |= gap(self.from, pos) > self.reach;
            if !back {
                pos = step(pos, self.aim, self.out);
                continue;
            }
            if gap(pos, self.home) < self.near {
                home = Some(k);
            }
            let way = (pos[1] - self.home[1])
                .atan2(self.home[0] - pos[0])
                .to_degrees();
            pos = step(pos, way, self.back);
        }
        (pos, home)
    }

    /// Where its check at `age` finds it.
    pub(crate) fn at(self, age: u32) -> [f32; 2] {
        self.walk((age + 1).saturating_sub(self.first)).0
    }
}

/// The centre at `age` of a circle that drifts, swirls `below` px under its swirl (Blender's
/// nanoblades, 6 px under a controller placed 6 px under the player) or stays `below` px under
/// the player.
pub(crate) fn centre(drift: Option<Drift>, swirl: Option<Swirl>, below: f32, age: u32) -> [f32; 2] {
    match (drift, swirl) {
        (Some(drift), _) => drift.at(age),
        (None, Some(swirl)) => {
            let [x, y] = swirl.at(age);
            [x, y + below]
        }
        (None, None) => [0., below],
    }
}

#[cfg(test)]
mod tests {
    use super::{Drift, Path, Spin, Swirl, centre};

    fn near(a: [f32; 2], b: [f32; 2]) -> bool {
        (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-3
    }

    #[test]
    fn a_dashing_player_waits_then_steps_onto_its_target_and_stays() {
        let path = Path {
            from: [0.; 2],
            wait: 3,
            spin: None,
            to: [40., 0.],
            speed: 15.,
            moves: 28,
        };
        let at: Vec<[f32; 2]> = (2..7).map(|age| path.at(age)).collect();
        assert_eq!(at, [[0., 0.], [0., 0.], [15., 0.], [30., 0.], [40., 0.]]);
        // A leap that lands first leaves it short.
        let short = Path { moves: 2, ..path };
        assert_eq!(short.at(9), [30., 0.]);
    }

    #[test]
    fn a_spinning_player_turns_round_its_point_before_it_dashes() {
        let path = Path {
            from: [0., 0.],
            wait: 0,
            spin: Some(Spin {
                about: [10., 0.],
                speed: 90.,
                steps: 2,
            }),
            to: [30., 0.],
            speed: 5.,
            moves: 28,
        };
        // Counter-clockwise with y down: from the left of the point to below it, then right.
        assert!(near(path.at(1), [10., 10.]));
        assert!(near(path.at(2), [20., 0.]));
        assert!(near(path.at(3), [25., 0.]));
    }

    #[test]
    fn a_swirling_centre_circles_the_player_from_its_start() {
        let swirl = Swirl {
            radius: 70.,
            speed: 12.,
            at: -45.,
            ..Swirl::default()
        };
        let [x, y] = centre(None, Some(swirl), 0., 0);
        assert!(
            (x - 49.497).abs() < 1e-2 && (y - 49.497).abs() < 1e-2,
            "{x}, {y}"
        );
        let [x, y] = centre(None, Some(swirl), 0., 5);
        assert!(
            (x - 67.615).abs() < 1e-2 && (y + 18.117).abs() < 1e-2,
            "{x}, {y}"
        );
        let drift = Drift {
            from: [1., 2.],
            step: [3., 0.],
        };
        assert_eq!(centre(Some(drift), None, 0., 2), [7., 2.]);
        assert_eq!(centre(None, None, 6., 9), [0., 6.]);
        let riding = Swirl {
            radius: 1.,
            spread: 2.,
            widest: Some(5.),
            narrow: Some(crate::skill_orbit::Narrow { from: 3, step: 4. }),
            ..Swirl::default()
        };
        let out: Vec<f32> = (0..5)
            .map(|age| centre(None, Some(riding), 0., age)[0])
            .collect();
        assert_eq!(out, [1., 3., 5., 5., 1.]);
    }
}
