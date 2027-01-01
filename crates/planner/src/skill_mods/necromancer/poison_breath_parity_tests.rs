//! The engine's dummy hits held to the sim's as Poison Breath's nodes play: the breaths, Plague
//! Breath's fan, Acid Spit's acids over their 41 aims and Necrotic Ward's totems at their odds;
//! Contamination's breath, which a lone dummy gives no second enemy to aim at, a known gap.
use super::rolled;
use crate::skill_effects::Proc;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::cell::RefCell;
use std::collections::HashMap;

const CLASS: &str = "necromancer";
const SKILL: &str = "poison_breath";
const PLAGUE: &str = "plague_breath";
const ACID: &str = "acid_spit";
const WARD: &str = "necrotic_ward";
const AERIAL: &str = "aerial_fumes";
const TONGUE: &str = "necrotic_tongue";
const BIO: &str = "bio_hazard";
const CONTAMINATION: &str = "contamination";
/// The nodes that change what a use lands, Contamination aside.
const SHAPING: [&str; 6] = [PLAGUE, ACID, WARD, AERIAL, TONGUE, BIO];
/// irandom(40) off the aim, from −20°.
const FIRST_AIM: i32 = -20;
const AIMS: i32 = 41;
/// L0x13c: Acid Spit adds 5r acids.
const ACIDS_PER_RANK: u32 = 5;
/// Contamination's row, per base hit; the sim draws no breath.
const CONTAMINATION_ROW: [f32; 6] = [0.154, 0.294, 0.422, 0.538, 0.64, 0.73];
/// A ward's seven salvos of one breath, two hits each.
const WARD_HITS: usize = 14;
/// An extra projectile from gear: case 113 reads none, the engine adds a breath.
const VOLLEY: u32 = 2;
const VOLLEY_ENGINE: f32 = 4.;
/// Sets of three nodes whose pairs' rows don't add up: Plague Breath's acids, a per-use row, miss
/// Aerial Fumes' and Necrotic Ward's per-hit rows, and Aerial Fumes' bigger acids land more of
/// the wards their hits roll.
const GAPPED: [[&str; 3]; 3] = [
    [PLAGUE, ACID, AERIAL],
    [PLAGUE, ACID, WARD],
    [ACID, WARD, AERIAL],
];
/// The sets of three or more shaping nodes that hold none.
const PLAIN: usize = 52;
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 6] = [
    (&[(PLAGUE, 1), (ACID, 1), (WARD, 1)], 5.0195, 4.8147),
    (&[(PLAGUE, 3), (ACID, 3), (WARD, 2)], 17.5171, 16.2878),
    (&[(PLAGUE, 1), (ACID, 1), (AERIAL, 2)], 3.7561, 3.7317),
    (&[(PLAGUE, 3), (ACID, 3), (AERIAL, 5)], 10.6585, 10.5119),
    (&[(ACID, 1), (WARD, 1), (AERIAL, 2)], 4.5512, 4.4488),
    (&[(ACID, 3), (WARD, 2), (AERIAL, 5)], 16.6244, 15.5314),
];

thread_local! {
    /// An acid's hits over its aims, by the ranks that shape one acid.
    static ACIDS: RefCell<HashMap<String, f32>> = RefCell::new(HashMap::new());
}

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    let learned = ranks.iter().find(|(id, _)| *id == node);
    learned.map_or(0, |&(_, rank)| rank)
}

fn made(ranks: &[(&str, u32)], aims: &[f32]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, aims, 0.)
    })
}

/// Damage-weighted hits one acid is expected to land over its aims, its wards at their odds.
fn per_acid(ranks: &[(&str, u32)]) -> f32 {
    let shaping: Vec<_> = ranks
        .iter()
        .filter(|(id, _)| ![ACID, PLAGUE].contains(id))
        .collect();
    let key = format!("{shaping:?}");
    if let Some(hits) = ACIDS.with(|known| known.borrow().get(&key).copied()) {
        return hits;
    }
    let aims = (FIRST_AIM..FIRST_AIM + AIMS).map(|aim| aim as f32);
    let landed: f32 = aims
        .map(|aim| parity::expected(SKILL, &made(ranks, &[aim])))
        .sum();
    let hits = landed / AIMS as f32;
    ACIDS.with(|known| known.borrow_mut().insert(key, hits));
    hits
}

