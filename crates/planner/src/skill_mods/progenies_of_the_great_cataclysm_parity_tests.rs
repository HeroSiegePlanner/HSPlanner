//! The engine's dummy hits held to the game's as Progenies' nodes play: the amplifier 30 px above
//! the dummy, each burning row counted at its odds and over irandom(360)'s directions.
use std::sync::LazyLock;

use super::{BURNING, DIRECTIONS, burning, cast};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn, TARGET_ABOVE};

pub(super) const CLASS: &str = "bard";
pub(super) const SKILL: &str = "progenies_of_the_great_cataclysm";
/// Nodes whose rows keep a gap: Electric Soundwaves' chains are left out of the sim.
const GAPPED: [&str; 1] = ["electric_soundwaves"];

/// Damage-weighted hits of one burning row at the whole hit over the directions irandom(360)
/// rolls, from the amplifier on the cursor.
static ROW_HITS: LazyLock<f32> = LazyLock::new(|| {
    let dummy = skill_sim::skill(SKILL).expect("skill motion").dummy;
    let hits = (0..DIRECTIONS).map(|d| {
        let row = Spawn {
            chance: None,
            ..burning([dummy, -TARGET_ABOVE], 0, d as f32, 1., 1.)
        };
        parity::weighted(&parity::play(SKILL, &[row], 1))
    });
    hits.sum::<f32>() / DIRECTIONS as f32
});

/// A use of `ranks` with its burning rows `direction`° out.
pub(super) fn made_as(ranks: &[(&str, u32)], direction: f32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let fx = skill_sim::skill(SKILL).expect("skill motion");
    cast(&fx.spawn, &tree, fx.dummy, || direction)
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_as(ranks, 0.)
}

/// Damage-weighted hits a use is expected to land.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (rows, rest): (Vec<Spawn>, Vec<Spawn>) =
        made(ranks).into_iter().partition(|s| s.object == BURNING);
    let rows: f32 = (rows.iter())
        .map(|row| row.chance.unwrap_or(1.) * row.share.unwrap_or(1.))
        .sum();
    parity::expected(SKILL, &rest) + rows * *ROW_HITS
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let gapped = |line: &&String| {
        GAPPED
            .iter()
            .any(|node| line.starts_with(&format!("{node} ")))
    };
    let open: Vec<&String> = wrong.iter().filter(|line| !gapped(line)).collect();
    assert!(open.is_empty(), "\n{open:#?}");
}

#[test]
fn the_base_lands_every_note_of_its_twenty_salvos() {
    assert!((expected(&[]) - 100.).abs() < 1e-3, "sim {}", expected(&[]));
    assert!((engine(&[]) - 100.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
#[ignore = "prints the sim's and the engine's hits"]
fn dump() {
    let (base, engine_base) = (expected(&[]), engine(&[]));
    println!(
        "row {:.4}, base: sim {base:.4}, engine {engine_base:.4}",
        *ROW_HITS
    );
    for node in parity::nodes(CLASS, SKILL) {
        for rank in 1..=node.max_rank + parity::GRANTED {
            let ranks = [(node.id.as_str(), rank)];
            let (sim, card) = (expected(&ranks) - base, engine(&ranks) - engine_base);
            println!("{} r{rank}: sim {sim:.4}, engine {card:.4}", node.id);
        }
    }
}

/// Nodes that change one another's hits.
const TOGETHER: [&str; 7] = [
    "black_metals_reach",
    "crushing_sound_levels",
    "overheated_amplifier",
    "orbital_soundwaves",
    "increasing_sound_levels",
    "tripping_electric_cord",
    "longer_cord",
];
/// Pairs whose rows keep a gap under the orbit: Overheated's rows and the cord land elsewhere
/// from an orbiting amplifier, the game's small amplifiers chase it (the sim's stay put), and
/// Longer Cord's orbit row is a mean over Orbital's ranks.
const GAPPED_PAIRS: [[&str; 2]; 4] = [
    ["overheated_amplifier", "orbital_soundwaves"],
    ["orbital_soundwaves", "tripping_electric_cord"],
    ["orbital_soundwaves", "increasing_sound_levels"],
    ["orbital_soundwaves", "longer_cord"],
];

fn top(id: &str) -> u32 {
    let node = parity::nodes(CLASS, SKILL)
        .iter()
        .find(|node| node.id == id);
    node.map_or(0, |node| node.max_rank) + parity::GRANTED
}

fn gapped(ranks: &[(&str, u32)]) -> bool {
    let has = |id: &str| ranks.iter().any(|(node, _)| *node == id);
    GAPPED_PAIRS.iter().any(|[a, b]| has(a) && has(b))
}

#[test]
fn the_engine_follows_the_nodes_together() {
    let ranks = |id: &str| [1, top(id) - parity::GRANTED, top(id)];
    let mut sets = Vec::new();
    for (i, &a) in TOGETHER.iter().enumerate() {
        for &b in &TOGETHER[i + 1..] {
            for ra in ranks(a) {
                sets.extend(ranks(b).map(|rb| vec![(a, ra), (b, rb)]));
            }
        }
    }
    sets.extend(parity::proc_sets(CLASS, SKILL, &TOGETHER));
    sets.retain(|set| !gapped(set));
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
