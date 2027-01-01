//! Marksman's Trickshot: talent case 38 (Sep 16 exe 0x146283cdb) arms an attack whose weapon arrow,
//! on its hit, runs hitboxCollisionTrickShot (0x143d55350): a Marksman_Trick_Shot_obj chain
//! (Chain_Lightning_Parent_obj, projTravel 1) with max_bounces = projEffect[1054] = 5 + Archery
//! Skills' 2 a rank, or 1 with Sniper's Touch; the arrow's [1054] is zeroed after, so one chain a
//! use. The chain carries the arrow's [1056], so its every hit, like the arrow's, runs PC03 case
//! 1056 (0x14517ed81): Splitting Trickshot's 1 + 2r Marksman_Turret_Arrow_obj, 360/n·i°, 8 px out
//! from the hitter, all on one singleHitPackId, so one of them hits.
//! The chain and Splitting Trickshot's arrows start on the enemy; the game makes them
//! where the arrow hit, short of its centre, which no hit tells apart.
//! Looping Shot's chain hits as the plain one does, 25 % of the hit a rank each; the
//! engine's row counts max_bounces of them (looping_shot note), a known gap.
//! Powershot's arrow pierces; on a lone dummy it ends at its hit all the same.
use super::{around, arrow, turret_arrow};
use crate::skill_chain::Chain;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::along;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "trickshot";
const ARCHERY: &str = "archery_skills";
const LOOPING: &str = "looping_shot";
const SNIPER: &str = "snipers_touch";
const SPLITTING: &str = "splitting_trickshot";
/// [1054] before Archery Skills' bounces (talent table p4).
const BOUNCES: f32 = 5.;
/// Sniper's Touch: the chain jumps once (talent table p11).
const SNIPER_BOUNCES: u32 = 1;
/// Looping Shot: each chain hit deals 25 % of the hit a rank (talent table p5).
const LOOPING_SHARE: f32 = 0.25;
const CHAIN: &str = "Marksman_Trick_Shot_obj";
/// The chain clears its single-hit list at every jump, as Orb of Frost's does.
const CHAIN_TICK: f32 = 1.;
/// PC03 case 1056 L0x11: Splitting Trickshot's arrows start 8 px out from the hitter.
const SPLIT_OUT: f32 = 8.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    vec![shot(tree, [fx.dummy, 0.])]
}

/// The arrow, the chain its hit leaves and Splitting Trickshot's arrows off both.
fn shot(tree: &Tree, dummy: [f32; 2]) -> Spawn {
    let share = tree
        .node(LOOPING)
        .map(|(_, rank)| LOOPING_SHARE * rank as f32);
    let chain = Spawn {
        object: CHAIN.into(),
        at_enemy: true,
        tick: CHAIN_TICK,
        share,
        procs: split(tree, dummy, share),
        ..Spawn::default()
    };
    let bounces = bounces(tree);
    Spawn {
        chain: Some(Box::new(Chain {
            bounces,
            spawn: chain,
            snaps: false,
            carrier_hits: false,
        })),
        procs: split(tree, dummy, None),
        ..arrow(0.)
    }
}

/// [1054]: the chain's jumps.
fn bounces(tree: &Tree) -> u32 {
    if tree.learned(SNIPER) {
        return SNIPER_BOUNCES;
    }
    (BOUNCES + tree.own(ARCHERY, "projectile_bounces")).round() as u32
}

/// Splitting Trickshot's arrows off one hit dealing `share`; the first, along the aim, hits.
fn split(tree: &Tree, dummy: [f32; 2], share: Option<f32>) -> Vec<Proc> {
    let n = tree.own(SPLITTING, "projectile_count") as u32;
    let arrow = |(i, heading): (usize, f32)| Proc {
        chance: 1.,
        spawn: Spawn {
            ability: i > 0,
            share,
            ..turret_arrow(along(dummy, heading, SPLIT_OUT), heading)
        },
        pull: None,
        once: false,
    };
    around(n).enumerate().map(arrow).collect()
}

#[cfg(test)]
#[path = "trickshot_parity_tests.rs"]
mod parity;
