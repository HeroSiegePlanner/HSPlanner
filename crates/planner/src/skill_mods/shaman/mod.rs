//! Shaman's skills.
use super::Modelled;

mod chaos_totem;
mod earth_bind;
mod earth_totem;
mod fire_totem;
mod fissures;
mod meteor_storm;
mod rock_fragments;
mod spirit_wolves;
mod storm_totem;
mod tectonic_boulder;
mod tornado;
mod twisters;

pub(super) use rock_fragments::casts as rock_fragments_casts;
pub(super) use storm_totem::shockwave as storm_shockwave;

pub(super) const MODELLED: &[Modelled] = &[
    ("tectonic_boulder", "shaman", tectonic_boulder::apply, &[]),
    ("twisters", "shaman", twisters::apply, &[]),
    ("rock_fragments", "shaman", rock_fragments::apply, &[]),
    ("earth_bind", "shaman", earth_bind::apply, &[]),
    ("meteor_storm", "shaman", meteor_storm::apply, &[]),
    ("tornado", "shaman", tornado::apply, &[]),
    ("fissures", "shaman", fissures::apply, &[]),
    ("earth_totem", "shaman", earth_totem::apply, &[]),
    ("storm_totem", "shaman", storm_totem::apply, &[]),
    ("fire_totem", "shaman", fire_totem::apply, &[]),
    ("chaos_totem", "shaman", chaos_totem::apply, &[]),
    ("spirit_wolves", "shaman", spirit_wolves::apply, &[]),
];
