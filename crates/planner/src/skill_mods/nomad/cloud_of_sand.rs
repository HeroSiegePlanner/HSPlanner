//! Nomad's Cloud of Sand: TalentsNomad case 75 (L0x9c-L0x17b, Sep 16 exe). A use throws a
//! Cloud_of_Sand_obj (944) from the player along the aim, deltaSpeed 8 × (1 + Zephyr), destroyTimer
//! 2.25 s × (1 + Desert's Endurance), 1 + Dust Storm's and Cloud Bender's area big; Cloud Bender
//! slows it to 0.75 and turns it to the cursor every Step (Step_0). The next use, while the cloud
//! is there and without Desert's Echo, lands the player on it (L0xd6-L0x12b): a
//! Cloud_of_Sand_Aoe_obj (943) as big as the cloud for 0.1 s, Sand Twisters' r Orbiting_Tornado_obj
//! 24 px out at 72°·i, each circling where it was made from 32 px out at 2 + 0.5i° a Step, its
//! circle widening 0.25 + 0.25i px a Step, and Field of Quicksand's 3r Sand_Vortex_obj 96 px out
//! at 360°·i/n, growing to 0.35. Desert's Echo throws 2r more clouds 8 px out, 8° apart round the
//! aim (L0x12e-L0x145), and none lands. With Sandbender each cloud leaves a Nomad_Cloud_Trail_obj
//! whenever it is more than 36 px from the last (Step_0), heading its way − 30 + irandom(60) and
//! dealing floor(damage[1] × Sandbender).
//! The landing comes 24 frames after the throw (a use at the base cast rate) where the
//! cloud is, though the player lands on the spot it kept every 3 frames; trails past the view are
//! left out.
use super::sand_carver::{
    VORTEX, VORTEX_FADE, VORTEX_FROM, VORTEX_GROW, VORTEX_SHRINK, VORTEX_TICK, VORTEX_TIMER,
};
use super::sand_tremors::{TORNADO, TORNADO_FADE, TORNADO_TIMER};
use crate::area_diagram::VIEW_WIDTH;
use crate::skill_effects::{Dice, Drift, Orbit};
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::damage_life;
use crate::skill_mods::pyro::{irandom, lengthdir};
use crate::skill_motion::Accel;
use crate::skill_sim::{self, Grow, Placement, Spawn};
use crate::skill_steer::{Steer, Turn, Weave, travel};

const SKILL: &str = "cloud_of_sand";
const ZEPHYR: &str = "zephyr";
const TWISTERS: &str = "sand_twisters";
const ENDURANCE: &str = "deserts_endurance";
const SANDBENDER: &str = "sandbender";
const DUST_STORM: &str = "dust_storm";
const CLOUD_BENDER: &str = "cloud_bender";
const QUICKSAND: &str = "field_of_quicksand";
const ECHO: &str = "deserts_echo";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// The aim, the sim's +x; the cursor is on the dummy along it.
const AIM: f32 = 0.;
/// Casts replayed: throws and landings take turns, each throw rolling its trails' ways.
pub(super) const CASTS: u64 = 8;
/// Create_0, L0xa0 and L0xc1: deltaSpeed 8, × 0.75 with Cloud Bender; L0x9c: destroyTimer 2.25 s.
const CLOUD: &str = "Cloud_of_Sand_obj";
const CLOUD_SPEED: f32 = 8.;
const BENDER_SLOW: f32 = 0.75;
const CLOUD_TIMER: f64 = 135.;
/// Frames from a throw to the next use's landing: a use at the skill's base cast rate, 2.5 a second.
const LANDING: u32 = 24;
/// L0x12e-L0x134: Desert's Echo's clouds 8 px out, 8° apart round the aim.
const ECHO_OUT: f32 = 8.;
const ECHO_FAN: f32 = 8.;
/// Cloud_of_Sand_Aoe_obj Create_0: destroyTimer 0.1 s, one hit.
const AOE: &str = "Cloud_of_Sand_Aoe_obj";
const AOE_TIMER: f64 = 6.;
/// L0x103-L0x106 and Orbiting_Tornado_obj Create_0: 24 px out at 72°·i, 0.75 big, orbitRadius 32.
const TWISTER_OUT: f32 = 24.;
const TWISTER_TURN: f32 = 72.;
const TWISTER_SPEED: f32 = 2.;
const TWISTER_SPEEDUP: f32 = 0.5;
const TWISTER_SPREAD: f32 = 0.25;
const TWISTER_SIZE: f32 = 0.75;
const RADIUS: f32 = 32.;
/// L0x119-L0x121: 96 px out, vortexSize 0.35.
const QUICKSAND_OUT: f32 = 96.;
const QUICKSAND_SIZE: f32 = 0.35;
/// Nomad_Cloud_Trail_obj (Create_0, Step_0): a drop past 36 px heading the cloud's way − 30 +
/// irandom(60), deltaSpeed from 0.25 by 0.1 a Step to 2, its 3° turns flipping after 0.25 s and
/// then every 0.5 s, 0.75 big for destroyTimer 2 s, then fading 0.1 of its 0.65 alpha a Step
/// (Alarm_10), gone the Step that takes it to 0.
const TRAIL: &str = "Nomad_Cloud_Trail_obj";
const TRAIL_GAP: f32 = 36.;
const TRAIL_SWAY: f32 = 30.;
const TRAIL_SPREAD: u32 = 60;
const TRAIL_SPEED: f32 = 2.;
const TRAIL_ACCEL: Accel = Accel {
    from: 0.25,
    step: 0.1,
    rate: 0.,
    steer: Some(Turn::Weave(Weave {
        rate: 3.,
        first: 15,
        every: 30,
    })),
};
const TRAIL_TIMER: f64 = 120.;
const TRAIL_SIZE: f32 = 0.75;
const TRAIL_FADE: u32 = 6;
/// The preview shows this far either side of the player.
const SEEN: f32 = VIEW_WIDTH / 2.;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let cloud = Cloud::of(tree, fx.dummy);
    if cloud.echoes == 0 && !tree.cast.is_multiple_of(2) {
        return cloud.landing();
    }
    cloud.thrown(&mut Dice::of_cast(tree.cast))
}

