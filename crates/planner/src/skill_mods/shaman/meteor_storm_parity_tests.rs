//! The engine's dummy hits held to the game's as Meteor Storm's nodes play: every meteor's
//! irandom spot round its controller counted at its odds, its blast, its roll and each piece its
//! Destroy_0 may make checked against the dummy on every frame the sim moves them through.
use super::{Cast, FULL_TURN, METEOR, PER_DROP, PIECE_STEPS, PIECES, SHAPING, apply, piece};
use crate::hitbox::HitObject;
use crate::skill_effects::Dice;
use crate::skill_mods::{Tree, parity_tests as parity, pyro};
use crate::skill_sim::{DUMMY_RADIUS, Placement, Spawn, overlaps};
use std::collections::HashMap;
use std::num::NonZero;
use std::sync::{Arc, LazyLock, Mutex};
use std::thread;

const CLASS: &str = "shaman";
const SKILL: &str = "meteor_storm";
/// Where a traced object is made: far enough that it never meets the dummy.
const FAR: [f32; 2] = [0., -4000.];
/// Each of the five turns with each x a piece may be made with.
const SHAPES: usize = (PIECES * PIECE_STEPS) as usize;
/// Spot counts at one distance: the blast, each piece, the roll, its blast and its pieces.
const BLAST: usize = 0;
const PIECE_AT: usize = 1;
const ROLL: usize = PIECE_AT + SHAPES;
const END_BLAST: usize = ROLL + 1;
const END_PIECE_AT: usize = END_BLAST + 1;
const COUNTS: usize = END_PIECE_AT + SHAPES;
/// px past the widest reach a traced course is checked from, for the rounding of its steps.
const SLACK: f32 = 2.;
/// The engine's 20 × P(96) = 20 × 0.399 over the random spots.
const ENGINE_HITS: f32 = 7.98;
/// The blasts a base use is expected to land: 20 meteors at 0.389 each.
const BASE_HITS: f32 = 7.7768;
/// Meteors replayed whole to hold the traced courses to the sim.
const SAMPLES: u32 = 160;
/// Spots this close to the controller, where the samples are drawn, can reach the dummy.
const SAMPLE_REACH: u32 = 80;

/// Ranks, the sim's hits and the engine's. The sim counts every irandom spot of every meteor
/// against the blast's mask, 0.389 a meteor round the base controller 30 px over the dummy, where
/// the engine's rows take the card's P(R) for a round 44 px contact (0.399), so the radius nodes
/// and Storm of Comets' 40 meteors differ by a little. Extended Meteorshower's and Rain from
/// Hell's extra meteors (2 × ceil(A / 2) fall) reach the engine as duration, not meteors.
/// Concentrated Shattering's ranks 6 to 8 shrink the radius to 9, 5 and 20 px, where every meteor
/// or most of them land on the dummy, beside the engine's rank 5 row. Meteoric Fragmentation's
/// pieces fly 8 px out at 72 i°, each from its own roll, and reach the dummy less often than the
/// card's 1.37 a fragmented meteor. Back into Orbit's 4 + r controllers 130 px round the player
/// land 0.94 to 0.97 a controller where the engine counts 1.33. Astroheated Shower keeps dropping
/// round the player: the sim plays the drops one cast would make, every 13 frames, so a wider
/// radius, rolls and pieces reach the dummy where the engine's set_hits is 0, and the engine adds
/// the other nodes' rows to it. Where two nodes play together the engine adds their rows, where
/// the sim plays them on the same meteors.
type Gap = (&'static [(&'static str, u32)], f32, f32);

