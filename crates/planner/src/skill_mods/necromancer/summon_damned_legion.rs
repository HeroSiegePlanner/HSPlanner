//! Necromancer's Summon Damned Legion: TalentsNecromancer case 125 summons a
//! Summon_Damned_Legion_obj at the cursor. SummonAttackScript makes it strike every 1.15 s: a
//! Hitbox_Summon_obj 8 px toward its target with Hitbox_Damned_Legion_spr once its attack reaches
//! attack_frame 5, and a second one 16 px further on Profane Zeal's burst shot (4r %). Each strike,
//! the burst's too, rolls Vile Shock (3r %): six Necromancer_Vile_Shock_obj, 60 px and 7 frames
//! apart from 24 px toward the target, each dealing damage × (1 + 0.35r). Crimson Aura pulses an invisible aura on the
//! legion 0.25 s after it appears, for a share of its life the engine leaves out. Damned
//! Sharpshooter shoots an exploding Necromancer_Damned_Bolt_obj instead, from 48 px. Abomination
//! strikes in the legion's place and, after one strike in 180 / 69, explodes 2 (1 + 0.33r) big.
//! One legion strikes once; the other legions, Catastrophic Legion's growth and the
//! abomination's own look (a sequence of body parts) are left out.
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_sim::{Placement, Spawn};

const PROFANE_ZEAL: &str = "profane_zeal";
const VILE_SHOCK: &str = "vile_shock";
const CRIMSON_AURA: &str = "crimson_aura";
const SHARPSHOOTER: &str = "damned_sharpshooter";
const ABOMINATION: &str = "abombination";
const PERCENT: f32 = 0.01;
/// Casts replayed, so a burst, a shock and an abomination's end show now and then.
pub(super) const CASTS: u64 = 8;
const LEGION: &str = "Summon_Damned_Legion_obj";
const ABOMINATION_LEGION: &str = "Summon_Damned_Legion_Abomination_obj";
pub(super) const STRIKE: &str = "Hitbox_Summon_obj";
const ABOMINATION_STRIKE: &str = "Hitbox_Summon_obj:Abomination";
pub(super) const SHOCK: &str = "Necromancer_Vile_Shock_obj";
pub(super) const AURA: &str = "Necromancer_Crimson_Aura_obj";
pub(super) const BOLT: &str = "Necromancer_Damned_Bolt_obj";
pub(super) const BLAST: &str = "Explosion_Item_obj:Abomination";
/// A burst shot's second strike or bolt is made 8 + 16 px out instead of 8.
const BURST_STEP: f32 = 16.;
/// The sharpshooter stands where the mage does, 48 px past the dummy instead of 40.
const SHARPSHOOTER_STEP: f32 = 8.;
const BLAST_SIZE: f32 = 2.;
/// The abomination lives 3 s and strikes every 69 frames, so one strike in 180 / 69 is its last.
const ABOMINATION_LIFE: f32 = 180.;
const COOLDOWN: f32 = 69.;

/// What one strike's rolls came up with.
#[derive(Clone, Copy, Default)]
pub(super) struct Rolls {
    pub burst: bool,
    pub shock: bool,
    /// The burst strike's own Vile Shock roll.
    pub second_shock: bool,
    /// The abomination's last strike, which its blast follows.
    pub last: bool,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut roll = |chance: f32| chance > 0. && dice.roll(chance);
    let shock = chance(tree, VILE_SHOCK, "physical_skill_damage");
    let rolls = Rolls {
        burst: roll(chance(tree, PROFANE_ZEAL, "of_total_damage")),
        shock: roll(shock),
        second_shock: roll(shock),
        last: roll(last_strike_chance(tree)),
    };
    rolled(spawns, tree, rolls)
}

fn chance(tree: &Tree, node: &str, effect: &str) -> f32 {
    tree.proc(node, effect).map_or(0., |(chance, _)| chance)
}

pub(super) fn last_strike_chance(tree: &Tree) -> f32 {
    if tree.learned(ABOMINATION) {
        COOLDOWN / ABOMINATION_LIFE
    } else {
        0.
    }
}

/// One strike, its rolls as `rolls` say.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, rolls: Rolls) -> Vec<Spawn> {
    let sharpshooter = tree.learned(SHARPSHOOTER);
    let abomination = tree.learned(ABOMINATION);
    let made = spawns.iter().flat_map(|spawn| match spawn.object.as_str() {
        LEGION if abomination => vec![renamed(spawn, ABOMINATION_LEGION)],
        STRIKE if sharpshooter => vec![],
        STRIKE if abomination => burst(&renamed(spawn, ABOMINATION_STRIKE), rolls.burst),
        STRIKE => burst(spawn, rolls.burst),
        BOLT if sharpshooter => burst(spawn, rolls.burst),
        SHOCK => vec![shocks(spawn, tree); shocks_rolled(rolls)],
        AURA if tree.learned(CRIMSON_AURA) => vec![spawn.clone()],
        BLAST if rolls.last => vec![blast(spawn, tree)],
        BOLT | AURA | BLAST => vec![],
        _ => vec![spawn.clone()],
    });
    let step = if sharpshooter { SHARPSHOOTER_STEP } else { 0. };
    made.map(|spawn| moved(&spawn, [step, 0.])).collect()
}

fn renamed(spawn: &Spawn, object: &str) -> Spawn {
    Spawn {
        object: object.into(),
        ..spawn.clone()
    }
}

fn moved(spawn: &Spawn, by: [f32; 2]) -> Spawn {
    let layout = spawn.layout.iter().map(|placed| Placement {
        frame: placed.frame,
        offset: [placed.offset[0] + by[0], placed.offset[1] + by[1]],
    });
    Spawn {
        layout: layout.collect(),
        ..spawn.clone()
    }
}

/// The strike or bolt, and on a burst shot a second one 16 px further along its heading.
fn burst(spawn: &Spawn, burst: bool) -> Vec<Spawn> {
    let (sin, cos) = spawn.heading.unwrap_or(0.).to_radians().sin_cos();
    let second = burst.then(|| moved(spawn, [BURST_STEP * cos, -BURST_STEP * sin]));
    std::iter::once(spawn.clone()).chain(second).collect()
}

fn shocks_rolled(rolls: Rolls) -> usize {
    usize::from(rolls.shock) + usize::from(rolls.burst && rolls.second_shock)
}

fn shocks(shock: &Spawn, tree: &Tree) -> Spawn {
    let bonus = tree.proc(VILE_SHOCK, "physical_skill_damage");
    let share = 1. + bonus.map_or(0., |(_, value)| value) * PERCENT;
    Spawn {
        share: Some(share),
        ..shock.clone()
    }
}

fn blast(blast: &Spawn, tree: &Tree) -> Spawn {
    let size = BLAST_SIZE * (1. + tree.own(ABOMINATION, "area_of_effect") * PERCENT);
    Spawn {
        scale: Some([size; 2]),
        ..blast.clone()
    }
}

#[cfg(test)]
#[path = "summon_damned_legion_parity_tests.rs"]
mod parity;
