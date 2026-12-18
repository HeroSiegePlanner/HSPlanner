//! The engine's dummy hits held to the game's as Noxious Strike's nodes play, over a turn of
//! playerEffect[79] with Noxious Duality's roll at its odds. Every swing lands on the dummy; the
//! throwing uses' bolts, gas and pools deal only the hit's poison part. Each swing is replayed on
//! its own, so no replay holds more objects than MAX_LIVE.
use super::{cast, turn};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "amazon";
pub(super) const SKILL: &str = "noxious_strike";
const BOLTS: &str = "noxious_bolts";
const SPEARS: &str = "spinning_speartips";
const TOXINS: &str = "explosive_toxins";
const SEQUENCE: &str = "noxious_sequence";
const DUALITY: &str = "noxious_duality";
/// The planner's volley before items: the skill sets no base projectiles, so Noxious Bolts and
/// items count from one.
const VOLLEY: u32 = 1;
/// The nodes that change what a use makes.
const SHAPING: [&str; 5] = [BOLTS, SPEARS, TOXINS, SEQUENCE, DUALITY];
/// Ranks, the sim's hits at the hit split the ranks give and the engine's: a node raising the
/// poison part raises the bolts', gas's and pool's share of the hit, where the engine's rows hold
/// the base build's split.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: &[Gap] = &[
    (&[("glimmering_venom", 8)], 1.9395, 1.89),
    (&[("elemental_fragmentation", 6)], 1.9668, 1.89),
];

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
/// count hits at that split, as its base does.
pub(super) fn mods(ranks: &[(&str, u32)]) -> Mods {
    mods_split(ranks, &[])
}

/// The `n`-th cast over `mods` with `extra` bolts, Noxious Duality's roll at its odds.
fn made_over(mods: &Mods, extra: u32, n: u64) -> Vec<Spawn> {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: n,
    };
    cast(&tree, extra, &mut Odds)
}

pub(super) fn made_with(ranks: &[(&str, u32)], extra: u32, n: u64) -> Vec<Spawn> {
    made_over(&mods(ranks), extra, n)
}

pub(super) fn made(ranks: &[(&str, u32)], n: u64) -> Vec<Spawn> {
    made_with(ranks, 0, n)
}

/// Damage-weighted hits a use over `mods` lands over a turn with `extra` bolts, every roll at its
/// odds.
fn expected_over(mods: &Mods, extra: u32) -> f32 {
    let uses = turn(mods);
    let one = |n: u64| parity::weighted_apart(SKILL, &made_over(mods, extra, n));
    (0..uses).map(one).sum::<f32>() / uses as f32
}

pub(super) fn expected_with(ranks: &[(&str, u32)], extra: u32) -> f32 {
    expected_over(&mods(ranks), extra)
}

pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_with(ranks, 0)
}

/// The same at the hit split `ranks` give.
fn expected_split(ranks: &[(&str, u32)]) -> f32 {
    expected_over(&mods_split(ranks, ranks), 0)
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
fn a_turn_lands_two_swings_and_a_third_with_its_poison_bolts() {
    let elemental = mods(&[]).elemental;
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 1. + elemental) && near(sim, base),
        "sim {sim}, engine {base}, poison part {elemental}"
    );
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
fn the_engines_item_projectiles_follow_the_sims_volleys() {
    let sets = [
        vec![],
        vec![(BOLTS, 2)],
        vec![(SEQUENCE, 2)],
        vec![(TOXINS, 1)],
        vec![(SEQUENCE, 3), (TOXINS, 1)],
        vec![
            (BOLTS, 8),
            (SPEARS, 6),
            (TOXINS, 6),
            (SEQUENCE, 6),
            (DUALITY, 8),
        ],
    ];
    for extra in 0..=8 {
        let sim = |ranks: &[(&str, u32)]| expected_with(ranks, extra);
        let engine = |ranks: &[(&str, u32)]| {
            parity::engine_volley_hits(CLASS, SKILL, ranks, Some(VOLLEY + extra))
        };
        let wrong = parity::set_misses(&sets, sim, engine);
        assert!(wrong.is_empty(), "{extra} items:\n{}", wrong.join("\n"));
    }
}

#[test]
fn a_poison_node_moves_the_bolts_share_of_the_hit_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (expected_split(ranks), engine(ranks));
        assert!(
            near(got, *sim) && near(engine, *engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
