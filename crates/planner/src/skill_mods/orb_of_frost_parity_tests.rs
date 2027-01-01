//! The engine's dummy hits held to the game's as Orb of Frost's nodes play: the orb's salvos at
//! every icicle count, size, spin and spread the nodes give them, Multicicles' salvo rolls,
//! Glacial Shredder's ring, Enlargening's growing hits and Orb of Duality's smaller orbs.
use super::apply_rolled;
use crate::skill_mods::parity_tests as parity;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "orb_of_frost";
const MULTICICLES: &str = "multicicles";
const SHREDDER: &str = "glacial_shredder";
const CHAINING: &str = "chaining_frost";
const DUALITY: &str = "orb_of_duality";
/// The nodes that move the salvos' hits or add objects that hit.
const GEOMETRY: [&str; 9] = [
    "frost_icicles",
    "frozen_mass",
    "icy_winds",
    "cold_singularity",
    "multicicles",
    "glacial_shredder",
    "enlargening_frost_orb",
    "orb_of_duality",
    "chaining_frost",
];
/// Learned ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
/// Three or more geometry nodes together: the engine adds up the pairs' rows, Chaining Frost's as
/// multipliers (known gap). Under Glacial Shredder the outer half-size orbs' rings reach the dummy
/// only once Frozen Mass and Frost Icicles grow them, which no pair row expresses.
const GAPS: [Gap; 6] = [
    (
        &[("frost_icicles", 5), ("frozen_mass", 5), ("icy_winds", 5)],
        39.,
        41.,
    ),
    (
        &[
            ("frost_icicles", 5),
            ("frozen_mass", 5),
            ("icy_winds", 5),
            ("multicicles", 5),
            ("enlargening_frost_orb", 3),
        ],
        76.56248,
        81.3503,
    ),
    (
        &[
            ("glacial_shredder", 3),
            ("frost_icicles", 5),
            ("frozen_mass", 5),
            ("orb_of_duality", 3),
        ],
        31.,
        15.,
    ),
    (
        &[
            ("chaining_frost", 3),
            ("frost_icicles", 5),
            ("frozen_mass", 5),
        ],
        137.,
        140.0553,
    ),
    (
        &[
            ("chaining_frost", 3),
            ("frost_icicles", 5),
            ("frozen_mass", 5),
            ("icy_winds", 5),
            ("multicicles", 5),
            ("enlargening_frost_orb", 3),
        ],
        339.768,
        327.6948,
    ),
    (
        &[
            ("chaining_frost", 1),
            ("orb_of_duality", 3),
            ("frost_icicles", 5),
        ],
        92.,
        86.3592,
    ),
];

/// The rank of `node` among `ranks`.
fn rank(ranks: &[(&str, u32)], node: &str) -> Option<u32> {
    ranks.iter().find(|(id, _)| *id == node).map(|&(_, r)| r)
}

/// Damage-weighted hits of one cast of `orbs` orbs with `ranks`, Multicicles' salvo rolls
/// coming up as `lucky` says (by orb and salvo).
pub(super) fn sure(
    ranks: &[(&str, u32)],
    orbs: Option<u32>,
    lucky: impl Fn(u32, u32) -> bool,
) -> f32 {
    let made = parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        let orbs = orbs.unwrap_or_else(|| super::orb_count(tree));
        apply_rolled(spawns, tree, orbs, &lucky)
    });
    parity::weighted(&parity::play(SKILL, &made, 1))
}

/// Damage-weighted hits a cast is expected to land: each salvo's Multicicles roll adds its own
/// icicles' hits at its odds.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let miss = sure(ranks, None, |_, _| false);
    let Some(r) = rank(ranks, MULTICICLES) else {
        return miss;
    };
    let odds = parity::cast_odds(CLASS, SKILL, &[(MULTICICLES, r)]);
    let salvos = salvos(ranks);
    let gains = (0..orbs(ranks)).flat_map(|orb| (0..salvos).map(move |salvo| (orb, salvo)));
    let gain = |(orb, salvo): (u32, u32)| sure(ranks, None, |o, s| o == orb && s == salvo) - miss;
    miss + odds * gains.map(gain).sum::<f32>()
}

