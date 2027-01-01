//! Demon Slayer's Trigger Finger: talent case 182 (Sep 16 exe 0x1464c4076) arms an attack whose
//! attackClasses (0x14027a6c0) fires 1 + n volleys of one Projectile_Player_obj, n = 2 +
//! Gunslinging Slayer's r: the first along the aim, the rest −2n + 4(k − 1)° off it (L0x19b,
//! L0x1e1-L0x1e9). Finger Tapped Killshot zeroes n (L0x4b). It's Raining Bullets adds 4r and
//! throws n Demon_Slayer_Trigger_Finger_Raining_obj at two rings round the cursor instead of the
//! attack (L0x6b-L0x92), each an Explosion_Item_obj where it lands. A bullet's or explosion's hit
//! holding [607] runs PC11 case 607: Bullet Fragmentation's roll for three
//! Demon_Slayer_Bullet_Hell_obj round the enemy, which InheritModifiers leaves without 607.
//! The case also adds RSS391 (L0x11), which the preview leaves out.
//! Shredder Slugs only pierces here; its [122] specialSprite (91×91) is unread until the
//! game shows what the sprite swaps.
use super::Tree;
#[cfg(test)]
use super::demon_slayer::FRAGMENT;
use super::demon_slayer::{burst, fragments};
use super::demonspawn::{odds, rolled, unless_one};
use super::jotunn::{along, damage_life, flight};
use crate::skill_effects::Proc;
use crate::skill_homing::point_direction;
use crate::skill_sim::{self, Fall, Spawn, TARGET_ABOVE};

const SKILL: &str = "trigger_finger";
const SLINGING: &str = "gunslinging_slayer";
const RAPID: &str = "rapid_gunslinger";
const FRAGMENTATION: &str = "bullet_fragmentation";
const PIERCING: &str = "piercing_mayhem";
const KILLSHOT: &str = "fingertapped_killshot";
const RAINING: &str = "its_raining_bullets";
const SHREDDER: &str = "shredder_slugs";
const PERCENT: f32 = 0.01;
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// L0x19: n before the nodes.
const VOLLEYS: u32 = 2;
/// [118] = 4 (L0x1a): degrees from one volley to the next.
const STEP: f32 = 4.;
/// attackClasses L0x1a5: volley k's bullet, made a frame into the attack, waits alarm[11] =
/// 2 + 0.035 s × k; its Alarm_11 arms it and the parent moves it from the next Step.
const MADE: u32 = 1;
const WAIT: f64 = 2.;
const STAGGER: f64 = 0.035;
const STILL: u32 = 1;
/// A weapon bullet's 12 px a frame (skill-projectile-speed) × (1 + [1085]).
const SPEED: f32 = 12.;
/// The weapon's attack range sets the bullet's destroyTimer (GPV, unread); 26 frames
/// carry any gun's bullet past the dummy.
const BULLET_LIFE: u32 = 26;
pub(super) const BULLET: &str = "Projectile_Player_obj";
/// L0x4a: Finger Tapped Killshot's [0xce0] += 0.15 n, unread in Sep 16; S11 fixed it, so the
/// preview grows the bullet by it as case 185 grows its own.
const KILLSHOT_SIZE: f32 = 0.15;
/// L0x6f-L0x76: rain i ≤ 6 lands 32 px from the cursor 60i° round, the rest 64 px out
/// 360/(n − 6)·i° round.
pub(super) const RAIN: &str = "Demon_Slayer_Trigger_Finger_Raining_obj";
const INNER: f32 = 32.;
const OUTER: f32 = 64.;
const INNER_LAST: u32 = 6;
const INNER_TURN: f32 = 60.;
/// L0x79-L0x87: alarm[0] 1, every third rain 1 + 0.1 s; it flies from the Step its alarm runs.
const LATE: u32 = 6;
const LATE_EVERY: u32 = 3;
/// Create_0: yy 22 rising 7 a frame against gravity 0.475; Alarm_0 L0x25-L0x26 sets deltaSpeed
/// to its distance over the frames the arc takes.
const FALL: Fall = Fall {
    height: 22.,
    height_step: 0.,
    z_speed: 7.,
    gravity: 0.475,
};
/// Step_0 L0x1e-L0x28: landed, an Explosion_Item_obj 2 big with Mask_Dot_spr, destroyTimer 0.1 s.
pub(super) const EXPLOSION: &str = "Explosion_Item_obj";
const EXPLOSION_SCALE: f32 = 2.;
const EXPLOSION_TIMER: f64 = 6.;
/// PC11 607 (0x145201871) L0xe-L0x28: the three fragments at the carrier's deltaSpeed; an unseen
/// carrier makes all three on one roll.
const BURST: &str = "ProjectileCollision11DemonSlayer_607";

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], false)
}

/// The cast with the dummy at `dummy`, the cursor above it and the aim along +x; `weighs` lays
/// Bullet Fragmentation's rolls out at their odds, as the engine averages them.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], weighs: bool) -> Vec<Spawn> {
    armed(tree, dummy, weighs, 0)
}

