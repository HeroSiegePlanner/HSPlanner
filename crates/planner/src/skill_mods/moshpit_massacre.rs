//! Bard's Moshpit Massacre: Talents_23_Bard case 415 toggles a Bard_Moshpit_Massacre_obj on the
//! player, moshpitRadius 280 × (1 + MAKE IT BIGGER!!'s and Brutal Intimacy's area %). Its Alarm_0
//! rings it with three crowds of Bard_Moshpitter_obj, ReturnSummonAmount case 8 = 3 + Pit Crowd's
//! value each, ring k at 80 + k (R - 120) / 3 px; its Step_0 sends Pit_Fighter_Moshpit_obj that
//! punch through a Hitbox_Summon_obj, one large fighter with Pitfighting Colossus. Total Anarchy
//! keeps the fighters at the player and drops the pit.
//! One fighter at its standoff punches once; its walk, the other fighters, Beach Balls
//! and the pit's red disc are left out, and the crowd runs facing down.
use super::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_sim::Spawn;

pub(super) const ZONE: &str = "Bard_Moshpit_Massacre_obj";
pub(super) const CROWD: &str = "Bard_Moshpitter_obj";
pub(super) const FIGHTER: &str = "Pit_Fighter_Moshpit_obj";
pub(super) const COLOSSUS_LOOK: &str = "Pit_Fighter_Moshpit_obj:Large";
const PIT_CROWD: &str = "pit_crowd";
const COLOSSUS: &str = "pitfighting_colossus";
const ANARCHY: &str = "total_anarchy";
const PERCENT: f32 = 0.01;
/// L0x485: moshpitRadius.
const RADIUS: f32 = 280.;
/// Alarm_0: image_xscale = R / 56 × 2.
const RADIUS_PER_SCALE: f32 = 28.;
/// Alarm_0 L0xc: ring k of 3 at 80 + k (R - 120) / 3 px.
const RING_FROM: f32 = 80.;
const RING_INSET: f32 = 120.;
const RINGS: f32 = 3.;
const CROWD_BASE: f32 = 3.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let radius = RADIUS * (1. + tree.stat("area_of_effect") * PERCENT);
    let pit = !tree.learned(ANARCHY) && radius > 0.;
    let crowd = (CROWD_BASE + tree.own(PIT_CROWD, "summon_max_amount")) as u32;
    let mut ring = 0.;
    let made = spawns
        .iter()
        .filter_map(|spawn| match spawn.object.as_str() {
            ZONE => pit.then(|| Spawn {
                scale: Some([radius / RADIUS_PER_SCALE; 2]),
                ..spawn.clone()
            }),
            CROWD => {
                ring += 1.;
                let at = RING_FROM + ring * (radius - RING_INSET) / RINGS;
                let orbit = (spawn.orbit).map(|orbit| Orbit {
                    radius: at,
                    count: crowd,
                    ..orbit
                });
                pit.then(|| Spawn {
                    orbit,
                    ..spawn.clone()
                })
            }
            FIGHTER if tree.learned(COLOSSUS) => Some(Spawn {
                object: COLOSSUS_LOOK.into(),
                ..spawn.clone()
            }),
            _ => Some(spawn.clone()),
        });
    made.collect()
}

#[cfg(test)]
#[path = "moshpit_massacre_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "moshpit_massacre_tests.rs"]
mod tests;