/// What a use's nodes make of its clouds.
struct Cloud {
    speed: f32,
    size: f32,
    bonus: f32,
    life: u32,
    bender: bool,
    echoes: u32,
    twisters: u32,
    quicksand: u32,
    share: f32,
    stretch: f64,
    dummy: f32,
}

impl Cloud {
    fn of(tree: &Tree, dummy: f32) -> Self {
        let own = |node, key| tree.own(node, key) * PERCENT;
        let count = |node| tree.own(node, "projectile_count") as u32;
        let bender = tree.learned(CLOUD_BENDER);
        let slow = if bender { BENDER_SLOW } else { 1. };
        let area = own(DUST_STORM, "area_of_effect") + own(CLOUD_BENDER, "area_of_effect");
        let timer = CLOUD_TIMER * f64::from(1. + own(ENDURANCE, "skill_duration"));
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        Self {
            speed: CLOUD_SPEED * slow * (1. + own(ZEPHYR, "projectile_speed_pct")),
            size: 1. + area + tree.mods.size_bonus,
            bonus: tree.mods.size_bonus,
            life: damage_life(timer, stretch),
            bender,
            echoes: count(ECHO),
            twisters: count(TWISTERS),
            quicksand: count(QUICKSAND),
            share: own(SANDBENDER, "of_total_damage"),
            stretch,
            dummy,
        }
    }

    /// Frames a thrown cloud flies: to the next use's landing, or its timer with Desert's Echo.
    fn flight(&self) -> u32 {
        if self.echoes > 0 {
            self.life
        } else {
            self.life.min(LANDING)
        }
    }

    /// Where the use's clouds start and their ways: one along the aim, and Desert's Echo's fan.
    fn clouds(&self) -> Vec<([f32; 2], f32)> {
        let n = self.echoes as f32;
        let fan = (0..self.echoes).map(|i| {
            let heading = AIM + ECHO_FAN * (i as f32 - (n - 1.) / 2.);
            (lengthdir(ECHO_OUT, heading), heading)
        });
        std::iter::once(([0.; 2], AIM)).chain(fan).collect()
    }

    /// Cloud Bender's turn to the cursor every Step, of a cloud made at `start`.
    fn steer(&self, start: [f32; 2]) -> Option<Accel> {
        self.bender.then_some(Accel {
            from: self.speed,
            step: 0.,
            rate: 0.,
            steer: Some(Turn::Toward(Steer {
                rate: FULL_TURN,
                toward: [self.dummy - start[0], -start[1]],
                ease: None,
            })),
        })
    }

    /// A throw: the clouds and, with Sandbender, their trails, each heading its way off the cloud's.
    fn thrown(&self, dice: &mut Dice) -> Vec<Spawn> {
        let mut spawns = Vec::new();
        for (start, heading) in self.clouds() {
            spawns.push(self.cloud(start, heading));
            for (frame, at, way) in self.drops(start, heading) {
                let rolled = way - TRAIL_SWAY + irandom(dice, TRAIL_SPREAD);
                spawns.push(self.trail(frame, at, rolled));
            }
        }
        spawns
    }

    fn cloud(&self, start: [f32; 2], heading: f32) -> Spawn {
        Spawn {
            object: CLOUD.into(),
            layout: vec![Placement {
                frame: 0,
                offset: start,
            }],
            heading: Some(heading),
            speed: self.speed,
            accel: self.steer(start),
            scale: Some([self.size; 2]),
            life: Some(self.flight()),
            ..Spawn::default()
        }
    }

