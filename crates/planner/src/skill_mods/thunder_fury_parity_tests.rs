//! The engine's dummy hits held to the sim's as Thunder Fury's nodes play: the arrow, its bolt,
//! Arc Lightning's arcs and Leaping Thunder's chains, the lightning part split as the base build
//! splits the hit. A node raising the lightning part moves the split the rows hold: a known gap.
use super::apply;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity};

const CLASS: &str = "amazon";
const SKILL: &str = "thunder_fury";
const ARC: &str = "arc_lightning";
const LEAPING: &str = "leaping_thunder";
const REACH: &str = "thunders_reach";
const IMPACT: &str = "tectonic_impact";
const VACUUM: &str = "vacuuming_thunder";
/// The nodes that change what a use makes.
const SHAPING: [&str; 5] = [ARC, LEAPING, REACH, IMPACT, VACUUM];
/// Ranks, the sim's hits at the hit split the ranks give and the engine's at the base build's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: &[Gap] = &[(&[(ARC, 3), (LEAPING, 3)], 11.968, 11.900)];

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

fn expected_over(mods: &Mods) -> f32 {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    parity::expected(SKILL, &apply(&[], &tree))
}

/// Damage-weighted hits a use with `ranks` lands at the base build's split.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_over(&mods(ranks))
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
fn a_use_lands_the_arrow_and_its_bolt_one_hit_between_them() {
    let lightning = mods(&[]).elemental;
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 1.) && near(base, 1.) && lightning > 0. && lightning < 1.,
        "sim {sim}, engine {base}, lightning {lightning}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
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
fn a_lightning_node_moves_the_bolts_share_of_the_hit_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected_over(&mods_split(ranks, ranks)), engine(ranks));
        assert!(
            near(got, *sim) && near(engine, *engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
