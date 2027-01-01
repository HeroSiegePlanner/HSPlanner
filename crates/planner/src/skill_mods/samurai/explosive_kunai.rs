//! Samurai's Explosive Kunai, TalentsSamurai case 135 (Sep 16 exe). It throws 1 + Penetration
//! Volley's 2r kunai 8° apart from 8 px out (L0x2e1-L0x2e3, L0x301-L0x305), 10 px a frame with
//! Willful Sacrifice's 30 % and Little Slicers' 15 % a rank on top (L0x2f1), grown by Packed Up
//! Kunai's and First Is Best's 10 % and Willful Sacrifice's 35 % a rank. A kunai stops on the first
//! enemy it hits, and its Destroy_0 leaves an Explosion_Item_obj 1.5 times its size and 8 shrapnel
//! kunai that carry its hit map. Penetration Volley and Little Slicers make it pierce (projType 0,
//! L0x2e2, L0x2e9): it flies on and lands far past the dummy.
//! ProjectileCollision08Samurai runs the kunai's list at each hit. Split Up (case 493, rolled
//! 8 %/r a kunai at the throw, L0x309), Doubleforking (case 497) and Chainsplosions (case 499) each
//! set the kunai's alarm[10], so a piercing kunai ends on the enemy and its explosion goes off
//! there; Split Up's and Doubleforking's copies carry its hit map and land far on, so they are left
//! out. Chainsplosions leaves a Samurai_Explosive_Kunai_Chain_obj of the kunai's size on the enemy,
//! jumping 2r times. Penetration Volley's [498] (case 498) leaves an Explosion_Item_obj of the
//! kunai's size on the enemy at each hit, the chain's too, as the chain is given [498].
//! Doubleblast rolls 4 %/r once a throw (L0x2d4) and gives the kunai's explosions and its
//! shrapnel's one pulse, a second explosion where each stands 0.15 s on (Explosion_Item_obj Step_0
//! L0x38-L0x4f); the chain is not given [117], so its explosions do not.
use crate::skill_chain::Chain;
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_motion::Trail;
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "explosive_kunai";
const PENETRATION_VOLLEY: &str = "penetration_volley";
const LITTLE_SLICERS: &str = "little_slicers";
const WILLFUL_SACRIFICE: &str = "willful_sacrifice";
const PACKED_UP_KUNAI: &str = "packed_up_kunai";
const FIRST_IS_BEST: &str = "first_is_best";
const CHAINSPLOSIONS: &str = "chainsplosions";
const DOUBLEFORKING: &str = "doubleforking_kunai";
const SPLIT_UP: &str = "split_up";
const DOUBLEBLAST: &str = "doubleblast";
const EXPLOSION: &str = "Explosion_Item_obj";
const CHAIN: &str = "Samurai_Explosive_Kunai_Chain_obj";
const PERCENT: f32 = 0.01;
const SPREAD: f32 = 8.;
const HALF: f32 = 0.5;
/// The chain clears its single-hit list at every jump.
const CHAIN_TICK: f32 = 1.;
/// pulseTimer: 0.15 s.
const PULSE: u32 = 9;
const ONCE: u32 = u32::MAX;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let chance = |node, effect| tree.proc(node, effect).map_or(0., |(chance, _)| chance);
    let pulsing = dice.roll(chance(DOUBLEBLAST, "of_total_damage"));
    let split = chance(SPLIT_UP, "projectile_count");
    let kunai = Throw::of(tree, pulsing).kunai;
    let splits: Vec<bool> = (0..kunai).map(|_| dice.roll(split)).collect();
    rolled(spawns, tree, pulsing, &|i| splits[i as usize])
}

/// The throw, its explosions pulsing once if Doubleblast came up and the kunai `split` picks
/// ending on the first enemy they hit, as a Split Up roll that comes up ends them.
pub(super) fn rolled(
    spawns: &[Spawn],
    tree: &Tree,
    pulsing: bool,
    split: &dyn Fn(u32) -> bool,
) -> Vec<Spawn> {
    let throw = Throw::of(tree, pulsing);
    spawns
        .iter()
        .flat_map(|kunai| throw.thrown(kunai, split))
        .collect()
}

/// What the learned nodes make of one throw.
struct Throw {
    kunai: u32,
    faster: f32,
    size: f32,
    ends: bool,
    jumps: u32,
    marks: bool,
    pulsing: bool,
}

