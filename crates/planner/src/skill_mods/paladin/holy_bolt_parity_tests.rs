//! The engine's dummy hits held to the sim's as Holy Bolt's nodes play: the bolt, Lightforce's
//! nova, Illumination's sentry, Reveal the Sinners' thunder bolt, Rolling Judgement's growth,
//! Righteous Path's volleys and Divine Assbeating's stuck bolt.
use super::cast;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "paladin";
const SKILL: &str = "holy_bolt";
const RAMPAGE: &str = "bolt_rampage";
const PATH: &str = "righteous_path";
const SINNERS: &str = "reveal_the_sinners";
const BEATING: &str = "divine_assbeating";
/// The nodes that change what a use lands, Bolt Rampage left to its gap.
const SHAPING: [&str; 7] = [
    "heavens_help",
    "lightforce",
    "illumination",
    SINNERS,
    "rolling_judgement",
    PATH,
    BEATING,
];
const MARKS: [u32; 2] = [0, 1];
/// Righteous Path's offsets across the aim, irandom(64) − 32.
const ACROSS: std::ops::RangeInclusive<i32> = -32..=32;
/// Bolt Rampage halves every bolt; the engine holds H(n) = 2 bolts on the dummy for every
/// n ≥ 2 (its horizontal layout), the sim fans 8° apart through the dummy's centre: the bolts
/// 8° off meet it too, so H(n) = 3 for odd n.
const RAMPAGE_SHARE: f32 = 0.5;
const RAMPAGE_ENGINE: f32 = 1.;
/// The stuck bolt's hits after the bolt's: three ticks, each at the first collision check after
/// its hit map clears, and the explosion its end leaves.
const STUCK_HITS: [u32; 5] = [0, 31, 64, 94, 125];

fn made(ranks: &[(&str, u32)], from: u32, across: f32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, from, || across)
}

/// Damage-weighted hits a use is expected to land: Reveal the Sinners' marks found either way and
/// Righteous Path's bolts at every offset alike.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let learned = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    let offsets: Vec<f32> = if learned(PATH) {
        ACROSS.map(|o| o as f32).collect()
    } else {
        vec![0.]
    };
    let marks: &[u32] = if learned(SINNERS) {
        &MARKS
    } else {
        &MARKS[..1]
    };
    let play = |&o: &f32| {
        let found = (marks.iter()).map(move |&f| parity::expected(SKILL, &made(ranks, f, o)));
        found.sum::<f32>() / marks.len() as f32
    };
    offsets.iter().map(play).sum::<f32>() / offsets.len() as f32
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

#[test]
fn the_bolt_hits_once_and_the_stuck_bolt_ticks_then_explodes() {
    let hits = |ranks: &[(&str, u32)]| parity::play(SKILL, &made(ranks, 0, 0.), 1).hits;
    let flown = hits(&[]);
    assert_eq!(flown.len(), 1, "{flown:?}");
    let stuck = hits(&[(BEATING, 1)]);
    let after: Vec<u32> = stuck.iter().map(|hit| hit - flown[0]).collect();
    assert_eq!(after, STUCK_HITS);
    assert!((engine(&[]) - 1.).abs() < 1e-3, "engine {}", engine(&[]));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(
        parity::owned(CLASS, SKILL),
        ["call_of_justice", "rolling_judgement"]
    );
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    wrong.retain(|line| !line.starts_with(RAMPAGE));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn bolt_rampages_fan_through_the_dummys_centre_a_known_gap() {
    for rank in 1..=top(RAMPAGE) {
        let ranks = [(RAMPAGE, rank)];
        let landed = 2 + (1 + rank) % 2;
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        assert!(
            (sim - RAMPAGE_SHARE * landed as f32).abs() < 1e-3
                && (engine - RAMPAGE_ENGINE).abs() < 1e-3,
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}
