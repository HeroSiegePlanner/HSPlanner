//! A falling damage object that bounces where it lands instead of ending there, as
//! Jotunn_Frozen_Boulder_obj's Step_0 bounces the boulder, and turns back off the enemy its centre
//! meets, as StepDamageParentCheckCollisions turns a projType 1 projectile (Sep 16 exe).
use crate::skill_sim::{DUMMY_RADIUS, Instance, Spawn};
use serde::Deserialize;

/// StepDamageParentCheckCollisions L0x65: direction -= 180.
const TURN_BACK: f32 = 180.;
/// Step_0 L0x24: a rolling object stays 1 px up once it lands.
const ROLL_HEIGHT: f32 = 1.;

/// What a falling object does where it lands (Jotunn_Frozen_Boulder_obj Step_0 L0x22-L0x4c): it
/// bounces `count` times, each bounce starting it again `height` px up at `lift` px a frame,
/// forgetting whom it hit before the next frame's hit check, leaving that bounce's `lands` and
/// then growing by `swell` and `grows`; the landing past its bounces sets alarm[10], so it flies
/// on, still deadly, until Alarm_10 ends it `linger` frames later.
#[derive(Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Hops {
    pub count: u32,
    pub height: f32,
    pub lift: f32,
    pub linger: u32,
    /// Stops falling at its first landing and rolls on without bouncing (L0x23-L0x25).
    pub rolls: bool,
    /// Added to its scale at each bounce (L0x3e-L0x3f).
    pub swell: f32,
    /// Share its damage grows by at each bounce, for its hits and what it makes later (L0x3d).
    pub grows: f32,
    /// What each bounce leaves where it lands, by bounce, with the damage it had before growing.
    pub lands: Vec<Vec<Spawn>>,
    /// Keeps its mask unturned (image_angle 0) whatever way it flies, until a recoil turns it.
    pub upright: bool,
    /// StepDamageParentCheckCollisions L0x62-L0x70 for a projType 1 projectile: where its centre
    /// meets the enemy it turns back while it has bounces left; with none left and no alarm[10]
    /// set, it stops on the enemy, unseen, and ends this many frames later.
    pub recoil: Option<u32>,
}

/// How far an object of a spawn with hops is through them.
#[derive(Default)]
pub(crate) struct Hopping {
    bounced: u32,
    rolling: bool,
    /// Past its last landing, waiting for Alarm_10.
    lingering: bool,
    stopped: bool,
    /// Its mask's turn once a recoil turned it.
    turned: Option<f32>,
}

impl Hops {
    /// What the `bounce`-th bounce of an object of `spawn` leaves where it lands.
    pub(crate) fn lands(spawn: &Spawn, bounce: usize) -> impl Iterator<Item = &Spawn> {
        let hops = spawn.hops.iter();
        hops.flat_map(move |hops| hops.lands.get(bounce)).flatten()
    }
}

