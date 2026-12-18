//! Amazon's Spearnage: talent case 176 (Sep 16 exe 0x1464b0335) makes
//! Amazon_Spearnage_Controller_obj, whose Steps throw 6 + Spear Storm's r Amazon_Spearnage_obj
//! (Controller Step_0 0x146f2cfb0), one every fourth frame, each 32 px out from 6 px under the
//! player, fanned 2° apart round the aim by the spears left. Spinning to Win throws 20 more, two a
//! throw half a turn apart, turning the throws 30° each time. Each spear is lobbed and ends where
//! it lands (Step_0 L0x1a-L0x1b); Boomerang Spears' [261] = 100 then sends a copy back to the
//! player with the spear's damage (Player_Damage_Parent_obj Destroy_0), holding none of its procs.
use super::Tree;
use super::demonspawn::{explosion, odds, rolled};
use super::jotunn::{along, flight};
use crate::skill_effects::{Orbit, Proc, Ramp};
use crate::skill_sim::{self, Fall, Spawn};

const SKILL: &str = "spearnage";
const STORM: &str = "spear_storm";
const FUNNEL: &str = "timefunneling_spears";
const SWIFT: &str = "swift_glaives";
const SPIN: &str = "spinning_to_win";
const BALLS: &str = "lightning_ball";
const BOOMERANG: &str = "boomerang_spears";
const TIPS: &str = "explosive_speartips";
const PERCENT: f32 = 0.01;
/// Spear Alarm_0 (age 1) arms timeFunnelTimer game_get_speed × 0.25; each time Step_0 runs it out
/// it grows damage[0] and [4] in place by [594][0] (4 %/r) and re-arms it, so a copy carries them.
const FUNNEL_EVERY: u32 = 15;
const FUNNEL_FROM: u32 = 1;
/// damage[4], the lightning part of a spear hit and all an explosion deals: 0.445 of the hit.
const LIGHTNING: f32 = 0.445;
/// ProjectileCollision10 case 262 on the spear's first hit ([262] zeroed either way): [262][2]
/// 15 %/r, an Explosion_Item_obj with Explosion_Pulse_spr on the enemy, the spear's image_xscale +
/// [262][1] (30 %/r) big, dealing damage[4] × (1 + [262][0]) (60 %/r).
const TIPS_BLAST: &str = "Explosion_Item_obj:Explosion_Pulse_spr";
/// Case 595, after 262 in the spear's collisionEffect: only the throw's own spear (Controller
/// Step_0's first branch) holds lightningBallChance (5 %/r); its hit makes
/// Amazon_Spearnage_Lightning_Ball_obj at the player (args[1]) flying the spear's direction at its
/// deltaSpeed, unhoming, damage[4] × (1 + 70 %/r).
const BALL: &str = "Amazon_Spearnage_Lightning_Ball_obj";
/// Ball Create_0: destroyTimer game_get_speed × 2.5 and alarm[1] 1, after which its Step_0
/// position_meeting point test makes an Explosion_Item_obj 0.85 big where it is on an enemy.
const BALL_LIFE: u32 = 150;
const BALL_STILL: u32 = 1;
const BALL_BLAST: f32 = 0.85;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// Case 176 skillAmount: 6 spears before Spear Storm's; Spinning to Win adds 20.
const SPEARS: u32 = 6;
const SPUN: u32 = 20;
/// Controller Step_0 L4-L0x4f: a spear from its first Step, then `skillTimer` 0.05 s (3) counted
/// down in the Steps between (if/else), so one every fourth frame.
const FIRST: u32 = 1;
const EVERY: u32 = 4;
/// L0xf-L0x10: the throw heads skillDirection - 2 × 3.5 + 2 × the spears left.
const SPREAD: f32 = 2.;
const CENTRE: f32 = 3.5;
/// L0x32, L0x48: spinning, a second spear half a turn round, and the throws turn 30° after it.
const HALF_TURN: f32 = 180.;
const SPIN_STEP: f32 = 30.;
/// L0x16: made at host.x + lengthdir_x(32, dir), host.y + 6 + lengthdir_y(32, dir).
const OUT: f32 = 32.;
const BELOW: f32 = 6.;
/// Case 176: spearSpeed 15 × (1 + Swift Glaives' %), the spear's deltaSpeed; the parent's Begin
/// Step moves it from age 2.
const SPEED: f32 = 15.;
const STILL: u32 = 2;
/// Spear Create_0: yy 22, zSpeed 1.5, gravityPower 0.085 from the parent's Alarm_11.
pub(super) const SPEAR: &str = "Amazon_Spearnage_obj";
pub(super) const LOB: Fall = Fall {
    height: 22.,
    height_step: 0.,
    z_speed: 1.5,
    gravity: 0.085,
};
/// Spear Step_0 L10-L0x13: image_angle leans back from the direction toward the level by
/// h = |angle_difference(dir, 90)| / 90 folded under 1, half of it.
const LEVEL: f32 = 90.;
const LEAN: f32 = 0.5;
/// Player_Damage_Parent_obj Alarm_11: deadly and falling from age 2.
const ACTIVE: u32 = 2;
/// The copy is made in the spear's Step: the sim plays it a Step behind.
const STEP_MADE: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, 0)
}