/// The cast with `extra` item projectiles, which the case adds twice (L0x12, L0x1d).
pub(super) fn armed(tree: &Tree, dummy: [f32; 2], weighs: bool, extra: u32) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, weighs, extra);
    if tree.learned(RAINING) {
        cast.rain()
    } else {
        cast.volleys()
    }
}

/// attackClasses' heading of volley `k` of 1 + `n`, `step`° apart: the aim, then
/// −n·step/2 + step·(k − 1)° off it.
pub(super) fn volley_heading(k: u32, n: u32, step: f32) -> f32 {
    match k {
        0 => AIM,
        k => AIM - n as f32 * step / 2. + step * (k - 1) as f32,
    }
}

/// Volley `k`'s bullet of 1 + `n`, flying `speed` px a frame from the player, made a frame into
/// the attack and armed after its alarm[11].
pub(super) fn volley_bullet(k: u32, n: u32, step: f32, speed: f32) -> Spawn {
    let wait = (WAIT + STAGGER * SECOND * f64::from(k)).ceil() as u32;
    Spawn {
        object: BULLET.into(),
        frame: MADE + wait,
        orbit: Some(flight([0., 0.], volley_heading(k, n, step), speed, STILL)),
        active_from: Some(STILL),
        life: Some(BULLET_LIFE),
        ends_on_contact: true,
        ..Spawn::default()
    }
}

/// One cast: the tree, where the dummy stands, n and how its bullets fly.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    weighs: bool,
    n: u32,
    speed: f32,
    scale: f32,
    pierces: bool,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], weighs: bool, extra: u32) -> Self {
        let slung = VOLLEYS + 2 * extra + tree.own(SLINGING, "projectile_count") as u32;
        let (kept, grown) = if tree.learned(KILLSHOT) {
            (0, KILLSHOT_SIZE * slung as f32)
        } else {
            (slung, 0.)
        };
        let faster = tree.own(RAPID, "projectile_speed_pct") + tree.own(KILLSHOT, "skill_range");
        Self {
            tree,
            dummy,
            weighs,
            n: kept + tree.own(RAINING, "projectile_count") as u32,
            speed: SPEED * (1. + faster * PERCENT),
            scale: 1. + grown + tree.mods.size_bonus,
            pierces: tree.learned(PIERCING) || tree.learned(SHREDDER),
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The attack's 1 + n volleys.
    fn volleys(&self) -> Vec<Spawn> {
        (0..=self.n).map(|k| self.bullet(k)).collect()
    }

    /// Volley `k`'s bullet.
    fn bullet(&self, k: u32) -> Spawn {
        let heading = volley_heading(k, self.n, STEP);
        Spawn {
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            ends_on_contact: !self.pierces,
            procs: self.fragments(heading, self.speed),
            ..volley_bullet(k, self.n, STEP, self.speed)
        }
    }

    /// The n rains, each landing in an explosion.
    fn rain(&self) -> Vec<Spawn> {
        let cursor = [self.dummy[0], -TARGET_ABOVE];
        let [v, g, yy] = [FALL.z_speed, FALL.gravity, FALL.height];
        let arc = (v + (v * v + 2. * g * yy).sqrt()) / g;
        let rain = |i: u32| {
            let (out, turn) = if i > INNER_LAST {
                (OUTER, FULL_TURN / (self.n - INNER_LAST) as f32 * i as f32)
            } else {
                (INNER, INNER_TURN * i as f32)
            };
            let at = along(cursor, turn, out);
            let late = (i + 1).is_multiple_of(LATE_EVERY);
            Spawn {
                object: RAIN.into(),
                frame: if late { LATE } else { 0 },
                ability: true,
                orbit: Some(flight(
                    [0., 0.],
                    point_direction([0., 0.], at),
                    at[0].hypot(at[1]) / arc,
                    STILL,
                )),
                fall: Some(FALL),
                on_end: vec![self.explosion()],
                ..Spawn::default()
            }
        };
        (0..self.n).map(rain).collect()
    }

    /// A rain's explosion, `2·(1 + aoe)` big.
    /// S11 fixed It's Raining Bullets' aoe, unread in Sep 16 (L0x4f); the preview grows
    /// the explosion by it.
    fn explosion(&self) -> Spawn {
        let aoe = self.tree.own(RAINING, "area_of_effect") * PERCENT;
        Spawn {
            object: EXPLOSION.into(),
            scale: Some([EXPLOSION_SCALE * (1. + aoe); 2]),
            life: Some(damage_life(EXPLOSION_TIMER, self.stretch)),
            procs: self.fragments(0., 0.),
            ..Spawn::default()
        }
    }

    /// Bullet Fragmentation's roll on a hit of a carrier heading `heading` at `speed`.
    fn fragments(&self, heading: f32, speed: f32) -> Vec<Proc> {
        let Some((chance, _)) = self.tree.proc(FRAGMENTATION, "") else {
            return Vec::new();
        };
        let (chance, share) = odds(self.weighs, chance, 1.);
        let then = fragments(self.dummy, heading, speed, share, self.stretch).collect();
        vec![rolled(chance, burst(BURST, then))]
    }
}

#[cfg(test)]
#[path = "trigger_finger_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "trigger_finger_tests.rs"]
mod tests;
