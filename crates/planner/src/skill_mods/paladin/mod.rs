//! Paladin's skills.
use super::Modelled;

mod ball_lightning;
mod divine_storm;
mod fist_of_the_heavens;
mod holy_bolt;
mod holy_hammer;
mod holy_nova;
mod lightning_fury;
mod vengeance;

pub(super) const BALL_LIGHTNING_CASTS: u64 = ball_lightning::CASTS;
pub(super) const DIVINE_STORM_CASTS: u64 = divine_storm::CASTS;
pub(super) const HOLY_BOLT_CASTS: u64 = holy_bolt::CASTS;
pub(super) const HOLY_HAMMER_CASTS: u64 = holy_hammer::CASTS;
pub(super) const LIGHTNING_FURY_CASTS: u64 = lightning_fury::CASTS;
pub(super) const VENGEANCE_CASTS: u64 = vengeance::CASTS;

pub(super) const MODELLED: &[Modelled] = &[
    ("holy_bolt", "paladin", holy_bolt::apply, &[]),
    (
        "fist_of_the_heavens",
        "paladin",
        fist_of_the_heavens::apply,
        &[],
    ),
    ("holy_nova", "paladin", holy_nova::apply, &[]),
    ("holy_hammer", "paladin", holy_hammer::apply, &[]),
    ("divine_storm", "paladin", divine_storm::apply, &[]),
    ("ball_lightning", "paladin", ball_lightning::apply, &[]),
    ("vengeance", "paladin", vengeance::apply, &[]),
    ("lightning_fury", "paladin", lightning_fury::apply, &[]),
];
