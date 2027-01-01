//! Jotunn's Frozen Boulder: TalentsJotunn case 326 (Sep 16 exe) rolls the cast and throws
//! ReturnExtraSpellProjectiles boulders 12° apart; each Jotunn_Frozen_Boulder_obj bounces where it
//! lands (Step_0), leaves Pulsing Monolith's novas, grows with Overgrowing Boulder, rolls with
//! Rolling Winterstone, turns back off the enemy with Splinter Stones
//! (StepDamageParentCheckCollisions L0x62-L0x70) and breaks up in its Destroy_0.
use super::{Tree, jotunn};
use crate::skill_effects::Dice;
use crate::skill_hops::Hops;
use crate::skill_sim::{Fall, Spawn};

const LOB: &str = "boulder_lob";
const SLAB: &str = "bouncing_slab";
const STONEFROST: &str = "expanding_stonefrost";
const MONOLITH: &str = "pulsing_monolith";
const DEMOLISHING: &str = "demolishing_frostone";
const ROLLING: &str = "rolling_winterstone";
const OVERGROWING: &str = "overgrowing_boulder";
const SPLINTER: &str = "splinter_stones";
const BARRAGE: &str = "boulder_barrage";
/// Casts replayed, so Demolishing Frostone's roll shows its odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x2b-L0x4a).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// Create_0 L3: destroyTimer 3.5 s.
const TIMER: f64 = 3.5;
/// L0x47: Overgrowing Boulder throws it at 0.75 of its speed.
const OVERGROWN_SPEED: f64 = 0.75;
/// L0x4e: Boulder Barrage's boulders are 0.45 as big.
const BARRAGE_SCALE: f64 = 0.45;
/// CheckCollisions L0x70: a boulder stopped on the enemy sets alarm[10] = 3.
const STOPS: u32 = 3;

/// Step_0 L0x34-L0x39: a Jotunn_Ice_Nova_obj where a bounce lands, maxScale 0.75 × the
/// boulder's image_xscale then, dealing pulsingMonolith × its damage then.
const NOVA_SIZE: f32 = 0.75;

/// Destroy_0 L0xe-L0x27: Splinter Stones' pieces, one per frame of the boulder's fragment sprite
/// (Jotunn_Frozen_Boulder_Fragment_spr, 8), 8 px out 45° apart, with x = 0, 0.5, 1, 0…: deltaSpeed
/// 2 + x, zSpeed 1 + x, yy 12 + 4x, each dealing splinterStones × the boulder's damage;
/// Marksman_Frag_Grenade_Shrapnel_obj Create_0: gravity 0.15. They stop and shrink where they land
/// (Step_0), which the preview leaves out, as Comet's do. Their 45° steps start from the line the
/// boulder flew along from the player, not from 0°: the same for a boulder on the aim.
const PIECE: &str = "Marksman_Frag_Grenade_Shrapnel_obj";
const PIECES: u32 = 8;
const PIECE_OUT: f32 = 8.;
const PIECE_SPEED: f32 = 2.;
const PIECE_LIFT: f32 = 1.;
const PIECE_HEIGHT: f32 = 12.;
const PIECE_RISE: f32 = 4.;
const PIECE_STEP: f32 = 0.5;
const PIECE_STEPS: u32 = 3;
const PIECE_GRAVITY: f32 = 0.15;

/// Destroy_0 L0x64-L0x6d: Rolling Winterstone's Explosion_Item_obj where the boulder ends, with
/// Jotunn_Hit_Impact_spr, 2.25 big, dealing the damage × (1 + rollingStones × the enemies it
/// gathered); the dummy is never gathered (Collision_Enemy_Child_Basic_obj), so the bonus and the
/// other explosion (L0x58-L0x61) stay out.
const BLAST_SCALE: f32 = 2.25;

/// What a cast rolls before its boulders exist: Demolishing Frostone's bonus (L0x39-L0x3c).
/// Shattering Frost's cold break (L0x31) and Subzero Temp's freeze (L0x35) are rolled too, but
/// change no hit.
pub(super) struct Rolls {
    demolishes: bool,
}

/// The cast's rolls, `roll` deciding each node's from its chance.
pub(super) fn rolls(tree: &Tree, mut roll: impl FnMut(&str, f32) -> bool) -> Rolls {
    let demolishes = tree
        .proc(DEMOLISHING, "")
        .is_some_and(|(chance, _)| roll(DEMOLISHING, chance));
    Rolls { demolishes }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    cast(spawns, tree, &rolls(tree, |_, chance| dice.roll(chance)))
}

/// A cast whose Demolishing Frostone roll comes up `lucky`.
#[cfg(test)]
pub(super) fn apply_rolled(spawns: &[Spawn], tree: &Tree, lucky: bool) -> Vec<Spawn> {
    cast(spawns, tree, &rolls(tree, |_, _| lucky))
}

/// The cast's boulders: the base one with what the learned nodes change.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: &Rolls) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let subtree = 100. + tree.stat("subtree_damage");
    let bonus = tree
        .proc(DEMOLISHING, "subtree_damage_on_proc")
        .filter(|_| rolls.demolishes)
        .map_or(0., |(_, bonus)| bonus);
    let cast = Cast {
        tree,
        base,
        share: (subtree + bonus) / subtree,
    };
    vec![cast.boulder()]
}

