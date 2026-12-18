//! The engine's dummy hits held to the game's as Sacrilegious Symphony's nodes play: a salvo's
//! notes counted at the share of irandom(360)'s directions that reach the dummy, the spiral
//! averaged over where the dummy stands around it.
use std::sync::LazyLock;

use super::{DIRECTIONS, NOTE, cast};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

pub(super) const CLASS: &str = "bard";
pub(super) const SKILL: &str = "sacrilegious_symphony";
const ANXIETY: &str = "symphony_of_anxiety";
const ENCORE: &str = "sacrilegious_encore";
const DESTRUCTION: &str = "symphony_of_destruction";
const SPIRALING: &str = "spiraling_to_insanity";
/// Where the dummy stands around the spiral: this many turns of its first note, evenly.
const TURNS: u32 = 72;
/// How far TURNS turns keep from the mean over 360, which the engine holds.
const TURN_ROUNDING: f32 = 0.1;
/// Nodes whose rows keep a gap, pinned below: Anxiety's salvos hold the card's share of a note
/// like the base, and Spiraling sets the whole use, held to the sim's whole use.
const GAPPED: [&str; 2] = [ANXIETY, SPIRALING];
/// The base use, sim and engine: the pulse and 25 notes, each on 22 of the 361 directions
/// (card 22.5/360).
const BASE: (f32, f32) = (2.5235, 2.56);
const CARD_NOTE: f32 = 0.0625;
const SALVO: f32 = 5.;
/// Salvos Anxiety's faster swing leaves out, by rank.
const ANXIETY_SALVOS: [f32; 8] = [0., 1., 1., 1., 2., 2., 2., 2.];
/// Spiraling with Anxiety, the sim's whole use: Anxiety's pace moves the spiral's hits, the
/// engine keeps Spiraling's own, an open question while the S11 clear rule waits for the game.
const SPIRAL_ANXIETY: [((u32, u32), f32); 4] = [
    ((1, 3), 16.0556),
    ((3, 3), 25.875),
    ((3, 8), 35.2639),
    ((6, 8), 59.7361),
];

/// Damage-weighted hits of one salvo note over the directions irandom(360) rolls.
static NOTE_HITS: LazyLock<f32> = LazyLock::new(|| {
    let hits = (0..DIRECTIONS).map(|d| {
        let made = made_as(&[], 0., d as f32);
        let note = made
            .iter()
            .find(|s| s.object == NOTE)
            .expect("a salvo note");
        parity::expected(SKILL, std::slice::from_ref(note))
    });
    hits.sum::<f32>() / DIRECTIONS as f32
});

/// A use of `ranks`, its spiral turned `turn`° and its salvos' notes `direction`° out.
pub(super) fn made_as(ranks: &[(&str, u32)], turn: f32, direction: f32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, turn, || direction)
}

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    made_as(ranks, 0., 0.)
}

/// Damage-weighted hits a use is expected to land.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    if ranks
        .iter()
        .any(|&(node, rank)| node == SPIRALING && rank > 0)
    {
        let turned = |k| parity::expected(SKILL, &made_as(ranks, (360 * k / TURNS) as f32, 0.));
        return (0..TURNS).map(turned).sum::<f32>() / TURNS as f32;
    }
    let (notes, rest): (Vec<Spawn>, Vec<Spawn>) =
        made(ranks).into_iter().partition(|s| s.object == NOTE);
    parity::expected(SKILL, &rest) + notes.len() as f32 * *NOTE_HITS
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
fn the_base_and_anxietys_salvos_keep_the_cards_share_of_a_note() {
    let (sim, card) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE.0) && near(card, BASE.1),
        "sim {sim}, engine {card}"
    );
    assert_eq!(ANXIETY_SALVOS.len() as u32, top(ANXIETY));
    for (rank, salvos) in (1..).zip(ANXIETY_SALVOS) {
        let ranks = [(ANXIETY, rank)];
        let (got, engine) = (expected(&ranks) - sim, engine(&ranks) - card);
        let notes = SALVO * salvos;
        let wrong = !near(got, -notes * *NOTE_HITS) || !near(engine, -notes * CARD_NOTE);
        assert!(!wrong, "anxiety r{rank}: sim {got}, engine {engine}");
    }
}

#[test]
fn destructions_waves_add_a_hit_for_every_pulse_echoes_included() {
    for encore in 0..=top(ENCORE) {
        let pulses = (2 * encore).max(1) as f32;
        for destruction in [1, top(DESTRUCTION)] {
            let alone = [(ENCORE, encore)];
            let waved = [(ENCORE, encore), (DESTRUCTION, destruction)];
            let got = expected(&waved) - expected(&alone);
            let card = engine(&waved) - engine(&alone);
            let wrong = !near(got, pulses) || !near(card, pulses);
            assert!(!wrong, "{waved:?}: sim {got}, engine {card}");
        }
    }
}

#[test]
fn spiraling_is_the_whole_use_whatever_else_is_learned() {
    for rank in 1..=top(SPIRALING) {
        let ranks = [(SPIRALING, rank)];
        let (got, card) = (expected(&ranks), engine(&ranks));
        assert!(
            (got - card).abs() < TURN_ROUNDING,
            "r{rank}: sim {got}, engine {card}"
        );
    }
    let alone = [(SPIRALING, 2)];
    let crowded = [
        (SPIRALING, 2),
        (ENCORE, top(ENCORE)),
        (DESTRUCTION, top(DESTRUCTION)),
        ("echoing_riffs", 8),
    ];
    assert!(near(expected(&crowded), expected(&alone)));
    assert!(near(engine(&crowded), engine(&alone)));
}

#[test]
fn spiraling_with_anxiety_keeps_spiralings_own_hits_an_open_question() {
    for ((spiral, anxiety), sim) in SPIRAL_ANXIETY {
        let ranks = [(SPIRALING, spiral), (ANXIETY, anxiety)];
        let got = expected(&ranks);
        assert!(near(got, sim), "{ranks:?}: sim {got}");
        assert!(near(engine(&ranks), engine(&[(SPIRALING, spiral)])));
    }
}

#[test]
fn the_biggest_use_stays_under_the_sims_cut() {
    let echoed = [
        (ENCORE, top(ENCORE)),
        (DESTRUCTION, top(DESTRUCTION)),
        ("echoing_riffs", 8),
    ];
    for ranks in [&echoed[..], &[(SPIRALING, top(SPIRALING))]] {
        let timeline = parity::play(SKILL, &made(ranks), 1);
        let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
        assert!(peak < parity::UNCUT, "{ranks:?}: {peak} objects at once");
    }
}

#[test]
#[ignore = "prints the sim's and the engine's hits"]
fn dump() {
    let (base, engine_base) = (expected(&[]), engine(&[]));
    println!(
        "note {:.4}, base: sim {base:.4}, engine {engine_base:.4}",
        *NOTE_HITS
    );
    for node in parity::nodes(CLASS, SKILL) {
        for rank in 1..=node.max_rank + parity::GRANTED {
            let ranks = [(node.id.as_str(), rank)];
            let (sim, card) = (expected(&ranks) - base, engine(&ranks) - engine_base);
            println!("{} r{rank}: sim {sim:.4}, engine {card:.4}", node.id);
        }
    }
}