impl Instance<'_> {
    /// Its Step's collision check, before the frame's motion: where its centre meets `enemy` it
    /// turns back, or stops there, unseen from the next frame on.
    pub(crate) fn recoil(&mut self, enemy: [f32; 2]) {
        let hops = self.spawn.hops.as_deref();
        let Some((stops, count)) = hops.and_then(|hops| Some((hops.recoil?, hops.count))) else {
            return;
        };
        if self.hopping.stopped {
            self.scale = [0.; 2];
            return;
        }
        let off = (enemy[0] - self.pos[0]).hypot(enemy[1] - self.pos[1]);
        if off > DUMMY_RADIUS as f32 {
            return;
        }
        if self.hopping.bounced < count {
            self.angle -= TURN_BACK;
            self.hopping.turned = Some(self.angle);
        } else if !self.hopping.lingering {
            // L0x6b-L0x70: on the enemy, deltaSpeed 0; the speed Begin Step set still moves it.
            let (sin, cos) = self.angle.to_radians().sin_cos();
            self.pos = [enemy[0] + cos * self.speed, enemy[1] - sin * self.speed];
            self.speed = 0.;
            self.end = self.end.min(self.age + stops);
            self.hopping.stopped = true;
        }
    }

    /// Its Step after its fall: whether it ended by landing, and the bounce it made in this frame
    /// with the growth its hits had before it.
    pub(crate) fn land(&mut self) -> (bool, Option<(usize, f32)>) {
        let landed = self.fall.is_some_and(|[height, ..]| height <= 0.);
        let Some(hops) = self.spawn.hops.as_deref() else {
            return (landed, None);
        };
        if !landed || self.hopping.rolling || self.hopping.lingering {
            return (false, None);
        }
        if hops.rolls {
            self.fall = Some([ROLL_HEIGHT, 0., 0.]);
            self.hopping.rolling = true;
            return (false, None);
        }
        if self.hopping.bounced >= hops.count {
            self.end = self.end.min(self.age + hops.linger);
            self.hopping.lingering = true;
            return (false, None);
        }
        let made = (self.hopping.bounced as usize, self.grown());
        self.hopping.bounced += 1;
        self.fall = (self.fall).map(|[.., gravity]| [hops.height, hops.lift, gravity]);
        self.scale = self.scale.map(|s| s + hops.swell);
        self.carry *= 1. + hops.grows;
        (false, Some(made))
    }

    /// The turn of its mask and sprite: its flight's, the one its homing left it facing, or none
    /// while it is upright until a recoil.
    pub(crate) fn facing(&self) -> f32 {
        let upright = self.spawn.hops.as_deref().is_some_and(|hops| hops.upright);
        match self.hopping.turned {
            Some(turned) => turned,
            None if upright => 0.,
            None => self.course.facing().unwrap_or(self.angle),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Hops;
    use crate::skill_sim::{Fall, SkillFx, Spawn, Timeline, replay_use};

    const BOULDER: &str = "Jotunn_Frozen_Boulder_obj";

    /// A boulder 10 px out at 2.5 px a frame, falling from 10 px at 1 px a frame up under 0.1.
    fn boulder(hops: Hops) -> Spawn {
        Spawn {
            object: BOULDER.into(),
            offset: 10.,
            speed: 2.5,
            scale: Some([0.8; 2]),
            life: Some(211),
            fall: Some(Fall {
                height: 10.,
                height_step: 0.,
                z_speed: 1.,
                gravity: 0.1,
            }),
            hops: Some(Box::new(hops)),
            ..Spawn::default()
        }
    }

    fn bounces(count: u32) -> Hops {
        Hops {
            count,
            height: 8.,
            lift: 1.5,
            linger: 9,
            upright: true,
            ..Hops::default()
        }
    }

    fn play(spawns: &[Spawn], dummy: f32, count: u32) -> Timeline {
        let fx = SkillFx {
            dummy,
            fan: 12.,
            skew: 0.,
            random: false,
            spawn: Vec::new(),
        };
        let hitbox = crate::hitbox::skill("frozen_boulder").expect("frozen boulder hitboxes");
        replay_use(&fx, hitbox, spawns, count, 0)
    }

    /// The ages of the boulder's steps that bounce it, and the age it is drawn at last.
    fn landings(timeline: &Timeline) -> (Vec<u32>, u32) {
        let drawn = timeline.frames.iter().flatten();
        let boulder: Vec<_> = drawn.filter(|s| s.object.name == BOULDER).collect();
        let low = boulder
            .windows(2)
            .filter(|w| w[1].height > w[0].height + 4.);
        let ages = low.map(|w| w[0].age).collect();
        (ages, boulder.last().map_or(0, |s| s.age))
    }

    #[test]
    fn a_hopping_object_bounces_off_each_landing_and_flies_on_nine_frames_after_the_last() {
        let timeline = play(&[boulder(bounces(2))], 160., 1);
        // 27 gravity steps from age 2 land it at age 28, then 34 a bounce; alarm[10] = 9 at 96
        // ends it before its step at 105.
        let (ages, last) = landings(&timeline);
        assert_eq!((ages, last), (vec![28, 62], 105));
    }

    #[test]
    fn a_bounce_makes_it_forget_whom_it_hit_before_the_next_frames_check() {
        // First contact at age 45 (x 122.5); the landing at 62 clears the map for the check at 63.
        assert_eq!(play(&[boulder(bounces(2))], 160., 1).hits, [45, 63]);
    }

    #[test]
    fn a_rolling_object_settles_one_px_up_and_hits_each_enemy_once() {
        let rolling = boulder(Hops {
            rolls: true,
            ..bounces(2)
        });
        let timeline = play(&[rolling], 160., 1);
        assert_eq!(timeline.hits, [45]);
        let last = timeline.frames.iter().flatten().last().expect("a boulder");
        assert_eq!((last.height, last.age), (1., 211));
    }

    #[test]
    fn a_recoil_turns_it_back_where_its_centre_meets_the_enemy_while_it_has_bounces_left() {
        let recoiling = boulder(Hops {
            recoil: Some(3),
            ..bounces(2)
        });
        let timeline = play(&[recoiling], 160., 1);
        let drawn = timeline.frames.iter().flatten();
        let farthest = drawn.map(|s| s.pos[0]).fold(0., f32::max);
        // Its centre reaches the dummy's circle at x 150 (age 56) and flies back from there.
        assert!((farthest - 150.).abs() < 1e-3, "{farthest}");
        assert_eq!(timeline.hits, [45, 63]);
    }

    #[test]
    fn with_no_bounce_left_a_recoil_stops_it_on_the_enemy_and_ends_it_three_frames_later() {
        let slow = Spawn {
            speed: 1.875,
            ..boulder(Hops {
                recoil: Some(3),
                ..bounces(2)
            })
        };
        let timeline = play(&[slow], 160., 1);
        let drawn: Vec<_> = timeline.frames.iter().flatten().collect();
        let stop = drawn.iter().find(|s| s.pos[0] > 160.).expect("a stop");
        // Its centre is in the circle at the step of age 75, after its last bounce (62): it lands
        // on the dummy, Begin Step's speed carries it 1.875 px on, and Alarm_10 comes at 78.
        assert!(
            (stop.pos[0] - 161.875).abs() < 1e-3 && stop.age == 76,
            "{:?}",
            stop.pos
        );
        let last = drawn.last().expect("a boulder");
        assert_eq!((last.age, last.scale), (78, [0.; 2]));
    }

    #[test]
    fn an_upright_object_keeps_its_mask_unturned_while_it_flies_off_the_aim() {
        let timeline = play(&[boulder(bounces(2))], 160., 2);
        let drawn = timeline.frames.iter().flatten();
        assert!(drawn.clone().any(|s| s.pos[1] != 0.));
        assert!(drawn.clone().all(|s| s.angle == 0.));
    }
}
