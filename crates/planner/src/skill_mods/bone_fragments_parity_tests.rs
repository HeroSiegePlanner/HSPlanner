//! The engine's dummy hits held to the game's as Bone Fragments' nodes play, every roll laid out
//! at its odds (flash_freeze::Odds), so the dummy bleeds whenever Blood Dipped Fragments is
//! learned. The dummy stands at 160 px: the 0° fragment stops in it, the ±8° ones graze it and fly
//! on, wider ones miss; Smart Bone homes them all in, the altar shoots them at it from 30 px. Each
//! spawn is replayed on its own (they never meet), so no replay holds more objects than MAX_LIVE.
use super::{aimed, cast};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

pub(super) const CLASS: &str = "demonspawn";
pub(super) const SKILL: &str = "bone_fragments";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
/// What the altar's shots hold past 15 fragments, Heterotopic Ossification's and Bone Frenzy's
/// together: the outermost of 17 fly past the dummy (two with Demon's Fury), the rows land all.
const FANNED: [(&str, u32); 3] = [
    ("heterotopic_ossification", 2),
    ("bone_frenzy", 5),
    ("bone_altar", 3),
];
/// The sim's share of the engine's hits on those sets: 88 of 90, 86 of 90 with Demon's Fury.
const FANNED_SHARES: [f32; 2] = [88. / 90., 86. / 90.];
/// The nodes that change what a cast makes or what its hits make.
const SHAPING: [&str; 11] = [
    "heterotopic_ossification",
    "bone_frenzy",
    "bone_cannonade",
    "demons_fury",
    "blood_dipped_fragments",
    "exoskeletal",
    "bloodshed",
    "sharp_bonerangs",
    "demons_grip",
    "bone_altar",
    "smart_bone",
];

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks`, every roll at its odds, the dummy bleeding if it can.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], &mut Odds))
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

/// The same with the volleys aimed at the cursor.
pub(super) fn expected_at_cursor(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let spawns = with_mods(&mods, |tree| {
        aimed(tree, [DUMMY, 0.], cursor_aim(), &mut Odds)
    });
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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 3.) && near(base, 3.), "sim {sim}, engine {base}");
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
    let fanned = |set: &[(&str, u32)]| FANNED.iter().all(|node| set.contains(node));
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let sets: Vec<_> = sets.into_iter().filter(|set| !fanned(set)).collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_altars_widest_shots_land_88_or_86_of_the_engines_90() {
    let fanned = |set: &Vec<(&str, u32)>| FANNED.iter().all(|node| set.contains(node));
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let off: Vec<String> = (sets.iter().filter(|set| fanned(set)))
        .filter_map(|ranks| {
            let (sim, engine) = (expected(ranks), engine(ranks));
            let known = FANNED_SHARES
                .iter()
                .any(|share| (sim / engine - share).abs() < 1e-4);
            (!known).then(|| format!("{ranks:?}: sim {sim}, engine {engine}"))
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
