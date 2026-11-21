//! Objects that home on their own: each Step they turn toward their target at a growing rate
//! (gml_Script_LoadHomingStep) and end once their centre stands on it (position_meeting).
use crate::skill_sim::Spawn;

/// The dummy's collision circle: a centre inside it meets the dummy.
const DUMMY_RADIUS: f32 = 12.;
/// GameMaker's epsilon when it compares reals.
const EPSILON: f32 = 1e-5;

/// Frames from its making to the first homing Step of a Frost Sunder icicle Dissecting Vortex
/// turned back, made the frame after its hit: frostHomingTimer 0.25 s (ProjectileCollision18Jotunn
/// case 13 L0x103) counted down from the hit's Step (icicle Step_0 L0x26-L0x29).
pub(crate) const VORTEX_WAIT: u32 = 14;

/// Objects whose own Step homes and ends on touching: Exo_Solar_Flare_obj Create_0 (turnRate 1.75)
/// and Step_0 L0x13-L0x16 (0.025 more a Step, straight at it from 5) and L0x1f-L0x22; Fireflies'
/// Pyromancer_Fire_Ball_Fly_obj the same from 3.5 (Create_0, Step_0 L5-L7), its direction left
/// at GameMaker's 0; Scorching Harvester's soul from 2 (Create_0, Step_0 L8-L0x12). A Frost
/// Sunder icicle Dissecting Vortex turned back homes from turnRate 2 (Create_0 L0x13), 0.2 more a
/// Step (Step_0 L0x18, LoadHomingStep), straight at it from 6 (L0x17-L0x1a, which sets only its
/// direction, so it keeps facing its last turn), and only stops homing where its centre meets the
/// enemy (L0x1d-L0x1f).
const HOMERS: [(&str, Homing); 4] = [
    (
        "Exo_Solar_Flare_obj",
        Homing {
            turn: 1.75,
            gain: 0.025,
            snap: 5.,
            start: None,
            wait: 1,
            passes: false,
            keeps_facing: false,
        },
    ),
    (
        "Pyromancer_Fire_Ball_Fly_obj",
        Homing {
            turn: 3.5,
            gain: 0.025,
            snap: 5.,
            start: Some(0.),
            wait: 1,
            passes: false,
            keeps_facing: false,
        },
    ),
    (
        "Pyromancer_Scorching_Harvester_obj",
        Homing {
            turn: 2.,
            gain: 0.025,
            snap: 5.,
            start: None,
            wait: 1,
            passes: false,
            keeps_facing: false,
        },
    ),
    (
        "Jotunn_Frost_Sunder_Icicle_obj:Vortex",
        Homing {
            turn: 2.,
            gain: 0.2,
            snap: 6.,
            start: None,
            wait: VORTEX_WAIT,
            passes: true,
            keeps_facing: true,
        },
    ),
];

/// The direction turns toward the target by at most the turn rate, which starts at `turn` and
/// grows by `gain` a Step; from `snap` on the object faces its target outright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Homing {
    pub turn: f32,
    pub gain: f32,
    pub snap: f32,
    /// The direction it starts from when nothing sets one, whatever it is made with.
    pub start: Option<f32>,
    /// Its age at its first homing Step; until then it flies straight.
    pub wait: u32,
    /// Meeting its target ends its homing, not the object.
    pub passes: bool,
    /// Pointing straight at its target turns only its direction: it keeps facing its last turn.
    pub keeps_facing: bool,
}

/// What an instance does on its own: homes unless it circles (isOrbital skips the homing) and
/// ends when its centre meets the enemy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Seeker {
    homing: Option<Homing>,
}

impl Seeker {
    /// The seeker of an instance of `spawn`, when its object homes on its own.
    pub(crate) fn of(spawn: &Spawn) -> Option<Self> {
        let (_, homing) = HOMERS.iter().find(|(object, _)| *object == spawn.object)?;
        Some(Self {
            homing: spawn.orbit.is_none().then_some(*homing),
        })
    }

    /// The direction it starts from instead of the one it is made with.
    pub(crate) fn start(self) -> Option<f32> {
        self.homing.and_then(|homing| homing.start)
    }

    /// Whether meeting its target only ends its homing.
    pub(crate) fn passes(self) -> bool {
        self.homing.is_some_and(|homing| homing.passes)
    }

    /// Whether the Step at `age` points it straight at its target and leaves it facing as it was.
    pub(crate) fn freezes(self, age: u32) -> bool {
        self.homing.is_some_and(|homing| {
            homing.keeps_facing && age >= homing.wait && homing.rate(age) >= homing.snap - EPSILON
        })
    }

    /// The Step at `age` (the first being 1) at `pos`: its angle turned toward `enemy`, and
    /// whether its centre meets it; one still waiting to home neither turns nor looks.
    pub(crate) fn step(self, age: u32, pos: [f32; 2], enemy: [f32; 2], angle: f32) -> (f32, bool) {
        if self.homing.is_some_and(|homing| age < homing.wait) {
            return (angle, false);
        }
        let turned = self
            .homing
            .map_or(angle, |homing| homing.steer(age, pos, enemy, angle));
        let meets = (enemy[0] - pos[0]).hypot(enemy[1] - pos[1]) <= DUMMY_RADIUS;
        (turned, meets)
    }
}

impl Homing {
    /// The direction after the Step at `age`: turned toward `enemy` by at most its rate.
    pub(crate) fn steer(self, age: u32, pos: [f32; 2], enemy: [f32; 2], angle: f32) -> f32 {
        let toward = point_direction(pos, enemy);
        let rate = self.rate(age);
        if rate >= self.snap - EPSILON {
            return toward;
        }
        let difference = angle_difference(toward, angle);
        angle + difference.abs().min(rate).copysign(difference)
    }