#[rustfmt::skip]
const GAPS: [Gap; 236] = [
    (&[("massive_stone", 1)], 6.7959, 6.94),
    (&[("massive_stone", 2)], 6.0348, 6.14),
    (&[("massive_stone", 3)], 5.3882, 5.5),
    (&[("massive_stone", 4)], 4.8984, 4.98),
    (&[("massive_stone", 5)], 4.4636, 4.56),
    (&[("massive_stone", 6)], 4.1221, 4.56),
    (&[("massive_stone", 7)], 3.8292, 4.56),
    (&[("massive_stone", 8)], 3.5583, 4.56),
    (&[("concentrated_shattering", 1)], 9.1994, 9.4),
    (&[("concentrated_shattering", 2)], 10.9019, 11.2),
    (&[("concentrated_shattering", 3)], 12.6379, 12.8),
    (&[("concentrated_shattering", 4)], 14.5493, 15.0),
    (&[("concentrated_shattering", 5)], 17.1812, 17.6),
    (&[("concentrated_shattering", 6)], 20.0, 17.6),
    (&[("concentrated_shattering", 7)], 20.0, 17.6),
    (&[("concentrated_shattering", 8)], 18.1586, 17.6),
    (&[("extended_meteorshower", 1)], 9.3322, 7.98),
    (&[("extended_meteorshower", 2)], 10.1098, 7.98),
    (&[("extended_meteorshower", 3)], 11.6652, 7.98),
    (&[("extended_meteorshower", 4)], 12.4429, 7.98),
    (&[("extended_meteorshower", 5)], 13.9982, 7.98),
    (&[("extended_meteorshower", 6)], 14.7759, 7.98),
    (&[("extended_meteorshower", 7)], 16.3313, 7.98),
    (&[("extended_meteorshower", 8)], 17.1089, 7.98),
    (&[("rain_from_hell", 1)], 10.8875, 7.98),
    (&[("rain_from_hell", 2)], 13.9982, 7.98),
    (&[("rain_from_hell", 3)], 17.1089, 7.98),
    (&[("rain_from_hell", 4)], 20.2197, 7.98),
    (&[("rain_from_hell", 5)], 23.3304, 7.98),
    (&[("rain_from_hell", 6)], 26.4411, 7.98),
    (&[("heat_seeking_storm", 1)], 8.7657, 8.5),
    (&[("heat_seeking_storm", 2)], 8.7646, 8.5),
    (&[("heat_seeking_storm", 3)], 8.7808, 8.5),
    (&[("heat_seeking_storm", 4)], 8.7832, 8.5),
    (&[("heat_seeking_storm", 5)], 8.7905, 8.5),
    (&[("heat_seeking_storm", 6)], 8.7809, 8.5),
    (&[("heat_seeking_storm", 7)], 8.796, 8.5),
    (&[("heat_seeking_storm", 8)], 8.8002, 8.5),
    (&[("meteoric_fragmentation", 1)], 8.2897, 8.75),
    (&[("meteoric_fragmentation", 2)], 8.8102, 9.53),
    (&[("meteoric_fragmentation", 3)], 9.3377, 10.3),
    (&[("meteoric_fragmentation", 4)], 9.8716, 11.08),
    (&[("meteoric_fragmentation", 5)], 10.4112, 11.85),
    (&[("meteoric_fragmentation", 6)], 10.9559, 12.63),
    (&[("meteoric_fragmentation", 7)], 11.5049, 13.4),
    (&[("meteoric_fragmentation", 8)], 12.0573, 14.18),
    (&[("rolling_meteorite", 1)], 7.6396, 7.86),
    (&[("rolling_meteorite", 2)], 7.5024, 7.73),
    (&[("rolling_meteorite", 3)], 7.3652, 7.61),
    (&[("rolling_meteorite", 4)], 7.2279, 7.49),
    (&[("rolling_meteorite", 5)], 7.0907, 7.37),
    (&[("rolling_meteorite", 6)], 6.9535, 7.24),
    (&[("rolling_meteorite", 7)], 6.8163, 7.12),
    (&[("rolling_meteorite", 8)], 6.6791, 7.0),
    (&[("storm_of_comets", 1)], 10.4048, 10.7),
    (&[("storm_of_comets", 2)], 7.8171, 7.9),
    (&[("storm_of_comets", 3)], 6.2602, 6.4),
    (&[("storm_of_comets", 4)], 5.2204, 5.3),
    (&[("storm_of_comets", 5)], 4.4768, 4.6),
    (&[("storm_of_comets", 6)], 3.9187, 4.0),
    (&[("back_into_orbit", 1)], 4.8303, 6.65),
    (&[("back_into_orbit", 2)], 5.7641, 7.98),
    (&[("back_into_orbit", 3)], 6.5171, 9.31),
    (&[("back_into_orbit", 4)], 7.5436, 10.64),
    (&[("back_into_orbit", 5)], 8.4899, 11.97),
    (&[("back_into_orbit", 6)], 9.3636, 13.3),
    (&[("massive_stone", 1), ("concentrated_shattering", 1)], 7.7768, 8.36),
    (&[("massive_stone", 1), ("concentrated_shattering", 8)], 20.0, 16.56),
    (&[("massive_stone", 8), ("concentrated_shattering", 1)], 3.8292, 5.98),
    (&[("massive_stone", 8), ("concentrated_shattering", 8)], 7.7768, 14.18),
    (&[("massive_stone", 1), ("extended_meteorshower", 1)], 8.1551, 6.94),
    (&[("massive_stone", 1), ("extended_meteorshower", 8)], 14.9511, 6.94),
    (&[("massive_stone", 8), ("extended_meteorshower", 1)], 4.2699, 4.56),
    (&[("massive_stone", 8), ("extended_meteorshower", 8)], 7.8282, 4.56),
    (&[("massive_stone", 1), ("rain_from_hell", 1)], 9.5143, 6.94),
    (&[("massive_stone", 1), ("rain_from_hell", 6)], 23.1062, 6.94),
    (&[("massive_stone", 8), ("rain_from_hell", 1)], 4.9816, 4.56),
    (&[("massive_stone", 8), ("rain_from_hell", 6)], 12.0981, 4.56),
    (&[("massive_stone", 1), ("heat_seeking_storm", 1)], 7.6601, 7.46),
    (&[("massive_stone", 1), ("heat_seeking_storm", 8)], 7.6903, 7.46),
    (&[("massive_stone", 8), ("heat_seeking_storm", 1)], 4.0107, 5.08),
    (&[("massive_stone", 8), ("heat_seeking_storm", 8)], 4.0265, 5.08),
    (&[("massive_stone", 1), ("meteoric_fragmentation", 1)], 7.2462, 7.71),
    (&[("massive_stone", 1), ("meteoric_fragmentation", 8)], 10.5794, 13.14),
    (&[("massive_stone", 8), ("meteoric_fragmentation", 1)], 3.7941, 5.33),
    (&[("massive_stone", 8), ("meteoric_fragmentation", 8)], 5.5475, 10.76),
    (&[("massive_stone", 1), ("rolling_meteorite", 1)], 6.676, 6.82),
    (&[("massive_stone", 1), ("rolling_meteorite", 8)], 5.8367, 5.96),
    (&[("massive_stone", 8), ("rolling_meteorite", 1)], 3.4955, 4.44),
    (&[("massive_stone", 8), ("rolling_meteorite", 8)], 3.056, 3.58),
    (&[("massive_stone", 8), ("astroheated_shower", 1)], 0.5762, 0.0),
    (&[("massive_stone", 8), ("astroheated_shower", 6)], 0.5762, 0.0),
    (&[("massive_stone", 1), ("storm_of_comets", 1)], 9.4887, 9.66),
    (&[("massive_stone", 1), ("storm_of_comets", 6)], 3.7812, 2.96),
    (&[("massive_stone", 8), ("storm_of_comets", 1)], 5.8027, 7.28),
    (&[("massive_stone", 8), ("storm_of_comets", 6)], 3.0174, 0.58),
    (&[("massive_stone", 1), ("back_into_orbit", 1)], 4.4958, 5.61),
    (&[("massive_stone", 1), ("back_into_orbit", 6)], 8.7699, 12.26),
    (&[("massive_stone", 8), ("back_into_orbit", 1)], 3.1489, 3.23),
    (&[("massive_stone", 8), ("back_into_orbit", 6)], 6.1606, 9.88),
    (&[("concentrated_shattering", 1), ("extended_meteorshower", 1)], 11.0393, 9.4),
    (&[("concentrated_shattering", 1), ("extended_meteorshower", 8)], 20.2386, 9.4),
    (&[("concentrated_shattering", 8), ("extended_meteorshower", 1)], 21.7903, 17.6),
    (&[("concentrated_shattering", 8), ("extended_meteorshower", 8)], 39.9488, 17.6),
    (&[("concentrated_shattering", 1), ("rain_from_hell", 1)], 12.8791, 9.4),
    (&[("concentrated_shattering", 1), ("rain_from_hell", 6)], 31.2779, 9.4),
    (&[("concentrated_shattering", 8), ("rain_from_hell", 1)], 25.422, 17.6),
    (&[("concentrated_shattering", 8), ("rain_from_hell", 6)], 61.7391, 17.6),
    (&[("concentrated_shattering", 1), ("heat_seeking_storm", 1)], 10.3692, 9.92),
    (&[("concentrated_shattering", 1), ("heat_seeking_storm", 8)], 10.41, 9.92),
    (&[("concentrated_shattering", 8), ("heat_seeking_storm", 1)], 19.708, 18.12),
    (&[("concentrated_shattering", 8), ("heat_seeking_storm", 8)], 19.7641, 18.12),
    (&[("concentrated_shattering", 1), ("meteoric_fragmentation", 1)], 9.792, 10.17),
    (&[("concentrated_shattering", 1), ("meteoric_fragmentation", 8)], 14.1094, 15.6),
    (&[("concentrated_shattering", 8), ("meteoric_fragmentation", 1)], 19.0288, 18.37),
    (&[("concentrated_shattering", 8), ("meteoric_fragmentation", 8)], 25.1025, 23.8),
    (&[("concentrated_shattering", 1), ("rolling_meteorite", 1)], 9.0371, 9.28),
    (&[("concentrated_shattering", 1), ("rolling_meteorite", 8)], 7.9009, 8.42),
    (&[("concentrated_shattering", 8), ("rolling_meteorite", 1)], 17.8177, 17.48),
    (&[("concentrated_shattering", 8), ("rolling_meteorite", 8)], 15.4315, 16.62),
    (&[("concentrated_shattering", 1), ("astroheated_shower", 1)], 0.0, 1.42),
    (&[("concentrated_shattering", 1), ("astroheated_shower", 6)], 0.0, 1.42),
    (&[("concentrated_shattering", 8), ("astroheated_shower", 1)], 0.0, 9.62),
    (&[("concentrated_shattering", 8), ("astroheated_shower", 6)], 0.0, 9.62),
    (&[("concentrated_shattering", 1), ("storm_of_comets", 1)], 11.6054, 12.12),
    (&[("concentrated_shattering", 1), ("storm_of_comets", 6)], 4.0776, 5.42),
    (&[("concentrated_shattering", 8), ("storm_of_comets", 1)], 32.6526, 20.32),
    (&[("concentrated_shattering", 8), ("storm_of_comets", 6)], 5.6085, 13.62),
    (&[("concentrated_shattering", 1), ("back_into_orbit", 1)], 5.2396, 8.07),
    (&[("concentrated_shattering", 1), ("back_into_orbit", 6)], 10.0734, 14.72),
    (&[("concentrated_shattering", 8), ("back_into_orbit", 1)], 6.8825, 16.27),
    (&[("concentrated_shattering", 8), ("back_into_orbit", 6)], 12.7305, 22.92),
    (&[("extended_meteorshower", 1), ("rain_from_hell", 1)], 12.4429, 7.98),
    (&[("extended_meteorshower", 1), ("rain_from_hell", 6)], 27.9965, 7.98),
    (&[("extended_meteorshower", 8), ("rain_from_hell", 1)], 20.2197, 7.98),
    (&[("extended_meteorshower", 8), ("rain_from_hell", 6)], 35.7733, 7.98),
    (&[("extended_meteorshower", 1), ("heat_seeking_storm", 1)], 10.5698, 8.5),
    (&[("extended_meteorshower", 1), ("heat_seeking_storm", 8)], 10.6025, 8.5),
    (&[("extended_meteorshower", 8), ("heat_seeking_storm", 1)], 19.5906, 8.5),
    (&[("extended_meteorshower", 8), ("heat_seeking_storm", 8)], 19.6135, 8.5),
    (&[("extended_meteorshower", 1), ("meteoric_fragmentation", 1)], 9.9477, 8.75),
    (&[("extended_meteorshower", 1), ("meteoric_fragmentation", 8)], 14.4687, 14.18),
    (&[("extended_meteorshower", 8), ("meteoric_fragmentation", 1)], 18.2374, 8.75),
    (&[("extended_meteorshower", 8), ("meteoric_fragmentation", 8)], 26.526, 14.18),
    (&[("extended_meteorshower", 1), ("rolling_meteorite", 1)], 9.1675, 7.86),
    (&[("extended_meteorshower", 1), ("rolling_meteorite", 8)], 8.0149, 7.0),
    (&[("extended_meteorshower", 8), ("rolling_meteorite", 1)], 16.8071, 7.86),
    (&[("extended_meteorshower", 8), ("rolling_meteorite", 8)], 14.694, 7.0),
    (&[("extended_meteorshower", 1), ("storm_of_comets", 1)], 11.9655, 10.7),
    (&[("extended_meteorshower", 1), ("storm_of_comets", 6)], 4.5065, 4.0),
    (&[("extended_meteorshower", 8), ("storm_of_comets", 1)], 22.8906, 10.7),
    (&[("extended_meteorshower", 8), ("storm_of_comets", 6)], 8.6211, 4.0),
    (&[("extended_meteorshower", 1), ("back_into_orbit", 1)], 5.5646, 6.65),
    (&[("extended_meteorshower", 1), ("back_into_orbit", 6)], 11.1291, 13.3),
    (&[("extended_meteorshower", 8), ("back_into_orbit", 1)], 10.3949, 6.65),
    (&[("extended_meteorshower", 8), ("back_into_orbit", 6)], 20.4927, 13.3),
    (&[("rain_from_hell", 1), ("heat_seeking_storm", 1)], 12.374, 8.5),
    (&[("rain_from_hell", 1), ("heat_seeking_storm", 8)], 12.4047, 8.5),
    (&[("rain_from_hell", 6), ("heat_seeking_storm", 1)], 30.4155, 8.5),
    (&[("rain_from_hell", 6), ("heat_seeking_storm", 8)], 30.4268, 8.5),
    (&[("rain_from_hell", 1), ("meteoric_fragmentation", 1)], 11.6056, 8.75),
    (&[("rain_from_hell", 1), ("meteoric_fragmentation", 8)], 16.8802, 14.18),
    (&[("rain_from_hell", 6), ("meteoric_fragmentation", 1)], 28.1851, 8.75),
    (&[("rain_from_hell", 6), ("meteoric_fragmentation", 8)], 40.9948, 14.18),
    (&[("rain_from_hell", 1), ("rolling_meteorite", 1)], 10.6954, 7.86),
    (&[("rain_from_hell", 1), ("rolling_meteorite", 8)], 9.3507, 7.0),
    (&[("rain_from_hell", 6), ("rolling_meteorite", 1)], 25.9746, 7.86),
    (&[("rain_from_hell", 6), ("rolling_meteorite", 8)], 22.7089, 7.0),
    (&[("rain_from_hell", 1), ("storm_of_comets", 1)], 14.5667, 10.7),
    (&[("rain_from_hell", 1), ("storm_of_comets", 6)], 5.4862, 4.0),
    (&[("rain_from_hell", 6), ("storm_of_comets", 1)], 35.3764, 10.7),
    (&[("rain_from_hell", 6), ("storm_of_comets", 6)], 13.3236, 4.0),
    (&[("rain_from_hell", 1), ("back_into_orbit", 1)], 6.5795, 6.65),
    (&[("rain_from_hell", 1), ("back_into_orbit", 6)], 13.1601, 13.3),
    (&[("rain_from_hell", 6), ("back_into_orbit", 1)], 15.9594, 6.65),
    (&[("rain_from_hell", 6), ("back_into_orbit", 6)], 31.6218, 13.3),
    (&[("heat_seeking_storm", 1), ("meteoric_fragmentation", 1)], 9.4679, 9.27),
    (&[("heat_seeking_storm", 1), ("meteoric_fragmentation", 8)], 14.5177, 14.7),
    (&[("heat_seeking_storm", 8), ("meteoric_fragmentation", 1)], 9.5156, 9.27),
    (&[("heat_seeking_storm", 8), ("meteoric_fragmentation", 8)], 14.6524, 14.7),
    (&[("heat_seeking_storm", 1), ("rolling_meteorite", 1)], 8.6561, 8.38),
    (&[("heat_seeking_storm", 1), ("rolling_meteorite", 8)], 7.8888, 7.52),
    (&[("heat_seeking_storm", 8), ("rolling_meteorite", 1)], 8.6921, 8.38),
    (&[("heat_seeking_storm", 8), ("rolling_meteorite", 8)], 7.9348, 7.52),
    (&[("heat_seeking_storm", 1), ("astroheated_shower", 1)], 0.0, 0.52),
    (&[("heat_seeking_storm", 1), ("astroheated_shower", 6)], 0.0, 0.52),
    (&[("heat_seeking_storm", 8), ("astroheated_shower", 1)], 0.0, 0.52),
    (&[("heat_seeking_storm", 8), ("astroheated_shower", 6)], 0.0, 0.52),
    (&[("heat_seeking_storm", 1), ("storm_of_comets", 1)], 11.8985, 11.22),
    (&[("heat_seeking_storm", 1), ("storm_of_comets", 6)], 4.4813, 4.52),
    (&[("heat_seeking_storm", 8), ("storm_of_comets", 1)], 11.9151, 11.22),
    (&[("heat_seeking_storm", 8), ("storm_of_comets", 6)], 4.4875, 4.52),
    (&[("heat_seeking_storm", 1), ("back_into_orbit", 1)], 4.8303, 7.17),
    (&[("heat_seeking_storm", 1), ("back_into_orbit", 6)], 9.3636, 13.82),
    (&[("heat_seeking_storm", 8), ("back_into_orbit", 1)], 4.8303, 7.17),
    (&[("heat_seeking_storm", 8), ("back_into_orbit", 6)], 9.3636, 13.82),
    (&[("meteoric_fragmentation", 1), ("rolling_meteorite", 1)], 8.1371, 8.63),
    (&[("meteoric_fragmentation", 1), ("rolling_meteorite", 8)], 7.0689, 7.77),
    (&[("meteoric_fragmentation", 8), ("rolling_meteorite", 1)], 11.7917, 14.06),
    (&[("meteoric_fragmentation", 8), ("rolling_meteorite", 8)], 9.9323, 13.2),
    (&[("meteoric_fragmentation", 1), ("astroheated_shower", 1)], 0.0061, 0.77),
    (&[("meteoric_fragmentation", 1), ("astroheated_shower", 6)], 0.0061, 0.77),
    (&[("meteoric_fragmentation", 8), ("astroheated_shower", 1)], 0.0488, 6.2),
    (&[("meteoric_fragmentation", 8), ("astroheated_shower", 6)], 0.0488, 6.2),
    (&[("meteoric_fragmentation", 1), ("storm_of_comets", 1)], 11.0946, 11.47),
    (&[("meteoric_fragmentation", 1), ("storm_of_comets", 6)], 4.1785, 4.77),
    (&[("meteoric_fragmentation", 8), ("storm_of_comets", 1)], 16.2215, 16.9),
    (&[("meteoric_fragmentation", 8), ("storm_of_comets", 6)], 6.1094, 10.2),
    (&[("meteoric_fragmentation", 1), ("back_into_orbit", 1)], 5.2391, 7.42),
    (&[("meteoric_fragmentation", 1), ("back_into_orbit", 6)], 10.166, 14.07),
    (&[("meteoric_fragmentation", 8), ("back_into_orbit", 1)], 8.3342, 12.85),
    (&[("meteoric_fragmentation", 8), ("back_into_orbit", 6)], 16.2624, 19.5),
    (&[("rolling_meteorite", 1), ("astroheated_shower", 1)], 0.0374, 0.0),
    (&[("rolling_meteorite", 1), ("astroheated_shower", 6)], 0.0374, 0.0),
    (&[("rolling_meteorite", 8), ("astroheated_shower", 1)], 0.2995, 0.0),
    (&[("rolling_meteorite", 8), ("astroheated_shower", 6)], 0.2995, 0.0),
    (&[("rolling_meteorite", 1), ("storm_of_comets", 1)], 10.3921, 10.58),
    (&[("rolling_meteorite", 1), ("storm_of_comets", 6)], 3.9139, 3.88),
    (&[("rolling_meteorite", 8), ("storm_of_comets", 1)], 10.3032, 9.72),
    (&[("rolling_meteorite", 8), ("storm_of_comets", 6)], 3.8804, 3.02),
    (&[("rolling_meteorite", 1), ("back_into_orbit", 1)], 4.8935, 6.53),
    (&[("rolling_meteorite", 1), ("back_into_orbit", 6)], 9.4989, 13.18),
    (&[("rolling_meteorite", 8), ("back_into_orbit", 1)], 5.3354, 5.67),
    (&[("rolling_meteorite", 8), ("back_into_orbit", 6)], 10.4456, 12.32),
    (&[("astroheated_shower", 1), ("storm_of_comets", 1)], 0.4921, 10.7),
    (&[("astroheated_shower", 1), ("storm_of_comets", 6)], 0.6346, 4.0),
    (&[("astroheated_shower", 6), ("storm_of_comets", 1)], 0.4921, 10.7),
    (&[("astroheated_shower", 6), ("storm_of_comets", 6)], 0.6346, 4.0),
    (&[("astroheated_shower", 1), ("back_into_orbit", 1)], 4.5941, 6.65),
    (&[("astroheated_shower", 1), ("back_into_orbit", 6)], 9.3204, 13.3),
    (&[("astroheated_shower", 6), ("back_into_orbit", 1)], 4.5941, 6.65),
    (&[("astroheated_shower", 6), ("back_into_orbit", 6)], 9.3204, 13.3),
    (&[("storm_of_comets", 1), ("back_into_orbit", 1)], 7.7495, 6.65),
    (&[("storm_of_comets", 1), ("back_into_orbit", 6)], 15.1936, 13.3),
    (&[("storm_of_comets", 6), ("back_into_orbit", 1)], 4.3581, 6.65),
    (&[("storm_of_comets", 6), ("back_into_orbit", 6)], 8.5789, 13.3),
];

