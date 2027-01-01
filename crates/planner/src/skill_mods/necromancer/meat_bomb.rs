//! Necromancer's Meat Bomb: TalentsNecromancer case 112 (Sep 16 exe, L0xa3-L0x11e) lobs
//! 1 + Multi Lumps' r Necromancer_Meat_Bomb_obj from the player 10° apart round the aim, each to
//! the cursor's distance, and on Double the Meat's 4r % cast roll a second one 64 px further
//! (L0xc1-L0xc2, L0xe6-L0xfa); case 112 reads no extra projectiles. Create_0 holds it under
//! zSpeed 4 and gravityPower 0.225 × (1 + Tossing the Meat's 10r %) (L0xe4), and Alarm_0 sets
//! deltaSpeed to land it on its target. Each landing (Step_0 L0x7-L0x28) makes an
//! Explosion_Item_obj image_xscale + explosionAOE big, explosionAOE 1.5 × (1 + High Blood
//! Pressure's 15r % + Colossal Carcass' 2), Colossal Carcass throwing a bomb 3 big (L0xdd-L0xe3).
//! Elastic Meat's r bounces each start it again 8 px up at 2 + 1.25 × the bounces it had,
//! 0.85 as fast, all its explosions then 15r % of its damage; the bounce that leaves none ends
//! it (L0x2a). Its end throws, on Fleshy Leftovers' 5r % cast roll (L0xc9-L0xca), five
//! Necromancer_Meat_Bomb_Leftovers_obj its size (L0x46-L0x5b), each ending in an explosion as
//! big at 20r % of its damage.
use crate::skill_effects::Dice;
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_mods::pyro::{self, toward};
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "meat_bomb";
const ELASTIC: &str = "elastic_meat";
const PRESSURE: &str = "high_blood_pressure";
const TOSSING: &str = "tossing_the_meat";
const DOUBLE: &str = "double_the_meat";
const FLESHY: &str = "fleshy_leftovers";
const MULTI: &str = "multi_lumps";
const COLOSSAL: &str = "colossal_carcass";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// Casts replayed, so the on-cast rolls show their odds.
pub(super) const CASTS: u64 = 8;
const BOMB: &str = "Necromancer_Meat_Bomb_obj";
const STEP: f32 = 10.;
const FURTHER: f32 = 64.;
/// Create_0: yy 0, zSpeed 4, deltaSpeed 0, alarm[0] 2; as Frag Grenade's, Alarm_0 sees it a Step
/// into its fall, where the sim takes it over.
const TAKEN_OVER: u32 = 1;
const LIFT: f32 = 4.;
const GRAVITY: f32 = 0.225;
const AOE: f32 = 1.5;
const COLOSSAL_AOE: f32 = 2.;
const COLOSSAL_SCALE: f32 = 3.;
const BOUNCE_HEIGHT: f32 = 8.;
const BOUNCE_LIFT: f32 = 2.;
const BOUNCE_LIFT_PER: f32 = 1.25;
const BOUNCE_KEEPS: f32 = 0.85;
/// Leftovers Create_0: yy 32, zSpeed irandom(3) + 3 under 0.15, random(1) + 0.75 px a frame at
/// random(360)°; Step_0 lifts it again at 4 on its first landing and ends it on its second.
const LEFTOVER: &str = "Necromancer_Meat_Bomb_Leftovers_obj";
const LEFTOVERS: usize = 5;
const LEFTOVER_HEIGHT: f32 = 32.;
const LEFTOVER_LIFT: f32 = 3.;
const LEFTOVER_LIFTS: u32 = 3;
const LEFTOVER_GRAVITY: f32 = 0.15;
const LEFTOVER_SPEED: f32 = 0.75;
const LEFTOVER_HOP: f32 = 4.;
const LEFTOVER_BLAST: &str = "Explosion_Item_obj:Leftovers";

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut roll = |node: &str| (tree.proc(node, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let (double, leftovers) = (roll(DOUBLE), roll(FLESHY));
    rolled(spawns, tree, double, leftovers.then_some(&mut dice))
}

/// A cast whose Double the Meat roll came up `double`, throwing leftovers rolled with
/// `leftovers` when Fleshy Leftovers' came up.
fn rolled(
    spawns: &[Spawn],
    tree: &Tree,
    double: bool,
    mut leftovers: Option<&mut Dice>,
) -> Vec<Spawn> {
    let ([_], Some(_)) = (spawns, skill_sim::skill(SKILL)) else {
        return spawns.to_vec();
    };
    let cast = Cast::new(tree);
    let target = pyro::cursor(SKILL);
    let (reach, aim) = (target[0].hypot(target[1]), toward([0., 0.], target));
    let n = 1 + tree.own(MULTI, "projectile_count") as u32;
    let further = if double { 2 } else { 1 };
    let headings = (0..n).map(|i| aim + STEP * (i as f32 - (n - 1) as f32 / 2.));
    let throws: Vec<(f32, f32)> = headings
        .flat_map(|heading| (0..further).map(move |j| (heading, reach + FURTHER * j as f32)))
        .collect();
    let bomb = |(heading, reach)| {
        let thrown = leftovers
            .as_deref_mut()
            .map_or_else(Vec::new, |dice| cast.leftovers(dice));
        cast.bomb(heading, reach, thrown)
    };
    throws.into_iter().map(bomb).collect()
}

/// One leftover's throw.
#[derive(Clone, Copy)]
struct Chunk {
    heading: f32,
    speed: f32,
    lift: f32,
}

impl Chunk {
    /// Leftovers Create_0's rolls.
    fn rolled(dice: &mut Dice) -> Self {
        Self {
            lift: LEFTOVER_LIFT + pyro::irandom(dice, LEFTOVER_LIFTS),
            speed: LEFTOVER_SPEED + dice.unit(),
            heading: FULL_TURN * dice.unit(),
        }
    }
}

/// What case 112 reads from the subtree for every bomb of a cast.
struct Cast {
    scale: f32,
    aoe: f32,
    fall: Fall,
    bounces: u32,
    bounce_share: f32,
    leftover_share: f32,
}

impl Cast {
    fn new(tree: &Tree) -> Self {
        let colossal = tree.learned(COLOSSAL);
        let wider = tree.own(PRESSURE, "area_of_effect") * PERCENT;
        let gravity = GRAVITY * (1. + tree.own(TOSSING, "projectile_speed_pct") * PERCENT);
        let z = LIFT - gravity;
        let leftover = tree.proc(FLESHY, "arcane_skill_damage");
        Self {
            scale: if colossal { COLOSSAL_SCALE } else { 1. },
            aoe: AOE * (1. + wider + if colossal { COLOSSAL_AOE } else { 0. }),
            fall: Fall {
                height: z,
                height_step: 0.,
                z_speed: z,
                gravity,
            },
            bounces: tree.own(ELASTIC, "projectile_bounces") as u32,
            bounce_share: tree.own(ELASTIC, "of_total_damage") * PERCENT,
            leftover_share: leftover.map_or(0., |(_, share)| share * PERCENT),
        }
    }

    /// A bomb lobbed `reach` px along `heading`, exploding where it lands and leaving `leftovers`.
    fn bomb(&self, heading: f32, reach: f32, leftovers: Vec<Spawn>) -> Spawn {
        let Fall {
            height: h,
            z_speed: z,
            gravity: g,
            ..
        } = self.fall;
        let flight = (z + (z * z + 2. * g * h).sqrt()) / g;
        let share = if self.bounces > 0 {
            self.bounce_share
        } else {
            1.
        };
        let blast = Spawn {
            share: unless_one(share),
            ..explosion(self.scale + self.aoe)
        };
        Spawn {
            object: BOMB.into(),
            layout: vec![Placement {
                frame: TAKEN_OVER,
                offset: [0., 0.],
            }],
            heading: Some(heading),
            speed: reach / flight,
            fall: Some(self.fall),
            ability: true,
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            hops: self.hops(&blast),
            on_end: std::iter::once(blast).chain(leftovers).collect(),
            ..Spawn::default()
        }
    }

    /// Elastic Meat's bounces but the last, each leaving its explosion.
    fn hops(&self, blast: &Spawn) -> Option<Box<Hops>> {
        let count = self.bounces.saturating_sub(1);
        let lift = |k: u32| BOUNCE_LIFT + BOUNCE_LIFT_PER * (self.bounces - k) as f32;
        (count > 0).then(|| {
            Box::new(Hops {
                count,
                height: BOUNCE_HEIGHT,
                lifts: (0..count).map(lift).collect(),
                keeps: Some(BOUNCE_KEEPS),
                lands: vec![vec![blast.clone()]; count as usize],
                ..Hops::default()
            })
        })
    }

    fn leftovers(&self, dice: &mut Dice) -> Vec<Spawn> {
        let chunk = |_| self.leftover(Chunk::rolled(dice));
        (0..LEFTOVERS).map(chunk).collect()
    }

    /// A leftover thrown as `chunk`, ending in an explosion its size.
    fn leftover(&self, chunk: Chunk) -> Spawn {
        let blast = Spawn {
            object: LEFTOVER_BLAST.into(),
            share: unless_one(self.leftover_share),
            ..explosion(self.scale)
        };
        Spawn {
            object: LEFTOVER.into(),
            heading: Some(chunk.heading),
            speed: chunk.speed,
            fall: Some(Fall {
                height: LEFTOVER_HEIGHT,
                height_step: 0.,
                z_speed: chunk.lift,
                gravity: LEFTOVER_GRAVITY,
            }),
            ability: true,
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            hops: Some(Box::new(Hops {
                count: 1,
                lift: LEFTOVER_HOP,
                ..Hops::default()
            })),
            on_end: vec![blast],
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "meat_bomb_parity_tests.rs"]
mod parity;
