//! Pirate's Powder Trail: TalentsPirate case 61 (Sep 16 exe, L0x23b-L0x2d7) rolls 1 + RSS(311) +
//! Flaming Barrels' 2r Pirate_Powder_Barrel_obj 8° apart (D − 4n + 8j + 4, L0x291-L0x292) from
//! 10 px in front at 3 px a frame × (1 + Spinning Barrel's 10r %) for 1.5 s, piercing; Dual
//! Barrel's 4r % roll throws the volley again with alarm[0] 1 + 6 (L0x25d, L0x2a5). Create_0 sets
//! xPowder = x and Step_0 leaves a Pirate_Powder_Trail_obj once the barrel's bbox is past 16 px of
//! the last one. Destroy_0's explosion (damage[3], scale 1 + explosionAOE) ignites the last puddle
//! and each puddle's (explosionDamage, 0.75 × (1 + explosionAOE)) the one before. damage[3] is
//! d × (1 + Colliding Barrel's 12r %), explosionDamage d × (1 + Blowing Up's 10r %) (L0x2a6-L0x2a7)
//! and explosionAOE Shortened Fuse's 20r % plus Heavy Barrel's 40r % (L0x267, L0x27a), the latter
//! also the barrel's scale (L0x2a2-L0x2a4); Barrel of Barrels' L0x26c multiplies the still-zero
//! size by its 45r %, so its barrel and blasts keep scale 1. Shortened Fuse cuts the timer to 0.55
//! (L0x266); Heavy Barrel rolls at a quarter for twice as long (L0x277-L0x278).
//! Each puddle's Alarm_0 rolls Powder Detonation's 3r %; its explosion then leaves on the enemy it
//! hits a Pirate_Powder_Trail_Detonation_obj of 0.2r its damage, growing by lerp 0.075 from 0.1 to
//! 0.75 × (1 + 10r %), deadly for 15 frames and singleHit (ProjectileCollision04Pirate
//! L0x8c-L0x92, its Create_0 and Step_0). Flaming Barrels' explosionFlames of 60r % makes each
//! puddle explosion leave a Pirate_Barrel_Blaze_obj of 0.6r its damage on the enemy it hits,
//! ticking every 30 frames for 2.5 s and fading for 20 (PC04 L72, Blaze Create_0 and Step_0).
//! Barrel of Barrels and Fragmenting Barrel stop the barrel on the first enemy (projType 1,
//! L0x2af-L0x2b6). Destroy_0 then rolls barrelOfBarrels = 5r Pirate_Powder_Barrel_obj 360/n°
//! apart, absolute, with Create_0's 5 px a frame for 1.5 s, the barrel's damage[3],
//! explosionDamage and detonation and their own trails (L0x36-L0x45), or lobs
//! fragmentingBarrel = 6r Pirate_Bomb_Rain_obj 64 + 24i px out at the barrel's direction + 10i°
//! (L0x4b-L0x4d).
//! A puddle explodes 100 frames after it is laid (the game chains them back from the
//! barrel's end); small barrels keep the horizontal mask and lay only the puddles that can reach
//! the dummy they start on, as 5r × 15 would pass the objects the sim keeps.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_motion::Trail;
use crate::skill_scale::Grow;
use crate::skill_sim::Spawn;

use super::blaze;