    /// When and where the trails of a cloud made at `start` heading `heading` drop, and its way
    /// then: each Step it is more than 36 px from the last drop, within the view.
    fn drops(&self, start: [f32; 2], heading: f32) -> Vec<(u32, [f32; 2], f32)> {
        if self.share <= 0. {
            return Vec::new();
        }
        let path = travel(self.speed, self.steer(start), heading).take(self.flight() as usize);
        let mut last = [0.; 2];
        let mut drops = Vec::new();
        for (age, (at, way)) in path.enumerate().skip(1) {
            if (at[0] - last[0]).hypot(at[1] - last[1]) <= TRAIL_GAP {
                continue;
            }
            last = at;
            let pos = [start[0] + at[0], start[1] + at[1]];
            if pos[0].hypot(pos[1]) > SEEN {
                break;
            }
            drops.push((age as u32, pos, way));
        }
        drops
    }

    fn trail(&self, frame: u32, at: [f32; 2], heading: f32) -> Spawn {
        Spawn {
            object: TRAIL.into(),
            layout: vec![Placement { frame, offset: at }],
            heading: Some(heading),
            speed: TRAIL_SPEED,
            accel: Some(TRAIL_ACCEL),
            scale: Some([TRAIL_SIZE + self.bonus; 2]),
            life: Some(damage_life(TRAIL_TIMER, self.stretch) - FADE_DELAY),
            fade: TRAIL_FADE,
            share: Some(self.share),
            ..Spawn::default()
        }
    }

    /// The next use's landing on the cloud: the burst there, Sand Twisters' tornadoes and Field of
    /// Quicksand's vortices round it.
    fn landing(&self) -> Vec<Spawn> {
        let landed = travel(self.speed, self.steer([0.; 2]), AIM).nth(LANDING as usize);
        let at = landed.map_or([0.; 2], |(at, _)| at);
        let twisters = (0..self.twisters).map(|i| self.twister(at, i));
        let vortices = (0..self.quicksand).map(|i| self.vortex(at, i));
        std::iter::once(self.burst(at))
            .chain(twisters)
            .chain(vortices)
            .collect()
    }

    fn burst(&self, at: [f32; 2]) -> Spawn {
        Spawn {
            object: AOE.into(),
            layout: vec![Placement {
                frame: 0,
                offset: at,
            }],
            scale: Some([self.size; 2]),
            life: Some(damage_life(AOE_TIMER, self.stretch)),
            ..Spawn::default()
        }
    }

    /// Sand Twisters' `i`-th tornado, circling where it is made round the landing at `at`.
    fn twister(&self, at: [f32; 2], i: u32) -> Spawn {
        let heading = TWISTER_TURN * i as f32;
        let [x, y] = lengthdir(TWISTER_OUT, heading);
        let out = [at[0] + x, at[1] + y];
        let spread = TWISTER_SPREAD * (i + 1) as f32;
        Spawn {
            object: TORNADO.into(),
            layout: vec![Placement {
                frame: 0,
                offset: out,
            }],
            scale: Some([TWISTER_SIZE + self.bonus; 2]),
            orbit: Some(Orbit {
                radius: RADIUS + spread,
                spread,
                speed: TWISTER_SPEED + TWISTER_SPEEDUP * i as f32,
                at: heading,
                drift: Some(Drift {
                    from: out,
                    step: [0.; 2],
                }),
                ..Orbit::CIRCLE
            }),
            life: Some(damage_life(TORNADO_TIMER, self.stretch) - FADE_DELAY),
            fade: TORNADO_FADE,
            ..Spawn::default()
        }
    }

    /// Field of Quicksand's `i`-th vortex on the ring round the landing at `at`.
    fn vortex(&self, at: [f32; 2], i: u32) -> Spawn {
        let turn = FULL_TURN * i as f32 / self.quicksand as f32;
        let [x, y] = lengthdir(QUICKSAND_OUT, turn);
        Spawn {
            object: VORTEX.into(),
            layout: vec![Placement {
                frame: 0,
                offset: [at[0] + x, at[1] + y],
            }],
            scale: Some([VORTEX_FROM; 2]),
            grow: Some(Grow {
                step: VORTEX_GROW,
                max: Some(QUICKSAND_SIZE),
                ..Grow::default()
            }),
            tick: VORTEX_TICK,
            life: Some(damage_life(VORTEX_TIMER, self.stretch) - FADE_DELAY),
            fade: VORTEX_FADE - 1,
            shrink: VORTEX_SHRINK,
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "cloud_of_sand_parity_tests.rs"]
mod parity;
