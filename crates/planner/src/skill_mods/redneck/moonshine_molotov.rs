//! Redneck's Moonshine Molotov (Sep 16 exe, TalentsRedneck case 92): each volley lobs its bottles
//! from the player as far as the cursor (L0x97-L0x98). A landing makes a Redneck_Fire_obj and
//! 3 + Redeeming Flames' r spills 360 / n° apart from the bottle's way, the i-th at
//! 2 + 0.5 (i mod 3) px a frame and 4 + 0.5 (i mod 3) up (bottle Step L0x3a-L0x63). Every flame
//! grows to 1 + Wider Flames' 0.15r and burns 2 s × (1 + Resilient Liquid's 0.1r) (L0x7c-L0x7d).
//! - Double Bourbon rolls 7r % a cast for a second volley (L0x5f-L0x60) woken 0.15 s later (L0xa3).
//! - Set the World on Fire throws 1 + 4r bottles 360 / n° apart round the player (L0x6c-L0x6e,
//!   L0x8e).
//! - Gas Leak drops a flame dealing 0.35r of the hit whenever the bottle is over 32 px from its
//!   last drop (Step L0x7-L0x1b); it is drawn small but keeps the flame's big mask.
//! - A landing bottle with bounces left bounces (Step L0x67-L0x71): 2 + bounces up, gravity 0.5
//!   from 8 px, at 0.75 of its speed. Bottle Flip gives it one bounce, onto the nearest enemy
//!   within floor(200 × (1 + 0.15r)) px (L0x56-L0x58, Step L0x73-L0x7d); Blazing Trail of Flames
//!   adds 3r bounces and turns that aim off (L0x76-L0x78).
use crate::skill_effects::Dice;
use crate::skill_homing::point_direction;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::flight;
use crate::skill_mods::retiarius_net::{landing, target};
use crate::skill_motion::Trail;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Spawn};
use std::iter::once;

const SKILL: &str = "moonshine_molotov";
const GAS_FLAME: &str = "Redneck_Fire_obj:Redneck_Oil_Flame_Small_spr";
const DOUBLE: &str = "double_bourbon";
const GAS: &str = "gas_leak";
const WIDER: &str = "wider_flames";
const REDEEMING: &str = "redeeming_flames";
const FLIP: &str = "bottle_flip";
const RESILIENT: &str = "resilient_liquid";
const WORLD: &str = "set_the_world_on_fire";
const BLAZING: &str = "blazing_trail_of_flames";
const PERCENT: f32 = 0.01;
pub(super) const CASTS: u64 = 8;
const VOLLEY_FRAMES: u32 = 9;
const SPILLS: u32 = 3;
const SPILL_STEP: f32 = 0.5;
const SPILL_STEPS: u32 = 3;
const GAS_GAP: f32 = 32.;
const FLIP_RANGE: f32 = 200.;
const BOUNCE_SPEED: f32 = 0.75;
const BOUNCE_UP: f32 = 2.;
const BOUNCE: Fall = Fall {
    height: 8.,
    height_step: 0.,
    z_speed: BOUNCE_UP,
    gravity: 0.5,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let doubled = tree
        .proc(DOUBLE, "of_total_damage")
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, doubled)
}

/// A cast whose Double Bourbon roll comes up `lucky`.
#[cfg(test)]
pub(super) fn apply_rolled(spawns: &[Spawn], tree: &Tree, lucky: bool) -> Vec<Spawn> {
    cast(spawns, tree, lucky && tree.learned(DOUBLE))
}

