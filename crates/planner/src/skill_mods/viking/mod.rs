//! Viking's skills.
use super::Modelled;

mod berserk;
mod charge;
mod odins_fury;
mod seismic_slam;
mod shockwave;
mod throw;
mod whirlwind;
mod ymirs_champion;
mod zeal;

pub(super) const MODELLED: &[Modelled] = &[
    ("charge", "viking", charge::apply, &[]),
    ("throw", "viking", throw::apply, &[]),
    ("ymirs_champion", "viking", ymirs_champion::apply, &[]),
    ("whirlwind", "viking", whirlwind::apply, &[]),
    ("zeal", "viking", zeal::apply, &[]),
    ("berserk", "viking", berserk::apply, &[]),
    ("odins_fury", "viking", odins_fury::apply, &[]),
    ("seismic_slam", "viking", seismic_slam::apply, &[]),
    ("shockwave", "viking", shockwave::apply, &[]),
];
