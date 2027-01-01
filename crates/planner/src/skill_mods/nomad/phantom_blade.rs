//! Nomad's Phantom Blade: TalentsNomad case 90 (Sep 16 exe, L0x5f2-L0x65c) makes a
//! Phantom_Blade_obj sentry at the cursor; with Spirit Blades it circles the player instead, 64 px
//! out from the cursor's way and 4° a frame, the circle setting its x and y even as it swings.
//! Step_0 tests its range at age 16 and every sF × 60 + 1 frames after; 26 frames after a test the
//! dummy passes, past image_index 6, it makes 1 + Twice the Price's roll Hitbox_obj 8 px out
//! toward where the test saw the dummy (a blade swung over 32 px off its test spot by the circle
//! turns back toward that spot), 10° apart, the j-th deadly from 3 + 9j frames, or with
//! Dimensional Ghostblade r more Flying_Scimitar_obj instead, asleep until 1 + 9j frames and flying
//! out and back to the blade. One blade swings once: the engine counts the blades and their swings.
use super::flying_scimitar::{FIRST_MOVE, SCIMITAR, spun, way_home};
use crate::skill_centre::Throw;
use crate::skill_effects::{Dice, Orbit};
use crate::skill_mods::Tree;
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::pyro::toward;
use crate::skill_sim::{self, DUMMY_RADIUS, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "phantom_blade";
const BLADE: &str = "Phantom_Blade_obj";
/// The blade before its first swing, idle; the swinging one takes over 16 frames before its test.
const IDLE: &str = "Phantom_Blade_obj:Idle";
const AGILITY: &str = "phantom_agility";
const REACH: &str = "ghostly_reach";
const TIME: &str = "essence_of_time";
const TWICE: &str = "twice_the_price";
const PULSE: &str = "malevolent_pulse";
const SPIRIT: &str = "spirit_blades";
const GHOSTBLADE: &str = "dimensional_ghostblade";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Twice the Price's second hitbox shows now and then.
pub(super) const CASTS: u64 = 8;
const SECOND: f64 = 60.;
/// destroyTimer: the S11 8 s × (1 + Essence of Time).
const DURATION: f64 = 8.;
/// Create_0 shootCooldown 15: the first range test's Step.
const TEST: u32 = 16;
/// Step_0: shootCooldown sF × 60 after each test, sF = max(1.5 − 0.004 × extraAttackSpeed, 0.2).
const COOLDOWN: f64 = 1.5;
const COOLDOWN_CUT: f64 = 0.004;
const COOLDOWN_FLOOR: f64 = 0.2;
/// attackRange 96 × (1 + Ghostly Reach) over distance_to_object from the blade's box
/// (Nomad_Phantom_Blade_spr, origin 9, 29, box 0-14 × 0-35) to the dummy's.
const RANGE: f32 = 96.;
const BOX: [f32; 4] = [-9., -29., 5., 6.];
/// The swing, 14 frames a second from the test, passes image_index 6 26 frames on.
const WINDUP: u32 = 26;
/// Step_0 L0x36-L0x37: a swinging blade farther than this from its test spot faces back to it.
const ANCHOR: f32 = 32.;
/// Other_7: the 8-frame swing ends and the blade idles again.
const SWUNG: u32 = 51;
/// Frames the preview keeps the blade after the last of its swing is gone.
const LINGER: u32 = 30;
/// Neither the case nor Create_0 scales the blade itself.
const BLADE_SCALE: f32 = 1.;
/// Hitbox_obj with sprite_index projSprite (Nomad_Phantom_Blade_Hitbox_spr) made lengthdir(8)
/// out, deadly from alarm[0] = 3 + 9j until its Alarm_1 2 frames on.
const HITBOX: &str = "Hitbox_obj:Hit";
const OUT: f32 = 8.;
const HITBOX_ACTIVE: u32 = 3;
const HITBOX_LIFE: u32 = 6;
const STAGGER: u32 = 9;
const FAN: f32 = 10.;
/// hitboxSize 1.5 (1 + Malevolent Pulse); a scimitar 0.625 of it.
const HITBOX_SCALE: f32 = 1.5;
const SCIMITAR_SIZE: f32 = 0.625;
/// Flying_Scimitar_obj Create_0: deltaSpeed 12, returnTimer 0.7 s.
const SCIMITAR_SPEED: f32 = 12.;
const RETURN_TIMER: u32 = 42;
/// Create_0 orbitRadius 64, orbit_speed 4.
const ORBIT_RADIUS: f32 = 64.;
const ORBIT_SPEED: f32 = 4.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(spawns, tree, fx.dummy, &mut Dice::of_cast(tree.cast))
}

