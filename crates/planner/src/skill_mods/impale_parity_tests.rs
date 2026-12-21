//! The engine's dummy hits held to the game's as Impale's nodes play, every roll laid out at its
//! odds (flash_freeze::Odds). The dummy stands at 160 px, the cursor 30 px above it: an impale
//! there hits it once; Hunger of the Demon fans more round the cursor, Via Dolorosa steps them
//! out from the player, the spear flies through the dummy, and each of their hits may make Hell's
//! Ascension's impale and Impaling Flames on it.
use super::{aimed, cast};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

pub(super) const CLASS: &str = "demonspawn";
pub(super) const SKILL: &str = "impale";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;

/// The nodes that move the impales or their hits.
const GEOMETRY: [&str; 5] = [
    "demonic_effect",
    "spiked_fields",
    "hunger_of_the_demon",
    "via_dolorosa",
    "spear_of_amaymon",
];
/// The nodes that change what a cast makes.
const SHAPING: [&str; 7] = [
    "demonic_effect",
    "hells_ascension",
    "impaling_flames",
    "spiked_fields",
    "hunger_of_the_demon",
    "via_dolorosa",
    "spear_of_amaymon",
];
/// Learned ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
/// Three or more geometry nodes together: the engine keeps one pair's row (known gap). Demonic
/// Effect and Spiked Fields' roll both grow the impales, and the spears with them, so together
/// they reach the dummy from further aside, or stride past it sooner, than either pair says.
const GAPS: [Gap; 8] = [
    (
        &[
            ("demonic_effect", 1),
            ("spiked_fields", 1),
            ("hunger_of_the_demon", 1),
        ],
        1.04,
        1.,
    ),
    (
        &[
            ("demonic_effect", 3),
            ("spiked_fields", 5),
            ("hunger_of_the_demon", 3),
        ],
        3.,
        1.4,
    ),
    (
        &[
            ("demonic_effect", 1),
            ("spiked_fields", 1),
            ("via_dolorosa", 1),
        ],
        2.8894,
        2.8434,
    ),
    (
        &[
            ("demonic_effect", 3),
            ("spiked_fields", 5),
            ("via_dolorosa", 3),
        ],
        3.5525,
        4.8314,
    ),
    (
        &[
            ("demonic_effect", 3),
            ("hunger_of_the_demon", 3),
            ("spear_of_amaymon", 3),
        ],
        4.,
        2.,
    ),
    (
        &[
            ("spiked_fields", 5),
            ("hunger_of_the_demon", 3),
            ("spear_of_amaymon", 3),
        ],
        2.4,
        2.,
    ),
    (
        &[
            ("demonic_effect", 3),
            ("spiked_fields", 5),
            ("hunger_of_the_demon", 3),
            ("spear_of_amaymon", 3),
        ],
        4.,
        2.,
    ),
    (
        &[
            ("demonic_effect", 3),
            ("spiked_fields", 5),
            ("hunger_of_the_demon", 3),
            ("via_dolorosa", 3),
            ("spear_of_amaymon", 3),
        ],
        0.6,
        0.,
    ),
];

/// `f` of the tree of `mods`.
pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks`, every roll at its odds.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], &mut Odds))
}

/// The direction of the cursor from the player, which the game aims along.
pub(super) fn cursor_aim() -> f32 {
    TARGET_ABOVE.atan2(DUMMY).to_degrees()
}

/// Damage-weighted hits a cast lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks), 1))
}

/// The same with what starts at the player aimed at the cursor.
pub(super) fn expected_at_cursor(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let spawns = with_mods(&mods, |tree| {
        aimed(tree, [DUMMY, 0.], cursor_aim(), &mut Odds)
    });
    parity::weighted(&parity::play(SKILL, &spawns, 1))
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

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

/// Every pair of ranks of the nodes that shape the use.
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    together
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The geometry nodes of `ranks`, in their order.
fn geometry(ranks: &[(&'static str, u32)]) -> Vec<(&'static str, u32)> {
    let moving = ranks.iter().filter(|(node, _)| GEOMETRY.contains(node));
    moving.copied().collect()
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let known = |set: &[(&'static str, u32)]| GAPS.iter().any(|(gap, ..)| *gap == geometry(set));
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let sets: Vec<_> = sets.into_iter().filter(|set| !known(set)).collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn three_or_more_geometry_nodes_keep_one_pairs_row_a_known_gap() {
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

#[test]
#[ignore]
fn dump_the_sims_hits() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let line = |ranks: &[(&str, u32)]| {
        let named: Vec<String> = ranks.iter().map(|(n, r)| format!("\"{n}\": {r}")).collect();
        format!(
            "{{\"ranks\": {{{}}}, \"sim\": {}, \"ray\": {}, \"engine\": {}}}",
            named.join(", "),
            expected(ranks),
            expected_at_cursor(ranks),
            engine(ranks)
        )
    };
    let mut lines = vec![line(&[])];
    for node in parity::nodes(CLASS, SKILL) {
        for rank in 1..=top(&node.id) {
            lines.push(line(&[(node.id.as_str(), rank)]));
        }
    }
    for ranks in shaping_pairs() {
        lines.push(line(&ranks));
    }
    for set in parity::proc_sets(CLASS, SKILL, &GEOMETRY) {
        lines.push(line(&set));
    }
    std::fs::write(path, lines.join("\n")).expect("hits written");
}
