//! Redneck's skills.
use super::Modelled;

mod chainsaw_massacre;
mod chainsaw_slash;
mod moonshine_molotov;
mod oil_spill;
mod pickup_raid;
mod pipe_bombs;
mod rogue_chainsaw;
mod tire_fire;
mod tree_trunk_triumph;

pub(super) const CHAINSAW_SLASH_CASTS: u64 = chainsaw_slash::CASTS;
pub(super) const MOONSHINE_MOLOTOV_CASTS: u64 = moonshine_molotov::CASTS;
pub(super) const ROGUE_CHAINSAW_CASTS: u64 = rogue_chainsaw::CASTS;
pub(super) const TREE_TRUNK_TRIUMPH_CASTS: u64 = tree_trunk_triumph::CASTS;

pub(super) const MODELLED: &[Modelled] = &[
    (
        "chainsaw_massacre",
        "redneck",
        chainsaw_massacre::apply,
        &[],
    ),
    ("chainsaw_slash", "redneck", chainsaw_slash::apply, &[]),
    (
        "moonshine_molotov",
        "redneck",
        moonshine_molotov::apply,
        &[],
    ),
    ("oil_spill", "redneck", oil_spill::apply, &[]),
    ("pickup_raid", "redneck", pickup_raid::apply, &[]),
    ("pipe_bombs", "redneck", pipe_bombs::apply, &[]),
    ("rogue_chainsaw", "redneck", rogue_chainsaw::apply, &[]),
    ("tire_fire", "redneck", tire_fire::apply, &[]),
    (
        "tree_trunk_triumph",
        "redneck",
        tree_trunk_triumph::apply,
        &[],
    ),
];
