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
/// Advanced Metabolism's Demonspawn_Blood_Bolt_obj: Player_Damage_Parent_obj's homingRate 5, its
/// Mask_Circle_24x_spr box 12 px each way.
const BLOOD_BOLT_TURN: f32 = 5.;
const BLOOD_BOLT_HALF: f32 = 12.;
/// Necromancer_Bone_Spirit_spr's mask box, 23 by 22 px.
const SHRED_HALF: f32 = 11.5;
/// Plague Radiator's cloud: Player_Damage_Parent_obj's homingRate 5 (its own turnRate 6 is read
/// by nothing), Plague_Doctor_Miasma_spr's box 22 px each way.
const TOXIC_CLOUD_TURN: f32 = 5.;
const TOXIC_CLOUD_HALF: f32 = 22.;
/// The base volley of 3's turnRate; the cast sets 5 - 2/n on its spirits (Spawn::turn_rate).
const RESTLESS_SPIRIT_TURN: f32 = 5. - 2. / 3.;
/// StepDamageParentHoming (0x1452d3550 L6-L0xf): within this many px between bounding boxes it
/// faces the target outright.
const GAP: f32 = 16.;
/// Clusterducks' duck flies straight for its homingTimer of 1 s (Create_0 L0x9, Step_0 L0x8-L0x9),
/// then faces the nearest enemy within 240 px outright (Step_0 L0xb-L0x13).
const DUCK_WAIT: u32 = 61;
const DUCK_REACH: f32 = 240.;
/// Homing Flames' fireball flies straight for its homingTimer of 0.25 s (Create_0 L0x10), then
/// faces the nearest enemy within 280 px outright (Step_0 L0xf-L0x24).
const FIREBALL_WAIT: u32 = 15;
const FIREBALL_REACH: f32 = 280.;
/// Smart Bone's fragment: 8° a Step from age 2, never more.
const BONE: Homing = Homing {
    turn: 8.,
    gain: 0.,
    snap: f32::INFINITY,
    start: None,
    wait: 2,
    passes: false,
    keeps_facing: false,
    boxed: None,
    within: None,
};

