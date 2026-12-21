//! The engine's dummy hits held to the game's as Slaying Riffs' nodes play, each use averaged over
//! the sweep's three places and the seven irandom(±3) offsets of its notes.
use super::{CASTS, cast, stands};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

pub(super) const CLASS: &str = "bard";
pub(super) const SKILL: &str = "slaying_riffs";
const JITTER: i32 = 3;
const MULTIPICKING: &str = "multipicking";
const SPLITTING: &str = "splitting_sound";
const BURSTING: &str = "bursting_sound";
const ECHOING: &str = "echoing_sound_wall";
const SATANIC: &str = "satanic_notes";
const SYMPHONY: &str = "symphony_of_destruction";
/// The nodes that add notes or roll on them.
const PROCS: [&str; 3] = [SPLITTING, ECHOING, SATANIC];
/// Nodes whose rows keep a gap, pinned below: Multipicking's and Symphony's volleys leave the
/// amplifier at the exe's heading and mostly miss, an open in-game question (aimed at the enemy
/// they all land); Satanic Notes and Splitting Sound scale the base use and Bursting drops its
/// note, which the card counts 0.8 where the sim lands 12/21.
const GAPPED: [&str; 5] = [MULTIPICKING, SYMPHONY, SATANIC, SPLITTING, BURSTING];
/// The base use, sim and engine: the pulse 0.5, the explosion 0.5 (card 0.45) and the note on 12
/// of the 21 sweep places and offsets (card 0.8).
const BASE: (f32, f32) = (1.5714, 1.75);
/// What Bursting leaves: the pulse and the explosion.
const BURST: (f32, f32) = (1., 0.95);
/// Splitting Sound's two notes at 4 % a rank on a note's hit.
const SPLITS: f32 = 0.08;
/// Multipicking r1-8 and Symphony r1-6 over the base use: the sim with the amplifier's notes at
/// the exe's heading, the sim with them aimed at the dummy, and the engine (the card's).
type Grid = (f32, f32, f32);
const MULTIPICKING_GRID: [Grid; 8] = [
    (0., 1., 0.52),
    (0., 2., 1.04),
    (0., 3., 1.84),
    (0., 4., 2.36),
    (0., 5., 2.88),
    (0., 6., 3.68),
    (0., 6., 4.2),
    (0., 6., 4.72),
];
const SYMPHONY_GRID: [Grid; 6] = [
    (1.0952, 15.0952, 7.2),
    (3.2857, 23.8571, 9.2),
    (5.5238, 34.7143, 11.2),
    (11.0952, 47.4286, 13.2),
    (13.0952, 54.4286, 15.2),
    (18.0952, 61.4286, 17.2),
];

/// The `n`-th use of `ranks`, every note `jitter`° off, the amplifier's notes `aimed` or not.
pub(super) fn made_as(ranks: &[(&str, u32)], n: u64, aimed: bool, jitter: f32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: n,
    };
    let base = &skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, aimed, || jitter)
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_as(ranks, 0, false, 0.)
}

/// Damage-weighted hits a use is expected to land, over the sweep's places and the offsets.
fn expected_as(ranks: &[(&str, u32)], aimed: bool) -> f32 {
    let uses = (0..CASTS).flat_map(|n| (-JITTER..=JITTER).map(move |d| (n, d)));
    let hits: Vec<f32> = uses
        .map(|(n, d)| parity::expected(SKILL, &made_as(ranks, n, aimed, d as f32)))
        .collect();
    hits.iter().sum::<f32>() / hits.len() as f32
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_as(ranks, false)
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

/// The hits `ranks` add together past what each of its nodes adds alone.
fn beyond(ranks: &[(&str, u32)], hits: impl Fn(&[(&str, u32)]) -> f32) -> f32 {
    let base = hits(&[]);
    let alone: f32 = ranks.iter().map(|&node| hits(&[node]) - base).sum();
    hits(ranks) - base - alone
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let gapped = |line: &&String| {
        GAPPED
            .iter()
            .any(|node| line.starts_with(&format!("{node} ")))
    };
    let open: Vec<&String> = wrong.iter().filter(|line| !gapped(line)).collect();
    assert!(open.is_empty(), "\n{open:#?}");
}

#[test]
fn the_base_note_is_a_known_gap_that_satanic_splitting_and_bursting_carry() {
    let (sim, card) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE.0) && near(card, BASE.1),
        "sim {sim}, engine {card}"
    );
    let notes = (BASE.0 - BURST.0, BASE.1 - BURST.1);
    for rank in 1..=top(BURSTING) {
        let ranks = [(BURSTING, rank)];
        let (got, engine) = (expected(&ranks), engine(&ranks));
        let wrong = !near(got, BURST.0) || !near(engine, BURST.1);
        assert!(!wrong, "bursting r{rank}: sim {got}, engine {engine}");
    }
    for rank in 1..=top(SATANIC) {
        let ranks = [(SATANIC, rank)];
        let (got, engine) = (expected(&ranks) - sim, engine(&ranks) - card);
        let wrong = !near(got, BASE.0) || !near(engine, BASE.1);
        assert!(!wrong, "satanic r{rank}: sim {got}, engine {engine}");
    }
    for rank in 1..=top(SPLITTING) {
        let ranks = [(SPLITTING, rank)];
        let split = SPLITS * rank as f32;
        let (got, engine) = (expected(&ranks) - sim, engine(&ranks) - card);
        let wrong = !near(got, split * notes.0) || !near(engine, split * notes.1);
        assert!(!wrong, "splitting r{rank}: sim {got}, engine {engine}");
    }
}