type Counts = [u32; COUNTS];
/// A controller's spot, the meteor's size, and whether pieces and rolls are counted.
type Key = ([u32; 2], u32, bool, bool);

static ROWS: LazyLock<Mutex<HashMap<Key, Vec<Counts>>>> = LazyLock::new(Default::default);
static COURSES: LazyLock<Mutex<HashMap<u32, Arc<Courses>>>> = LazyLock::new(Default::default);

/// Where an object can hit as the sim moves it: each active frame's offset from where it is
/// made, its scale and its turn, and the line they lie on.
struct Course {
    object: &'static HitObject,
    frames: Vec<([f32; 2], [f32; 2], f32)>,
    /// Each frame's box, offset as the frame is, when its mask is an unturned box.
    boxes: Vec<Option<[f32; 4]>>,
    /// Offset of its last frame, where what it leaves is made.
    end: [f32; 2],
    line: [[f32; 2]; 2],
    reach: f32,
}

impl Course {
    /// `spawn` played on its own from FAR, made as its creator would make it there.
    fn of(spawn: &Spawn) -> Self {
        let out = pyro::lengthdir(spawn.offset, spawn.heading.unwrap_or(0.));
        let alone = Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: [FAR[0] + out[0], FAR[1] + out[1]],
            }],
            target: false,
            offset: 0.,
            on_end: Vec::new(),
            ..spawn.clone()
        };
        let timeline = parity::play(SKILL, &[alone], 1);
        let shapes: Vec<_> = timeline.frames.iter().flatten().collect();
        let object = shapes.first().expect("a traced object").object;
        let off = |pos: [f32; 2]| [pos[0] - FAR[0], pos[1] - FAR[1]];
        let mut frames: Vec<([f32; 2], [f32; 2], f32)> = Vec::new();
        for shape in shapes.iter().filter(|shape| shape.active) {
            let frame = (off(shape.pos), shape.scale, shape.angle);
            if frames.last() != Some(&frame) {
                frames.push(frame);
            }
        }
        let widest = frames.iter().map(|(_, scale, _)| scale[0].max(scale[1]));
        let reach = object.reach * widest.fold(0., f32::max);
        let ends = |frame: Option<&([f32; 2], [f32; 2], f32)>| frame.map_or([0.; 2], |f| f.0);
        let boxed = |&(off, scale, angle): &([f32; 2], [f32; 2], f32)| {
            let [x0, y0, x1, y1] = object
                .bounds
                .filter(|_| object.mask.is_none() && angle == 0.)?;
            let [ox, oy] = object.origin;
            Some([
                off[0] + (x0 - ox) * scale[0],
                off[1] + (y0 - oy) * scale[1],
                off[0] + (x1 + 1. - ox) * scale[0],
                off[1] + (y1 + 1. - oy) * scale[1],
            ])
        };
        Self {
            object,
            boxes: frames.iter().map(boxed).collect(),
            line: [ends(frames.first()), ends(frames.last())],
            end: shapes.last().map_or([0.; 2], |shape| off(shape.pos)),
            frames,
            reach: reach + DUMMY_RADIUS as f32 + 1. + SLACK,
        }
    }

    /// Whether, made at `at`, it meets the dummy on one of its active frames.
    fn hits(&self, at: [f32; 2]) -> bool {
        let dummy = dummy();
        let from = [dummy[0] - at[0], dummy[1] - at[1]];
        if gap(from, self.line) > self.reach {
            return false;
        }
        let frames = self.frames.iter().zip(&self.boxes);
        frames.into_iter().any(|(&(off, scale, angle), rect)| {
            let apart = rect.map_or(0., |[x0, y0, x1, y1]| {
                let dx = (x0 - from[0]).max(from[0] - x1).max(0.);
                let dy = (y0 - from[1]).max(from[1] - y1).max(0.);
                dx.hypot(dy)
            });
            let pos = [at[0] + off[0], at[1] + off[1]];
            apart <= DUMMY_RADIUS as f32 + SLACK && overlaps(self.object, scale, pos, angle, dummy)
        })
    }
}

