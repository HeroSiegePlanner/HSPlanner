//! Cast requirements from TalentRequirement, distinct from equipment damage
//! bonuses. See ../weapon-requirements-evidence.md for the executable evidence.
use std::collections::HashMap;

use crate::calc::{
    data,
    subskill::subskill_key,
    types::{Inventory, SkillSpec, SkillWeaponRequirement},
};

pub fn unmet_requirement(
    skill: &SkillSpec,
    inventory: &Inventory,
    subskills: &HashMap<String, u32>,
    restrictions_removed: bool,
) -> Option<&'static str> {
    use SkillWeaponRequirement::*;
    if restrictions_removed || skill.weapon_requirement == None {
        return Option::None;
    }
    let kind = held(inventory, "weapon");
    let allocated = |id| {
        subskills
            .get(&subskill_key(&skill.id, id))
            .copied()
            .unwrap_or(0)
            > 0
    };
    if skill.class_id == "viking" {
        if skill.id == "berserk" && allocated("deadly_advantage") {
            return Option::None;
        }
        if skill.id == "zeal"
            && allocated("weapon_marksman")
            && matches!(kind, "Throwing" | "1-Handed Throwing Weapon")
        {
            return Option::None;
        }
    }
    // Shield Slam additionally rejects ranged main-hand weapons before the
    // common shield check. Counter and Shield Wall only require the shield.
    if skill.class_id == "shield_lancer" && skill.id == "shield_slam" && is_ranged(kind) {
        return Some("Requires a melee main-hand weapon and a shield");
    }
    unmet_weapon(skill.weapon_requirement, inventory)
}

pub fn unmet_weapon(
    requirement: SkillWeaponRequirement,
    inventory: &Inventory,
) -> Option<&'static str> {
    use SkillWeaponRequirement::*;
    let [weapon, offhand] = ["weapon", "offhand"].map(|slot| held(inventory, slot));
    let (met, reason) = match requirement {
        None => return Option::None,
        Melee => (!is_ranged(weapon), "Requires a melee main-hand weapon"),
        Ranged => (is_ranged(weapon), "Requires a ranged main-hand weapon"),
        Shield => (offhand == "Shield", "Requires a shield"),
        NoShield => (offhand != "Shield", "Requires no shield"),
        Chainsaw => (
            [weapon, offhand].contains(&"Chainsaw"),
            "Requires a chainsaw",
        ),
        Mace => ([weapon, offhand].contains(&"Mace"), "Requires a mace"),
        Sword => ([weapon, offhand].contains(&"Sword"), "Requires a sword"),
    };
    (!met).then_some(reason)
}

fn held<'a>(inventory: &Inventory, slot: &str) -> &'a str {
    (inventory.get(slot))
        .and_then(|item| data::get_item(&item.base_id))
        .map_or("", |item| item.base_type.as_str())
}

/// Unlike Enhanced Damage's weapon grouping, cast requirements include Wand.
fn is_ranged(kind: &str) -> bool {
    matches!(
        kind,
        "Wand" | "Bow" | "Gun" | "Rifle Gun" | "Flask" | "Throwing" | "1-Handed Throwing Weapon"
    )
}