impl Throw {
    fn of(tree: &Tree, pulsing: bool) -> Self {
        let volley = tree.own(PENETRATION_VOLLEY, "projectile_count").round() as u32;
        let faster = tree.own(WILLFUL_SACRIFICE, "projectile_speed_pct")
            + tree.own(LITTLE_SLICERS, "projectile_speed_pct");
        let grown = [PACKED_UP_KUNAI, FIRST_IS_BEST, WILLFUL_SACRIFICE];
        let size: f32 = grown
            .map(|node| tree.own(node, "area_of_effect"))
            .iter()
            .sum();
        let piercing = tree.learned(PENETRATION_VOLLEY) || tree.learned(LITTLE_SLICERS);
        let jumps = tree.own(CHAINSPLOSIONS, "projectile_bounces").round() as u32;
        Self {
            kunai: 1 + volley,
            faster: 1. + faster * PERCENT,
            size: 1. + size * PERCENT,
            ends: !piercing || jumps > 0 || tree.learned(DOUBLEFORKING),
            jumps,
            marks: tree.learned(PENETRATION_VOLLEY),
            pulsing: pulsing && tree.learned(DOUBLEBLAST),
        }
    }

    /// The volley, 8° apart round the aim.
    fn thrown(&self, kunai: &Spawn, split: &dyn Fn(u32) -> bool) -> Vec<Spawn> {
        let n = self.kunai;
        let aimed = |i: u32| {
            let heading = SPREAD * (i as f32 - (n - 1) as f32 * HALF);
            let (sin, cos) = heading.to_radians().sin_cos();
            Spawn {
                layout: vec![Placement {
                    frame: kunai.frame,
                    offset: [kunai.offset * cos, -kunai.offset * sin],
                }],
                heading: Some(heading),
                offset: 0.,
                ends_on_contact: self.ends || split(i),
                ..self.kunai(kunai)
            }
        };
        (0..n).map(aimed).collect()
    }

    fn kunai(&self, kunai: &Spawn) -> Spawn {
        let marks = self.marks.then(|| self.mark(self.pulsing));
        Spawn {
            speed: kunai.speed * self.faster,
            scale: Some(self.sized(kunai)),
            chain: (self.jumps > 0).then(|| Box::new(self.chain())),
            procs: kunai.procs.iter().cloned().chain(marks).collect(),
            on_end: kunai.on_end.iter().map(|end| self.grown(end)).collect(),
            ..kunai.clone()
        }
    }

    fn sized(&self, spawn: &Spawn) -> [f32; 2] {
        spawn.scale.unwrap_or([1.; 2]).map(|s| s * self.size)
    }

    /// What the kunai leaves, at its size, every explosion pulsing once if Doubleblast came up.
    fn grown(&self, end: &Spawn) -> Spawn {
        let made = Spawn {
            scale: Some(self.sized(end)),
            on_end: end.on_end.iter().map(|end| self.grown(end)).collect(),
            ..end.clone()
        };
        match self.pulsing && end.object == EXPLOSION {
            true => pulse(made),
            false => made,
        }
    }

    fn chain(&self) -> Chain {
        Chain {
            bounces: self.jumps,
            spawn: Spawn {
                object: CHAIN.into(),
                at_enemy: true,
                scale: Some([self.size; 2]),
                tick: CHAIN_TICK,
                procs: self.marks.then(|| self.mark(false)).into_iter().collect(),
                ..Spawn::default()
            },
            snaps: true,
            carrier_hits: false,
        }
    }

    /// Penetration Volley's explosion of the kunai's size on the enemy it hits.
    fn mark(&self, pulses: bool) -> Proc {
        let explosion = Spawn {
            object: EXPLOSION.into(),
            at_enemy: true,
            scale: Some([self.size; 2]),
            ..explosion()
        };
        Proc {
            chance: 1.,
            spawn: if pulses { pulse(explosion) } else { explosion },
            pull: None,
            once: false,
        }
    }
}

/// The explosion Destroy_0 leaves, as the skill's motion has it.
fn explosion() -> Spawn {
    let kunai = crate::skill_sim::skill(SKILL).and_then(|fx| fx.spawn.first());
    let mut ends = kunai.into_iter().flat_map(|kunai| kunai.on_end.iter());
    ends.find(|end| end.object == EXPLOSION)
        .cloned()
        .unwrap_or_default()
}

/// `explosion` with its one pulse, a second explosion where it stands 0.15 s on.
pub(super) fn pulse(explosion: Spawn) -> Spawn {
    Spawn {
        trail: Some(Box::new(Trail {
            every: ONCE,
            first: PULSE - 1,
            gap: 0.,
            spawn: explosion.clone(),
            next: None,
        })),
        ..explosion
    }
}

#[cfg(test)]
#[path = "explosive_kunai_parity_tests.rs"]
mod parity;