/// The courses of one meteor size: its blast, each piece shape, and its roll at each whole turn.
struct Courses {
    blast: Course,
    pieces: Vec<Course>,
    rolls: Vec<Course>,
}

/// `f` of the tree with `ranks`.
fn with_tree<T>(ranks: &[(&str, u32)], f: impl FnOnce(&Tree) -> T) -> T {
    let mods = parity::mods(SKILL, ranks);
    f(&Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    })
}

/// `f` of the cast with `ranks`.
fn with_cast<T>(ranks: &[(&str, u32)], f: impl FnOnce(&Cast) -> T) -> T {
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    let meteor = base.iter().find(|spawn| spawn.object == METEOR);
    with_tree(ranks, |tree| f(&Cast::new(meteor.expect("a meteor"), tree)))
}

/// The courses of `cast`'s meteors, traced once a size.
fn courses(cast: &Cast) -> Arc<Courses> {
    let key = cast.size.to_bits();
    if let Some(known) = COURSES.lock().expect("courses").get(&key) {
        return Arc::clone(known);
    }
    let blast = cast.meteor.on_end.first().expect("a blast");
    let shapes = (0..PIECES).flat_map(|i| (0..PIECE_STEPS).map(move |x| piece(i, x)));
    let turns = (0..FULL_TURN).map(|turn| cast.rolling(turn as f32, Vec::new()));
    let traced = Arc::new(Courses {
        blast: Course::of(blast),
        pieces: shapes.map(|shape| Course::of(&shape)).collect(),
        rolls: turns.map(|roll| Course::of(&roll)).collect(),
    });
    let mut known = COURSES.lock().expect("courses");
    Arc::clone(known.entry(key).or_insert(traced))
}