const SPINNING: &str = "spinning_barrel";
const BLOWING: &str = "blowing_up";
const COLLIDING: &str = "colliding_barrel";
const DETONATION: &str = "powder_detonation";
const DUAL: &str = "dual_barrel";
const FUSE: &str = "shortened_fuse";
const BARRELS: &str = "barrel_of_barrels";
const FRAGMENTING: &str = "fragmenting_barrel";
const HEAVY: &str = "heavy_barrel";
const FLAMING: &str = "flaming_barrels";
const DAMAGE: &str = "fire_skill_damage";
const AREA: &str = "area_of_effect";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Dual Barrel's roll shows.
pub(super) const CASTS: u64 = 8;
/// alarm[0] 1 + 0.1 s × the volley's pass (L0x2a5).
const DUAL_DELAY: u32 = 6;
/// L0x266's destroyTimer × 0.55.
const FUSE_TIME: f32 = 0.55;
const HEAVY_SPEED: f32 = 0.25;
const HEAVY_TIME: f32 = 2.;
/// Create_0's deltaSpeed and destroyTimer, which Barrel of Barrels' small barrels keep.
const SMALL_SPEED: f32 = 5.;
const SMALL_LIFE: u32 = 90;
/// A small barrel from the dummy lays its puddles 6 moves apart, and only its first 2 reach it.
const SMALL_EVERY: u32 = 6;
const SMALL_PUDDLES: u32 = 2;
/// The puddle's explosion is 0.75 × (1 + explosionAOE) big (Pirate_Powder_Trail_obj Alarm_0).
const PUDDLE_BLAST: f32 = 0.75;
const DETONATION_OBJECT: &str = "Pirate_Powder_Trail_Detonation_obj";
const DETONATION_FROM: f32 = 0.1;
const DETONATION_SIZE: f32 = 0.75;
const DETONATION_LERP: f32 = 0.075;
const DETONATION_DEADLY: u32 = 15;
/// dissolveAmount 1 losing 0.025 a frame.
const DETONATION_LIFE: u32 = 40;
const BOMB: &str = "Pirate_Bomb_Rain_obj";
const BOMB_FROM: f32 = 64.;
const BOMB_STEP: f32 = 24.;
const BOMB_TURN: f32 = 10.;
const FULL_TURN: f32 = 360.;
/// px of the barrel's bbox behind its origin: Step_0 drops a puddle once that edge is 16 px past
/// the last, so a barrel `s` big lays them 16 + 13s apart.
const BBOX_BEHIND: f32 = 13.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let dual = tree
        .proc(DUAL, "of_total_damage")
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, dual)
}

/// A use whose Dual Barrel roll came up as `dual` says.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, dual: bool) -> Vec<Spawn> {
    let [barrel] = spawns else {
        return spawns.to_vec();
    };
    let barrel = Barrels::of(tree).thrown(barrel);
    let again = Spawn {
        frame: barrel.frame + DUAL_DELAY,
        ..barrel.clone()
    };
    std::iter::once(barrel)
        .chain(dual.then_some(again))
        .collect()
}

/// What the cast hands its barrels (L0x281-L0x2b6).
struct Barrels {
    speed: f32,
    time: f32,
    scale: f32,
    /// explosionAOE.
    blast: f32,
    /// damage[3] and explosionDamage as shares of the skill's hit.
    barrel: f32,
    puddle: f32,
    extra: u32,
    stops: bool,
    small: u32,
    fragments: u32,
    /// Powder Detonation's chance, damage and size.
    detonation: Option<(f32, f32, f32)>,
    /// Flaming Barrels' explosionFlames.
    flames: f32,
}

impl Barrels {
    fn of(tree: &Tree) -> Self {
        let heavy = tree.learned(HEAVY);
        let heavy_size = tree.own(HEAVY, "projectile_size") * PERCENT;
        let small = tree.own(BARRELS, COUNT).round().max(0.) as u32;
        let fragments = tree.own(FRAGMENTING, COUNT).round().max(0.) as u32;
        let detonation = tree.proc(DETONATION, DAMAGE).map(|(chance, damage)| {
            let (_, area) = tree.proc(DETONATION, AREA).unwrap_or_default();
            (chance, damage * PERCENT, area * PERCENT)
        });
        let slowed = if heavy { HEAVY_SPEED } else { 1. };
        let fused = if tree.learned(FUSE) { FUSE_TIME } else { 1. };
        Self {
            speed: (1. + tree.own(SPINNING, "projectile_speed_pct") * PERCENT) * slowed,
            time: fused * if heavy { HEAVY_TIME } else { 1. },
            scale: 1. + heavy_size,
            blast: tree.own(FUSE, AREA) * PERCENT + heavy_size,
            barrel: 1. + tree.own(COLLIDING, DAMAGE) * PERCENT,
            puddle: 1. + tree.own(BLOWING, DAMAGE) * PERCENT,
            extra: tree.own(FLAMING, COUNT).round().max(0.) as u32,
            stops: small > 0 || fragments > 0,
            small,
            fragments,
            detonation,
            flames: tree.own(FLAMING, "of_total_damage") * PERCENT,
        }
    }

