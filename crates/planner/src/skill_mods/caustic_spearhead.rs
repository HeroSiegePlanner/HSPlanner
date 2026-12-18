//! Amazon's Caustic Spearhead: talent case 165 (Sep 16 exe 0x1464913b3) arms an attack whose
//! attackClasses fires 1 + n volleys of one Projectile_Player_obj as Trigger Finger's, n = [117] =
//! 2 + Stocked Quiver's r + Caustic Rampage's r, [118] = 5° apart, 4° with the rampage. An arrow's
//! hit runs ProjectileCollision10 in its collision list's order: 5 stacks Venomous Touch's buff 69
//! on the enemy or, with Venomous Burst's [578], bursts an Amazon_Envenom_obj on finding ten; 573
//! rolls Arrow Wound's wound; 575 explodes when the use's one roll armed Erupting Spearheads; 576
//! rolls Caustic Arc's ring of spears, arrows only. What each makes holds the carrier's effects
//! but its own (InheritModifiers), and 573 and 575 are spent on the carrier once used.
//! [1039]-[1045] trail each arrow with Medusa_Poison_Gas_spr (LoadTrails), unseen here.
use super::demon_slayer::burst;
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::jotunn::along;
use super::trigger_finger::{volley_bullet, volley_heading};
use super::{Tree, leaping_ambush, spearnage};
use crate::hitbox;
use crate::skill_effects::{Dice, Proc, Stacks};
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "caustic_spearhead";
const QUIVER: &str = "stocked_quiver";
const RAPID: &str = "rapid_arrows";
const WOUND: &str = "arrow_wound";
const ERUPT: &str = "erupting_spearheads";
const ARC: &str = "caustic_arc";
const RAMPAGE: &str = "caustic_rampage";
const TOUCH: &str = "venomous_touch";
const BURST: &str = "venomous_burst";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// Case 165: n before the nodes, and [118] between volleys, the rampage's 4.
const VOLLEYS: u32 = 2;
const STEP: f32 = 5.;
const RAMPAGE_STEP: f32 = 4.;
/// A weapon arrow's 12 px a frame × (1 + [1085]), Rapid Arrows' 15 %/r.
const SPEED: f32 = 12.;
/// PC10 573 (0x1451f3ad3): irandom < [573][1] for an Amazon_Caustic_Spearhead_Wound_obj on the
/// enemy dealing floor(damage × [573][0]); its Create_0 ticks every 0.25 s until 2.5 s, 0.5 big.
const WOUND_OBJ: &str = "Amazon_Caustic_Spearhead_Wound_obj";
const WOUND_TICK: f32 = 15.;
const WOUND_LIFE: u32 = 150;
const WOUND_SCALE: f32 = 0.5;
/// PC10 575 (0x1451f46d1): a pulsing Explosion_Item_obj on the enemy, 1 + [575] big, dealing
/// floor(damage × [575]).
const ERUPTION: &str = "Explosion_Item_obj:Explosion_Pulse_spr";
/// PC10 576 (0x1451fcc81): n Amazon_Spearnage_obj 8 px out of the enemy, 360/n° apart from the
/// arrow's direction, at deltaSpeed 10, on one pack: the first to touch lands the ring's hit.
const ARC_RING: &str = "ProjectileCollision10Amazon_576";
const ARC_OUT: f32 = 8.;
const ARC_SPEED: f32 = 10.;
/// PC10 5: buff 69's stacks the burst waits for.
const STACKS: u32 = 10;
/// Casts replayed: a whole turn of the venom counter, Erupting Spearheads' roll at its odds.
pub(super) const CASTS: u64 = STACKS as u64 + 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, 0, stacks_before(tree))
}

/// The cast with `extra` item arrows, finding `from` venom stacks on the dummy; Erupting
/// Spearheads rolled on the cast's own dice.
pub(super) fn cast(tree: &Tree, extra: u32, from: u32) -> Vec<Spawn> {
    let armed = tree
        .proc(ERUPT, "")
        .filter(|(chance, _)| Dice::of_cast(tree.cast).roll(*chance));
    Attack::new(tree, extra, false, armed.map(|_| 1.), from).volleys()
}

/// The cast with every roll laid out at its odds.
#[cfg(test)]
pub(super) fn weighed(tree: &Tree, extra: u32, from: u32) -> Vec<Spawn> {
    let armed = tree.proc(ERUPT, "").map(|(chance, _)| chance);
    Attack::new(tree, extra, true, armed, from).volleys()
}

/// Venom stacks the turn's earlier casts left on the dummy, in cycles of ten and the burst.
fn stacks_before(tree: &Tree) -> u32 {
    if !stacking(tree) {
        return 0;
    }
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return 0;
    };
    let piled = (0..tree.cast).map(|n| {
        let earlier = Tree {
            nodes: tree.nodes,
            mods: tree.mods,
            cast: n,
        };
        let spawns = cast(&earlier, 0, 0);
        skill_sim::replay_use(fx, hitbox, &spawns, 1, n)
            .effects
            .stacks
    });
    piled.sum::<u32>() % (STACKS + 1)
}

/// Whether hits stack venom toward a burst: Venomous Touch's [5] and Venomous Burst's [578].
fn stacking(tree: &Tree) -> bool {
    tree.learned(TOUCH) && tree.learned(BURST)
}

/// Which collision effects a carrier still holds: the venom stack ([5]), Arrow Wound's [573] and
/// Erupting Spearheads' [575].
#[derive(Clone, Copy, Default)]
struct Held {
    venom: bool,
    wound: bool,
    erupt: bool,
}