/// Damage-weighted hits a cast is expected to land: each meteor's spot, roll and pieces at their
/// odds, round where its controller drops it.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    with_cast(ranks, |cast| {
        let shares = shares(cast.breaks);
        let mut hits = 0.;
        for nth in 0..cast.controllers() {
            for drop in cast.drops(nth) {
                hits += f64::from(PER_DROP) * meteor(cast, drop.at, &shares);
            }
        }
        hits as f32
    })
}

/// One meteor's expected hits round a controller at `centre`.
fn meteor(cast: &Cast, centre: [f32; 2], shares: &[f64; SHAPES]) -> f64 {
    let counts = summed(cast, centre);
    let pieces = |at: usize| -> f64 {
        let each = shares.iter().zip(&counts[at..at + SHAPES]);
        each.map(|(share, &count)| share * f64::from(count)).sum()
    };
    let landed = f64::from(counts[BLAST]) + pieces(PIECE_AT);
    let rolled = f64::from(counts[ROLL] + counts[END_BLAST]) + pieces(END_PIECE_AT);
    let rolls = f64::from(cast.rolls);
    let spots = f64::from((cast.radius + 1) * (FULL_TURN + 1));
    ((1. - rolls) * landed + rolls * rolled) / spots
}

/// Odds that Destroy_0 makes each piece shape: the i-th turn's roll comes up after j of the
/// turns before it did, so its piece is made with x = j mod 3 steps.
fn shares(chance: f32) -> [f64; SHAPES] {
    let p = f64::from(chance);
    let mut out = [0.; SHAPES];
    for i in 0..PIECES {
        let mut ways = 1.;
        for j in 0..=i {
            let x = j % PIECE_STEPS;
            out[(i * PIECE_STEPS + x) as usize] +=
                p * ways * p.powi(j as i32) * (1. - p).powi((i - j) as i32);
            ways = ways * f64::from(i - j) / f64::from(j + 1);
        }
    }
    out
}

