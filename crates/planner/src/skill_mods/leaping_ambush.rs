//! Amazon's Leaping Ambush: talent case 166 (Sep 16 exe 0x146494bfa) leaps to the cursor with
//! Charge_Controller_obj holding the subtree's values; skillsLeap's case 166 lands it (L0x2ec-
//! L0x321): an Amazon_Leaping_Ambush_obj 6 px under the player, Arc of Spears' ring of
//! Amazon_Spearnage_obj and, while Ground Stomper's [572] lasts, a hop in place to land again.
//! Each hit of the blast or a spear runs ProjectileCollision10 568 (Tribal Spearnage's raining
//! spear) and 570 (Envenomous Groundslam's envenom); what either makes holds the carrier's
//! effects but its own (InheritModifiers): two deep at most.
use super::demonspawn::{explosion, odds, rolled};
use super::jotunn::along;
use super::leap::Jump;
use super::{Tree, spearnage};
use crate::skill_effects::Proc;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "leaping_ambush";
const TRIBAL: &str = "tribal_spearnage";
const LANDING: &str = "landing_blast";
const GROUNDSLAM: &str = "envenomous_groundslam";
const ARC: &str = "arc_of_spears";
const STOMPER: &str = "ground_stomper";
const PERCENT: f32 = 0.01;
/// Case 166: the leap from pSt[40] + 16 px ([146]) with [144] 16 and [155] 0.5; skillsLeap
/// L0x317-L0x320 hops in place from 32 px with [144] 4 while [572] (Ground Stomper's r) lasts,
/// one fewer each landing.
pub(super) const LEAP: Jump = Jump {
    takeoff: 16.,
    rise: 64. + 16.,
    gravity: 0.35 + 0.5,
};
pub(super) const HOP: Jump = Jump {
    takeoff: 32.,
    rise: 64. + 4.,
    gravity: 0.35 + 0.5,
};
/// L0x2ec-L0x2f1: the blast at the player's (x, y + 6), maxScale [71] = 1 + Landing Blast's 20r %
/// + Ground Stomper's 33r % (case 166 L0x111-L0x147).
pub(super) const BLAST: &str = "Amazon_Leaping_Ambush_obj";
const BELOW: f32 = 6.;
/// Blast Create_0 and Step_0: from scale 0, 0.1 × maxScale more a Step; at maxScale its alpha
/// drops 0.2 a Step: 10 + 5 Steps, the sim's fade 2 frames past life 8.
const BLAST_GROW: f32 = 0.1;
const BLAST_LIFE: u32 = 8;
const BLAST_FADE: u32 = 5;
/// L0x301-L0x308: Arc of Spears' [571][1] spears 360/n apart, each 8 px out of the player heading
/// its way at its own deltaSpeed 7, dealing floor(damage × (1 + [571][0])).
const ARC_OUT: f32 = 8.;
const ARC_SPEED: f32 = 7.;
const FULL_TURN: f32 = 360.;
/// PC10 568, irandom(99) < [568][1]: an Amazon_Raining_Spear_obj on the enemy dealing
/// floor(damage × [568][0]); Create_0 drops it from 370 + irandom(200) px under 0.75 a Step².
pub(super) const RAINING: &str = "Amazon_Raining_Spear_obj";
const RAIN: Fall = Fall {
    height: 470.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.75,
};
/// Its Step_0 at yy <= 0: an unseen Explosion_Item_obj with Mask_Fire_spr, destroyTimer 0.05 s,
/// deadly from Alarm_11.
pub(super) const SPLASH: &str = "Explosion_Item_obj:Mask_Fire_spr";
const SPLASH_LIFE: u32 = 3;
/// PC10 570: an Amazon_Envenom_obj on the enemy dealing floor(damage × (1 + 35r %)); Alarm_1 at
/// age 1 plays Amazon_Envenom_Ground_spr's 9 frames at 30 fps, then Other_7 makes an
/// Explosion_Item_obj with Amazon_Envenom_Burst_spr, 1.75 × 2.5 big, gone with its 12 frames at
/// 40 fps.
pub(super) const ENVENOM: &str = "Amazon_Envenom_obj";
const ENVENOM_LIFE: u32 = 19;
pub(super) const BURST: &str = "Explosion_Item_obj:Amazon_Envenom_Burst_spr";
const BURST_SCALE: [f32; 2] = [1.75, 2.5];
const BURST_LIFE: u32 = 18;
/// What the controller hands the blast and the spears (L0x2f3-L0x2f9): both rolls.
const ALL: Held = Held {
    tribal: true,
    envenom: true,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, false)
}

/// The cast; `weighs` lays its procs out at their odds.
pub(super) fn cast(tree: &Tree, weighs: bool) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    Ambush::new(tree, [dummy, -TARGET_ABOVE], weighs).spawns()
}

/// Which collision effects a carrier still holds: Tribal Spearnage's [568], Envenomous
/// Groundslam's [570].
#[derive(Clone, Copy)]
struct Held {
    tribal: bool,
    envenom: bool,
}

