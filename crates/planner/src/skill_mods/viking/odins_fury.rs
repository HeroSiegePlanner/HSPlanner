//! Viking's Odin's Fury: TalentsViking case 7 (Sep 16 exe 0x1461f0b90) bursts round the player,
//! 2 big, deadly for 0.25 s. The game draws the burst growing from 0.15 by 0.1 a frame while its
//! mask is full-size from the start; the preview draws it full-size.
//! Pulsing Echo sets its pulseAmount to r (L0x7a): 0.15 s after it is made a burst makes the next
//! where it stands, with one pulse fewer and its damage × (1 + 20r %) (Step_0 L0xa-L0x1c), so r
//! more bursts follow, the k-th dealing (1 + 0.2r)^k of the hit.
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

const ECHO: &str = "pulsing_echo";
const PULSE_EVERY: u32 = 9;
const PERCENT: f32 = 0.01;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let pulses = tree.own(ECHO, "projectile_count").round() as u32;
    let growth = 1. + tree.own(ECHO, "arcane_skill_damage") * PERCENT;
    spawns
        .iter()
        .flat_map(|burst| {
            (0..=pulses).map(move |k| Spawn {
                frame: burst.frame + PULSE_EVERY * k,
                share: Some(burst.share.unwrap_or(1.) * growth.powi(k as i32)),
                ..burst.clone()
            })
        })
        .collect()
}

#[cfg(test)]
#[path = "odins_fury_parity_tests.rs"]
mod parity;