/// Objects whose own Step homes and ends on touching: Exo_Solar_Flare_obj Create_0 (turnRate 1.75)
/// and Step_0 L0x13-L0x16 (0.025 more a Step, straight at it from 5) and L0x1f-L0x22; Fireflies'
/// Pyromancer_Fire_Ball_Fly_obj the same from 3.5 (Create_0, Step_0 L5-L7), its direction left
/// at GameMaker's 0; Scorching Harvester's soul from 2 (Create_0, Step_0 L8-L0x12). A Frost
/// Sunder icicle Dissecting Vortex turned back homes from turnRate 2 (Create_0 L0x13), 0.2 more a
/// Step (Step_0 L0x18, LoadHomingStep), straight at it from 6 (L0x17-L0x1a, which sets only its
/// direction, so it keeps facing its last turn), and only stops homing where its centre meets the
/// enemy (L0x1d-L0x1f). Smart Bone's Demonspawn_Bone_Fragment_obj turns at most homingRate 8 a
/// Step (TalentsDemonSpawn L0x7a) from its Step at age 2, when Player_Damage_Parent_obj Alarm_11
/// pushes StepDamageParentHoming (0x1452d3550); that faces it outright within a 16 px gap of
/// bounding boxes, which the 8° turn leaves to the sim, and ends homing there for projType 0 (the
/// `:Smart` one, which flies on). A fragment of projType 1 stops where its centre meets the enemy
/// (StepDamageParentCheckCollisions L0x62-L0x70), homing or not. Master of Boneology's
/// Demonspawn_Bone_Barrage_obj homes the same way (Controller Step_0 L0x1f-L0x21: homingRate 8
/// unless it swirls), turning its image_angle too, and flies on (the `:Homing` one). Malignance's
/// Demon_Slayer_Possessed_Bullet_Ghost_obj homes from turnRate 3 (Create_0 L10), 0.025 more a
/// Step and straight at it from 5 (Step_0 L6-L9), its direction left at GameMaker's 0. Bone
/// Spirit's Necromancer_Bone_Spirit_obj the same from 3 (Create_0 L0xa, Step_0 L0x5-L0x9), on
/// the heading it is made with; its shreds home as Smart Bone's fragments at homingRate 5
/// (isHoming, homingTarget the lone dummy instance_nth_nearest clamps to), the 24 px box of
/// Necromancer_Bone_Spirit_spr's mask, and fly on (projType 0).
/// Restless Spirits' White_Mage_Restless_Spirit_obj takes the nearest enemy within 500 px (Step_0
/// 0x14b3270d0), homes from turnRate 5 - 2/n (TalentsWhiteMage#237 L0x157), 0.025 more a Step
/// (LoadHomingStep) and straight at it from 5, and its projType 1 ends it where its centre meets
/// the enemy. Plague Radiator's Plague_Doctor_Toxic_Flask_Cloud_obj homes on the nearest enemy
/// (Toxic_Flask_obj Step_0 L0x29-L0x31) as a fragment of projType 0 does and drifts on through it.
const HOMERS: [(&str, Homing); 15] = [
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
            boxed: None,
            within: None,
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
            boxed: None,
            within: None,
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
            boxed: None,
            within: None,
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
            boxed: None,
            within: None,
        },
    ),
    ("Demonspawn_Bone_Fragment_obj", BONE),
    (
        "Demonspawn_Bone_Fragment_obj:Smart",
        Homing {
            passes: true,
            ..BONE
        },
    ),
    (
        "Demonspawn_Bone_Barrage_obj:Homing",
        Homing {
            passes: true,
            ..BONE
        },
    ),
    (
        "Demonspawn_Blood_Bolt_obj:Homing",
        Homing {
            turn: BLOOD_BOLT_TURN,
            boxed: Some(BLOOD_BOLT_HALF),
            ..BONE
        },
    ),
    (
        "Demon_Slayer_Possessed_Bullet_Ghost_obj",
        Homing {
            turn: 3.,
            gain: 0.025,
            snap: 5.,
            start: Some(0.),
            wait: 1,
            passes: false,
            keeps_facing: false,
            boxed: None,
            within: None,
        },
    ),
    (
        "Necromancer_Bone_Spirit_obj",
        Homing {
            turn: 3.,
            gain: 0.025,
            snap: 5.,
            start: None,
            wait: 1,
            passes: false,
            keeps_facing: false,
            boxed: None,
            within: None,
        },
    ),
    (
        "Necromancer_Bone_Spirit_Shred_obj",
        Homing {
            turn: 5.,
            passes: true,
            boxed: Some(SHRED_HALF),
            ..BONE
        },
    ),
    (
        "Plague_Doctor_Toxic_Flask_Cloud_obj:Radiator",
        Homing {
            turn: TOXIC_CLOUD_TURN,
            passes: true,
            boxed: Some(TOXIC_CLOUD_HALF),
            ..BONE
        },
    ),
    (
        "White_Mage_Restless_Spirit_obj",
        Homing {
            turn: RESTLESS_SPIRIT_TURN,
            gain: 0.025,
            snap: 5.,
            start: None,
            wait: 2,
            passes: false,
            keeps_facing: false,
            boxed: None,
            within: None,
        },
    ),
    (
        "Samurai_Exploding_Bolas_Cluster_Duck_obj",
        Homing {
            turn: 0.,
            gain: 0.,
            snap: 0.,
            start: None,
            wait: DUCK_WAIT,
            passes: false,
            keeps_facing: false,
            boxed: None,
            within: Some(DUCK_REACH),
        },
    ),
    (
        "Shaman_Totem_Fire_Projectile_obj:Homing",
        Homing {
            turn: 0.,
            gain: 0.,
            snap: 0.,
            start: None,
            wait: FIREBALL_WAIT,
            passes: true,
            keeps_facing: false,
            boxed: None,
            within: Some(FIREBALL_REACH),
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
    /// Half its bounding box at scale 1, when StepDamageParentHoming faces it at its target once
    /// that box is `GAP` px or less from the target's.
    pub boxed: Option<f32>,
    /// It homes only on a target nearer than this many px; farther, it flies straight on.
    pub within: Option<f32>,
}

/// What an instance does on its own: homes unless it circles (isOrbital skips the homing) and
/// ends when its centre meets the enemy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Seeker {
    homing: Option<Homing>,
    /// Half its bounding box at its scale, when it faces its target from `GAP` px.
    half: Option<f32>,
}

impl Seeker {
    /// The seeker of an instance of `spawn`, when its object homes on its own.
    pub(crate) fn of(spawn: &Spawn) -> Option<Self> {
        let (_, homing) = HOMERS.iter().find(|(object, _)| *object == spawn.object)?;
        let scale = spawn.scale.map_or(1., |scale| scale[0]);
        let homing = Homing {
            turn: spawn.turn_rate.unwrap_or(homing.turn),
            ..*homing
        };
        Some(Self {
            homing: spawn.orbit.is_none().then_some(homing),
            half: homing.boxed.map(|half| half * scale),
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
        let distance = (enemy[0] - pos[0]).hypot(enemy[1] - pos[1]);
        let waits = |homing: Homing| {
            age < homing.wait || homing.within.is_some_and(|within| distance >= within)
        };
        if self.homing.is_some_and(waits) {
            return (angle, false);
        }
        let close = self
            .half
            .is_some_and(|half| box_gap(pos, enemy, half) <= GAP);
        let turned = match self.homing {
            Some(_) if close => point_direction(pos, enemy),
            Some(homing) => homing.steer(age, pos, enemy, angle),
            None => angle,
        };
        let meets = distance <= DUMMY_RADIUS;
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

/// GameMaker's distance_to_object from a box `half` px each way round `pos` to the dummy's.
pub(crate) fn box_gap(pos: [f32; 2], enemy: [f32; 2], half: f32) -> f32 {
    let apart = |a: f32, b: f32| ((a - b).abs() - half - DUMMY_RADIUS).max(0.);
    apart(pos[0], enemy[0]).hypot(apart(pos[1], enemy[1]))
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
        boxed: None,
        within: None,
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