fn cast(spawns: &[Spawn], tree: &Tree, doubled: bool) -> Vec<Spawn> {
    let (Some(fx), [bottle]) = (skill_sim::skill(SKILL), spawns) else {
        return spawns.to_vec();
    };
    let Some(throw) = Throw::new(bottle, tree, [fx.dummy, 0.]) else {
        return spawns.to_vec();
    };
    let cursor = target(fx.dummy, 0.);
    let (aim, reach) = (point_direction([0.; 2], cursor), cursor[0].hypot(cursor[1]));
    let count = 1 + tree.own(WORLD, "projectile_count").round() as u32;
    let mut angles: Vec<f32> = (0..count)
        .map(|j| aim + 360. * j as f32 / count as f32)
        .collect();
    // Nearest the dummy first, so the sim's cap on live objects drops the far flames.
    let off = |angle: f32| distance(Leg::at_angle(angle, reach), throw.dummy);
    angles.sort_by(|a, b| off(*a).total_cmp(&off(*b)));
    let volley: Vec<Spawn> = angles
        .iter()
        .map(|&angle| throw.lobbed(angle, reach))
        .collect();
    let again = volley.iter().filter(|_| doubled).map(|bottle| Spawn {
        frame: bottle.frame + VOLLEY_FRAMES,
        ..bottle.clone()
    });
    volley.iter().cloned().chain(again).collect()
}

/// What every bottle of a cast carries: its flame and spills, Gas Leak's flame, its bounces and
/// the reach of Bottle Flip's aim.
struct Throw<'a> {
    bottle: &'a Spawn,
    fire: Spawn,
    spill: Spawn,
    spills: u32,
    gas: Option<Spawn>,
    bounces: u32,
    flip: Option<f32>,
    dummy: [f32; 2],
}

impl<'a> Throw<'a> {
    fn new(bottle: &'a Spawn, tree: &Tree, dummy: [f32; 2]) -> Option<Self> {
        let [fire, spill, ..] = bottle.on_end.as_slice() else {
            return None;
        };
        let wider = 1. + tree.own(WIDER, "area_of_effect") * PERCENT;
        let longer = 1. + tree.own(RESILIENT, "skill_duration") * PERCENT;
        let burning = |flame: &Spawn| flame_of(flame, wider, longer);
        let fire = burning(fire);
        let leak = tree.own(GAS, "of_total_damage") * PERCENT;
        let gas = (leak > 0.).then(|| Spawn {
            object: GAS_FLAME.into(),
            share: Some(leak),
            ..fire.clone()
        });
        let range = FLIP_RANGE * (1. + tree.own(FLIP, "skill_range") * PERCENT);
        let aims = tree.learned(FLIP) && !tree.learned(BLAZING);
        Some(Self {
            bottle,
            spill: Spawn {
                on_end: spill.on_end.iter().map(burning).collect(),
                ..spill.clone()
            },
            fire,
            spills: SPILLS + tree.own(REDEEMING, "projectile_count").round() as u32,
            gas,
            bounces: u32::from(tree.learned(FLIP))
                + tree.own(BLAZING, "projectile_bounces").round() as u32,
            flip: aims.then_some(range.floor()),
            dummy,
        })
    }

    /// A bottle thrown `reach` px from the player at `angle`.
    fn lobbed(&self, angle: f32, reach: f32) -> Spawn {
        let Some(fall) = self.bottle.fall else {
            return self.bottle.clone();
        };
        let speed = reach / landing(fall, 1) as f32;
        let leg = Leg {
            from: [0.; 2],
            angle,
            speed,
            fall,
        };
        self.flown(leg, self.bounces, self.flip, [0.; 2])
    }

    /// The bottle on `leg`, Gas Leak dropping from its last drop at `spot`, and its bounces.
    fn flown(&self, leg: Leg, bounces: u32, flip: Option<f32>, spot: [f32; 2]) -> Spawn {
        let moves = landing(leg.fall, 1);
        let (trail, spot) = self.leak(leg, moves, spot);
        let next = (bounces > 0).then(|| self.bounce(leg, leg.at(moves), bounces, flip, spot));
        Spawn {
            orbit: Some(flight(leg.from, leg.angle, leg.speed, 1)),
            fall: Some(leg.fall),
            trail,
            on_end: self.landed(leg.angle).chain(next).collect(),
            ..self.bottle.clone()
        }
    }

