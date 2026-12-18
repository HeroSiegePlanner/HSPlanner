//! White Mage's skills.
use super::Modelled;

mod black_mass;
mod burst_of_light;
mod chain_of_holy_lightning;
mod heavenly_fire;
mod mana_orb;
mod restless_spirits;
mod shadow_bolt;
mod soul_spurn;

pub(super) const MODELLED: &[Modelled] = &[
    ("shadow_bolt", "white_mage", shadow_bolt::apply, &[]),
    ("soul_spurn", "white_mage", soul_spurn::apply, &[]),
    (
        "restless_spirits",
        "white_mage",
        restless_spirits::apply,
        &[],
    ),
    ("black_mass", "white_mage", black_mass::apply, &[]),
    ("heavenly_fire", "white_mage", heavenly_fire::apply, &[]),
    ("burst_of_light", "white_mage", burst_of_light::apply, &[]),
    (
        "chain_of_holy_lightning",
        "white_mage",
        chain_of_holy_lightning::apply,
        &[],
    ),
    ("mana_orb", "white_mage", mana_orb::apply, &[]),
];
