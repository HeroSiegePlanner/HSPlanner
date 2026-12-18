//! Necromancer's Poison Nova: TalentsNecromancer case 118 (Sep 16 exe, L0x38f-L0x463) rings
//! n = 5 + Hollow Fangs' 2r Necromancer_Poison_Nova_obj 360/n° apart from the aim, each made
//! 12 px out from the centre (L0x3a6, L0x3db-L0x3f4) and flying 3 px a frame × (1 + Conjurer's
//! Might's 10r %) for 1.5 s, image scale 1 + Overwhelming Presence's 20r % (L0x3fc-L0x3fe).
//! Toxic Twist spirals each out round the centre (Step_0 L0xc-L0x1b) for 10r % longer,
//! forgetting whom it hit each full turn; Poison Cloud makes one Necromancer_Poison_Nova_Cloud_obj
//! on the centre instead, one more for each extra spell projectile, maxScale 1 plus Presence's
//! 0.2r and 0.45r, its hit 1 + (5 + Hollow Fangs' 2r)r times a projectile's (L0x3b2-L0x3b7).
//! Virulent Blink centres the nova on the cursor (L0x3ba-L0x3c1); Center of Epidemy rolls 8r % a
//! projectile to turn it at its end toward the player with a fresh hit list, a twister at
//! 4.75 px a frame (Alarm_10 L0x3-L0xe), until it meets them (Step_0 L0x5-L0x7); Puppet Master
//! makes the same nova on each poisoned enemy within 96 × 35r % px of the centre (L0x3c4-L0x3c7,
//! L0x420-L0x45b).
//! The dummy counts as poisoned, and the preview leaves out the extra spell projectiles
//! case 118 adds (L0x3cf).
use super::poison_breath::cloud;
use crate::skill_effects::{Drift, Orbit};
use crate::skill_homing::point_direction;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::jotunn::along;
use crate::skill_sim::{self, DUMMY_RADIUS, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "poison_nova";
const HOLLOW: &str = "hollow_fangs";
const CONJURER: &str = "conjurers_might";
const PRESENCE: &str = "overwhelming_presence";
const TWIST: &str = "toxic_twist";
const POISON_CLOUD: &str = "poison_cloud";
const BLINK: &str = "virulent_blink";
const EPIDEMY: &str = "center_of_epidemy";
const PUPPET: &str = "puppet_master";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
const NOVA: &str = "Necromancer_Poison_Nova_obj";
/// L0x38e: five projectiles, made 12 px out from the centre.
const RING: f32 = 5.;
const OUT: f32 = 12.;
const SPEED: f32 = 3.;
/// destroyTimer 1.5 s; Alarm_10 destroys it unfaded.
const LIFE: u32 = 90;
/// Toxic Twist's Step_0: after the parent's push along its direction and hit check, image_angle
/// takes orbitAngle + 90, then orbitAngle turns 4.75° and orbitRadius widens 1.75 px from 12;
/// the sim circles before the check, so its turn at an age is the game's a frame before, and
/// counting the turns from age 2 lets the clear a full resetAngle sets land after the next
/// frame's check, as the parent reads it.
const TWISTS: f32 = 4.75;
const WIDENS: f32 = 1.75;
const FACES: f32 = 90.;
const TWISTING: u32 = 2;
/// The aim and a return's target: 6 px under the player.
const EYE: [f32; 2] = [0., 6.];
/// L0x3c5: collision_circle_list 96 × Puppet Master's 35r % px round the centre.
const PUPPET_REACH: f32 = 96.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    rolled(spawns, tree, 0)
}

/// A use whose ring holds `extra` more projectiles from the build.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, extra: u32) -> Vec<Spawn> {
    let ([_], Some(fx)) = (spawns, skill_sim::skill(SKILL)) else {
        return spawns.to_vec();
    };
    let dummy = [fx.dummy, 0.];
    let blink = tree.learned(BLINK);
    let centre = if blink {
        [fx.dummy, -TARGET_ABOVE]
    } else {
        [0., 0.]
    };
    let presence = tree.own(PRESENCE, "projectile_size") * PERCENT;
    let quicker = tree.own(CONJURER, "projectile_speed_pct") * PERCENT;
    let cast = Cast {
        tree,
        home: [centre[0] + EYE[0], centre[1] + EYE[1]],
        ring: (RING + tree.own(HOLLOW, "projectile_count")).round() as u32,
        extra,
        speed: SPEED * (1. + quicker),
        presence,
        scale: unless_one(1. + presence + tree.mods.size_bonus).map(|scale| [scale; 2]),
    };
    let aim = if blink {
        point_direction(EYE, centre)
    } else {
        0.
    };
    let mut made = cast.nova(centre, aim);
    let reach = PUPPET_REACH * tree.own(PUPPET, "skill_range") * PERCENT + DUMMY_RADIUS as f32;
    let near = (dummy[0] - centre[0]).hypot(dummy[1] - centre[1]) <= reach;
    if tree.learned(PUPPET) && near {
        made.extend(cast.nova(dummy, point_direction(EYE, dummy)));
    }
    made
}