/// The use with the dummy `dummy` px out, Twice the Price's roll decided by `fate`.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, dummy: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let blade = Blade::new(tree, dummy);
    let second = tree
        .proc(TWICE, "")
        .map_or(0., |(chance, _)| fate.split(chance)[0]);
    let swings = [(1, 1. - second), (2, second)].into_iter();
    let swings = swings.filter(|&(_, weight)| weight > 0.);
    let test = blade.test();
    let pieces: Vec<Spawn> = test.map_or_else(Vec::new, |test| {
        let swing = |(made, weight)| blade.swing(test, made, weight);
        swings.flat_map(swing).collect()
    });
    let ends = |spawn: &Spawn| {
        let made = spawn
            .layout
            .first()
            .map_or(spawn.frame, |place| place.frame);
        made + spawn.life.unwrap_or(0)
    };
    let takes_over = test.map_or(0, |test| test - TEST);
    let life = pieces.iter().map(ends).fold(takes_over + SWUNG, u32::max) + LINGER;
    let blades = spawns.iter().filter(|spawn| spawn.object == BLADE);
    let blades = blades.flat_map(|spawn| blade.blades(spawn, test, life));
    blades.chain(pieces).collect()
}

/// What the case sets for the blade.
struct Blade {
    cursor: [f32; 2],
    dummy: [f32; 2],
    /// Spirit Blades' circle, starting on the way to the cursor (orbitAngle = tupm[7]).
    orbit: Option<Orbit>,
    range: f32,
    /// Frames from one range test to the next.
    period: u32,
    /// destroyTimer frames.
    life: u32,
    scale: f32,
    size_bonus: f32,
    /// ghostBlade: Dimensional Ghostblade's scimitars over the swing's own count.
    ghostblades: u32,
}

impl Blade {
    fn new(tree: &Tree, dummy: f32) -> Self {
        let cursor = [dummy, -TARGET_ABOVE];
        let orbit = tree.learned(SPIRIT).then(|| Orbit {
            radius: ORBIT_RADIUS,
            speed: ORBIT_SPEED,
            at: toward([0.; 2], cursor),
            ..Orbit::CIRCLE
        });
        let percent = |node: &str, key: &str| f64::from(tree.own(node, key)) * f64::from(PERCENT);
        let cooldown =
            COOLDOWN - COOLDOWN_CUT * f64::from(tree.own(AGILITY, "sentry_attack_speed"));
        let cooldown = cooldown.max(COOLDOWN_FLOOR);
        let size = 1. + tree.own(PULSE, "area_of_effect") * PERCENT;
        Self {
            cursor,
            dummy: [dummy, 0.],
            orbit,
            range: RANGE * (1. + tree.own(REACH, "skill_range") * PERCENT),
            period: (cooldown * SECOND).ceil() as u32 + 1,
            life: (DURATION * SECOND * (1. + percent(TIME, "skill_duration"))).round() as u32,
            scale: HITBOX_SCALE * size,
            size_bonus: tree.mods.size_bonus,
            ghostblades: tree.own(GHOSTBLADE, "projectile_count").round().max(0.) as u32,
        }
    }

    /// Where the blade is after the frame at `age`.
    fn at(&self, age: u32) -> [f32; 2] {
        match self.orbit {
            Some(orbit) => along([0.; 2], orbit.at + ORBIT_SPEED * age as f32, ORBIT_RADIUS),
            None => self.cursor,
        }
    }

    /// distance_to_object from the blade's box after the frame at `age` to the dummy's.
    fn gap(&self, age: u32) -> f32 {
        let [x, y] = self.at(age);
        let [left, top, right, bottom] = [x + BOX[0], y + BOX[1], x + BOX[2], y + BOX[3]];
        let ([cx, cy], r) = (self.dummy, DUMMY_RADIUS as f32);
        let dx = (cx - r - right).max(left - cx - r).max(0.);
        let dy = (cy - r - bottom).max(top - cy - r).max(0.);
        dx.hypot(dy)
    }