/// The orbs a cast with `ranks` throws: 1 + Orb of Duality's.
fn orbs(ranks: &[(&str, u32)]) -> u32 {
    let duality = rank(ranks, DUALITY).and_then(|r| {
        let node = parity::nodes(CLASS, SKILL)
            .iter()
            .find(|n| n.id == DUALITY)?;
        Some(node.planner_stat("projectile_count", r))
    });
    1 + duality.unwrap_or(0.).round() as u32
}

/// The salvos each orb of a cast with `ranks` lets out.
fn salvos(ranks: &[(&str, u32)]) -> u32 {
    let made = parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        let orbs = super::orb_count(tree);
        apply_rolled(spawns, tree, orbs, |_, _| false)
    });
    let mut frames: Vec<u32> = made.iter().skip(1).map(|s| s.frame).collect();
    frames.sort_unstable();
    frames.dedup();
    frames.len() as u32
}

/// The engine's damage-weighted hits.
pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Each of `together` whose hits differ between the sim and the engine.
fn misses(together: &[Vec<(&str, u32)>]) -> Vec<String> {
    parity::set_misses(together, expected, engine)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 13.) && near(base, 13.),
        "sim {sim}, engine {base}"
    );
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_move_the_salvos_hits() {
    let mut together = Vec::new();
    for (i, a) in GEOMETRY.iter().enumerate() {
        for b in &GEOMETRY[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_extra_orbs_follow_the_sims_fan() {
    for count in 1..=9 {
        let sim = sure(&[], Some(count), |_, _| false);
        let engine = parity::engine_volley_hits(CLASS, SKILL, &[], Some(count));
        assert!(
            near(sim, engine),
            "{count} orbs: sim {sim}, engine {engine}"
        );
    }
}

/// Glacial Shredder's ring never gets chainBounces (orb Alarm_1 copies no chainBounces), so a
/// shredder that learned Chaining Frost lands the shredder's hits in the game, the sim and the
/// engine alike.
#[test]
fn chaining_frost_leaves_glacial_shredders_ring_alone() {
    let wrong = misses(&pairs(SHREDDER, CHAINING));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Three or more geometry nodes together play off each other in ways the pairs' rows only add
/// up (known gap).
#[test]
fn three_geometry_nodes_together_are_the_pairs_rows_added_up_a_known_gap() {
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

/// The build's extra orbs each bring Glacial Shredder's ring in the game and the sim, but its
/// set_hits replaces the engine's byProjectiles base whatever the orbs (known gap).
#[test]
fn extra_orbs_under_glacial_shredder_stay_one_ring_in_the_engine_a_known_gap() {
    let ranks = [(SHREDDER, 3)];
    let sim = sure(&ranks, Some(2), |_, _| false);
    let engine = parity::engine_volley_hits(CLASS, SKILL, &ranks, Some(2));
    assert!(
        near(sim, 12.) && near(engine, 6.),
        "sim {sim}, engine {engine}"
    );
}

/// The build's extra orbs with Orb of Duality are half-size orbs in the game and the sim, but the
/// engine adds them from the full-size byProjectiles table (known gap).
#[test]
fn extra_orbs_with_orb_of_duality_are_full_size_in_the_engine_a_known_gap() {
    let ranks = [("orb_of_duality", 1)];
    let sim = sure(&ranks, Some(3), |_, _| false);
    let engine = parity::engine_volley_hits(CLASS, SKILL, &ranks, Some(3));
    assert!(
        near(sim, 13.) && near(engine, 28.),
        "sim {sim}, engine {engine}"
    );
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

#[test]
#[ignore]
fn dump_the_sims_pairs() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let mut lines = Vec::new();
    for node in GEOMETRY {
        for r in 0..=top(node) {
            let sim = expected(&[(node, r)]);
            lines.push(format!(
                "{{\"single\": \"{node}\", \"ra\": {r}, \"sim\": {sim}}}"
            ));
        }
    }
    let fan: Vec<String> = (1..=9)
        .map(|n| sure(&[], Some(n), |_, _| false).to_string())
        .collect();
    lines.push(format!("{{\"fan\": [{}]}}", fan.join(", ")));
    for (i, a) in GEOMETRY.iter().enumerate() {
        for b in &GEOMETRY[i + 1..] {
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
