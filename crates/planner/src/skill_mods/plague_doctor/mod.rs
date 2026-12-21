//! Plague Doctor's skills.
use super::Modelled;

mod crematus;
mod jar_of_leeches;
mod miasma;
mod plague_master;
mod plague_of_rats;
mod randy_the_rancid_rat;
mod surgical_blood_letting;
mod toxic_flask;

pub(super) const CREMATUS_CASTS: u64 = crematus::CASTS;

/// Frames Crematus' Unstable Contamination channel is shown.
pub(super) fn crematus_held_frames(tree: &super::Tree) -> Option<u32> {
    crematus::held_frames(tree)
}

pub(super) const MODELLED: &[Modelled] = &[
    ("crematus", "plague_doctor", crematus::apply, &[]),
    (
        "jar_of_leeches",
        "plague_doctor",
        jar_of_leeches::apply,
        &[],
    ),
    ("miasma", "plague_doctor", miasma::apply, &[]),
    ("plague_master", "plague_doctor", plague_master::apply, &[]),
    (
        "plague_of_rats",
        "plague_doctor",
        plague_of_rats::apply,
        &[],
    ),
    (
        "randy_the_rancid_rat",
        "plague_doctor",
        randy_the_rancid_rat::apply,
        &[],
    ),
    (
        "surgical_blood_letting",
        "plague_doctor",
        surgical_blood_letting::apply,
        &[],
    ),
    ("toxic_flask", "plague_doctor", toxic_flask::apply, &[]),
];