/// One attack: its arrows and what their hits make.
struct Attack<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    weighs: bool,
    n: u32,
    step: f32,
    speed: f32,
    scale: f32,
    /// What an armed use's explosions deal of their carrier's hit, the roll's odds in when
    /// weighed; none unarmed.
    erupts: Option<f32>,
    blast: f32,
    from: u32,
}

impl<'a> Attack<'a> {
    fn new(tree: &'a Tree<'a>, extra: u32, weighs: bool, armed: Option<f32>, from: u32) -> Self {
        let erupt = |effect: &str| tree.proc(ERUPT, effect).map_or(0., |(_, value)| value);
        let nodes = tree.own(QUIVER, "projectile_count") + tree.own(RAMPAGE, "projectile_count");
        Self {
            tree,
            dummy: [skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy), 0.],
            weighs,
            n: VOLLEYS + extra + nodes.round().max(0.) as u32,
            step: if tree.learned(RAMPAGE) {
                RAMPAGE_STEP
            } else {
                STEP
            },
            speed: SPEED * (1. + tree.own(RAPID, "projectile_speed_pct") * PERCENT),
            scale: 1. + tree.mods.size_bonus,
            erupts: armed.map(|weight| weight * erupt("secondary_damage_increased") * PERCENT),
            blast: 1. + erupt("secondary_area_of_effect") * PERCENT,
            from,
        }
    }

    fn volleys(&self) -> Vec<Spawn> {
        let held = Held {
            venom: stacking(self.tree),
            wound: true,
            erupt: true,
        };
        let arrow = |k: u32| {
            let heading = volley_heading(k, self.n, self.step);
            let procs = self.procs(1., held).into_iter().chain(self.arc(heading));
            Spawn {
                scale: unless_one(self.scale).map(|scale| [scale; 2]),
                procs: procs.collect(),
                ..volley_bullet(k, self.n, self.step, self.speed)
            }
        };
        (0..=self.n).map(arrow).collect()
    }

    /// What a hit of a carrier dealing `share` and holding `held` makes, in collision order: the
    /// venom, the wound, then the explosion, which finds 573 spent.
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let venom = held.venom.then(|| {
            let rest = Held {
                venom: false,
                ..held
            };
            self.burst(share, rest)
        });
        let wound = held.wound.then(|| {
            let rest = Held {
                wound: false,
                ..held
            };
            self.wound(share, rest)
        });
        let erupt = held.erupt.then(|| {
            let rest = Held {
                venom: held.venom,
                ..Held::default()
            };
            self.eruption(share, rest)
        });
        let rolls = wound.flatten().into_iter().chain(erupt.flatten());
        venom.into_iter().chain(rolls).collect()
    }

    /// PC10 5: the hit that finds ten stacks bursts an envenom dealing the carrier's hit × (1 +
    /// ten Venomous Touch values) and clears them instead of stacking.
    /// A wound's burst holds its [575] only on its first tick; here on every one.
    fn burst(&self, share: f32, held: Held) -> Proc {
        let value = self.tree.own(TOUCH, "secondary_damage_increased") * PERCENT;
        let part = share * (1. + value * STACKS as f32);
        let envenom = leaping_ambush::envenom(part, self.procs(part, held));
        let stacks = Some(Stacks {
            max: STACKS,
            from: self.from,
        });
        rolled(1., Spawn { stacks, ..envenom })
    }

    /// Arrow Wound's wound, made when its roll comes up.
    fn wound(&self, share: f32, held: Held) -> Option<Proc> {
        let (chance, ratio) = self.tree.proc(WOUND, "secondary_damage_percent")?;
        let (chance, part) = odds(self.weighs, chance, share * ratio * PERCENT);
        let wound = Spawn {
            object: WOUND_OBJ.into(),
            at_enemy: true,
            scale: Some([WOUND_SCALE; 2]),
            tick: WOUND_TICK,
            life: Some(WOUND_LIFE),
            share: Some(part),
            procs: self.procs(part, held),
            ..Spawn::default()
        };
        Some(Proc {
            once: true,
            ..rolled(chance, wound)
        })
    }

    /// An armed carrier's explosion on its first hit.
    fn eruption(&self, share: f32, held: Held) -> Option<Proc> {
        let part = share * self.erupts?;
        let blast = Spawn {
            object: ERUPTION.into(),
            at_enemy: true,
            share: Some(part),
            procs: self.procs(part, held),
            ..explosion(self.blast)
        };
        Some(Proc {
            once: true,
            ..rolled(1., blast)
        })
    }

    /// Caustic Arc's ring round the enemy an arrow heading `heading` hits, each spear dealing the
    /// arrow's damage and holding only the venom (InheritModifiers skips 576, 258 and 574; 573
    /// and 575 are spent).
    fn arc(&self, heading: f32) -> Option<Proc> {
        let (chance, _) = self.tree.proc(ARC, "")?;
        let count = self.tree.own(ARC, "secondary_projectile_count").round() as u32;
        let (chance, share) = odds(self.weighs, chance, 1.);
        let held = Held {
            venom: stacking(self.tree),
            ..Held::default()
        };
        let spear = |i: u32| {
            let dir = heading + FULL_TURN / count as f32 * i as f32;
            Spawn {
                ability: i > 0,
                share: unless_one(share),
                procs: self.procs(share, held),
                ..spearnage::lobbed(along(self.dummy, dir, ARC_OUT), dir, ARC_SPEED)
            }
        };
        let ring = (0..count).map(spear).collect();
        (count > 0).then(|| rolled(chance, burst(ARC_RING, ring)))
    }
}

#[cfg(test)]
#[path = "caustic_spearhead_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "caustic_spearhead_tests.rs"]
mod tests;
