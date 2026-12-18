//! Amazon's Thunder Fury: talent case 180 (Sep 16 exe) fires one weapon arrow dealing the hit's
//! physical part. Its hit runs hitboxCollisionThunderFury (PC00Skills case 205): an
//! Amazon_Thunder_Fury_obj on the enemy for each enemy within GetTalentInfo(180, 24), up to [208],
//! turned to it, so one at 0° on a lone dummy, flying [209] = 10 × (1 + Thunder's Reach) px a
//! frame, dealing [205], the lightning part, and holding all but [205] and [602]. Every hit then
//! runs ProjectileCollision10 in collision order: 603 lets Arc Lightning's 1 + [603] bolts out 8 px
//! from the enemy, 10° apart, flying the carrier's way at 8 px a frame with its d4 and holding all
//! but [603], then fades the carrier; 207 lets Leaping Thunder's Chain_Lightning_Parent_obj out on
//! the enemy with its d4. The arrow's own d4 is 0: its arcs deal nothing, and only they and the
//! arrow hold Tectonic Impact's [602]. The hit splits as the preview's: the bolt's lightning part,
//! the arrow's the rest.
use super::Tree;
use super::demonspawn::unless_one;
use super::jotunn::{along, flight};
use super::pyro::sure;
use super::trigger_finger::volley_bullet;
use crate::skill_effects::Proc;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "thunder_fury";
const ARC_NODE: &str = "arc_lightning";
const LEAPING: &str = "leaping_thunder";
const REACH: &str = "thunders_reach";
const PERCENT: f32 = 0.01;
/// A weapon arrow's 12 px a frame.
const ARROW_SPEED: f32 = 12.;
/// Amazon_Thunder_Fury_obj Create_0 and Step_0: 0.75 wide, widening 0.05 a Step to projScale 1.5,
/// destroyTimer 75, singleHit, awake after alarm[0] = 1; it moves from its first Step.
const BOLT: &str = "Amazon_Thunder_Fury_obj";
const BOLT_SPEED: f32 = 10.;
const BOLT_SCALE: f32 = 0.75;
const BOLT_GROW: f32 = 0.05;
const BOLT_WIDEST: f32 = 1.5;
const BOLT_LIFE: u32 = 75;
const BOLT_FADE: u32 = 20;
const STILL: u32 = 1;
/// Made on the dummy, a bolt takes it at age 2; letting arcs out sets its alarm[10] = 1.
/// The sim starts a fade two Steps past `life`, a Step after the game's.
const HIT_AGE: u32 = 2;
/// PC10 603: arcs 8 px out round the carrier's direction, 10° apart, at Create_0's deltaSpeed 8.
const ARC_OUT: f32 = 8.;
const ARC_STEP: f32 = 10.;
const ARC_SPEED: f32 = 8.;
/// PC10 207's Chain_Lightning_Parent_obj: on the dummy it hits once from frame 2 and, with no other
/// enemy to jump to, is gone at its first jump, 13 frames in.
pub(super) const CHAIN: &str = "Chain_Lightning_Parent_obj";
pub(super) const CHAIN_LIFE: u32 = 13;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    vec![Thunder::new(tree).arrow()]
}

struct Thunder {
    dummy: [f32; 2],
    lightning: f32,
    arcs: u32,
    chains: bool,
    speed: f32,
    scale: f32,
}

impl Thunder {
    fn new(tree: &Tree) -> Self {
        let arcs = 1 + tree
            .own(ARC_NODE, "secondary_projectile_count")
            .round()
            .max(0.) as u32;
        Self {
            dummy: [skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy), 0.],
            lightning: tree.mods.elemental,
            arcs: if tree.learned(ARC_NODE) { arcs } else { 0 },
            chains: tree.learned(LEAPING),
            speed: BOLT_SPEED * (1. + tree.own(REACH, "skill_range") * PERCENT),
            scale: 1. + tree.mods.size_bonus,
        }
    }

    /// The weapon arrow: its bolt, then its own arcs, dealing its d4 of 0.
    fn arrow(&self) -> Spawn {
        let arcs = self.fan(0., false).into_iter().map(sure);
        Spawn {
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            share: unless_one(1. - self.lightning),
            procs: std::iter::once(sure(self.bolt())).chain(arcs).collect(),
            ..volley_bullet(0, 0, 0., ARROW_SPEED)
        }
    }

    /// The bolt on the dummy: its arcs, then its chain.
    fn bolt(&self) -> Spawn {
        let fan = self.fan(self.lightning, self.chains);
        let life = if fan.is_empty() { BOLT_LIFE } else { HIT_AGE };
        let procs = fan.into_iter().map(sure).chain(self.chain(self.lightning));
        Spawn {
            life: Some(life),
            procs: procs.collect(),
            ..self.flying(self.dummy, self.speed, self.lightning)
        }
    }

    /// Arc Lightning's arcs off a carrier's hit, each dealing `share` and, with `chains`, letting
    /// its own chain out.
    fn fan(&self, share: f32, chains: bool) -> Vec<Spawn> {
        let centre = self.arcs.saturating_sub(1) as f32 / 2.;
        let arc = |i: u32| {
            let from = along(self.dummy, ARC_STEP * (i as f32 - centre), ARC_OUT);
            let chain = chains.then(|| self.chain(share)).flatten();
            Spawn {
                procs: chain.into_iter().collect(),
                ..self.flying(from, ARC_SPEED, share)
            }
        };
        (0..self.arcs).map(arc).collect()
    }

    /// An Amazon_Thunder_Fury_obj made at `from`, flying 0° at `speed`.
    fn flying(&self, from: [f32; 2], speed: f32, share: f32) -> Spawn {
        let grow = Grow {
            step: BOLT_GROW,
            max: Some(BOLT_WIDEST),
            x_only: true,
            ..Grow::default()
        };
        Spawn {
            object: BOLT.into(),
            orbit: Some(flight(from, 0., speed, STILL)),
            scale: Some([BOLT_SCALE, 1.]),
            grow: Some(grow),
            life: Some(BOLT_LIFE),
            fade: BOLT_FADE,
            fixed: true,
            share: Some(share),
            ..Spawn::default()
        }
    }

    /// Leaping Thunder's chain on the dummy.
    fn chain(&self, share: f32) -> Option<Proc> {
        let chain = Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            life: Some(CHAIN_LIFE),
            share: Some(share),
            ..Spawn::default()
        };
        self.chains.then(|| sure(chain))
    }
}

#[cfg(test)]
#[path = "thunder_fury_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "thunder_fury_tests.rs"]
mod tests;
