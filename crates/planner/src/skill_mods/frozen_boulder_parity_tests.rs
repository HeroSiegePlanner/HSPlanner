//! The engine's dummy hits held to the game's as Frozen Boulder's nodes play: the boulder's bounces
//! at every speed, size and bounce count the nodes give it, Pulsing Monolith's novas, Overgrowing
//! Boulder's growth, Rolling Winterstone's roll, Splinter Stones' pieces and Boulder Barrage's fan.
//! The sim draws Demolishing Frostone's roll per cast; the engine averages it into its hit.
use super::apply_rolled;
use crate::skill_mods::parity_tests as parity;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "frozen_boulder";
const DEMOLISHING: &str = "demolishing_frostone";
const PETRIFYING: &str = "petrifying_frost";
const BARRAGE: &str = "boulder_barrage";
/// The nodes that move the boulders' hits or add objects that hit.
const GEOMETRY: [&str; 8] = [
    "boulder_lob",
    "bouncing_slab",
    "expanding_stonefrost",
    "pulsing_monolith",
    "rolling_winterstone",
    "overgrowing_boulder",
    "splinter_stones",
    "boulder_barrage",
];
/// Learned ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
/// Three or more geometry nodes together: the engine adds up the pairs' rows (known gap). With
/// Bouncing Slab the overgrown boulder still has a bounce left when its centre meets the dummy, so
/// Splinter Stones turns it back (its pieces' row is off then) and it also misses the slab's later
/// hits; the slab's row is off from Boulder Lob r2, but at r1 some of its bounces already miss.
const GAPS: [Gap; 5] = [
    (
        &[
            ("bouncing_slab", 2),
            ("overgrowing_boulder", 4),
            ("splinter_stones", 1),
        ],
        15.0454,
        33.0536,
    ),
    (
        &[
            ("boulder_lob", 1),
            ("bouncing_slab", 5),
            ("overgrowing_boulder", 4),
        ],
        15.0454,
        33.0536,
    ),
    (
        &[
            ("boulder_lob", 2),
            ("expanding_stonefrost", 6),
            ("pulsing_monolith", 3),
        ],
        5.1,
        5.625,
    ),
    (
        &[
            ("pulsing_monolith", 5),
            ("overgrowing_boulder", 3),
            ("boulder_barrage", 3),
        ],
        35.4872,
        30.4529,
    ),
    (
        &[
            ("boulder_lob", 5),
            ("bouncing_slab", 5),
            ("expanding_stonefrost", 5),
            ("pulsing_monolith", 5),
            ("overgrowing_boulder", 3),
            ("splinter_stones", 3),
        ],
        11.7033,
        12.548,
    ),
];

/// The rank of `node` among `ranks`.
fn rank(ranks: &[(&str, u32)], node: &str) -> Option<u32> {
    ranks.iter().find(|(id, _)| *id == node).map(|&(_, r)| r)
}

/// Damage-weighted hits of one cast with `ranks` and `projectiles` boulders, Demolishing
/// Frostone's roll coming up `lucky`.
pub(super) fn sure(ranks: &[(&str, u32)], lucky: bool, projectiles: u32) -> f32 {
    let made = parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        apply_rolled(spawns, tree, lucky)
    });
    parity::weighted(&parity::play(SKILL, &made, projectiles))
}

/// Damage-weighted hits a cast is expected to land, Demolishing Frostone's roll at its odds.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let odds = rank(ranks, DEMOLISHING)
        .map_or(0., |r| parity::cast_odds(CLASS, SKILL, &[(DEMOLISHING, r)]));
    let miss = sure(ranks, false, 1);
    if odds > 0. {
        miss + odds * (sure(ranks, true, 1) - miss)
    } else {
        miss
    }
}

/// The engine's damage-weighted hits, Demolishing Frostone's roll averaged into its hit.
pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    let roll = parity::engine_skill_roll(CLASS, SKILL, ranks, DEMOLISHING);
    parity::engine_weighted(CLASS, SKILL, ranks) * roll
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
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

/// Each of `together` whose hits differ between the sim and the engine.
fn misses(together: &[Vec<(&str, u32)>]) -> Vec<String> {
    parity::set_misses(together, expected, engine)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_move_the_boulders_hits() {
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
fn the_engines_extra_boulders_follow_the_sims_fan() {
    for count in 1..=9 {
        let sim = sure(&[], false, count);
        let engine = parity::engine_volley_hits(CLASS, SKILL, &[], Some(count));
        assert!(
            near(sim, engine),
            "{count} boulders: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn demolishing_frostones_roll_on_the_whole_cast_follows_the_engines_average_with_each_node() {
    let mut together = Vec::new();
    for node in GEOMETRY.iter().filter(|node| **node != BARRAGE) {
        together.extend(pairs(DEMOLISHING, node));
    }
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The game adds Demolishing Frostone's 22.5r% to the subtree's LSSD (case 326 L0x3a), which
/// Petrifying Frost's and Boulder Barrage's subtree damage dilute; the engine adds it to the
/// skill-damage pool, which they do not (known gap, as Comet's Molten Aftershock).
#[test]
fn subtree_damage_dilutes_demolishing_frostones_bonus_in_the_game_but_not_the_engine_a_known_gap() {
    for diluting in [PETRIFYING, BARRAGE] {
        let ranks = [(DEMOLISHING, 5), (diluting, 3)];
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(sim < engine - 0.05, "{ranks:?}: sim {sim}, engine {engine}");
    }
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

#[test]
#[ignore]
fn dump_the_sims_pairs() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let mut lines = Vec::new();
    for (i, a) in GEOMETRY.iter().enumerate() {
        for b in &GEOMETRY[i + 1..] {
            for ranks in pairs(a, b) {
                let (sim, engine) = (expected(&ranks), engine(&ranks));
                let [(a, ra), (b, rb)] = [ranks[0], ranks[1]];
                lines.push(format!(
                    "{{\"a\": \"{a}\", \"ra\": {ra}, \"b\": \"{b}\", \"rb\": {rb}, \"sim\": {sim}, \"engine\": {engine}}}"
                ));
            }
        }
    }
    for node in GEOMETRY {
        for r in 0..=top(node) {
            let fan: Vec<String> = (1..=9)
                .map(|n| sure(&[(node, r)], false, n).to_string())
                .collect();
            lines.push(format!(
                "{{\"fan\": \"{node}\", \"ra\": {r}, \"hits\": [{}]}}",
                fan.join(", ")
            ));
        }
    }
    std::fs::write(path, lines.join("\n")).expect("pairs written");
}
