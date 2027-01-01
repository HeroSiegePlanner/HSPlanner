//! Necromancer's Raise Skeleton Mage: TalentsNecromancer case 122 raises a
//! Summon_Skeleton_Mage_obj on a corpse, drawn 48 px past the dummy. SummonAttackScript
//! (L0xd7-L0xe8) fires burstShot salvos, a second one at burstShotChance (1 + Reflection's 3r %),
//! of multiShot (1 + Dark Bolts' r) projectiles at attackDirection + 8i − 4(multiShot − 1), each
//! made 8 px out along its heading; the mage's Alarm_0 (L0x44-L0x45) cuts their damage to 0.25
//! when multiShot > 1. A projectile's first hit (ProjectileCollision07Necromancer) makes Cursed
//! Blast's nova (damage × 0.4r) and Chaining Scorn's 8-jump chain (damage × (1 + 0.3r)) on the
//! enemy. Unholy Lightning swaps the bolt for a beam held 8 px out, lerped 0.185 a frame to full
//! width, then thinned 0.1 a frame; its Alarm_1 at 0.75 s clears its hit list once. Summon
//! Archmage draws the mage 2.25 big.
//! One mage attacks once; the other mages and missed bolts' Destroy chains are left out.
use super::bone_spear::{every_hit, nova};
use crate::skill_chain::chain_end;
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const REFLECTION: &str = "reflection";
const DARK_BOLTS: &str = "dark_bolts";
const CURSED_BLAST: &str = "cursed_blast";
const CHAINING_SCORN: &str = "chaining_scorn";
const ARCHMAGE: &str = "summon_archmage";
const UNHOLY_LIGHTNING: &str = "unholy_lightning";
const PERCENT: f32 = 0.01;
/// Casts replayed, so a second salvo shows now and then.
pub(super) const CASTS: u64 = 8;
const MAGE: &str = "Summon_Skeleton_Mage_obj";
pub(super) const BOLT: &str = "Necromancer_Summon_Skeleton_Mage_Projectile_obj";
pub(super) const BEAM: &str = "Necromancer_Unholy_Lightning_obj";
const BLAST: &str = "Necromancer_Cursed_Blast_obj";
const SCORN: &str = "Necromancer_Chaining_Scorn_obj";
/// burstShotChance without Reflection.
const BURST: f32 = 0.01;
const SPREAD: f32 = 8.;
const OUT: f32 = 8.;
const SPLIT_SHARE: f32 = 0.25;
/// Chain_Lightning_Parent_obj's max_bounces; its Alarm_0 takes the first target at age 1.
const SCORN_BOUNCES: u32 = 8;
const SCORN_ACTIVE: u32 = 1;
const SCORN_TICK: f32 = 1.;
const ARCHMAGE_SIZE: f32 = 2.25;
/// Create_0 image scale 0.05 wide (its 1.85 height lerped down to 1 is left at 1); Step_0 thins
/// it once its width reaches 1, 57 frames on, and ends it 10 frames later.
const BEAM_SCALE: [f32; 2] = [0.05, 1.];
const BEAM_LERP: f32 = 0.185;
const BEAM_LIFE: u32 = 55;
const BEAM_FADE: u32 = 10;
const BEAM_THIN: f32 = 0.1;
const BEAM_TICK: f32 = 45.;
/// The mage stays while its beam does: made at frame 27, gone 67 frames on.
const HOLDING_LIFE: u32 = 94;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    rolled(spawns, tree, dice.roll(burst_chance(tree)))
}

/// burstShotChance: 1 % and Reflection's 3r %, 0 to 1.
fn burst_chance(tree: &Tree) -> f32 {
    let reflection = tree.proc(REFLECTION, "of_total_damage");
    BURST + reflection.map_or(0., |(chance, _)| chance)
}

/// One attack, with a second salvo or not as `burst` says.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, burst: bool) -> Vec<Spawn> {
    let salvos = if burst { 2 } else { 1 };
    let made = spawns.iter().flat_map(|spawn| match spawn.object.as_str() {
        MAGE => vec![raised(spawn, tree)],
        BOLT => (0..salvos).flat_map(|_| salvo(spawn, tree)).collect(),
        _ => vec![spawn.clone()],
    });
    made.collect()
}

