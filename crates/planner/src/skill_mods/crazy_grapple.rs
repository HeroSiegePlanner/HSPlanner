//! Crazy Grapple: a spike ball lobbed onto the cursor that bursts where it lands, the player
//! leaping after it.
use super::Tree;
use super::retiarius_net::lobbed;
use crate::skill_sim::Spawn;

const SKILL: &str = "crazy_grapple";
const BALL: &str = "Marauder_Crazy_Grapple_obj";

// High RPM Reel's heavier ball (gravityPower 0.725 x (1 + 15r %), 0x146621aa0) lands
// and leaps sooner but keeps its hits; scale the ball's and the leap's fall by it if timing shows.
pub(super) fn apply(spawns: &[Spawn], _tree: &Tree) -> Vec<Spawn> {
    lobbed(spawns, SKILL, BALL)
}

#[cfg(test)]
#[path = "crazy_grapple_parity_tests.rs"]
mod parity;