    /// The age of the first range test that finds the dummy before the blade is gone.
    fn test(&self) -> Option<u32> {
        let tests = (0..).map(|k| TEST + k * self.period);
        let mut alive = tests.take_while(|&age| age < self.life);
        alive.find(|&age| self.gap(age) < self.range)
    }

    /// The fx's blade: idle until 16 frames before its `test`, then swinging, the circle carried
    /// over; only idle, for the whole `life`, if no test finds the dummy.
    fn blades(&self, spawn: &Spawn, test: Option<u32>, life: u32) -> Vec<Spawn> {
        let circling = |object: &str, from: u32, until: u32, fade: u32| Spawn {
            object: object.into(),
            frame: from,
            target: self.orbit.is_none(),
            orbit: self.orbit.map(|orbit| Orbit {
                at: orbit.at + ORBIT_SPEED * from as f32,
                ..orbit
            }),
            life: Some(until - from),
            fade,
            scale: Some([BLADE_SCALE; 2]),
            ..spawn.clone()
        };
        let Some(test) = test else {
            return vec![circling(IDLE, 0, life, spawn.fade)];
        };
        let takes_over = test - TEST;
        let idle = (takes_over > 0).then(|| circling(IDLE, 0, takes_over, 0));
        let swinging = circling(BLADE, takes_over, life, spawn.fade);
        idle.into_iter().chain([swinging]).collect()
    }

    /// A swing after the `test` of `made` (1 + Twice the Price's roll) hitboxes, or of the
    /// scimitars with them, each hit dealing `weight`.
    fn swing(&self, test: u32, made: u32, weight: f32) -> Vec<Spawn> {
        let (anchor, at) = (self.at(test), test + WINDUP);
        let from = self.at(at);
        let pulled = (from[0] - anchor[0]).hypot(from[1] - anchor[1]) > ANCHOR;
        let (start, end) = if pulled {
            (from, anchor)
        } else {
            (anchor, self.dummy)
        };
        let aim = toward(start, end);
        let count = made + self.ghostblades;
        let fanned = |j: u32| aim + FAN * (j as f32 - (count - 1) as f32 / 2.);
        let share = (weight != 1.).then_some(weight);
        let piece = |j: u32| match self.ghostblades {
            0 => self.hitbox(j, at, fanned(j), from, share),
            _ => self.scimitar(j, at, fanned(j), from, share),
        };
        (0..count).map(piece).collect()
    }

    fn hitbox(&self, j: u32, at: u32, angle: f32, from: [f32; 2], share: Option<f32>) -> Spawn {
        Spawn {
            object: HITBOX.into(),
            layout: vec![Placement {
                frame: at,
                offset: along(from, angle, OUT),
            }],
            heading: Some(angle),
            scale: Some([self.scale + self.size_bonus; 2]),
            active_from: Some(HITBOX_ACTIVE + STAGGER * j),
            life: Some(HITBOX_LIFE + STAGGER * j),
            share,
            ..Spawn::default()
        }
    }

    /// The `j`-th scimitar: flying unseen and harmless from the swing until alarm[1] = 1 + 9j
    /// wakes it, out until its returnTimer runs out, then back to where the blade swung.
    fn scimitar(&self, j: u32, at: u32, heading: f32, from: [f32; 2], share: Option<f32>) -> Spawn {
        let asleep = STAGGER * j;
        let start = along(from, heading, OUT + SCIMITAR_SPEED * asleep as f32);
        let switch = RETURN_TIMER + 1;
        let throw = Throw {
            from: start,
            aim: heading,
            out: SCIMITAR_SPEED,
            reach: SCIMITAR_SPEED * (switch as f32 - 0.5),
            back: SCIMITAR_SPEED,
            home: from,
            near: 0.,
            first: FIRST_MOVE,
        };
        let turned = along(start, heading, SCIMITAR_SPEED * switch as f32);
        Spawn {
            object: SCIMITAR.into(),
            frame: at + asleep,
            active_from: Some(1),
            orbit: Some(Orbit {
                throw: Some(throw),
                ..spun(0)
            }),
            scale: Some([self.scale * SCIMITAR_SIZE + self.size_bonus; 2]),
            clears_at: Some(switch + 2),
            life: Some(switch + 2 + way_home(turned, from, SCIMITAR_SPEED)),
            share,
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "phantom_blade_parity_tests.rs"]
mod parity_tests;