fn raised(mage: &Spawn, tree: &Tree) -> Spawn {
    let archmage = tree.learned(ARCHMAGE).then_some([ARCHMAGE_SIZE; 2]);
    let holding = tree.learned(UNHOLY_LIGHTNING).then_some(HOLDING_LIFE);
    Spawn {
        scale: archmage.or(mage.scale),
        life: holding.or(mage.life),
        ..mage.clone()
    }
}

/// multiShot projectiles fanned round the bolt's heading, each made 8 px out from the mage.
fn salvo(bolt: &Spawn, tree: &Tree) -> Vec<Spawn> {
    let count = 1 + tree.own(DARK_BOLTS, "projectile_count") as u32;
    let share = if count > 1 { SPLIT_SHARE } else { 1. };
    let made = if tree.learned(UNHOLY_LIGHTNING) {
        beam(bolt)
    } else {
        exploding(bolt, share)
    };
    let projectile = Spawn {
        share: unless_one(share),
        procs: procs(tree, share),
        ..made
    };
    let aim = bolt.heading.unwrap_or(0.);
    let (aim_sin, aim_cos) = aim.to_radians().sin_cos();
    let first = aim - SPREAD / 2. * (count - 1) as f32;
    (0..count)
        .map(|i| {
            let heading = first + SPREAD * i as f32;
            let (sin, cos) = heading.to_radians().sin_cos();
            let shift = [OUT * (cos - aim_cos), OUT * (aim_sin - sin)];
            let layout = (bolt.layout.iter()).map(|placed| Placement {
                frame: placed.frame,
                offset: [placed.offset[0] + shift[0], placed.offset[1] + shift[1]],
            });
            Spawn {
                heading: Some(heading),
                layout: layout.collect(),
                ..projectile.clone()
            }
        })
        .collect()
}

/// The bolt, its explosion dealing the bolt's `share`.
fn exploding(bolt: &Spawn, share: f32) -> Spawn {
    let on_end = bolt.on_end.iter().map(|end| Spawn {
        share: unless_one(share),
        ..end.clone()
    });
    Spawn {
        on_end: on_end.collect(),
        ..bolt.clone()
    }
}

/// Unholy Lightning's beam in the bolt's place: held where it is made, with no explosion.
fn beam(bolt: &Spawn) -> Spawn {
    Spawn {
        object: BEAM.into(),
        speed: 0.,
        scale: Some(BEAM_SCALE),
        grow: Some(Grow {
            lerp: BEAM_LERP,
            max: Some(1.),
            x_only: true,
            fade_y: true,
            ..Grow::default()
        }),
        life: Some(BEAM_LIFE),
        fade: BEAM_FADE,
        shrink: BEAM_THIN,
        tick: BEAM_TICK,
        hops: None,
        on_end: Vec::new(),
        ..bolt.clone()
    }
}

/// Cursed Blast's nova and Chaining Scorn's chain on the enemy a projectile dealing `share` first
/// hits.
fn procs(tree: &Tree, share: f32) -> Vec<Proc> {
    let blast = tree.own(CURSED_BLAST, "of_total_damage") * PERCENT;
    let blasted = (blast > 0.).then(|| every_hit(nova(BLAST, blast * share)));
    let scorn = 1. + tree.own(CHAINING_SCORN, "arcane_skill_damage") * PERCENT;
    let scorned = tree
        .learned(CHAINING_SCORN)
        .then(|| every_hit(chain(scorn * share)));
    blasted.into_iter().chain(scorned).collect()
}

/// Chaining Scorn's chain on the enemy, dealing `share`.
fn chain(share: f32) -> Spawn {
    Spawn {
        object: SCORN.into(),
        at_enemy: true,
        tick: SCORN_TICK,
        active_from: Some(SCORN_ACTIVE),
        life: Some(chain_end(SCORN_BOUNCES, 0.) - 1),
        share: unless_one(share),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "raise_skeleton_mage_parity_tests.rs"]
mod parity;