/// The spot counts up to `cast`'s radius round `centre`, counted once and kept.
fn summed(cast: &Cast, centre: [f32; 2]) -> Counts {
    let kinds = (cast.breaks > 0., cast.rolls > 0.);
    let key = (
        centre.map(f32::to_bits),
        cast.size.to_bits(),
        kinds.0,
        kinds.1,
    );
    let have = ROWS.lock().expect("rows").get(&key).map_or(0, Vec::len) as u32;
    if have <= cast.radius {
        let more = counted(&courses(cast), centre, have..=cast.radius, kinds);
        let mut rows = ROWS.lock().expect("rows");
        let row = rows.entry(key).or_default();
        let known = row.len() - have as usize;
        row.extend(more.into_iter().skip(known));
    }
    let rows = ROWS.lock().expect("rows");
    let mut sum = [0; COUNTS];
    for row in &rows[&key][..=cast.radius as usize] {
        sum.iter_mut()
            .zip(row)
            .for_each(|(total, count)| *total += count);
    }
    sum
}

/// The counts at each distance of `distances`, shared out over the machine's threads.
fn counted(
    courses: &Courses,
    centre: [f32; 2],
    distances: std::ops::RangeInclusive<u32>,
    kinds: (bool, bool),
) -> Vec<Counts> {
    let distances: Vec<u32> = distances.collect();
    let threads = thread::available_parallelism().map_or(1, NonZero::get);
    let mut out = vec![[0; COUNTS]; distances.len()];
    let parts: Vec<Vec<(usize, Counts)>> = thread::scope(|scope| {
        let workers: Vec<_> = (0..threads)
            .map(|t| {
                let distances = &distances;
                scope.spawn(move || {
                    let mine = distances.iter().enumerate().skip(t).step_by(threads);
                    let at = |(i, &d)| (i, count(courses, centre, d, kinds));
                    mine.map(at).collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().expect("a worker"))
            .collect()
    });
    for (i, counts) in parts.into_iter().flatten() {
        out[i] = counts;
    }
    out
}

/// What the meteors dropped `distance` px from `centre` land, over every whole turn.
fn count(courses: &Courses, centre: [f32; 2], distance: u32, kinds: (bool, bool)) -> Counts {
    let (with_pieces, with_rolls) = kinds;
    let mut counts = [0; COUNTS];
    for turn in 0..=FULL_TURN {
        let [x, y] = pyro::lengthdir(distance as f32, turn as f32);
        let at = [centre[0] + x, centre[1] + y];
        land(
            courses,
            at,
            with_pieces,
            &mut counts[BLAST..PIECE_AT + SHAPES],
        );
        if with_rolls {
            let roll = rolled(courses, distance, turn);
            counts[ROLL] += u32::from(roll.hits(at));
            let end = [at[0] + roll.end[0], at[1] + roll.end[1]];
            land(courses, end, with_pieces, &mut counts[END_BLAST..COUNTS]);
        }
    }
    counts
}

/// Counts a blast where a meteor ends at `at`, then each piece shape it may make there.
fn land(courses: &Courses, at: [f32; 2], with_pieces: bool, counts: &mut [u32]) {
    counts[0] += u32::from(courses.blast.hits(at));
    let pieces = courses.pieces.iter().filter(|_| with_pieces);
    for (shape, course) in pieces.enumerate() {
        counts[1 + shape] += u32::from(course.hits(at));
    }
}

/// The roll of a meteor dropped `distance` px out at `turn`: away from its controller, or
/// along 0° from right under it.
fn rolled(courses: &Courses, distance: u32, turn: u32) -> &Course {
    let heading = if distance == 0 { 0 } else { turn % FULL_TURN };
    &courses.rolls[heading as usize]
}

/// The hits the traced courses give one meteor dropped `spot` from `centre`.
fn traced(courses: &Courses, centre: [f32; 2], spot: [u32; 2], rolls: bool, lucky: &[bool]) -> u32 {
    let [distance, turn] = spot;
    let [x, y] = pyro::lengthdir(distance as f32, turn as f32);
    let mut at = [centre[0] + x, centre[1] + y];
    let mut hits = 0;
    if rolls {
        let roll = rolled(courses, distance, turn);
        hits += u32::from(roll.hits(at));
        at = [at[0] + roll.end[0], at[1] + roll.end[1]];
    }
    hits += u32::from(courses.blast.hits(at));
    let made = lucky.iter().enumerate().filter(|(_, lucky)| **lucky);
    for (k, (i, _)) in made.enumerate() {
        let shape = i as u32 * PIECE_STEPS + k as u32 % PIECE_STEPS;
        hits += u32::from(courses.pieces[shape as usize].hits(at));
    }
    hits
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn dummy() -> [f32; 2] {
    [pyro::cursor(SKILL)[0], 0.]
}

/// Distance from `point` to the segment `line`.
fn gap(point: [f32; 2], [a, b]: [[f32; 2]; 2]) -> f32 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = dx * dx + dy * dy;
    let along = if length > 0. {
        (((point[0] - a[0]) * dx + (point[1] - a[1]) * dy) / length).clamp(0., 1.)
    } else {
        0.
    };
    (point[0] - a[0] - along * dx).hypot(point[1] - a[1] - along * dy)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn seven_blasts_of_the_stratified_rain_reach_the_dummy() {
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    let made = with_tree(&[], |tree| apply(base, tree));
    let hits = parity::play(SKILL, &made, 1).hits;
    assert_eq!(hits.len(), 7, "{hits:?}");
    assert!((engine(&[]) - ENGINE_HITS).abs() < 1e-3);
    assert!(
        (expected(&[]) - BASE_HITS).abs() < 1e-3,
        "{}",
        expected(&[])
    );
}

/// Whole meteors replayed in the sim land what their traced courses say, round a controller at
/// the cursor, one heading for the dummy and one of Storm of Comets' big meteors.
#[test]
fn whole_meteors_hit_where_their_traced_courses_say() {
    let mut dice = Dice::of_cast(1);
    let (mut wrong, mut hitting) = (Vec::new(), 0);
    let casts: [&[(&str, u32)]; 3] = [&[], &[("heat_seeking_storm", 8)], &[("storm_of_comets", 1)]];
    for ranks in casts {
        with_cast(ranks, |cast| {
            let courses = courses(cast);
            let drops = cast.drops(0);
            for n in 0..SAMPLES {
                let drop = drops[n as usize % drops.len()];
                let distance = pyro::irandom(&mut dice, SAMPLE_REACH) as u32;
                let turn = pyro::irandom(&mut dice, FULL_TURN) as u32;
                let spot = pyro::lengthdir(distance as f32, turn as f32);
                let rolls = dice.roll(0.5);
                let lucky: Vec<bool> = (0..PIECES).map(|_| dice.roll(0.5)).collect();
                let whole = cast.meteor_at(drop, spot, rolls, &lucky);
                let sim = parity::weighted(&parity::play(SKILL, &[whole], 1));
                let traced = traced(&courses, drop.at, [distance, turn], rolls, &lucky);
                hitting += u32::from(sim > 0.);
                if (sim - traced as f32).abs() > 1e-3 {
                    wrong.push(format!("{ranks:?} {drop:?} {distance} {turn} {rolls} {lucky:?}: sim {sim}, traced {traced}"));
                }
            }
        });
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    assert!(hitting > SAMPLES, "only {hitting} samples hit");
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                sets.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &sets {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
