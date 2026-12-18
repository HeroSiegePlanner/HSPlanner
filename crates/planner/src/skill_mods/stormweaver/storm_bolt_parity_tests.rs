//! The engine's dummy hits held to the sim's as Storm Bolt's nodes play: Beaming Cast's speed,
//! Expanding Storm's size, Static Explosion's blast, the bolts of Tiny Storms and Quantity of
//! Power, the piercing of Pulsating Bolt and Bouncing Charge, and the hit effects of Unleash
//! Discharge, Storm Breeds Storm, Storm Claw and Magnetize.
use super::{Odds, cast};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::cell::RefCell;

const CLASS: &str = "stormweaver";
const SKILL: &str = "storm_bolt";
const BEAMING: &str = "beaming_cast";
const EXPANDING: &str = "expanding_storm";
const STATIC: &str = "static_explosion";
const TINY: &str = "tiny_storms";
const POWER: &str = "quantity_of_power";
const UNLEASH: &str = "unleash_discharge";
const BREEDS: &str = "storm_breeds_storm";
const PULSATING: &str = "pulsating_bolt";
const BOUNCING: &str = "bouncing_charge";
const CLAW: &str = "storm_claw";
const MAGNETIZE: &str = "magnetize";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 11] = [
    BEAMING, EXPANDING, STATIC, TINY, POWER, UNLEASH, BREEDS, PULSATING, BOUNCING, CLAW, MAGNETIZE,
];
const UNROLLED: [bool; 2] = [false, false];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the game's hits part from the engine's rows:
/// - Tiny Storms' and Quantity of Power's bolts land outside the engine's hits a use, which the
///   planner multiplies by expected_additional_projectiles. Quantity of Power's second bolt flies
///   on the aim and lands with its blast, the engine's own +0.08r. Tiny Storms' fan lands its +8°
///   bolt and the blast the sim ends it into, where a projType 1 bolt stops only once its origin
///   is inside the dummy (the card's H(n) lands 1 hit for the ±8° pair); its -8° and ±16° bolts
///   miss.
/// - Unleash Discharge rolls on the bolt's hit, on its explosion's, which inherits it unless the
///   bolt's roll zeroed it, and on each pulse's; the engine rolls it once a bolt.
/// - Storm Breeds Storm's cloud hits the dummy three times with its %; the engine keeps it as a
///   DoT.
/// - Pulsating Bolt's pulses reach the dummy once at rank 1, twice at rank 2 and three times from
///   rank 3 on; the engine counts 1, 1 and 2.5 hits in all.
/// - Magnetize hits only through its explosion 2 s on; the engine adds a hit of its own.
/// - A piercing bolt's explosion goes off far past the dummy, taking its rolls of Storm Claw and
///   the other effects with it.
/// - Beaming Cast, Expanding Storm and Static Explosion move where the bolt meets the dummy and
///   so where its effects' objects stand.
const GAPS: [Gap; 225] = [
    (&[(TINY, 1)], 2.1, 2.0),
    (&[(TINY, 2)], 2.2, 2.0),
    (&[(TINY, 3)], 2.3, 2.0),
    (&[(TINY, 4)], 2.4, 2.0),
    (&[(TINY, 5)], 3.0, 2.0),
    (&[(TINY, 6)], 3.8, 2.0),
    (&[(TINY, 7)], 4.1, 2.0),
    (&[(TINY, 8)], 4.4, 2.0),
    (&[(POWER, 1)], 2.08, 2.0),
    (&[(POWER, 2)], 2.16, 2.0),
    (&[(POWER, 3)], 2.24, 2.0),
    (&[(POWER, 4)], 2.32, 2.0),
    (&[(POWER, 5)], 2.4, 2.0),
    (&[(POWER, 6)], 2.48, 2.0),
    (&[(POWER, 7)], 2.56, 2.0),
    (&[(POWER, 8)], 2.64, 2.0),
    (&[(UNLEASH, 1)], 2.12, 2.06),
    (&[(UNLEASH, 2)], 2.24, 2.12),
    (&[(UNLEASH, 3)], 2.36, 2.18),
    (&[(UNLEASH, 4)], 2.48, 2.24),
    (&[(UNLEASH, 5)], 2.6, 2.3),
    (&[(UNLEASH, 6)], 2.72, 2.36),
    (&[(UNLEASH, 7)], 2.84, 2.42),
    (&[(UNLEASH, 8)], 2.96, 2.48),
    (&[(BREEDS, 1)], 2.072, 2.0),
    (&[(BREEDS, 2)], 2.288, 2.0),
    (&[(BREEDS, 3)], 2.648, 2.0),
    (&[(BREEDS, 4)], 3.152, 2.0),
    (&[(BREEDS, 5)], 3.8, 2.0),
    (&[(BREEDS, 6)], 4.592, 2.0),
    (&[(BREEDS, 7)], 5.528, 2.0),
    (&[(BREEDS, 8)], 6.608, 2.0),
    (&[(PULSATING, 1)], 2.0, 1.0),
    (&[(PULSATING, 2)], 3.0, 1.0),
    (&[(PULSATING, 3)], 4.0, 2.5),
    (&[(PULSATING, 4)], 4.0, 2.5),
    (&[(PULSATING, 5)], 4.0, 2.5),
    (&[(PULSATING, 6)], 4.0, 2.5),
    (&[(MAGNETIZE, 1)], 3.4, 4.8),
    (&[(MAGNETIZE, 2)], 3.8, 5.6),
    (&[(MAGNETIZE, 3)], 4.2, 6.4),
    (&[(MAGNETIZE, 4)], 4.6, 7.2),
    (&[(MAGNETIZE, 5)], 5.0, 8.0),
    (&[(MAGNETIZE, 6)], 5.4, 8.8),
    (&[(BEAMING, 1), (TINY, 1)], 2.1, 2.0),
    (&[(BEAMING, 1), (TINY, 8)], 4.4, 2.0),
    (&[(BEAMING, 8), (TINY, 1)], 2.1, 2.0),
    (&[(BEAMING, 8), (TINY, 8)], 4.4, 2.0),
    (&[(BEAMING, 1), (POWER, 1)], 2.08, 2.0),
    (&[(BEAMING, 1), (POWER, 8)], 2.64, 2.0),
    (&[(BEAMING, 8), (POWER, 1)], 2.08, 2.0),
    (&[(BEAMING, 8), (POWER, 8)], 2.64, 2.0),
    (&[(BEAMING, 1), (UNLEASH, 1)], 2.12, 2.06),
    (&[(BEAMING, 1), (UNLEASH, 8)], 2.96, 2.48),
    (&[(BEAMING, 8), (UNLEASH, 1)], 2.12, 2.06),
    (&[(BEAMING, 8), (UNLEASH, 8)], 2.96, 2.48),
    (&[(BEAMING, 1), (BREEDS, 1)], 2.072, 2.0),
    (&[(BEAMING, 1), (BREEDS, 8)], 6.608, 2.0),
    (&[(BEAMING, 8), (BREEDS, 1)], 2.072, 2.0),
    (&[(BEAMING, 8), (BREEDS, 8)], 6.608, 2.0),
    (&[(BEAMING, 1), (PULSATING, 1)], 2.0, 1.0),
    (&[(BEAMING, 1), (PULSATING, 6)], 4.0, 2.5),
    (&[(BEAMING, 8), (PULSATING, 1)], 2.0, 1.0),
    (&[(BEAMING, 8), (PULSATING, 6)], 2.0, 2.5),
    (&[(BEAMING, 1), (MAGNETIZE, 1)], 3.4, 4.8),
    (&[(BEAMING, 1), (MAGNETIZE, 6)], 5.4, 8.8),
    (&[(BEAMING, 8), (MAGNETIZE, 1)], 3.4, 4.8),
    (&[(BEAMING, 8), (MAGNETIZE, 6)], 5.4, 8.8),
    (&[(EXPANDING, 1), (TINY, 1)], 2.1, 2.0),
    (&[(EXPANDING, 1), (TINY, 8)], 5.2, 2.0),
    (&[(EXPANDING, 8), (TINY, 1)], 2.1, 2.0),
    (&[(EXPANDING, 8), (TINY, 8)], 5.2, 2.0),
    (&[(EXPANDING, 1), (POWER, 1)], 2.08, 2.0),
    (&[(EXPANDING, 1), (POWER, 8)], 2.64, 2.0),
    (&[(EXPANDING, 8), (POWER, 1)], 2.08, 2.0),
    (&[(EXPANDING, 8), (POWER, 8)], 2.64, 2.0),
    (&[(EXPANDING, 1), (UNLEASH, 1)], 2.12, 2.06),
    (&[(EXPANDING, 1), (UNLEASH, 8)], 2.96, 2.48),
    (&[(EXPANDING, 8), (UNLEASH, 1)], 2.12, 2.06),
    (&[(EXPANDING, 8), (UNLEASH, 8)], 2.96, 2.48),
    (&[(EXPANDING, 1), (BREEDS, 1)], 2.072, 2.0),
    (&[(EXPANDING, 1), (BREEDS, 8)], 6.608, 2.0),
    (&[(EXPANDING, 8), (BREEDS, 1)], 2.036, 2.0),
    (&[(EXPANDING, 8), (BREEDS, 8)], 4.304, 2.0),
    (&[(EXPANDING, 1), (PULSATING, 1)], 2.0, 1.0),
    (&[(EXPANDING, 1), (PULSATING, 6)], 4.0, 2.5),
    (&[(EXPANDING, 8), (PULSATING, 1)], 2.0, 1.0),
    (&[(EXPANDING, 8), (PULSATING, 6)], 4.0, 2.5),
    (&[(EXPANDING, 8), (CLAW, 6)], 17.36, 19.28),
    (&[(EXPANDING, 1), (MAGNETIZE, 1)], 3.4, 4.8),
    (&[(EXPANDING, 1), (MAGNETIZE, 6)], 5.4, 8.8),
    (&[(EXPANDING, 8), (MAGNETIZE, 1)], 2.0, 4.8),
    (&[(EXPANDING, 8), (MAGNETIZE, 6)], 5.4, 8.8),
    (&[(STATIC, 1), (TINY, 1)], 2.1, 2.0),
    (&[(STATIC, 1), (TINY, 8)], 4.4, 2.0),
    (&[(STATIC, 8), (TINY, 1)], 2.1, 2.0),
    (&[(STATIC, 8), (TINY, 8)], 4.4, 2.0),
    (&[(STATIC, 1), (POWER, 1)], 2.08, 2.0),
    (&[(STATIC, 1), (POWER, 8)], 2.64, 2.0),
    (&[(STATIC, 8), (POWER, 1)], 2.08, 2.0),
    (&[(STATIC, 8), (POWER, 8)], 2.64, 2.0),
    (&[(STATIC, 1), (UNLEASH, 1)], 2.12, 2.06),
    (&[(STATIC, 1), (UNLEASH, 8)], 2.96, 2.48),
    (&[(STATIC, 8), (UNLEASH, 1)], 2.12, 2.06),
    (&[(STATIC, 8), (UNLEASH, 8)], 2.96, 2.48),
    (&[(STATIC, 1), (BREEDS, 1)], 2.072, 2.0),
    (&[(STATIC, 1), (BREEDS, 8)], 6.608, 2.0),
    (&[(STATIC, 8), (BREEDS, 1)], 2.072, 2.0),
    (&[(STATIC, 8), (BREEDS, 8)], 6.608, 2.0),
    (&[(STATIC, 1), (PULSATING, 1)], 2.0, 1.0),
    (&[(STATIC, 1), (PULSATING, 6)], 4.0, 2.5),
    (&[(STATIC, 8), (PULSATING, 1)], 2.0, 1.0),
    (&[(STATIC, 8), (PULSATING, 6)], 4.0, 2.5),
    (&[(STATIC, 1), (MAGNETIZE, 1)], 3.4, 4.8),
    (&[(STATIC, 1), (MAGNETIZE, 6)], 5.4, 8.8),
    (&[(STATIC, 8), (MAGNETIZE, 1)], 3.4, 4.8),
    (&[(STATIC, 8), (MAGNETIZE, 6)], 5.4, 8.8),
    (&[(TINY, 1), (POWER, 1)], 2.176, 2.0),
    (&[(TINY, 1), (POWER, 8)], 2.708, 2.0),
    (&[(TINY, 8), (POWER, 1)], 4.448, 2.0),
    (&[(TINY, 8), (POWER, 8)], 4.784, 2.0),
    (&[(TINY, 1), (UNLEASH, 1)], 2.226, 2.06),
    (&[(TINY, 1), (UNLEASH, 8)], 3.108, 2.48),
    (&[(TINY, 8), (UNLEASH, 1)], 4.664, 2.06),
    (&[(TINY, 8), (UNLEASH, 8)], 6.512, 2.48),
    (&[(TINY, 1), (BREEDS, 1)], 2.1756, 2.0),
    (&[(TINY, 1), (BREEDS, 8)], 6.9384, 2.0),
    (&[(TINY, 8), (BREEDS, 1)], 4.5584, 2.0),
    (&[(TINY, 8), (BREEDS, 8)], 14.5376, 2.0),
    (&[(TINY, 1), (PULSATING, 1)], 2.1, 1.0),
    (&[(TINY, 1), (PULSATING, 6)], 4.2, 2.5),
    (&[(TINY, 8), (PULSATING, 1)], 6.4, 1.0),
    (&[(TINY, 8), (PULSATING, 6)], 14.8, 2.5),
    (&[(TINY, 1), (BOUNCING, 1)], 1.05, 1.0),
    (&[(TINY, 1), (BOUNCING, 6)], 1.05, 1.0),
    (&[(TINY, 8), (BOUNCING, 1)], 2.2, 1.0),
    (&[(TINY, 8), (BOUNCING, 6)], 2.2, 1.0),
    (&[(TINY, 1), (CLAW, 1)], 2.604, 2.48),
    (&[(TINY, 1), (CLAW, 6)], 20.244, 19.28),
    (&[(TINY, 8), (CLAW, 1)], 5.456, 2.48),
    (&[(TINY, 8), (CLAW, 6)], 42.416, 19.28),
    (&[(TINY, 1), (MAGNETIZE, 1)], 3.57, 4.8),
    (&[(TINY, 1), (MAGNETIZE, 6)], 5.67, 8.8),
    (&[(TINY, 8), (MAGNETIZE, 1)], 7.48, 4.8),
    (&[(TINY, 8), (MAGNETIZE, 6)], 11.88, 8.8),
    (&[(POWER, 1), (UNLEASH, 1)], 2.2048, 2.06),
    (&[(POWER, 1), (UNLEASH, 8)], 3.0784, 2.48),
    (&[(POWER, 8), (UNLEASH, 1)], 2.7984, 2.06),
    (&[(POWER, 8), (UNLEASH, 8)], 3.9072, 2.48),
    (&[(POWER, 1), (BREEDS, 1)], 2.1549, 2.0),
    (&[(POWER, 1), (BREEDS, 8)], 6.8723, 2.0),
    (&[(POWER, 8), (BREEDS, 1)], 2.735, 2.0),
    (&[(POWER, 8), (BREEDS, 8)], 8.7226, 2.0),
    (&[(POWER, 1), (PULSATING, 1)], 2.08, 1.0),
    (&[(POWER, 1), (PULSATING, 6)], 4.16, 2.5),
    (&[(POWER, 8), (PULSATING, 1)], 2.64, 1.0),
    (&[(POWER, 8), (PULSATING, 6)], 5.28, 2.5),
    (&[(POWER, 1), (BOUNCING, 1)], 1.04, 1.0),
    (&[(POWER, 1), (BOUNCING, 6)], 1.04, 1.0),
    (&[(POWER, 8), (BOUNCING, 1)], 1.32, 1.0),
    (&[(POWER, 8), (BOUNCING, 6)], 1.32, 1.0),
    (&[(POWER, 1), (CLAW, 1)], 2.5792, 2.48),
    (&[(POWER, 1), (CLAW, 6)], 20.0512, 19.28),
    (&[(POWER, 8), (CLAW, 1)], 3.2736, 2.48),
    (&[(POWER, 8), (CLAW, 6)], 25.4496, 19.28),
    (&[(POWER, 1), (MAGNETIZE, 1)], 3.536, 4.8),
    (&[(POWER, 1), (MAGNETIZE, 6)], 5.616, 8.8),
    (&[(POWER, 8), (MAGNETIZE, 1)], 4.488, 4.8),
    (&[(POWER, 8), (MAGNETIZE, 6)], 7.128, 8.8),
    (&[(UNLEASH, 1), (BREEDS, 1)], 2.192, 2.06),
    (&[(UNLEASH, 1), (BREEDS, 8)], 6.728, 2.06),
    (&[(UNLEASH, 8), (BREEDS, 1)], 3.032, 2.48),
    (&[(UNLEASH, 8), (BREEDS, 8)], 7.568, 2.48),
    (&[(UNLEASH, 1), (PULSATING, 1)], 2.12, 1.06),
    (&[(UNLEASH, 1), (PULSATING, 6)], 4.12, 2.56),
    (&[(UNLEASH, 8), (PULSATING, 1)], 2.96, 1.48),
    (&[(UNLEASH, 8), (PULSATING, 6)], 4.96, 2.98),
    (&[(UNLEASH, 1), (CLAW, 1)], 2.6, 2.54),
    (&[(UNLEASH, 1), (CLAW, 6)], 19.4, 19.34),
    (&[(UNLEASH, 8), (CLAW, 1)], 3.44, 2.96),
    (&[(UNLEASH, 8), (CLAW, 6)], 20.24, 19.76),
    (&[(UNLEASH, 1), (MAGNETIZE, 1)], 3.52, 4.86),
    (&[(UNLEASH, 1), (MAGNETIZE, 6)], 5.52, 8.86),
    (&[(UNLEASH, 8), (MAGNETIZE, 1)], 4.36, 5.28),
    (&[(UNLEASH, 8), (MAGNETIZE, 6)], 6.36, 9.28),
    (&[(BREEDS, 1), (PULSATING, 1)], 2.072, 1.0),
    (&[(BREEDS, 1), (PULSATING, 6)], 4.072, 2.5),
    (&[(BREEDS, 8), (PULSATING, 1)], 6.608, 1.0),
    (&[(BREEDS, 8), (PULSATING, 6)], 8.608, 2.5),
    (&[(BREEDS, 1), (BOUNCING, 1)], 1.036, 1.0),
    (&[(BREEDS, 1), (BOUNCING, 6)], 1.036, 1.0),
    (&[(BREEDS, 8), (BOUNCING, 1)], 3.304, 1.0),
    (&[(BREEDS, 8), (BOUNCING, 6)], 3.304, 1.0),
    (&[(BREEDS, 1), (CLAW, 1)], 2.552, 2.48),
    (&[(BREEDS, 1), (CLAW, 6)], 19.352, 19.28),
    (&[(BREEDS, 8), (CLAW, 1)], 7.088, 2.48),
    (&[(BREEDS, 8), (CLAW, 6)], 23.888, 19.28),
    (&[(BREEDS, 1), (MAGNETIZE, 1)], 3.472, 4.8),
    (&[(BREEDS, 1), (MAGNETIZE, 6)], 5.472, 8.8),
    (&[(BREEDS, 8), (MAGNETIZE, 1)], 8.008, 4.8),
    (&[(BREEDS, 8), (MAGNETIZE, 6)], 10.008, 8.8),
    (&[(PULSATING, 1), (BOUNCING, 1)], 2.0, 1.0),
    (&[(PULSATING, 1), (BOUNCING, 6)], 2.0, 1.0),
    (&[(PULSATING, 6), (BOUNCING, 1)], 4.0, 1.0),
    (&[(PULSATING, 6), (BOUNCING, 6)], 4.0, 1.0),
    (&[(PULSATING, 1), (CLAW, 1)], 2.48, 1.48),
    (&[(PULSATING, 1), (CLAW, 6)], 19.28, 18.28),
    (&[(PULSATING, 6), (CLAW, 1)], 4.72, 2.98),
    (&[(PULSATING, 6), (CLAW, 6)], 23.2, 19.78),
    (&[(PULSATING, 1), (MAGNETIZE, 1)], 3.4, 3.8),
    (&[(PULSATING, 1), (MAGNETIZE, 6)], 5.4, 7.8),
    (&[(PULSATING, 6), (MAGNETIZE, 1)], 5.4, 5.3),
    (&[(PULSATING, 6), (MAGNETIZE, 6)], 7.4, 9.3),
    (&[(BOUNCING, 1), (CLAW, 1)], 1.24, 1.48),
    (&[(BOUNCING, 1), (CLAW, 6)], 9.64, 18.28),
    (&[(BOUNCING, 6), (CLAW, 1)], 1.24, 1.48),
    (&[(BOUNCING, 6), (CLAW, 6)], 9.64, 18.28),
    (&[(BOUNCING, 1), (MAGNETIZE, 1)], 2.4, 3.8),
    (&[(BOUNCING, 1), (MAGNETIZE, 6)], 4.4, 7.8),
    (&[(BOUNCING, 6), (MAGNETIZE, 1)], 2.4, 3.8),
    (&[(BOUNCING, 6), (MAGNETIZE, 6)], 4.4, 7.8),
    (&[(CLAW, 1), (MAGNETIZE, 1)], 3.88, 5.28),
    (&[(CLAW, 1), (MAGNETIZE, 6)], 5.88, 9.28),
    (&[(CLAW, 6), (MAGNETIZE, 1)], 20.68, 22.08),
    (&[(CLAW, 6), (MAGNETIZE, 6)], 22.68, 26.08),
];

