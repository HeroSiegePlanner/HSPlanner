//! The engine's dummy hits held to the game's as Frost Sunder's nodes play: every roll laid out at
//! its odds (Odds), each wave replayed on its own, so no replay holds more objects than MAX_LIVE
//! (Gelid Riptide's waves of Unstoppable Assault's spirals reach 238 icicles at its granted ranks).
//! Frostbite stays out: the engine deals it as its ailment, not as hits.
use super::cast;
use crate::skill_effects::Proc;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "frost_sunder";
const SHRAPNEL: &str = "frost_shrapnel";
const ONSLAUGHT: &str = "frost_sunder_onslaught";
const FROZEN: &str = "frozen_to_the_core";
const VORTEX: &str = "dissecting_vortex";
const RIPTIDE: &str = "gelid_riptide";
const ASSAULT: &str = "unstoppable_assault";
/// Objects a parity replay may hold at once, well under the 256 past which the sim drops some.
const UNCUT: usize = 192;

/// The nodes that change what a cast makes or how its objects hit the dummy.
const SHAPING: [&str; 6] = [SHRAPNEL, ONSLAUGHT, FROZEN, VORTEX, RIPTIDE, ASSAULT];

/// `f` of the base spawns and the tree of `mods`, for the first cast.
pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&[Spawn], &Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("frost sunder").spawn;
    f(base, &tree)
}

/// `spawn` and all it makes without frostbite.
fn bare(spawn: &Spawn) -> Spawn {
    let procs = spawn.procs.iter().map(|proc| Proc {
        spawn: bare(&proc.spawn),
        ..proc.clone()
    });
    Spawn {
        frostbite: None,
        on_end: spawn.on_end.iter().map(bare).collect(),
        procs: procs.collect(),
        ..spawn.clone()
    }
}

/// Damage-weighted hits of one replay of `spawns`, held under UNCUT objects at once.
fn weighted(spawns: &[Spawn]) -> f32 {
    let timeline = parity::play(SKILL, spawns, 1);
    let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
    assert!(peak < UNCUT, "{peak} objects at once");
    parity::weighted(&timeline)
}

/// Damage-weighted hits a cast is expected to land, every roll at its odds: the swing and each
/// wave in a replay of its own (nothing a wave makes meets another's).
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let made = with_mods(&parity::mods(SKILL, ranks), |spawns, tree| {
        cast(spawns, tree, &mut Odds)
    });
    let made: Vec<Spawn> = made.iter().map(bare).collect();
    let mut frames: Vec<u32> = made.iter().map(|spawn| spawn.frame).collect();
    frames.sort_unstable();
    frames.dedup();
    let wave = |frame: u32| {
        let at: Vec<Spawn> = made.iter().filter(|s| s.frame == frame).cloned().collect();
        weighted(&at)
    };
    frames.into_iter().map(wave).sum()
}

pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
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

/// The sets whose rows the engine gates on three nodes: Gelid Riptide's waves of Dissecting
/// Vortex's returns, and of Unstoppable Assault's spirals with Frost Shrapnel's icicles.
fn triples() -> Vec<Vec<(&'static str, u32)>> {
    let returns = pairs(FROZEN, RIPTIDE).into_iter().map(|mut ranks| {
        ranks.push((VORTEX, 1));
        ranks
    });
    let spirals = pairs(ASSAULT, RIPTIDE).into_iter().flat_map(|ranks| {
        (1..=top(SHRAPNEL)).map(move |s| [ranks.clone(), vec![(SHRAPNEL, s)]].concat())
    });
    returns.chain(spirals).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 5.) && near(base, 5.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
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
fn the_engine_follows_every_set_of_three_or_more_shaping_nodes() {
    // Onslaught multiplies every icicle hit, the swing taken back out; the waves, the returns and
    // the spiral add up inside it.
    let wrong = parity::set_misses(&parity::proc_sets(CLASS, SKILL, &SHAPING), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_waves_of_the_returns_and_of_the_spirals_at_every_rank() {
    let wrong = parity::set_misses(&triples(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore]
fn dump_the_sims_pairs() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let mut lines = Vec::new();
    for node in SHAPING {
        for r in 0..=top(node) {
            let sim = expected(&[(node, r)]);
            lines.push(format!(
                "{{\"single\": \"{node}\", \"ra\": {r}, \"sim\": {sim}}}"
            ));
        }
    }
    for (i, a) in SHAPING.iter().enumerate() {
        for b in &SHAPING[i + 1..] {
            for ranks in pairs(a, b) {
                let sim = expected(&ranks);
                let [(a, ra), (b, rb)] = [ranks[0], ranks[1]];
                lines.push(format!(
                    "{{\"a\": \"{a}\", \"ra\": {ra}, \"b\": \"{b}\", \"rb\": {rb}, \"sim\": {sim}}}"
                ));
            }
        }
    }
    for ranks in triples() {
        let sim = expected(&ranks);
        let [(a, ra), (b, rb), (c, rc)] = [ranks[0], ranks[1], ranks[2]];
        lines.push(format!(
            "{{\"a\": \"{a}\", \"ra\": {ra}, \"b\": \"{b}\", \"rb\": {rb}, \"c\": \"{c}\", \"rc\": {rc}, \"sim\": {sim}}}"
        ));
    }
    std::fs::write(path, lines.join("\n")).expect("pairs written");
}
