//! Necromancer's Raise Skeleton: TalentsNecromancer case 120 raises a Summon_Skeleton_Warrior_obj
//! on a corpse. SummonAttackScript makes it strike every 1.1 s: a Hitbox_Summon_obj 8 px toward
//! its target with Hitbox_Minion_Melee_spr once its attack reaches attack_frame 5. Winds of the
//! Dead rolls 6r % a strike (L0x156-L0x168): damageMultiplier + 32.5r %, the hitbox
//! Aura_Hitbox_spr at scale 1 + 30r %, and a Whirlwind_Effect_obj on the warrior that spins
//! 20° a frame, grows 0.125 a frame to that scale and shrinks 0.115 a frame after 1 s.
//! One warrior strikes once; the other warriors, Zombies' death blast and Last Stand's
//! shards are left out.
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::Spawn;

const WINDS: &str = "winds_of_the_dead";
const PERCENT: f32 = 0.01;
/// Casts replayed, so a whirlwind shows now and then.
pub(super) const CASTS: u64 = 8;
const WARRIOR: &str = "Summon_Skeleton_Warrior_obj";
pub(super) const STRIKE: &str = "Hitbox_Summon_obj";
pub(super) const WHIRL_STRIKE: &str = "Hitbox_Summon_obj:Winds";
const WHIRLWIND: &str = "Whirlwind_Effect_obj";
/// The warrior stays while its whirlwind spins (frame 27, 60 frames) and shrinks (12 frames).
const WHIRLING_LIFE: u32 = 98;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let chance = tree
        .proc(WINDS, "area_of_effect")
        .map_or(0., |(chance, _)| chance);
    rolled(spawns, tree, chance > 0. && dice.roll(chance))
}

/// A strike that whirls, or not, as `winds` says.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, winds: bool) -> Vec<Spawn> {
    let bonus = |effect| tree.proc(WINDS, effect).map_or(0., |(_, value)| value) * PERCENT;
    let scale = 1. + bonus("area_of_effect");
    let made = spawns
        .iter()
        .filter_map(|spawn| match spawn.object.as_str() {
            WHIRLWIND => winds.then(|| Spawn {
                grow: (spawn.grow).map(|grow| Grow {
                    max: Some(scale),
                    ..grow
                }),
                ..spawn.clone()
            }),
            STRIKE if winds => Some(Spawn {
                object: WHIRL_STRIKE.into(),
                scale: Some([scale; 2]),
                share: Some(1. + bonus("arcane_skill_damage")),
                ..spawn.clone()
            }),
            WARRIOR if winds => Some(Spawn {
                life: Some(WHIRLING_LIFE),
                ..spawn.clone()
            }),
            _ => Some(spawn.clone()),
        });
    made.collect()
}

#[cfg(test)]
#[path = "raise_skeleton_parity_tests.rs"]
mod parity;
