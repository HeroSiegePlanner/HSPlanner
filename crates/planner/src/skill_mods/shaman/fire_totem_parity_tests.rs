//! The engine's dummy hits held to the sim's as Fire Totem's nodes play: one totem's first shot,
//! Arcfire's roll at its odds, and Flamescarred Sentry's burnings over a shot of the totem.
use super::shot;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "fire_totem";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "burning_radius",
    "paralyzing_napalm",
    "arcfire",
    "firestorm_totems",
    "homing_flames",
    "light_the_soil",
    "flamescarred_sentry",
];
const ARCFIRE: &str = "arcfire";
const FLAMESCARRED: &str = "flamescarred_sentry";
/// Flamescarred Sentry's burnings in the preview's totem: at 0, 30 and 60 frames of its 82.
const WINDOW_BURNS: f32 = 3.;
/// Its burnings in one shot of the totem: a shot every 0.45 s, a burning every 0.5 s.
const BURNS_PER_SHOT: f32 = 0.9;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine adds Arcfire's fireballs to the use after Light the Soil's per-hit row, so only the
/// first fireball rolls the burning ground; in the game each fireball's hit rolls it.
const GAPS: [Gap; 3] = [
    (&[("arcfire", 1), ("light_the_soil", 8)], 5.3842, 5.102),
    (&[("arcfire", 8), ("light_the_soil", 1)], 5.8252, 5.543),
    (&[("arcfire", 8), ("light_the_soil", 8)], 27.5754, 9.512),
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

/// Damage-weighted hits of a shot, Arcfire's roll at its odds.
fn at_odds(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let tree = tree_of(&mods);
    let chance = tree
        .proc(ARCFIRE, "projectile_count")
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
        .filter(|(node, _)| *node != FLAMESCARRED)
        .collect();
    if plain.len() == ranks.len() {
        return at_odds(ranks);
    }
    // The engine counts the burnings of a whole shot, which the one-shot preview cuts.
    let without = at_odds(&plain);
    without + (at_odds(ranks) - without) * BURNS_PER_SHOT / WINDOW_BURNS
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_totems_first_fireball_hits_the_dummy_once() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn the_sentry_burns_the_dummy_three_times_while_the_preview_totem_stands() {
    let hits = parity::play(SKILL, &made(&[(FLAMESCARRED, 1)], false), 1).hits;
    assert_eq!(hits.len() as f32, 1. + WINDOW_BURNS, "{hits:?}");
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