    /// Its turn rate at the Step at `age`.
    fn rate(self, age: u32) -> f32 {
        self.turn + self.gain * age.saturating_sub(self.wait) as f32
    }
}

/// GameMaker's point_direction: degrees counter-clockwise with y down.
pub(crate) fn point_direction(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

/// GameMaker's angle_difference: the shortest turn from `from` to `to`, in [-180, 180).
pub(crate) fn angle_difference(to: f32, from: f32) -> f32 {
    (to - from + 180.).rem_euclid(360.) - 180.
}

#[cfg(test)]
mod tests {
    use super::{Homing, Seeker, angle_difference};
    use crate::skill_effects::Orbit;
    use crate::skill_sim::Spawn;

    const FLARE: Homing = Homing {
        turn: 1.75,
        gain: 0.025,
        snap: 5.,
        start: None,
        wait: 1,
        passes: false,
        keeps_facing: false,
    };

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    #[test]
    fn the_turn_is_capped_by_a_rate_that_grows_each_step() {
        let mut angle = 90.;
        let mut turns = Vec::new();
        for age in 1..=4 {
            let next = FLARE.steer(age, [0., 0.], [100., 0.], angle);
            turns.push(angle - next);
            angle = next;
        }
        for (turn, expected) in turns.iter().zip([1.75, 1.775, 1.8, 1.825]) {
            assert!(near(*turn, expected), "{turns:?}");
        }
    }

    #[test]
    fn a_turn_smaller_than_the_rate_faces_the_target_at_once_either_way() {
        assert!(near(FLARE.steer(1, [0., 0.], [100., 0.], 1.), 0.));
        assert!(near(FLARE.steer(1, [0., 0.], [100., 0.], -1.), 0.));
        assert!(near(FLARE.steer(1, [0., 0.], [100., 0.], -30.), -28.25));
        assert!(near(FLARE.steer(1, [0., 0.], [0., -100.], 350.), 351.75));
    }

    #[test]
    fn from_the_snap_rate_on_it_faces_the_target_outright() {
        let capped = FLARE.steer(130, [0., 0.], [100., 0.], 90.);
        assert!(near(capped, 90. - 4.975), "{capped}");
        assert!(near(FLARE.steer(131, [0., 0.], [100., 0.], 90.), 0.));
    }

    #[test]
    fn angle_differences_take_the_shorter_way_round() {
        assert!(near(angle_difference(10., 350.), 20.));
        assert!(near(angle_difference(350., 10.), -20.));
        assert!(near(angle_difference(0., 720.), 0.));
    }

    fn spawn(object: &str, orbit: Option<Orbit>) -> Spawn {
        Spawn {
            object: object.into(),
            orbit,
            ..Spawn::default()
        }
    }

    #[test]
    fn a_firefly_starts_heading_right_whatever_it_is_made_with_then_homes() {
        use crate::skill_motion::Course;
        let fly = spawn("Pyromancer_Fire_Ball_Fly_obj", None);
        let mut course = Course::new(&fly, 135.);
        let mut end = 600;
        assert_eq!(course.home([0., -40.], [160., 0.], 135., &mut end), 0.);
        let turned = course.home([6., -40.], [160., 0.], 0., &mut end);
        assert!(near(turned, -3.5), "{turned}");
        let flare = spawn("Exo_Solar_Flare_obj", None);
        assert_eq!(
            Course::new(&flare, 12.).home([24., 0.], [160., 0.], 12., &mut end),
            12.
        );
    }

    #[test]
    fn a_vortex_icicle_flies_straight_until_its_wait_then_turns_faster_each_step() {
        let icicle = Seeker::of(&spawn("Jotunn_Frost_Sunder_Icicle_obj:Vortex", None));
        let icicle = icicle.expect("a seeker");
        assert!(icicle.passes());
        let wait = super::VORTEX_WAIT;
        assert_eq!(
            icicle.step(wait - 1, [200., 0.], [100., 0.], 0.),
            (0., false)
        );
        let (first, _) = icicle.step(wait, [200., 0.], [100., 0.], 90.);
        assert!(near(first, 92.), "{first}");
        let (second, _) = icicle.step(wait + 1, [200., 0.], [100., 0.], 90.);
        assert!(near(second, 92.2), "{second}");
        // From turnRate 6, 20 Steps on, it heads straight at its target, its sprite left as it was.
        assert!(!icicle.freezes(wait + 19) && icicle.freezes(wait + 20));
        let (snapped, meets) = icicle.step(wait + 20, [200., 10.], [100., 0.], 90.);
        assert!(near(snapped, 174.2894) && !meets, "{snapped}");
        assert!(icicle.step(wait, [104., 0.], [100., 0.], 0.).1);
    }

    #[test]
    fn only_a_flare_seeks_and_an_orbiting_one_only_touches() {
        assert!(Seeker::of(&spawn("Explosion_Item_obj", None)).is_none());
        let flare = Seeker::of(&spawn("Exo_Solar_Flare_obj", None)).expect("a seeker");
        let (turned, meets) = flare.step(1, [0., 0.], [100., 0.], 90.);
        assert!(near(turned, 88.25) && !meets);
        let circling = Seeker::of(&spawn("Exo_Solar_Flare_obj", Some(Orbit::CIRCLE)));
        let circling = circling.expect("a seeker");
        assert_eq!(circling.step(1, [100., 11.], [100., 0.], 90.), (90., true));
        assert!(!circling.step(1, [100., 13.], [100., 0.], 90.).1);
    }
}
