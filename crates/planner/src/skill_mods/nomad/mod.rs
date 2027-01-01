//! Nomad's skills.
use super::Modelled;

mod blade_strike;
mod chainslice;
mod cloud_of_sand;
mod eye_of_ra;
mod flying_scimitar;
mod phantom_blade;
mod rupture;
mod sand_carver;
mod sand_gush;
mod sand_tremors;
mod sand_vortex;
mod scimitar_charge;

pub(super) use flying_scimitar::{FIRST_MOVE, spun, way_home};

pub(super) const BLADE_STRIKE_CASTS: u64 = blade_strike::CASTS;
pub(super) const CLOUD_OF_SAND_CASTS: u64 = cloud_of_sand::CASTS;
pub(super) const EYE_OF_RA_CASTS: u64 = eye_of_ra::CASTS;
pub(super) const FLYING_SCIMITAR_CASTS: u64 = flying_scimitar::CASTS;
pub(super) const PHANTOM_BLADE_CASTS: u64 = phantom_blade::CASTS;
pub(super) const SAND_CARVER_CASTS: u64 = sand_carver::CASTS;
pub(super) const SAND_GUSH_CASTS: u64 = sand_gush::CASTS;
pub(super) const SAND_TREMORS_CASTS: u64 = sand_tremors::CASTS;
pub(super) const SCIMITAR_CHARGE_CASTS: u64 = scimitar_charge::CASTS;

pub(super) const MODELLED: &[Modelled] = &[
    ("blade_strike", "nomad", blade_strike::apply, &[]),
    ("chainslice", "nomad", chainslice::apply, &[]),
    ("cloud_of_sand", "nomad", cloud_of_sand::apply, &[]),
    ("eye_of_ra", "nomad", eye_of_ra::apply, &[]),
    ("flying_scimitar", "nomad", flying_scimitar::apply, &[]),
    ("phantom_blade", "nomad", phantom_blade::apply, &[]),
    ("rupture", "nomad", rupture::apply, &[]),
    ("sand_carver", "nomad", sand_carver::apply, &[]),
    ("sand_gush", "nomad", sand_gush::apply, &[]),
    ("sand_tremors", "nomad", sand_tremors::apply, &[]),
    ("sand_vortex", "nomad", sand_vortex::apply, &[]),
    ("scimitar_charge", "nomad", scimitar_charge::apply, &[]),
];
