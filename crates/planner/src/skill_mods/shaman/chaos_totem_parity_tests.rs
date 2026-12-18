//! The engine's dummy hits held to the sim's as Chaos Totem's nodes play: one totem's first shot,
//! Chaos Arc's roll at its odds, and Chaos Aura's meteors over a shot of the totem.
use super::shot;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "chaos_totem";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "arcing_destruction",
    "colossal_chaos",
    "chaos_arc",
    "split_chaos",
    "chaos_pulse",
    "chaos_aura",
];
const CHAOS_ARC: &str = "chaos_arc";
const CHAOS_AURA: &str = "chaos_aura";
/// Chaos Aura's pulses in the preview's totem: at 9, 39 and 69 frames of its 82.
const WINDOW_PULSES: f32 = 3.;
/// Its pulses in one shot of the totem: a shot every shootFrequency 0.25 s, 15 frames, as
/// Shaman_Totem_Parent_obj's attackTimer runs out (Step_0 L0x3-L0x9), a pulse every 30.
const PULSES_PER_SHOT: f32 = 0.5;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Arcing Destruction's granted 6th rank fans 13 bolts out to ±60°: the outer two only graze the
/// dummy, so their blasts, 24 px further along, miss it, and the split bolts the wide bolts make
/// fly off it; the engine counts every blast and split bolt. With Arcing Destruction learned the
/// engine rounds the volley, Chaos Arc's expected 3r % × r bolts included, and takes their
/// unrounded share back off, so Chaos Arc's bolts come short. It adds those bolts after the per-hit
/// rows, so they roll neither Split Chaos nor Chaos Pulse. Split Chaos' bolts carry Chaos Pulse
/// ([676] copies [677]), which the engine rolls on the shot's own hits only.
const GAPS: [Gap; 21] = [
    (&[("arcing_destruction", 6)], 24.0, 26.0),
    (
        &[("arcing_destruction", 6), ("colossal_chaos", 1)],
        24.0,
        26.0,
    ),
    (
        &[("arcing_destruction", 6), ("colossal_chaos", 6)],
        24.0,
        26.0,
    ),
    (&[("arcing_destruction", 1), ("chaos_arc", 1)], 6.06, 6.0),
    (&[("arcing_destruction", 1), ("chaos_arc", 8)], 9.84, 8.0),
    (&[("arcing_destruction", 6), ("chaos_arc", 1)], 24.0, 26.0),
    (&[("arcing_destruction", 6), ("chaos_arc", 8)], 24.96, 28.0),
    (
        &[("arcing_destruction", 6), ("split_chaos", 1)],
        25.02,
        27.56,
    ),
    (
        &[("arcing_destruction", 6), ("split_chaos", 8)],
        32.16,
        38.48,
    ),
    (
        &[("arcing_destruction", 6), ("chaos_pulse", 1)],
        24.108,
        26.117,
    ),
    (
        &[("arcing_destruction", 6), ("chaos_pulse", 8)],
        30.912,
        33.488,
    ),
    (
        &[("arcing_destruction", 6), ("chaos_aura", 1)],
        24.01,
        26.0107,
    ),
    (
        &[("arcing_destruction", 6), ("chaos_aura", 8)],
        24.08,
        26.0853,
    ),
    (&[("chaos_arc", 1), ("split_chaos", 8)], 3.0488, 3.02),
    (&[("chaos_arc", 8), ("split_chaos", 1)], 6.1328, 5.96),
    (&[("chaos_arc", 8), ("split_chaos", 8)], 8.1824, 6.8),
    (&[("chaos_arc", 1), ("chaos_pulse", 8)], 2.6533, 2.636),
    (&[("chaos_arc", 8), ("chaos_pulse", 1)], 5.8663, 5.849),
    (&[("chaos_arc", 8), ("chaos_pulse", 8)], 7.5219, 6.416),
    (&[("split_chaos", 1), ("chaos_pulse", 8)], 2.7306, 2.696),
    (&[("split_chaos", 8), ("chaos_pulse", 8)], 3.8125, 3.536),
];

fn tree_of(mods: &crate::skill_mods::Mods) -> Tree<'_> {
    Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    }
}

fn made(ranks: &[(&str, u32)], arcs: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    shot(base, &tree_of(&mods), arcs)
}

/// Damage-weighted hits of a shot, Chaos Arc's roll at its odds.
fn at_odds(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let tree = tree_of(&mods);
    let chance = tree
        .proc(CHAOS_ARC, "projectile_count")
        .map_or(0., |(c, _)| c);
    let rolled = |arcs: bool| proc_odds::expected(SKILL, &made(ranks, arcs));
    let arcs = if chance > 0. {
        chance * rolled(true)
    } else {
        0.
    };
    (1. - chance) * rolled(false) + arcs
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    let plain: Vec<(&str, u32)> = (ranks.iter().copied())
        .filter(|(node, _)| *node != CHAOS_AURA)
        .collect();
    if plain.len() == ranks.len() {
        return at_odds(ranks);
    }
    // The engine counts the meteors of a whole shot, which the one-shot preview cuts.
    let without = at_odds(&plain);
    without + (at_odds(ranks) - without) * PULSES_PER_SHOT / WINDOW_PULSES
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_totems_first_bolt_and_its_blast_hit_the_dummy() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn the_aura_meets_the_dummy_three_times_while_the_preview_totem_stands() {
    let hits = parity::play(SKILL, &made(&[(CHAOS_AURA, 1)], false), 1).hits;
    assert_eq!(hits.len() as f32, 2. + WINDOW_PULSES, "{hits:?}");
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for &a in &SHAPING {
        pairs.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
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
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