struct Ambush<'a> {
    tree: &'a Tree<'a>,
    /// The cursor, where the leap and every hop land.
    at: [f32; 2],
    weighs: bool,
    /// The blast's maxScale with the size bonus.
    scale: f32,
}

impl<'a> Ambush<'a> {
    fn new(tree: &'a Tree<'a>, at: [f32; 2], weighs: bool) -> Self {
        let area = tree.own(LANDING, "area_of_effect") + tree.own(STOMPER, "area_of_effect");
        Self {
            tree,
            at,
            weighs,
            scale: 1. + area * PERCENT + tree.mods.size_bonus,
        }
    }

    /// The leap and Ground Stomper's hops, each landing the frame after it comes down.
    fn spawns(&self) -> Vec<Spawn> {
        let hops = self.tree.own(STOMPER, "wave_count").round().max(0.) as u32;
        let mut landed = LEAP.landing() + 1;
        let mut spawns = vec![LEAP.mover(1, [0.; 2], self.at)];
        spawns.extend(self.landing(landed));
        for _ in 0..hops {
            spawns.push(HOP.mover(landed + 1, self.at, self.at));
            landed += HOP.landing() + 1;
            spawns.extend(self.landing(landed));
        }
        spawns
    }

    /// What a landing on `frame` makes: the blast and Arc of Spears' ring.
    fn landing(&self, frame: u32) -> Vec<Spawn> {
        let count = self
            .tree
            .own(ARC, "secondary_projectile_count")
            .round()
            .max(0.) as u32;
        let share = 1. + self.tree.own(ARC, "secondary_damage_increased") * PERCENT;
        let spear = |i: u32| {
            let heading = FULL_TURN / count as f32 * i as f32;
            Spawn {
                frame,
                share: Some(share),
                procs: self.procs(share, ALL),
                ..spearnage::lobbed(along(self.at, heading, ARC_OUT), heading, ARC_SPEED)
            }
        };
        std::iter::once(self.blast(frame))
            .chain((0..count).map(spear))
            .collect()
    }

    fn blast(&self, frame: u32) -> Spawn {
        Spawn {
            object: BLAST.into(),
            layout: vec![Placement {
                frame,
                offset: [self.at[0], self.at[1] + BELOW],
            }],
            scale: Some([0.; 2]),
            grow: Some(Grow {
                step: BLAST_GROW,
                max: Some(self.scale),
                per_max: true,
                ..Grow::default()
            }),
            life: Some(BLAST_LIFE),
            fade: BLAST_FADE,
            procs: self.procs(1., ALL),
            ..Spawn::default()
        }
    }

    /// What a hit of a carrier dealing `share` and holding `held` makes, in collision order (568
    /// before 570).
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if held.tribal
            && let Some((chance, part)) = self.tree.proc(TRIBAL, "secondary_damage_percent")
        {
            let (chance, part) = odds(self.weighs, chance, share * part * PERCENT);
            let rest = Held {
                tribal: false,
                ..held
            };
            procs.push(rolled(chance, self.raining(part, rest)));
        }
        if held.envenom
            && let Some((chance, _)) = self.tree.proc(GROUNDSLAM, "")
        {
            let more = self.tree.own(GROUNDSLAM, "secondary_damage_increased") * PERCENT;
            let (chance, part) = odds(self.weighs, chance, share * (1. + more));
            let rest = Held {
                envenom: false,
                ..held
            };
            procs.push(rolled(chance, self.envenom(part, rest)));
        }
        procs
    }

    /// Tribal Spearnage's spear falling on the enemy, its landing dealing `share`.
    fn raining(&self, share: f32, held: Held) -> Spawn {
        let splash = Spawn {
            object: SPLASH.into(),
            life: Some(SPLASH_LIFE),
            share: Some(share),
            procs: self.procs(share, held),
            ..Spawn::default()
        };
        Spawn {
            object: RAINING.into(),
            at_enemy: true,
            ability: true,
            // The mean drop; its irandom(200) only moves the landing 4 Steps either way.
            fall: Some(RAIN),
            on_end: vec![splash],
            ..Spawn::default()
        }
    }

    /// Envenomous Groundslam's envenom on the enemy, its burst dealing `share`.
    fn envenom(&self, share: f32, held: Held) -> Spawn {
        envenom(share, self.procs(share, held))
    }
}

/// An Amazon_Envenom_obj on the enemy, its burst dealing `share` and rolling `procs` on its hit.
pub(super) fn envenom(share: f32, procs: Vec<Proc>) -> Spawn {
    let burst = Spawn {
        object: BURST.into(),
        scale: Some(BURST_SCALE),
        life: Some(BURST_LIFE),
        share: Some(share),
        procs,
        ..explosion(1.)
    };
    Spawn {
        object: ENVENOM.into(),
        at_enemy: true,
        ability: true,
        life: Some(ENVENOM_LIFE),
        on_end: vec![burst],
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "leaping_ambush_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "leaping_ambush_tests.rs"]
mod tests;