fn made(ranks: &[(&str, u32)], rolls: [bool; 2], odds: Odds) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, rolls, odds)
}

fn weighted(spawns: &[Spawn]) -> f32 {
    parity::weighted(&parity::play(SKILL, spawns, 1))
}

/// Damage-weighted hits of a cast whose rolls come up as given, each proc counted at its odds.
fn rolled(ranks: &[(&str, u32)], rolls: [bool; 2]) -> f32 {
    let seen = RefCell::new(Vec::new());
    let none = weighted(&made(ranks, rolls, &|node, chance| {
        seen.borrow_mut().push((node.to_string(), chance));
        0.
    }));
    let mut procs = seen.into_inner();
    procs.sort_by(|a, b| a.0.cmp(&b.0));
    procs.dedup_by(|a, b| a.0 == b.0);
    let forced = |node: &str| {
        let odds = |id: &str, _| f32::from(u8::from(id == node));
        weighted(&made(ranks, rolls, &odds))
    };
    let added = procs
        .iter()
        .map(|(node, chance)| chance * (forced(node) - none));
    none + added.sum::<f32>()
}

/// Damage-weighted hits of a use, over the four ways Tiny Storms and Quantity of Power roll.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let odds = |node: &str| {
        let own: Vec<_> = ranks
            .iter()
            .filter(|(id, _)| *id == node)
            .copied()
            .collect();
        parity::cast_odds(CLASS, SKILL, &own)
    };
    let (tiny, power) = (odds(TINY), odds(POWER));
    let at = |chance: f32, rolled: bool| if rolled { chance } else { 1. - chance };
    [UNROLLED, [true, false], [false, true], [true, true]]
        .into_iter()
        .map(|rolls| (at(tiny, rolls[0]) * at(power, rolls[1]), rolls))
        .filter(|&(weight, _)| weight > 0.)
        .map(|(weight, rolls)| weight * rolled(ranks, rolls))
        .sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn hits(ranks: &[(&str, u32)], rolls: [bool; 2], forced: &str) -> Vec<u32> {
    let spawns = made(ranks, rolls, &|id, _| f32::from(u8::from(id == forced)));
    parity::play(SKILL, &spawns, 1).hits
}

#[test]
fn the_bolt_and_its_blast_land() {
    let hits = hits(&[], UNROLLED, "");
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_second_bolt_flies_on_the_aim_and_more_fan_out() {
    assert_eq!(hits(&[(TINY, 1)], [true, false], "").len(), 4);
    // Five bolts at 0, 8, 16, -16 and -8 degrees: the mask, off its origin, lands only the +8.
    assert_eq!(hits(&[(TINY, 4)], [true, false], "").len(), 4);
    assert_eq!(hits(&[(TINY, 3), (POWER, 1)], [false, true], "").len(), 4);
}

#[test]
fn magnetizes_blast_lands_two_seconds_after_the_bolt() {
    let hits = hits(&[(MAGNETIZE, 1)], UNROLLED, MAGNETIZE);
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!(hits[2] >= 120, "{hits:?}");
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for &a in &SHAPING {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
