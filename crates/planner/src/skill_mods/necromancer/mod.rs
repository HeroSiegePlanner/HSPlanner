//! Necromancer's skills.
use super::Modelled;

mod bone_shred;
mod bone_spear;
mod bone_spirit;
mod corpse_explosion;
mod meat_bomb;
mod poison_breath;
mod poison_nova;
mod raise_skeleton;
mod raise_skeleton_mage;
mod summon_damned_legion;
mod summon_vengeful_spirit;

pub(super) const BONE_SHRED_CASTS: u64 = bone_shred::CASTS;
pub(super) const MEAT_BOMB_CASTS: u64 = meat_bomb::CASTS;
pub(super) const CORPSE_EXPLOSION_CASTS: u64 = corpse_explosion::CASTS;
pub(super) const POISON_BREATH_CASTS: u64 = poison_breath::CASTS;
pub(super) const RAISE_SKELETON_CASTS: u64 = raise_skeleton::CASTS;
pub(super) const RAISE_SKELETON_MAGE_CASTS: u64 = raise_skeleton_mage::CASTS;
pub(super) const SUMMON_DAMNED_LEGION_CASTS: u64 = summon_damned_legion::CASTS;
pub(super) const SUMMON_VENGEFUL_SPIRIT_CASTS: u64 = summon_vengeful_spirit::CASTS;

pub(super) const MODELLED: &[Modelled] = &[
    ("bone_shred", "necromancer", bone_shred::apply, &[]),
    ("bone_spear", "necromancer", bone_spear::apply, &[]),
    ("bone_spirit", "necromancer", bone_spirit::apply, &[]),
    (
        "corpse_explosion",
        "necromancer",
        corpse_explosion::apply,
        &[],
    ),
    ("meat_bomb", "necromancer", meat_bomb::apply, &[]),
    ("poison_breath", "necromancer", poison_breath::apply, &[]),
    ("poison_nova", "necromancer", poison_nova::apply, &[]),
    ("raise_skeleton", "necromancer", raise_skeleton::apply, &[]),
    (
        "raise_skeleton_mage",
        "necromancer",
        raise_skeleton_mage::apply,
        &[],
    ),
    (
        "summon_damned_legion",
        "necromancer",
        summon_damned_legion::apply,
        &[],
    ),
    (
        "summon_vengeful_spirit",
        "necromancer",
        summon_vengeful_spirit::apply,
        &[],
    ),
];
