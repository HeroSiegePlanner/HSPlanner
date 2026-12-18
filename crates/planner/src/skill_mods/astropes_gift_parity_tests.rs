//! The engine's dummy hits held to the game's as Astrope's Gift's nodes play. The swing lands on the
//! dummy and its hit makes the thunderbolt, the storm, the pulse or the eye; the pulse and the eye
//! deal only the hit's lightning part. The eye's ticks come per second, not per use, so the engine
//! leaves them out: a known gap.
use super::{EYE, apply};
use crate::skill_effects::Proc;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "amazon";
const SKILL: &str = "astropes_gift";
const REVENGE: &str = "astropes_revenge";
const SURGING: &str = "surging_stormbolt";
const THUNDERING: &str = "thundering_storm";
const EYE_NODE: &str = "eye_of_storm";
/// The nodes that change what a use makes.
const SHAPING: [&str; 4] = [REVENGE, SURGING, THUNDERING, EYE_NODE];
/// Ranks, the sim's hits at the hit split the ranks give and the engine's: a node raising the
/// lightning part raises the pulse's share of the hit, where the engine's rows hold the base
/// build's split.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: &[Gap] = &[(&[("power_current", 8), (SURGING, 3)], 3.9819, 3.9654)];
/// Eye of Storm's ranks and the ticks a fresh eye lands on the dummy in a use.
const EYE_TICKS: [(u32, f32); 4] = [(1, 2.), (3, 2.), (4, 3.), (6, 7.)];

/// The preview's modifiers for `ranks`, its hit split as the engine splits it with `split` learned.
fn mods_split(ranks: &[(&str, u32)], split: &[(&str, u32)]) -> Mods {
    let mods = parity::mods(SKILL, ranks);
    let perf = parity::performance(CLASS, SKILL, split, None);
    let hit = Hit::of(
        perf.damage.as_ref(),
        perf.attack_damage.as_ref(),
        Pools::default(),
    );
    let hit = hit.expect("an attack's hit");
    Mods {
        elemental: hit.elemental,
        weapon_bonus: hit.weapon_bonus,
        ..mods
    }
}

/// The preview's modifiers for `ranks`, the hit split held at the base build's: the engine's rows
/// count hits at that split.
fn mods(ranks: &[(&str, u32)]) -> Mods {
    mods_split(ranks, &[])
}

fn made_over(mods: &Mods) -> Vec<Spawn> {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    apply(&[], &tree)
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_over(&mods(ranks))
}

/// The use as the engine counts it: the eye's ticks left out.
fn per_use(spawns: Vec<Spawn>) -> Vec<Spawn> {
    let unless_eye = |proc: Proc| {
        if proc.spawn.object != EYE {
            return proc;
        }
        let spawn = Spawn {
            share: Some(0.),
            ..proc.spawn
        };
        Proc { spawn, ..proc }
    };
    let swing = |swing: Spawn| Spawn {
        procs: swing.procs.into_iter().map(unless_eye).collect(),
        ..swing
    };
    spawns.into_iter().map(swing).collect()
}

/// Damage-weighted hits a use over `mods` lands as the engine counts them, every roll at its odds.
fn expected_over(mods: &Mods) -> f32 {
    parity::expected(SKILL, &per_use(made_over(mods)))
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_over(&mods(ranks))
}

/// The same at the hit split `ranks` give.
fn expected_split(ranks: &[(&str, u32)]) -> f32 {
    expected_over(&mods_split(ranks, ranks))
}

/// The eye's own damage-weighted hits in a use.
fn eye_hits(ranks: &[(&str, u32)]) -> f32 {
    let mods = mods(ranks);
    parity::expected(SKILL, &made_over(&mods)) - expected_over(&mods)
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

/// Every rank of `a` with every rank of `b`, unlearned included.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        learned.collect()
    };
    ranks.map(set).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

#[test]
fn a_use_lands_the_swing_and_its_thunderbolt() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            pairs.extend(grid(a, b));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_lightning_node_moves_the_pulses_share_of_the_hit_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected_split(ranks), engine(ranks));
        assert!(
            near(got, *sim) && near(engine, *engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}

#[test]
fn the_eyes_own_ticks_come_per_second_and_the_engine_leaves_them_out_a_known_gap() {
    let lightning = mods(&[]).elemental;
    for (rank, ticks) in EYE_TICKS {
        let ranks = [(EYE_NODE, rank)];
        let (got, engine) = (eye_hits(&ranks), engine(&ranks));
        assert!(
            near(got, ticks * lightning) && near(engine, 1.),
            "r{rank}: eye {got}, engine {engine}"
        );
    }
}
