//! Stormweaver's skills.
use super::Modelled;

mod apocalyptic_thunder;
mod charged_bolts;
mod lightning_surge;
mod storm_bolt;
mod storm_cloud;

pub(super) const APOCALYPTIC_THUNDER_CASTS: u64 = apocalyptic_thunder::CASTS;
pub(super) use charged_bolts::casts as charged_bolts_casts;
pub(super) use storm_bolt::casts as storm_bolt_casts;
pub(super) use storm_cloud::casts as storm_cloud_casts;

pub(super) const MODELLED: &[Modelled] = &[
    ("charged_bolts", "stormweaver", charged_bolts::apply, &[]),
    (
        "lightning_surge",
        "stormweaver",
        lightning_surge::apply,
        &[],
    ),
    ("storm_cloud", "stormweaver", storm_cloud::apply, &[]),
    (
        "apocalyptic_thunder",
        "stormweaver",
        apocalyptic_thunder::apply,
        &[],
    ),
    ("storm_bolt", "stormweaver", storm_bolt::apply, &[]),
];
