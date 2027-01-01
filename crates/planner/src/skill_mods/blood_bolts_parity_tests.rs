//! The engine's dummy hits held to the game's as Blood Bolts' nodes play. The dummy stands at
//! 160 px on the aim: the middle bolt of each volley reaches it, every bolt once they home. Each
//! spawn is replayed on its own (they never meet), so no replay holds more objects than MAX_LIVE.
use super::{aimed, cast};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Spawn, TARGET_ABOVE};

pub(super) const CLASS: &str = "demonspawn";
pub(super) const SKILL: &str = "blood_bolts";
/// The dummy's distance from the player (skill-fx).
pub(super) const DUMMY: f32 = 160.;
pub(super) const HEMOGLOBIN: &str = "high_hemoglobin";
pub(super) const VOLUME: &str = "volume_increase";
pub(super) const ADRENALINE: &str = "adrenaline_secretion";
pub(super) const METABOLISM: &str = "advanced_metabolism";
pub(super) const SENTRY: &str = "demon_sentry";
pub(super) const BLOODSHED: &str = "bloodshed";
pub(super) const MARK: &str = "mark_of_the_demon";
pub(super) const WAVE: &str = "wave_of_blood";
/// The nodes that change what a cast makes.
const SHAPING: [&str; 8] = [
    HEMOGLOBIN, VOLUME, ADRENALINE, METABOLISM, SENTRY, BLOODSHED, MARK, WAVE,
];
/// Demon Sentry 4 at Volume Increase 2 and Adrenaline's granted rank 6 (9.5 px a frame): some
/// demons' ±10° bolts graze the dummy and step over it between frames (known gap). The sim's hits
/// and the engine's by High Hemoglobin's rank.
const GRAZING: [(f32, f32); 7] = [
    (9., 11.),
    (16., 19.),
    (20., 25.),
    (27., 33.),
    (34., 41.),
    (38., 47.),
    (45., 55.),
];
/// The demons' 15 s cooldown gates the uses (GetTalentCooldown 0x2c).
const COOLDOWN: f64 = 15.;

pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// A cast with `ranks`.
pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, [DUMMY, 0.]))
}

/// The direction of the cursor from the player, which the game aims along.
fn cursor_aim() -> f32 {
    TARGET_ABOVE.atan2(DUMMY).to_degrees()
}

/// Hits a cast lands on the dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks))
}

/// The same with the volleys aimed at the cursor.
fn expected_at_cursor(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let spawns = with_mods(&mods, |tree| aimed(tree, [DUMMY, 0.], cursor_aim()));
    parity::weighted_apart(SKILL, &spawns)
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

/// `with` at every rank of each of `nodes`, unlearned ones too.
fn grid(with: &[(&'static str, u32)], nodes: &[&'static str]) -> Vec<Vec<(&'static str, u32)>> {
    nodes.iter().fold(vec![with.to_vec()], |sets, &node| {
        let ranked = |set: Vec<(&'static str, u32)>| {
            (0..=top(node)).map(move |rank| {
                let learned = (rank > 0).then_some((node, rank));
                set.iter().copied().chain(learned).collect::<Vec<_>>()
            })
        };
        sets.into_iter().flat_map(ranked).collect()
    })
}

/// Every pair of ranks of the nodes that shape the use.
fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            together.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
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
    assert!(near(expected_at_cursor(&[]), 3.));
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
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_sim_over_the_demons_and_the_homing_volleys() {
    let demons = [vec![], vec![(METABOLISM, 1)]]
        .iter()
        .flat_map(|with| grid(with, &[SENTRY, HEMOGLOBIN, VOLUME]))
        .collect::<Vec<_>>();
    let homing = grid(&[(METABOLISM, 1)], &[HEMOGLOBIN, ADRENALINE, VOLUME]);
    let wrong = parity::set_misses(&[demons, homing].concat(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn grazing_demon_bolts_at_adrenalines_rank_6_are_a_known_gap() {
    let off: Vec<String> = (0..)
        .zip(GRAZING)
        .filter_map(|(hemoglobin, (sim, engine_hits))| {
            let mut ranks = vec![(SENTRY, 4), (VOLUME, 2), (ADRENALINE, 6)];
            ranks.extend((hemoglobin > 0).then_some((HEMOGLOBIN, hemoglobin)));
            let (got, engine) = (expected(&ranks), engine(&ranks));
            let pinned = near(got, sim) && near(engine, engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}

#[test]
fn the_demons_of_a_use_land_all_their_hits_once_a_cooldown() {
    let perf = parity::performance(CLASS, SKILL, &[(SENTRY, 1), (METABOLISM, 1)], None);
    let steps = perf.calculation();
    let rate = steps.iter().find(|s| s.label() == "Actions per second");
    assert_eq!(perf.entity_count, None);
    assert_eq!(perf.hits_per_cast, Some((44., 44.)));
    assert!(rate.is_some_and(|step| (step.value().1 - 1. / COOLDOWN).abs() < 1e-9));
}

#[test]
#[ignore]
fn print_the_grids() {
    for set in grid(&[(METABOLISM, 1)], &[HEMOGLOBIN, ADRENALINE, VOLUME]) {
        println!("HOM {set:?} {}", expected(&set));
    }
    for with in [vec![], vec![(METABOLISM, 1)]] {
        for set in grid(&with, &[SENTRY, HEMOGLOBIN, VOLUME, ADRENALINE]) {
            if set.iter().any(|(node, _)| *node == SENTRY) {
                println!("DEM {set:?} {}", expected(&set));
            }
        }
    }
}