    /// The cast's barrel from the skill's.
    fn thrown(&self, barrel: &Spawn) -> Spawn {
        let life = barrel
            .life
            .map(|life| (life as f32 * self.time).ceil() as u32);
        let small = (0..self.small).map(|i| self.small_barrel(barrel, i));
        let fragments = (0..self.fragments).map(|i| self.fragment(i));
        Spawn {
            speed: barrel.speed * self.speed,
            life,
            extra: barrel.extra + self.extra,
            scale: (self.scale != 1.).then_some([self.scale; 2]),
            share: unless_one(self.barrel),
            ends_on_contact: self.stops,
            trail: self.trail(barrel, self.scale, self.blast, self.flames),
            on_end: std::iter::once(self.end_blast(self.blast))
                .chain(small)
                .chain(fragments)
                .collect(),
            ..barrel.clone()
        }
    }

    /// The trail of `barrel` `scale` big, each puddle exploding `blast` big and leaving `flames`'
    /// blaze.
    fn trail(&self, barrel: &Spawn, scale: f32, blast: f32, flames: f32) -> Option<Box<Trail>> {
        let trail = barrel.trail.as_deref()?;
        let explodes = Spawn {
            share: unless_one(self.puddle),
            procs: self.procs(flames),
            ..explosion(PUDDLE_BLAST * (1. + blast))
        };
        Some(Box::new(Trail {
            spawn: Spawn {
                on_end: vec![explodes],
                ..trail.spawn.clone()
            },
            gap: trail.gap + BBOX_BEHIND * (scale - 1.),
            ..trail.clone()
        }))
    }

    fn end_blast(&self, blast: f32) -> Spawn {
        Spawn {
            share: unless_one(self.barrel),
            ..explosion(1. + blast)
        }
    }

    /// What a puddle explosion leaves on the enemy it hits.
    fn procs(&self, flames: f32) -> Vec<Proc> {
        let at_enemy = |spawn: Spawn, chance: f32| Proc {
            chance,
            spawn: Spawn {
                at_enemy: true,
                ..spawn
            },
            pull: None,
            once: false,
        };
        let detonation = self.detonation.map(|(chance, damage, area)| {
            let spawn = Spawn {
                object: DETONATION_OBJECT.into(),
                scale: Some([DETONATION_FROM; 2]),
                grow: Some(Grow {
                    lerp: DETONATION_LERP,
                    max: Some(DETONATION_SIZE * (1. + area)),
                    ..Grow::default()
                }),
                deadly: Some(DETONATION_DEADLY),
                life: Some(DETONATION_LIFE),
                share: Some(self.puddle * damage),
                ..Spawn::default()
            };
            at_enemy(spawn, chance)
        });
        let blaze = (flames > 0.).then(|| at_enemy(blaze(self.puddle * flames), 1.));
        detonation.into_iter().chain(blaze).collect()
    }

    /// Barrel of Barrels' i-th small barrel from where the barrel stopped: Create_0's speed and
    /// timer, explosionAOE 0 and no explosionFlames.
    fn small_barrel(&self, barrel: &Spawn, i: u32) -> Spawn {
        Spawn {
            object: barrel.object.clone(),
            heading: Some(FULL_TURN / self.small as f32 * i as f32),
            speed: SMALL_SPEED,
            life: Some(SMALL_LIFE),
            active_from: barrel.active_from,
            share: unless_one(self.barrel),
            trail: self.small_trail(barrel),
            on_end: vec![self.end_blast(0.)],
            ..Spawn::default()
        }
    }

    /// A small barrel's first puddles; it lays them 29 px apart as its big one does.
    fn small_trail(&self, barrel: &Spawn) -> Option<Box<Trail>> {
        let puddle = self.trail(barrel, 1., 0., 0.)?.spawn;
        (1..=SMALL_PUDDLES).rev().fold(None, |next, k| {
            Some(Box::new(Trail {
                every: SMALL_LIFE,
                first: SMALL_EVERY * k,
                gap: 0.,
                spawn: puddle.clone(),
                next,
            }))
        })
    }

    /// Fragmenting Barrel's i-th bomb, landing as Bomb Barrage's do.
    fn fragment(&self, i: u32) -> Spawn {
        let bomb = crate::skill_sim::skill(super::bomb_barrage::SKILL)
            .and_then(|fx| fx.spawn.first())
            .cloned()
            .unwrap_or_default();
        let out = BOMB_FROM + BOMB_STEP * i as f32;
        Spawn {
            object: BOMB.into(),
            layout: Vec::new(),
            heading: None,
            turn: Some(BOMB_TURN * i as f32),
            speed: out / super::bomb_barrage::FLIGHT,
            on_end: vec![self.end_blast(0.)],
            ..bomb
        }
    }
}

#[cfg(test)]
#[path = "powder_trail_parity_tests.rs"]
mod parity;