/// The cast aimed along +x with `extra` more spears from the build (ReturnExtraProjectilesRanged).
pub(super) fn cast(tree: &Tree, extra: u32) -> Vec<Spawn> {
    aimed(tree, AIM, extra, false)
}

/// The cast aimed `aim` degrees; `weighs` lays its procs out at their odds.
pub(super) fn aimed(tree: &Tree, aim: f32, extra: u32, weighs: bool) -> Vec<Spawn> {
    let throw = Throw::new(tree, weighs);
    let spins = tree.learned(SPIN);
    let count = SPEARS + extra + tree.own(STORM, "projectile_count") as u32;
    let count = if spins { count + SPUN } else { count };
    let mut spawns = Vec::new();
    let (mut left, mut toward, mut frame) = (count, aim, FIRST);
    while left > 0 {
        let heading = toward - SPREAD * CENTRE + SPREAD * left as f32;
        spawns.push(throw.spear(frame, heading, true));
        if spins {
            spawns.push(throw.spear(frame, heading - HALF_TURN, false));
            toward += SPIN_STEP;
            left = left.saturating_sub(1);
        }
        left -= left.min(1);
        frame += EVERY;
    }
    spawns
}

/// What every spear of a cast carries.
struct Throw {
    speed: f32,
    back: bool,
    ramp: Option<Ramp>,
    tips: Option<Proc>,
    /// Lightning Ball's chance and its explosion's share, laid out at their odds.
    ball: Option<(f32, f32)>,
}

impl Throw {
    fn new(tree: &Tree, weighs: bool) -> Self {
        let back = tree.learned(BOOMERANG);
        let blast = |node: &str| {
            let (chance, more) = tree.proc(node, "secondary_damage_increased")?;
            Some(odds(weighs, chance, LIGHTNING * (1. + more * PERCENT)))
        };
        let tips = blast(TIPS).map(|(chance, share)| {
            let size = tree
                .proc(TIPS, "secondary_area_of_effect")
                .map_or(0., |p| p.1);
            let pulse = Spawn {
                object: TIPS_BLAST.into(),
                at_enemy: true,
                share: Some(share),
                ..explosion(1. + size * PERCENT)
            };
            Proc {
                once: true,
                ..rolled(chance, returned(back, pulse))
            }
        });
        let funnel = tree.own(FUNNEL, "secondary_travel_damage_increase") * PERCENT;
        Self {
            speed: SPEED * (1. + tree.own(SWIFT, "projectile_speed_pct") * PERCENT),
            back,
            ramp: (funnel > 0.).then_some(Ramp {
                every: FUNNEL_EVERY,
                rate: funnel,
                from: FUNNEL_FROM,
                cap: None,
                linear: false,
                first: None,
            }),
            tips,
            ball: blast(BALLS),
        }
    }

    /// A spear made `frame` frames into the cast heading `heading`, lobbed from 32 px out; `own`
    /// for the throw's own spear, the only one that may carry a Lightning Ball.
    fn spear(&self, frame: u32, heading: f32, own: bool) -> Spawn {
        let from = along([0., BELOW], heading, OUT);
        let on_end = if self.back {
            vec![copy(from, heading, self.speed)]
        } else {
            Vec::new()
        };
        let ball = (self.ball.filter(|_| own))
            .map(|(chance, share)| rolled(chance, self.ball(heading, share)));
        Spawn {
            frame,
            ramp: self.ramp,
            procs: self.tips.iter().cloned().chain(ball).collect(),
            on_end,
            ..lobbed(from, heading, self.speed)
        }
    }

