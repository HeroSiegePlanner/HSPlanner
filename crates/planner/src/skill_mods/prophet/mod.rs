//! Prophet's skills.
use super::Modelled;

mod carrion_worm;
mod leaping_charge;
mod maelstrom_of_frost;
mod summon_ent;
mod summon_ent_colossus;
mod summon_raven;
mod summon_spirit_of_the_forest;
mod thorned_branch;
mod thorned_roots;
mod wounding_paw;

pub(super) const CARRION_WORM_CASTS: u64 = carrion_worm::CASTS;
pub(super) const THORNED_BRANCH_CASTS: u64 = thorned_branch::CASTS;

pub(super) const MODELLED: &[Modelled] = &[
    ("carrion_worm", "prophet", carrion_worm::apply, &[]),
    ("leaping_charge", "prophet", leaping_charge::apply, &[]),
    (
        "maelstrom_of_frost",
        "prophet",
        maelstrom_of_frost::apply,
        &[],
    ),
    ("summon_ent", "prophet", summon_ent::apply, &[]),
    (
        "summon_ent_colossus",
        "prophet",
        summon_ent_colossus::apply,
        &[],
    ),
    ("summon_raven", "prophet", summon_raven::apply, &[]),
    (
        "summon_spirit_of_the_forest",
        "prophet",
        summon_spirit_of_the_forest::apply,
        &[],
    ),
    ("thorned_branch", "prophet", thorned_branch::apply, &[]),
    ("thorned_roots", "prophet", thorned_roots::apply, &[]),
    ("wounding_paw", "prophet", wounding_paw::apply, &[]),
];