/// One cast: the base boulder and the share of the engine's hit its damage comes to.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    base: &'a Spawn,
    /// floor(LTD × (1 + LSSD)) over the engine's hit: a lucky Demolishing Frostone adds to LSSD.
    share: f32,
}

impl Cast<'_> {
    /// A node's own stat as a share, in the case's doubles.
    fn part(&self, node: &str, key: &str) -> f64 {
        f64::from(self.tree.own(node, key)) * PERCENT
    }

    /// The cast's share of the engine's hit times `of`, unset when it is the whole hit.
    fn dealing(&self, of: f32) -> Option<f32> {
        let share = self.share * of;
        (share != 1.).then_some(share)
    }

    /// L0x5d-L0x7a: the boulders, Boulder Barrage's extra ones fanned with the base one, with
    /// L0x2e's bounces, Overgrowing Boulder's growth (L0x44-L0x46), Rolling Winterstone's roll
    /// (L0x41) and Splinter Stones' projType 1 (Alarm_0 L0x15-L0x16).
    fn boulder(&self) -> Spawn {
        let hops = self.base.hops.as_deref().cloned().unwrap_or_default();
        let count = hops.count + self.tree.own(SLAB, "projectile_bounces").round() as u32;
        let scale = self.scale();
        let swell = self.part(OVERGROWING, "projectile_size") as f32;
        let stretch = f64::from(self.tree.mods.duration_pct) / 100.;
        let hops = Hops {
            count,
            rolls: self.tree.learned(ROLLING),
            swell,
            grows: self.part(OVERGROWING, "cold_skill_damage") as f32,
            lands: self.novas(count, scale, swell),
            recoil: self.tree.learned(SPLINTER).then_some(STOPS),
            ..hops
        };
        Spawn {
            extra: self.tree.own(BARRAGE, "projectile_count").round() as u32,
            speed: self.speed(),
            scale: Some([scale; 2]),
            life: Some(jotunn::damage_life(TIMER * SECOND, stretch)),
            share: self.dealing(1.),
            hops: Some(Box::new(hops)),
            on_end: self.destroyed(),
            ..self.base.clone()
        }
    }

    /// L0x19, L0x47, L0x52: deltaSpeed 2.5, × 0.75 overgrown, + itself × Boulder Lob's share.
    fn speed(&self) -> f32 {
        let mut speed = f64::from(self.base.speed);
        if self.tree.learned(OVERGROWING) {
            speed *= OVERGROWN_SPEED;
        }
        (speed + speed * self.part(LOB, "projectile_speed_pct")) as f32
    }

    /// L0x18, L0x4e, L0x53: 0.8, × 0.45 in a barrage, + itself × Expanding Stonefrost's share,
    /// then the build's size bonus (Alarm_11).
    fn scale(&self) -> f32 {
        let mut scale = f64::from(self.base.scale.map_or(1., |[x, _]| x));
        if self.tree.learned(BARRAGE) {
            scale *= BARRAGE_SCALE;
        }
        let grown = scale + scale * self.part(STONEFROST, "projectile_size");
        grown as f32 + self.tree.mods.size_bonus
    }

    /// Pulsing Monolith's nova at each of `count` bounces of a boulder `scale` big that swells
    /// by `swell` a bounce.
    fn novas(&self, count: u32, scale: f32, swell: f32) -> Vec<Vec<Spawn>> {
        if !self.tree.learned(MONOLITH) {
            return Vec::new();
        }
        let share = self.tree.own(MONOLITH, "of_total_damage") / 100.;
        let nova = |bounce: u32| Spawn {
            share: Some(self.share * share),
            ..jotunn::ice_nova(NOVA_SIZE * (scale + swell * bounce as f32))
        };
        (0..count).map(|bounce| vec![nova(bounce)]).collect()
    }

    /// Destroy_0: Splinter Stones' pieces, then Rolling Winterstone's explosion.
    fn destroyed(&self) -> Vec<Spawn> {
        let pieces = self.tree.learned(SPLINTER).then(|| self.pieces());
        let blast = self.tree.learned(ROLLING).then(|| Spawn {
            share: self.dealing(1.),
            ..jotunn::impact(BLAST_SCALE)
        });
        pieces.into_iter().flatten().chain(blast).collect()
    }

    fn pieces(&self) -> Vec<Spawn> {
        let share = self.tree.own(SPLINTER, "cold_skill_damage") / 100.;
        let piece = |i: u32| {
            let x = (i % PIECE_STEPS) as f32 * PIECE_STEP;
            Spawn {
                object: PIECE.into(),
                turn: Some(360. / PIECES as f32 * i as f32),
                offset: PIECE_OUT,
                speed: PIECE_SPEED + x,
                fall: Some(Fall {
                    height: PIECE_HEIGHT + PIECE_RISE * x,
                    height_step: 0.,
                    z_speed: PIECE_LIFT + x,
                    gravity: PIECE_GRAVITY,
                }),
                share: Some(self.share * share),
                ..Spawn::default()
            }
        };
        (0..PIECES).map(piece).collect()
    }
}

#[cfg(test)]
#[path = "frozen_boulder_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "frozen_boulder_tests.rs"]
mod tests;