    /// Lightning Ball's ball flying `heading` from the player, its explosion dealing `share`.
    fn ball(&self, heading: f32, share: f32) -> Spawn {
        let blast = Spawn {
            share: Some(share),
            ..explosion(BALL_BLAST)
        };
        Spawn {
            object: BALL.into(),
            at_player: true,
            ability: true,
            ends_on_contact: true,
            orbit: Some(flight([0., 0.], heading, self.speed, BALL_STILL)),
            active_from: Some(BALL_STILL),
            life: Some(BALL_LIFE),
            // One that misses explodes too, 150 steps out where nothing stands.
            on_end: vec![returned(self.back, blast)],
            ..Spawn::default()
        }
    }
}

/// `blast`, which with Boomerang Spears holds the spear's [261] through InheritModifiers: as it
/// ends, Destroy_0 makes a copy where it is with its damage, unmoving at its deltaSpeed 0.
fn returned(back: bool, blast: Spawn) -> Spawn {
    if !back {
        return blast;
    }
    // The copy's own size goes unread; it stands where the dummy is either way.
    let copy = Spawn {
        at_enemy: false,
        scale: None,
        ..blast.clone()
    };
    Spawn {
        on_end: vec![copy],
        ..blast
    }
}

/// A spear made at `from` heading `heading` at `speed`, lobbed and leaning as its own Create_0 and
/// Step_0 fly it.
pub(super) fn lobbed(from: [f32; 2], heading: f32, speed: f32) -> Spawn {
    Spawn {
        object: SPEAR.into(),
        orbit: Some(leaning(flight(from, heading, speed, STILL), heading)),
        fall: Some(LOB),
        ..Spawn::default()
    }
}

/// Boomerang Spears' copy: made where the spear lands, heading for 6 px under the player at the
/// spear's speed, lobbed again; it holds no [261], so it makes no copy.
fn copy(from: [f32; 2], heading: f32, speed: f32) -> Spawn {
    let landing = landing_age();
    let at = along(from, heading, speed * (landing - (STILL - 1)) as f32);
    let back = point_direction(at, [0., BELOW]);
    Spawn {
        object: SPEAR.into(),
        orbit: Some(leaning(flight(at, back, speed, STILL - STEP_MADE), back)),
        active_from: Some(ACTIVE - STEP_MADE),
        // Its lob plays a Step late, so its life ends it on the game's landing Step.
        fall: Some(LOB),
        life: Some(landing),
        ..Spawn::default()
    }
}

/// The age of the Step a spear lands in: its yy at or under 0 after that Step's gravity.
pub(super) fn landing_age() -> u32 {
    let (mut height, mut z_speed, mut age) = (LOB.height, LOB.z_speed, ACTIVE);
    loop {
        z_speed -= LOB.gravity;
        height += z_speed;
        if height <= 0. {
            return age;
        }
        age += 1;
    }
}

/// `orbit` facing the spear's image_angle instead of its heading.
pub(super) fn leaning(orbit: Orbit, heading: f32) -> Orbit {
    Orbit {
        face: angle_difference(image_angle(heading), heading),
        ..orbit
    }
}

/// Spear Step_0 L10-L0x13: the angle it is drawn and collides at while heading `dir`.
pub(super) fn image_angle(dir: f32) -> f32 {
    let dir = dir.rem_euclid(360.);
    let h = (angle_difference(dir, LEVEL) / LEVEL).abs();
    let h = if h > 1. { 1. - h.fract() } else { h };
    let level = if (LEVEL..=LEVEL * 3.).contains(&dir) {
        HALF_TURN
    } else {
        0.
    };
    (dir - LEAN * h * angle_difference(dir, level)).rem_euclid(360.)
}

/// GameMaker's angle_difference: `a` - `b` wrapped into [-180, 180).
fn angle_difference(a: f32, b: f32) -> f32 {
    (a - b + HALF_TURN * 3.).rem_euclid(HALF_TURN * 2.) - HALF_TURN
}

/// GameMaker's point_direction, y down.
fn point_direction(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

#[cfg(test)]
#[path = "spearnage_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "spearnage_tests.rs"]
mod tests;
