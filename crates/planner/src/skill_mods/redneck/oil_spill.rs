//! Redneck's Oil Spill: a Redneck_Oil_Fly_obj lobbed onto the cursor leaves a puddle that oils and
//! slows but deals no damage.
//! It burns only when Moonshine Molotov's fire touches it (the skill's text), so a use of its own
//! lights nothing.
use crate::skill_mods::Tree;
use crate::skill_mods::retiarius_net::lobbed;
use crate::skill_sim::Spawn;

pub(super) fn apply(spawns: &[Spawn], _tree: &Tree) -> Vec<Spawn> {
    lobbed(spawns, "oil_spill", "Redneck_Oil_Fly_obj")
}

#[cfg(test)]
mod tests {
    use super::apply;
    use crate::skill_mods::Tree;
    use crate::skill_mods::parity_tests as parity;

    #[test]
    fn the_puddle_lands_on_the_dummy_without_hitting_it() {
        let tree = Tree {
            nodes: &[],
            mods: &parity::mods("oil_spill", &[]),
            cast: 0,
        };
        let base = &crate::skill_sim::skill("oil_spill")
            .expect("skill motion")
            .spawn;
        let timeline = parity::play("oil_spill", &apply(base, &tree), 1);
        assert!(timeline.hits.is_empty(), "{:?}", timeline.hits);
        assert!(
            timeline
                .frames
                .iter()
                .flatten()
                .any(|s| s.object.name == "Redneck_Oil_Ground_Big_obj")
        );
    }
}