struct Cast<'a> {
    tree: &'a Tree<'a>,
    /// Where a return flies: 6 px under the player, who blinks onto the centre.
    home: [f32; 2],
    /// Projectiles before the extra spell projectiles case 118 adds.
    ring: u32,
    extra: u32,
    speed: f32,
    presence: f32,
    scale: Option<[f32; 2]>,
}

impl Cast<'_> {
    /// The ring round `centre` from `aim`, or Poison Cloud's clouds on it.
    fn nova(&self, centre: [f32; 2], aim: f32) -> Vec<Spawn> {
        if self.tree.learned(POISON_CLOUD) {
            let rank = self.tree.own(POISON_CLOUD, "of_total_damage") * PERCENT;
            let wider = self.tree.own(POISON_CLOUD, "area_of_effect") * PERCENT;
            let cloud = Spawn {
                layout: vec![made(centre)],
                share: Some(1. + self.ring as f32 * rank),
                ..cloud(1. + self.presence + wider + self.tree.mods.size_bonus)
            };
            return vec![cloud; 1 + self.extra as usize];
        }
        let n = self.ring + self.extra;
        let turn = |i: u32| aim + FULL_TURN * i as f32 / n as f32;
        (0..n).map(|i| self.projectile(centre, turn(i))).collect()
    }

    /// A projectile made 12 px from `centre` along `angle`, flying on, or spiralling out with
    /// Toxic Twist, the parent's push along its direction carrying its circle.
    fn projectile(&self, centre: [f32; 2], angle: f32) -> Spawn {
        let start = along(centre, angle, OUT);
        let spawn = Spawn {
            object: NOVA.into(),
            layout: vec![made(start)],
            heading: Some(angle),
            scale: self.scale,
            ..Spawn::default()
        };
        if !self.tree.learned(TWIST) {
            let end = along(start, angle, self.speed * (LIFE - 1) as f32);
            return Spawn {
                speed: self.speed,
                life: Some(LIFE),
                on_end: self.back(end, self.speed),
                ..spawn
            };
        }
        let longer = 1. + self.tree.own(TWIST, "skill_duration") * PERCENT;
        let life = (LIFE as f32 * longer).round() as u32;
        let pushed = along(centre, angle, self.speed);
        let last = (life - 2) as f32;
        let end = along(pushed, angle + TWISTS * last, OUT + WIDENS * last);
        let orbit = Orbit {
            radius: OUT - WIDENS,
            spread: WIDENS,
            speed: TWISTS,
            from: TWISTING,
            turns: true,
            face: FACES - TWISTS,
            clears: true,
            late: true,
            drift: Some(Drift {
                from: pushed,
                step: [0., 0.],
            }),
            ..Orbit::CIRCLE
        };
        Spawn {
            orbit: Some(orbit),
            life: Some(life),
            on_end: self.back(end, TWISTS),
            ..spawn
        }
    }

    /// Center of Epidemy's roll to turn a projectile at its `end` back toward the player at
    /// `speed`, gone as it meets them.
    fn back(&self, end: [f32; 2], speed: f32) -> Vec<Spawn> {
        let Some((chance, _)) = self.tree.proc(EPIDEMY, "") else {
            return Vec::new();
        };
        let gap = (self.home[0] - end[0]).hypot(self.home[1] - end[1]);
        vec![Spawn {
            object: NOVA.into(),
            chance: Some(chance),
            heading: Some(point_direction(end, self.home)),
            speed,
            life: Some(((gap / speed) as u32).min(LIFE)),
            scale: self.scale,
            ..Spawn::default()
        }]
    }
}

fn made(at: [f32; 2]) -> Placement {
    Placement {
        frame: 0,
        offset: at,
    }
}

#[cfg(test)]
#[path = "poison_nova_parity_tests.rs"]
mod parity;
