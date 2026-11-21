//! The engine's dummy hits held to the game's as Furious Strike's nodes play, every roll laid out
//! at its odds. On a lone dummy the swing is the only hit whatever the nodes: Flames of Fury's
//! flames burn out of its reach and Spread the Word's flies circle inside it. Blade Uppercut's
//! lucky cast grows only the weapon part of the hit, held against the engine's own chance-weighted
//! weapon multiplier (skills/attack.rs); parity_tests::engine_rolls weighs a spell's whole hit.
use super::{CASTS, Rolls, cast};
use crate::skill_effects::Dice;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "furious_strike";
const UPPERCUT: &str = "blade_uppercut";
const MEDIOCRE: &str = "mediocre_unit";
/// A cast once the stacks are full: the dummy took a hit every cast before it.
pub(super) const STEADY: u64 = CASTS - 1;
/// The engine's chance-weighted weapon multiplier step (skills/attack.rs).
const EXPECTED_MULTIPLIER: &str = "Expected weapon multiplier";
/// Unholy Form's rats the engine's Mediocre Unit row counts, per hit and rank.
const RATS_PER_RANK: f32 = 0.32;

/// The nodes that change what a cast makes or what its hit deals.
const SHAPING: [&str; 7] = [
    "furious_reach",
    UPPERCUT,
    "serious_fever",
    "spread_the_word",
    "flames_of_fury",
    "sick_to_the_core",
    "strike_of_hate",
];

/// `f` of the base spawns and the tree of `mods` at the `cast`-th cast.
pub(super) fn with_cast<T>(mods: &Mods, cast: u64, f: impl FnOnce(&[Spawn], &Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast,
    };
    let base = &crate::skill_sim::skill(SKILL)
        .expect("furious strike")
        .spawn;
    f(base, &tree)
}

fn learns(ranks: &[(&str, u32)], node: &str) -> bool {
    ranks.iter().any(|&(id, rank)| id == node && rank > 0)
}

/// The preview's modifiers for `ranks`, its hit split as the engine splits the hit without
/// Blade Uppercut's roll, so a flame's tick weighs its share of the swing's physical part.
fn mods(ranks: &[(&str, u32)]) -> Mods {
    let mods = parity::mods(SKILL, ranks);
    let plain: Vec<(&str, u32)> = ranks
        .iter()
        .filter(|(id, _)| *id != UPPERCUT)
        .copied()
        .collect();
    let perf = parity::performance(CLASS, SKILL, &plain, None);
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

/// A full-stacked cast with `ranks`, Blade Uppercut's roll at its odds.
fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    with_cast(&mods(ranks), STEADY, |spawns, tree| {
        let odds = tree.proc(UPPERCUT, "").map_or(0., |(chance, _)| chance);
        let rolls = Rolls {
            uppercut: odds,
            ..Rolls::rolled(tree, &mut Dice::of_cast(tree.cast))
        };
        cast(spawns, tree, &rolls)
    })
}

/// Damage-weighted hits a full-stacked cast lands, every roll at its odds.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

/// Hits a full-stacked cast lands when every proc on its hits comes up.
fn every_hit(ranks: &[(&str, u32)]) -> usize {
    let lucky: Vec<Spawn> = made(ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
    parity::play(SKILL, &lucky, 1).hits.len()
}

/// The engine's hits per use times its Blade Uppercut expectation: the chance-weighted weapon
/// multiplier over the plain one.
pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    let hits = parity::engine_hits(CLASS, SKILL, ranks);
    if !learns(ranks, UPPERCUT) {
        return hits;
    }
    let perf = parity::performance(CLASS, SKILL, ranks, None);
    let attack = perf.attack_damage.expect("an attack's breakdown");
    let steps = attack.calculation().iter();
    let expected = steps
        .clone()
        .find(|step| step.label() == EXPECTED_MULTIPLIER);
    let expected = expected.expect("Blade Uppercut's expectation").value().1;
    hits * (expected / attack.weapon_multiplier_max) as f32
}

/// The highest rank of `node`, granted ranks included.
pub(super) fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let wrong: Vec<String> = (wrong.into_iter())
        .filter(|line| !line.starts_with(MEDIOCRE))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_swing_is_the_only_hit_on_the_dummy_whatever_the_nodes() {
    // Every node alone up to its granted ranks, every proc on the swing's hit coming up: the
    // cinders' flames burn 44-103 px out and the flies circle 32 px round the player.
    for node in parity::nodes(CLASS, SKILL) {
        for rank in 1..=node.max_rank + parity::GRANTED {
            let hits = every_hit(&[(node.id.as_str(), rank)]);
            assert_eq!(hits, 1, "{} r{rank}", node.id);
        }
    }
    let all: Vec<(&str, u32)> = SHAPING.iter().map(|&node| (node, top(node))).collect();
    assert_eq!(every_hit(&all), 1);
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut together = Vec::new();
    for (i, a) in SHAPING.iter().enumerate() {
        for b in &SHAPING[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    let wrong = parity::set_misses(&together, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn mediocre_units_rats_need_unholy_form_a_known_gap() {
    // Without a form PC21 case 828 makes nothing (Holy Form, buff 140, a Healthglobe_obj; Unholy
    // Form, buff 141, the rats); the engine's row counts Unholy Form's rats on every build.
    for rank in 1..=top(MEDIOCRE) {
        let ranks = [(MEDIOCRE, rank)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(near(sim, 1.), "r{rank}: sim {sim}");
        assert!(
            near(engine, 1. + RATS_PER_RANK * rank as f32),
            "r{rank}: engine {engine}"
        );
    }
}

#[test]
#[ignore]
fn dump_the_sims_hits() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let nodes = parity::nodes(CLASS, SKILL).iter();
    let lines = nodes.flat_map(|node| {
        (0..=node.max_rank + parity::GRANTED).map(|r| {
            let ranks = [(node.id.as_str(), r)];
            format!(
                "{{\"single\": \"{}\", \"ra\": {r}, \"sim\": {}, \"hits\": {}, \"engine\": {}}}",
                node.id,
                expected(&ranks),
                every_hit(&ranks),
                engine(&ranks)
            )
        })
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("hits written");
}
