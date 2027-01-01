//! The engine's dummy hits held to the game's as Temporal Heroes' nodes play: one hero's attack a
//! use, the three heroes' uses weighed by how often each attacks, as the engine's base is.
use super::{CASTS, apply};
use crate::skill_mods::parity_tests as parity;

const CLASS: &str = "illusionist";
const SKILL: &str = "temporal_heroes";
/// The heroes' attackCooldown in s as their uses take turns: Viking, Marksman, Pyromancer.
const COOLDOWNS: [f32; 3] = [1.15, 1., 1.35];
/// The engine's base 1.67 rounds the rate-weighted 1.6663.
const WITHIN: f32 = 0.01;
/// Hits of one attack: the Viking's axe, the Marksman's arrow, the Pyromancer's fire bolt.
const ATTACKS: [f32; 3] = [3., 1., 1.];
/// Nodes the preview doesn't draw, whose engine rows (relative to the old 2.049 base for The Four
/// Horsemen and The Singularity) stand as known gaps: their engine hits at ranks 1 to 6.
const AUGMENTED: &str = "augmented_heroics";
const HORSEMEN: &str = "the_four_horsemen";
const SINGULARITY: &str = "the_singularity";
const GAPS: [(&str, [f32; 6]); 3] = [
    (AUGMENTED, [2.9559, 4.2418, 5.5277, 6.8136, 8.0995, 9.3854]),
    (HORSEMEN, [1.76519; 6]),
    (SINGULARITY, [1.62992; 6]),
];

fn hits(ranks: &[(&str, u32)]) -> f32 {
    let weights = COOLDOWNS.map(|cooldown| 1. / cooldown);
    let made = |cast| parity::rewritten(CLASS, SKILL, ranks, cast, apply);
    let hits = (0..CASTS).map(|cast| parity::expected(SKILL, &made(cast)));
    let weighed: f32 = hits.zip(weights).map(|(hits, weight)| hits * weight).sum();
    weighed / weights.iter().sum::<f32>()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, hits, engine, WITHIN, parity::GRANTED);
    let gap = |line: &String| GAPS.iter().any(|(node, _)| line.starts_with(node));
    let wrong: Vec<_> = wrong.into_iter().filter(|line| !gap(line)).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn each_hero_attacks_in_turn_and_their_rates_weigh_the_engines_base() {
    let made = |cast| parity::rewritten(CLASS, SKILL, &[], cast, apply);
    let attacks = [0, 1, 2].map(|cast| parity::expected(SKILL, &made(cast)));
    assert_eq!(attacks, ATTACKS);
    let (sim, base) = (hits(&[]), engine(&[]));
    assert!((sim - base).abs() < WITHIN, "sim {sim}, engine {base}");
}

#[test]
fn the_nodes_the_preview_leaves_out_keep_their_engine_rows_a_known_gap() {
    let base = hits(&[]);
    let off: Vec<String> = (GAPS.iter())
        .flat_map(|(node, rows)| (1..).zip(rows).map(move |(rank, row)| (*node, rank, *row)))
        .filter_map(|(node, rank, row)| {
            let ranks = [(node, rank)];
            let (sim, engine) = (hits(&ranks), engine(&ranks));
            let held = (sim - base).abs() < 1e-4 && (engine - row).abs() < 1e-3;
            (!held).then(|| format!("{node} r{rank}: sim {sim}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
