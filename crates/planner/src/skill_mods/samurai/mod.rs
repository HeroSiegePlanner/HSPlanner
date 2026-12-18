//! Samurai's skills.
use super::Modelled;

mod battle_glance;
mod blade_barrier;
mod empires_slash;
mod exploding_bolas;
mod explosive_kunai;
mod omnislash;
mod quickslash;
mod shadow_step;
mod shuriken_throw;
mod smoke_bomb;

pub(super) use shuriken_throw::casts as shuriken_throw_casts;

pub(super) const MODELLED: &[Modelled] = &[
    ("battle_glance", "samurai", battle_glance::apply, &[]),
    ("blade_barrier", "samurai", blade_barrier::apply, &[]),
    ("empires_slash", "samurai", empires_slash::apply, &[]),
    ("exploding_bolas", "samurai", exploding_bolas::apply, &[]),
    ("explosive_kunai", "samurai", explosive_kunai::apply, &[]),
    ("omnislash", "samurai", omnislash::apply, &[]),
    ("quickslash", "samurai", quickslash::apply, &[]),
    ("shadow_step", "samurai", shadow_step::apply, &[]),
    ("shuriken_throw", "samurai", shuriken_throw::apply, &[]),
    ("smoke_bomb", "samurai", smoke_bomb::apply, &[]),
];
