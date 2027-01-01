//! The engine's dummy hits held to the game's as Flash Freeze's nodes play: every roll laid out at
//! its odds (Odds), so a replay gives the mean hits a cast lands. The swing's procs are replayed
//! one at a time, so no replay holds more objects than MAX_LIVE (Swirling Wintershard's salvos
//! come every frame at its granted ranks).
use super::{Odds, cast};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "flash_freeze";
/// Objects a parity replay may hold at once, well under the 256 past which the sim drops some.
const UNCUT: usize = 192;

/// The nodes that change what a cast makes or how its objects hit the dummy.
const SHAPING: [&str; 7] = [
    "excess_cold",
    "fractured_ice",
    "gelid_sequence",
    "eternal_cascade",
    "icicle_bombardment",
    "swirling_wintershard",
    "coldflash_volley",
];

/// Ranks learned, the sim's hits, the engine's hits.
type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Orb builds at their highest ranks: the engine adds the pairs' rows up, while the orb's nodes
/// multiply (more icicles fork more, a longer chain lets more salvos out, each cascade repeats it
/// all).
const GAPS: [Gap; 3] = [
    (
        &[
            ("excess_cold", 5),
            ("fractured_ice", 5),
            ("eternal_cascade", 5),
        ],
        9.870015,
        9.228,
    ),
    (
        &[
            ("gelid_sequence", 5),
            ("eternal_cascade", 5),
            ("icicle_bombardment", 3),
        ],
        20.750004,
        19.0625,
    ),
    (
        &[
            ("excess_cold", 5),
            ("fractured_ice", 5),
            ("gelid_sequence", 5),
            ("eternal_cascade", 5),
            ("icicle_bombardment", 3),
        ],
        25.87003,
        23.5405,
    ),
];

/// `f` of the base spawns and the tree of `mods`, for the first cast.
pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&[Spawn], &Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("flash freeze").spawn;
    f(base, &tree)
}

/// Damage-weighted hits of one replay of `spawns`, held under UNCUT objects at once.
fn weighted(spawns: &[Spawn]) -> f32 {
    let timeline = parity::play(SKILL, spawns, 1);
    let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
    assert!(peak < UNCUT, "{peak} objects at once");
    parity::weighted(&timeline)
}

/// Damage-weighted hits a cast is expected to land, every roll at its odds: the swing, the slash
/// and the volley in one replay, each of the swing's procs in one of its own.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let made = with_mods(&parity::mods(SKILL, ranks), |spawns, tree| {
        cast(spawns, tree, &mut Odds)
    });
    let Some(strike) = made.get(1) else {
        return 0.;
    };
    let bare = Spawn {
        procs: Vec::new(),
        ..strike.clone()
    };
    let mut alone = made.clone();
    alone[1] = bare.clone();
    let base = weighted(&alone);
    let swing = weighted(std::slice::from_ref(&bare));
    let mut frames: Vec<u32> = strike.procs.iter().map(|proc| proc.spawn.frame).collect();
    frames.dedup();
    let each = frames.into_iter().map(|frame| {
        let procs = strike.procs.iter().filter(|proc| proc.spawn.frame == frame);
        let with = Spawn {
            procs: procs.cloned().collect(),
            ..bare.clone()
        };
        weighted(&[with]) - swing
    });
    base + each.sum::<f32>()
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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 4.) && near(base, 4.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_cast() {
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
fn orb_builds_are_the_pairs_rows_added_up_a_known_gap() {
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
    std::fs::write(path, lines.join("\n")).expect("pairs written");
}
