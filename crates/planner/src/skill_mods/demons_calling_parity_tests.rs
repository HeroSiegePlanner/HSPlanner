//! The engine's dummy hits held to the game's as Demon's Calling's nodes play, the once-a-cast
//! rolls (flash_freeze::Odds) and Dark Meteors' laid out at their odds. The dummy stands 96 px out
//! on the aim, inside the pentagram.
use super::cast;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "demon_slayer";
pub(super) const SKILL: &str = "demons_calling";
pub(super) const RADIUS: &str = "pentagram_radius";
pub(super) const METEORS: &str = "dark_meteors";
pub(super) const MIND: &str = "demons_mind";
pub(super) const INFUSED: &str = "hell_infused_aftershock";
pub(super) const UNHOLY: &str = "unholy_aftershock";
pub(super) const SHADOWS: &str = "appearing_from_shadows";
pub(super) const SHOCKWAVE: &str = "pentagram_shockwave";
/// Hellflame Burst's buff 47 is not read yet: its row stays the card's.
const UNREAD: &str = "hellflame_burst";
/// The nodes that change what a cast makes or what its hits make.
const SHAPING: [&str; 7] = [RADIUS, METEORS, MIND, INFUSED, UNHOLY, SHADOWS, SHOCKWAVE];
/// The nodes that leave these gaps as they are: Hell Infused Aftershock's pulse stands past the
/// dummy, and at Pentagram Radius r5 Unholy Aftershock's growth keeps the count.
const KEEPING_THE_GAP: [&str; 2] = [INFUSED, UNHOLY];
/// A lucky Demon's Mind that takes the area to 110% or more with Pentagram Radius (15r + 10r: r4 +
/// r5 and r5 + r4 in the tree) moves Pentagram Shockwave's second pulse off the dummy on those
/// casts; the engine's rows hold for either node alone (known gap).
const GAPS: [Gap; 2] = [
    (&[(RADIUS, 5), (MIND, 5), (SHOCKWAVE, 3)], 3., 3.225),
    (
        &[(RADIUS, 5), (METEORS, 5), (MIND, 5), (SHOCKWAVE, 3)],
        3.3375,
        3.5878,
    ),
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A use with `ranks`, every roll at its odds.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, &mut Odds))
}

/// Damage-weighted hits a use lands on the dummy: each way its rolls go, replayed on its own.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks))
}

/// The engine averages Demon's Mind's roll, which the sim draws as a share of the whole cast, into
/// its hit's subtree damage.
fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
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

/// Every pair of ranks of the nodes that shape the use.
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            together.extend(grid(a, b));
        }
    }
    together
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The gap `set` falls in, the nodes that keep it left out.
fn gap(set: &[(&str, u32)]) -> Option<&'static Gap> {
    let core = set.iter().filter(|(id, _)| !KEEPING_THE_GAP.contains(id));
    let core: Vec<_> = core.copied().collect();
    GAPS.iter().find(|(ranks, ..)| ranks[..] == core[..])
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let wrong: Vec<_> = (wrong.into_iter())
        .filter(|line| !line.starts_with(UNREAD))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let sets: Vec<_> = sets.into_iter().filter(|set| gap(set).is_none()).collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Pentagram Radius' high ranks move the pulses Pentagram Shockwave shifts: every rank of it with
/// every rank of each node but Demon's Mind (the gap below).
#[test]
fn the_engine_follows_the_shockwave_through_every_rank_of_the_radius() {
    let with = [UNHOLY, METEORS, INFUSED, SHADOWS].iter();
    let sets = with.flat_map(|&node| grid(RADIUS, node));
    let shocked = |set: Vec<_>| {
        [1, top(SHOCKWAVE)].map(|rank| [set.clone(), vec![(SHOCKWAVE, rank)]].concat())
    };
    let sets: Vec<_> = sets.flat_map(shocked).collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_lucky_demons_mind_taking_the_area_to_110_percent_shifts_a_pulse_off_the_dummy_a_known_gap() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let pinned = |(ranks, _, _): &Gap| sets.iter().any(|set| set[..] == ranks[..]);
    assert!(GAPS.iter().all(pinned));
    let off: Vec<String> = (sets.iter())
        .filter_map(|ranks| {
            let (_, sim, engine_hits) = gap(ranks)?;
            let (got, engine) = (expected(ranks), engine(ranks));
            let held = near(got, *sim) && near(engine, *engine_hits);
            (!held).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}

#[test]
#[ignore]
fn print_the_grids() {
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            println!("{a} x {b}");
            for ranks in grid(a, b) {
                println!(
                    "{ranks:?}: sim {:.4}, engine {:.4}",
                    expected(&ranks),
                    engine(&ranks)
                );
            }
        }
    }
}