/// Damage-weighted hits a use is expected to land, its acids over their aims and its wards at
/// their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    if rank(ranks, ACID) == 0 {
        return parity::expected(SKILL, &made(ranks, &[]));
    }
    let acids = 1 + ACIDS_PER_RANK * rank(ranks, ACID) + rank(ranks, PLAGUE);
    per_acid(ranks) * acids as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Whether a set holds three nodes whose pairs' rows don't add up.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let holds = |node: &&str| ranks.iter().any(|(id, _)| id == node);
    GAPPED.iter().any(|three| three.iter().all(holds))
}

#[test]
fn the_breaths_hit_the_dummy_twice_and_four_of_a_wide_fan_reach_it() {
    let hits = |ranks: &[(&str, u32)]| parity::play(SKILL, &made(ranks, &[]), 1).hits;
    assert_eq!(hits(&[]), [7, 19]);
    assert_eq!(hits(&[(PLAGUE, 3)]).len(), 8);
    assert_eq!(hits(&[(PLAGUE, 6)]).len(), 8);
    assert!(near(engine(&[]), 2.), "engine {}", engine(&[]));
}

#[test]
fn an_acid_lands_21_of_its_41_aims_with_its_cloud() {
    assert!(near(per_acid(&[(ACID, 1)]) * AIMS as f32, 21.));
    let straight = parity::play(SKILL, &made(&[(ACID, 1)], &[2.]), 1);
    assert_eq!(straight.hits.len(), 2, "the acid and its cloud");
}

#[test]
fn a_ward_breathes_seven_times_at_the_dummy() {
    let sure = |spawn: Spawn| Spawn {
        procs: (spawn.procs.iter())
            .map(|proc| Proc {
                chance: 1.,
                ..proc.clone()
            })
            .collect(),
        ..spawn
    };
    let forced: Vec<Spawn> = made(&[(WARD, 1)], &[]).into_iter().map(sure).collect();
    assert_eq!(
        parity::play(SKILL, &forced, 1).hits.len(),
        2 + 2 * WARD_HITS
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim_but_contaminations() {
    assert_eq!(parity::owned(CLASS, SKILL), ["acid_components"]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let wrong: Vec<String> = (wrong.into_iter())
        .filter(|line| !line.starts_with(CONTAMINATION))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn contaminations_breath_a_lone_dummy_cannot_aim_a_known_gap() {
    for rank in 1..=top(CONTAMINATION) {
        let ranks = [(CONTAMINATION, rank)];
        let row = CONTAMINATION_ROW[rank as usize - 1];
        assert!(
            near(expected(&ranks), 2.),
            "r{rank}: sim {}",
            expected(&ranks)
        );
        assert!(
            near(engine(&ranks), 2. * (1. + row)),
            "r{rank}: engine {}",
            engine(&ranks)
        );
    }
}

#[test]
fn an_extra_projectile_makes_no_breath_but_the_engine_counts_one_a_known_gap() {
    let sim = parity::play(SKILL, &made(&[], &[]), VOLLEY).hits.len();
    let engine = parity::engine_volley_hits(CLASS, SKILL, &[], Some(VOLLEY));
    assert_eq!(sim, 2);
    assert!(near(engine, VOLLEY_ENGINE), "engine {engine}");
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    assert_eq!(plain.len(), PLAIN);
}

#[test]
fn three_nodes_whose_pairs_rows_dont_add_up_a_known_gap() {
    let off: Vec<String> = GAPS
        .iter()
        .filter_map(|(ranks, sim, engine_hits)| {
            let (got, engine) = (expected(ranks), engine(ranks));
            let pinned = near(got, *sim) && near(engine, *engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}