    /// The flame and spills a bottle heading `angle` makes where it lands.
    fn landed(&self, angle: f32) -> impl Iterator<Item = Spawn> + '_ {
        let spills = (0..self.spills).map(move |i| {
            let faster = SPILL_STEP * (i % SPILL_STEPS) as f32;
            Spawn {
                heading: Some(angle + 360. * i as f32 / self.spills as f32),
                speed: self.spill.speed + faster,
                fall: (self.spill.fall).map(|fall| Fall {
                    z_speed: fall.z_speed + faster,
                    ..fall
                }),
                ..self.spill.clone()
            }
        });
        once(self.fire.clone()).chain(spills)
    }

    /// The bounce off `from` after `leg`, onto the dummy while Bottle Flip's aim reaches it.
    fn bounce(
        &self,
        leg: Leg,
        from: [f32; 2],
        bounces: u32,
        flip: Option<f32>,
        spot: [f32; 2],
    ) -> Spawn {
        let fall = Fall {
            z_speed: BOUNCE_UP + bounces as f32,
            ..BOUNCE
        };
        let away = distance(from, self.dummy);
        let next = match flip.filter(|&range| away < range) {
            Some(_) => Leg {
                from,
                angle: point_direction(from, self.dummy),
                speed: away / landing(fall, 1) as f32,
                fall,
            },
            None => Leg {
                from,
                speed: leg.speed * BOUNCE_SPEED,
                fall,
                ..leg
            },
        };
        self.flown(next, bounces - 1, None, spot)
    }

    /// Gas Leak's drops on `leg` over its `moves`, the last before it at `spot`: the trail and the
    /// last drop after it.
    fn leak(&self, leg: Leg, moves: u32, mut spot: [f32; 2]) -> (Option<Box<Trail>>, [f32; 2]) {
        let Some(gas) = &self.gas else {
            return (None, spot);
        };
        let mut drops = Vec::new();
        for move_ in 1..=moves {
            let at = leg.at(move_);
            if distance(at, spot) > GAS_GAP {
                drops.push(move_);
                spot = at;
            }
        }
        let trail = drops.first().map(|&first| {
            Box::new(Trail {
                every: drops.get(1).map_or(moves + 1, |second| second - first),
                first,
                gap: 0.,
                spawn: gas.clone(),
                next: None,
            })
        });
        (trail, spot)
    }
}

/// `flame` grown to `wider` and burning `longer`, its shrink after that lasting till it is gone.
fn flame_of(flame: &Spawn, wider: f32, longer: f32) -> Spawn {
    let grow = flame.grow.map(|grow| Grow {
        max: grow.max.map(|max| max * wider),
        ..grow
    });
    let widest = grow.and_then(|grow| grow.max);
    Spawn {
        grow,
        life: flame.life.map(|life| (life as f32 * longer).round() as u32),
        fade: widest
            .filter(|_| flame.shrink > 0.)
            .map_or(flame.fade, |max| (max / flame.shrink).ceil() as u32),
        on_end: flame
            .on_end
            .iter()
            .map(|end| flame_of(end, wider, longer))
            .collect(),
        ..flame.clone()
    }
}

/// One flight of a bottle: where from, which way, how fast and how it falls.
#[derive(Clone, Copy)]
struct Leg {
    from: [f32; 2],
    angle: f32,
    speed: f32,
    fall: Fall,
}

impl Leg {
    /// Where it is after `moves` moves.
    fn at(self, moves: u32) -> [f32; 2] {
        let [x, y] = Self::at_angle(self.angle, self.speed * moves as f32);
        [self.from[0] + x, self.from[1] + y]
    }

    /// `gone` px from the origin at `angle`.
    fn at_angle(angle: f32, gone: f32) -> [f32; 2] {
        let (sin, cos) = angle.to_radians().sin_cos();
        [cos * gone, -sin * gone]
    }
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[cfg(test)]
#[path = "moonshine_molotov_parity_tests.rs"]
mod parity;
