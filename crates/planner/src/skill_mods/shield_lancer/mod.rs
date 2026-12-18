//! Shield Lancer's skills.
use super::Modelled;

mod battle_charge;
mod crushing_lance;
mod glorious_strike;
mod lance_thrust;
mod shield_slam;

pub(super) use crushing_lance::CASTS as CRUSHING_LANCE_CASTS;
pub(super) use crushing_lance::node as seismic_node;
pub(super) use lance_thrust::CASTS as LANCE_THRUST_CASTS;

pub(super) const MODELLED: &[Modelled] = &[
    ("lance_thrust", "shield_lancer", lance_thrust::apply, &[]),
    (
        "crushing_lance",
        "shield_lancer",
        crushing_lance::apply,
        &[],
    ),
    (
        "glorious_strike",
        "shield_lancer",
        glorious_strike::apply,
        &[],
    ),
    ("shield_slam", "shield_lancer", shield_slam::apply, &[]),
    ("battle_charge", "shield_lancer", battle_charge::apply, &[]),
];