#[test]
fn the_amplifiers_volleys_keep_the_cards_hits_an_open_question() {
    let base = (expected_as(&[], false), expected_as(&[], true), engine(&[]));
    for (node, grid) in [
        (MULTIPICKING, &MULTIPICKING_GRID[..]),
        (SYMPHONY, &SYMPHONY_GRID),
    ] {
        assert_eq!(grid.len() as u32, top(node), "{node}");
        for (rank, &(literal, aimed, card)) in (1..).zip(grid) {
            let ranks = [(node, rank)];
            let got = (
                expected_as(&ranks, false) - base.0,
                expected_as(&ranks, true) - base.1,
                engine(&ranks) - base.2,
            );
            let wrong = !near(got.0, literal) || !near(got.1, aimed) || !near(got.2, card);
            assert!(!wrong, "{node} r{rank}: {got:?}");
        }
    }
}

#[test]
fn the_engine_follows_the_nodes_on_the_notes_together() {
    let ranks = |node: &str| [1, top(node) - parity::GRANTED, top(node)];
    let mut sets = Vec::new();
    for (i, &a) in PROCS.iter().enumerate() {
        for &b in &PROCS[i + 1..] {
            for (ra, rb) in ranks(a)
                .into_iter()
                .flat_map(|ra| ranks(b).map(|rb| (ra, rb)))
            {
                sets.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    sets.extend(parity::proc_sets(CLASS, SKILL, &PROCS));
    let together = |hits: fn(&[(&str, u32)]) -> f32| move |r: &[(&str, u32)]| beyond(r, hits);
    let wrong = parity::set_misses(&sets, together(expected), together(engine));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn bursting_leaves_the_pulse_and_the_explosion_whatever_rides_the_notes() {
    for set in 0u32..1 << PROCS.len() {
        let rides = (PROCS.iter().enumerate()).filter(|(i, _)| set & (1 << i) != 0);
        let mut ranks: Vec<(&str, u32)> = rides.map(|(_, &node)| (node, top(node))).collect();
        ranks.push((BURSTING, top(BURSTING)));
        let doubled = if set & (1 << 2) != 0 { 2. } else { 1. };
        let (got, engine) = (expected(&ranks), engine(&ranks));
        let wrong = !near(got, BURST.0 * doubled) || !near(engine, BURST.1 * doubled);
        assert!(!wrong, "{ranks:?}: sim {got}, engine {engine}");
    }
}

#[test]
fn the_amplifier_stands_the_parity_builds_recast() {
    let perf = parity::performance(CLASS, SKILL, &[], None);
    let rate = perf.skill_costs[SKILL].cast_rate_max.expect("a use rate");
    assert_eq!(stands(&made(&[])[0]), (60. / rate).round() as u32, "{rate}");
}

#[test]
fn the_biggest_use_stays_under_the_sims_cut() {
    let biggest = [
        (MULTIPICKING, 8),
        (SPLITTING, 8),
        (ECHOING, 6),
        (SATANIC, 6),
        (SYMPHONY, 6),
    ];
    let spawns: Vec<Spawn> = made_as(&biggest, 0, true, 0.)
        .iter()
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect();
    let timeline = parity::play(SKILL, &spawns, 1);
    let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
    assert!(peak < parity::UNCUT, "{peak} objects at once");
}

#[test]
#[ignore = "prints both readings of the amplifier's notes"]
fn dump() {
    let (base, aimed_base, engine_base) = (expected(&[]), expected_as(&[], true), engine(&[]));
    println!("base: sim {base:.4}, aimed {aimed_base:.4}, engine {engine_base:.4}");
    for node in parity::nodes(CLASS, SKILL) {
        for rank in 1..=node.max_rank + parity::GRANTED {
            let ranks = [(node.id.as_str(), rank)];
            println!(
                "{} r{rank}: sim {:.4}, aimed {:.4}, engine {:.4}",
                node.id,
                expected(&ranks) - base,
                expected_as(&ranks, true) - aimed_base,
                engine(&ranks) - engine_base
            );
        }
    }
}
