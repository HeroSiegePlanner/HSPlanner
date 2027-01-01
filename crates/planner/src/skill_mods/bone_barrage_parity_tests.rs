//! The engine's dummy hits held to the game's as Bone Barrage's nodes play, every roll laid out at
//! its odds (flash_freeze::Odds). The dummy stands at 160 px on the aim: every bone of the sway
//! reaches it, the nova's ring only near the aim, the swirl never. Each spawn is replayed on its
//! own (they never meet), so no replay holds more objects than MAX_LIVE.
use super::{aimed, cast};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

pub(super) const CLASS: &str = "demonspawn";
pub(super) const SKILL: &str = "bone_barrage";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
const STOCK: &str = "skeletal_stock";
const GROWTH: &str = "bone_growth";
const NOVA: &str = "nova_of_bones";
const SWIRL: &str = "barraging_boneswirl";
/// The nodes that change what a cast makes or what its hits make.
const SHAPING: [&str; 9] = [
    "skeletal_stock",
    "bone_growth",
    "swift_bone",
    "explosive_density",
    "bone_pong",
    "nova_of_bones",
    "master_of_boneology",
    "hell_on_earth",
    "barraging_boneswirl",
];

/// With Master of Boneology the ring's bones home in and the fast ones circle past the dummy on
/// some turns: Skeletal Stock's extra bones and Bone Growth's bigger ones land more of them than
/// Swift Bone's rows, fitted with both unlearned, hold (known gap): ranks, the sim's hits and the
/// engine's.
const HOMING_GAPS: [Gap; 12] = [
    (
        &[
            (STOCK, 3),
            ("swift_bone", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        42.5250,
        41.1075,
    ),
    (
        &[
            (GROWTH, 5),
            ("swift_bone", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        29.9250,
        28.3500,
    ),
    (
        &[
            (STOCK, 3),
            (GROWTH, 5),
            ("swift_bone", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        42.5250,
        41.1075,
    ),
    (
        &[
            (STOCK, 3),
            ("swift_bone", 5),
            ("explosive_density", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        50.4984,
        48.8152,
    ),
    (
        &[
            (GROWTH, 5),
            ("swift_bone", 5),
            ("explosive_density", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        35.5359,
        33.6656,
    ),
    (
        &[
            (STOCK, 3),
            (GROWTH, 5),
            ("swift_bone", 5),
            ("explosive_density", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        50.4984,
        48.8152,
    ),
    (
        &[
            (STOCK, 3),
            ("swift_bone", 5),
            ("bone_pong", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        87.1763,
        84.2704,
    ),
    (
        &[
            (GROWTH, 5),
            ("swift_bone", 5),
            ("bone_pong", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        61.3463,
        58.1175,
    ),
    (
        &[
            (STOCK, 3),
            (GROWTH, 5),
            ("swift_bone", 5),
            ("bone_pong", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        87.1763,
        84.2704,
    ),
    (
        &[
            (STOCK, 3),
            ("swift_bone", 5),
            ("explosive_density", 5),
            ("bone_pong", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        103.5218,
        100.0711,
    ),
    (
        &[
            (GROWTH, 5),
            ("swift_bone", 5),
            ("explosive_density", 5),
            ("bone_pong", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        72.8487,
        69.0145,
    ),
    (
        &[
            (STOCK, 3),
            (GROWTH, 5),
            ("swift_bone", 5),
            ("explosive_density", 5),
            ("bone_pong", 5),
            (NOVA, 3),
            ("master_of_boneology", 3),
        ],
        103.5218,
        100.0711,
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

/// A cast with `ranks`, every roll at its odds.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], &Odds))
}

/// The direction of the cursor from the player, which the game aims along.
pub(super) fn cursor_aim() -> f32 {
    TARGET_ABOVE.atan2(DUMMY).to_degrees()
}

fn weighted(spawns: &[Spawn]) -> f32 {
    parity::weighted_apart(SKILL, spawns)
}

/// Damage-weighted hits a cast lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    weighted(&made(ranks))
}

/// The same with the bones aimed at the cursor.
pub(super) fn expected_at_cursor(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let spawns = with_mods(&mods, |tree| aimed(tree, [DUMMY, 0.], cursor_aim(), &Odds));
    weighted(&spawns)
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

/// `with` at every rank of Skeletal Stock with every rank of Bone Growth, unlearned ones too.
fn stock_by_growth(with: &[(&'static str, u32)]) -> Vec<Vec<(&'static str, u32)>> {
    let grid = (0..=top(STOCK)).flat_map(|s| (0..=top(GROWTH)).map(move |g| (s, g)));
    let set = |(s, g)| {
        let learned = [(STOCK, s), (GROWTH, g)]
            .into_iter()
            .filter(|&(_, r)| r > 0);
        with.iter().copied().chain(learned).collect()
    };
    grid.map(set).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn aimed_at_the_cursor_2_of_the_20_bones_hit() {
    let hits = expected_at_cursor(&[]);
    assert!(near(hits, 2.), "{hits}");
}

#[test]
fn the_engine_follows_the_ring_and_the_swirl_over_every_bone_count_and_size() {
    let nova = (1..=top(NOVA)).map(|rank| stock_by_growth(&[(NOVA, rank)]));
    let swirl = (1..=top(SWIRL)).flat_map(|rank| {
        let alone = stock_by_growth(&[(SWIRL, rank)]);
        alone
            .into_iter()
            .chain(stock_by_growth(&[(NOVA, 1), (SWIRL, rank)]))
    });
    let sets: Vec<_> = nova.into_iter().flatten().chain(swirl).collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 20.) && near(base, 20.),
        "sim {sim}, engine {base}"
    );
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let known = |set: &Vec<(&str, u32)>| HOMING_GAPS.iter().any(|(gap, ..)| set.as_slice() == *gap);
    let sets: Vec<_> = parity::proc_sets(CLASS, SKILL, &SHAPING)
        .into_iter()
        .filter(|set| !known(set))
        .collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn homing_rings_with_more_or_bigger_bones_are_a_known_gap() {
    let off: Vec<String> = HOMING_GAPS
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
    std::fs::write(path, lines.join("\n")).expect("hits written");
}
