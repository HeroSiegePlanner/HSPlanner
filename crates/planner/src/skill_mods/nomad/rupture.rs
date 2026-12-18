//! Nomad's Rupture: TalentsNomad case 88 (Sep 16 exe, L0x576-L0x58b) only fills the player's
//! projEffect with the bleed ([22]) and swings the weapon (melee::strike): one hit.
use crate::skill_mods::{Tree, melee};
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "rupture";

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    vec![melee::strike(1. + tree.mods.size_bonus)]
}

#[cfg(test)]
mod tests {
    use super::{SKILL, apply};
    use crate::skill_mods::{Tree, parity_tests as parity};

    #[test]
    fn a_use_lands_the_swing_once_as_the_engine_counts() {
        let mods = parity::mods(SKILL, &[]);
        let tree = Tree {
            nodes: &[],
            mods: &mods,
            cast: 0,
        };
        let made = apply(&[], &tree);
        let (sim, engine) = (
            parity::expected(SKILL, &made),
            parity::engine_hits("nomad", SKILL, &[]),
        );
        assert!(
            (sim - 1.).abs() < 1e-3 && (engine - 1.).abs() < 1e-3,
            "sim {sim}, engine {engine}"
        );
    }
}
