//! The engine's dummy hits held to the sim's, and both to the game's sums, as Lightning Fury's
//! nodes play: the swing and its chain, or Fury Within's, what Electro Pulse, Forking Bolt and
//! Double Conduit make of every hit, nested, and Storm Surge's beam and Concentrated Fury's sphere
//! and chains rolling them too. The lightning part is split as the base build splits the hit.
use super::cast;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, proc_odds};
use crate::skill_sim::Spawn;

const CLASS: &str = "paladin";
const SKILL: &str = "lightning_fury";
const ELECTRO: &str = "electro_pulse";
const FORKING: &str = "forking_bolt";
const CONDUIT: &str = "double_conduit";
const SURGE: &str = "storm_surge";
const CONCENTRATED: &str = "concentrated_fury";
const IONIZING: &str = "ionizing_fury";
const WITHIN: &str = "fury_within";
const VOLT: &str = "million_volt_charge";
/// The nodes whose objects nest, in the bits `nested` takes, and their chance a rank.
const PROCS: [(&str, f32); 3] = [(ELECTRO, 0.04), (FORKING, 0.04), (CONDUIT, 0.03)];
/// The engine's base: the swing and its chain, the chain counted at 0.95 of the hit.
const BASE: f32 = 1.95;
/// Storm Surge's rank from which its beam outlives its hit list's clear.
const TWICE_FROM: f32 = 5.;
/// Concentrated Fury's sphere and its nine chains.
const SPHERE_OBJECTS: f32 = 10.;
const SPHERE_MORE: f32 = 0.2;
/// Ranks, the sim's hits at the hit split the ranks give and the engine's at the base build's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: &[Gap] = &[
    (&[(VOLT, 8), (ELECTRO, 8)], 2.617, 2.5832),
    (&[(SURGE, 6), (FORKING, 8)], 4.8012, 4.7158),
    (&[(WITHIN, 6), (CONDUIT, 8)], 2.2262, 2.1955),
];

/// The preview's modifiers for `ranks`, its hit split as the engine splits it with `split` learned.
fn mods_split(ranks: &[(&str, u32)], split: &[(&str, u32)]) -> Mods {
    let mods = parity::mods(SKILL, ranks);
    let perf = parity::performance(CLASS, SKILL, split, None);
    let hit = Hit::of(
        perf.damage.as_ref(),
        perf.attack_damage.as_ref(),
        Pools::default(),
    );
    let hit = hit.expect("an attack's hit");
    Mods {
        elemental: hit.elemental,
        weapon_bonus: hit.weapon_bonus,
        ..mods
    }
}

/// The preview's modifiers for `ranks`, the hit split held at the base build's: the engine's rows
/// count hits at that split.
fn mods(ranks: &[(&str, u32)]) -> Mods {
    mods_split(ranks, &[])
}

/// The base build's lightning part of the hit.
fn lightning() -> f32 {
    mods(&[]).elemental
}

/// The cast at `mods`, Ionizing Fury's roll come up as `ionized`.
fn made(mods: &Mods, ionized: bool) -> Vec<Spawn> {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL)
        .expect("lightning fury")
        .spawn;
    cast(base, &tree, ionized)
}

/// The odds of Ionizing Fury's cast roll at its rank in `ranks`.
fn ionizing_odds(ranks: &[(&str, u32)]) -> f32 {
    let ionizing: Vec<_> = ranks
        .iter()
        .copied()
        .filter(|(id, _)| *id == IONIZING)
        .collect();
    parity::cast_odds(CLASS, SKILL, &ionizing).min(1.)
}

/// Damage-weighted hits a use lands at `mods`, Ionizing Fury's cast roll at its odds.
fn expected_over(ranks: &[(&str, u32)], mods: &Mods) -> f32 {
    let odds = ionizing_odds(ranks);
    let calm = proc_odds::expected(SKILL, &made(mods, false));
    if odds == 0. {
        return calm;
    }
    calm + odds * (proc_odds::expected(SKILL, &made(mods, true)) - calm)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_over(ranks, &mods(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The engine's hits less its base's surplus over the game's swing and chain: lightning, which
/// Ionizing Fury halves with the rest.
fn matched(ranks: &[(&str, u32)]) -> f32 {
    let surplus = BASE - 1. - lightning();
    engine(ranks) - surplus * (1. - ionizing_odds(ranks) / 2.)
}

/// What a hit adds through the procs left in `left`, in lightning parts: each proc's chance and
/// its object with all it makes, and with `chain` the chain the hit lets out and all it makes.
fn nested(chances: &[f32; 3], left: u8, chain: bool) -> f32 {
    let made = |i: usize| chances[i] * (1. + nested(chances, left & !(1 << i), chain));
    let procs: f32 = (0..3).filter(|i| left >> i & 1 == 1).map(made).sum();
    if chain {
        1. + nested(chances, left, false) + procs
    } else {
        procs
    }
}

/// The game's hits per use with `ranks`: the swing's physical part and the lightning of the swing,
/// the chains, the beam and the sphere with all their procs make, halved on an ionized cast.
fn game(ranks: &[(&str, u32)]) -> f32 {
    let rank = |node: &str| {
        let found = ranks.iter().find(|(id, _)| *id == node);
        found.map_or(0., |(_, rank)| *rank as f32)
    };
    let chances = PROCS.map(|(node, per)| per * rank(node));
    let rolling = 1. + nested(&chances, 0b111, false);
    let swing = if rank(WITHIN) > 0. {
        2. * rolling
    } else {
        1. + nested(&chances, 0b111, true)
    };
    let surge = rank(SURGE);
    let beams = f32::from(u8::from(surge > 0.) + u8::from(surge >= TWICE_FROM));
    let concentrated = rank(CONCENTRATED);
    let sphere = if concentrated > 0. {
        SPHERE_OBJECTS * (1. + SPHERE_MORE * concentrated)
    } else {
        0.
    };
    let lightning = lightning();
    let halved = 1. - ionizing_odds(ranks) / 2.;
    1. - lightning + halved * lightning * (swing + (beams + sphere) * rolling)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Ranks of `node` the grid takes: unlearned, the first, the highest and the highest granted.
fn sampled(node: &str) -> [u32; 4] {
    let top = top(node);
    [0, 1, top - parity::GRANTED, top]
}

/// The nodes past the procs a set adds: none, each alone and all of them.
fn shapes() -> Vec<Vec<(&'static str, u32)>> {
    let all = vec![
        (WITHIN, 1),
        (SURGE, top(SURGE)),
        (CONCENTRATED, top(CONCENTRATED)),
        (IONIZING, top(IONIZING)),
    ];
    let mut shapes = vec![Vec::new(), vec![(SURGE, 4)]];
    shapes.extend(all.iter().map(|&node| vec![node]));
    shapes.push(all);
    shapes
}

/// Every set of the procs at their sampled ranks, the unlearned left out.
fn grid() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = vec![Vec::new()];
    for (node, _) in PROCS {
        let mut grown = Vec::new();
        for set in &sets {
            for rank in sampled(node) {
                let mut more: Vec<(&str, u32)> = set.clone();
                more.extend((rank > 0).then_some((node, rank)));
                grown.push(more);
            }
        }
        sets = grown;
    }
    sets
}

/// The sets the sim plays uncut: every pair of the procs at their first and highest granted
/// ranks, and all three at those ranks with each shape.
fn held() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = Vec::new();
    for (i, &(a, _)) in PROCS.iter().enumerate() {
        for ra in [1, top(a)] {
            for &(b, _) in &PROCS[i + 1..] {
                sets.extend([1, top(b)].map(|rb| vec![(a, ra), (b, rb)]));
            }
        }
    }
    for rank in [1, u32::MAX] {
        let at_rank = |&(node, _): &(&'static str, f32)| (node, rank.min(top(node)));
        let procs: Vec<(&str, u32)> = PROCS.iter().map(at_rank).collect();
        sets.extend(
            shapes()
                .into_iter()
                .map(|shape| [procs.clone(), shape].concat()),
        );
    }
    sets
}

/// The most objects one spawn of the use keeps alive at once with every roll made.
fn peak(ranks: &[(&str, u32)]) -> usize {
    let alive = |spawn: &Spawn| {
        let timeline = parity::play(SKILL, &[parity::rolled(spawn, 1.)], 1);
        timeline.frames.iter().map(Vec::len).max().unwrap_or(0)
    };
    made(&mods(ranks), false)
        .iter()
        .map(alive)
        .max()
        .unwrap_or(0)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

#[test]
fn a_use_lands_the_swing_and_its_chain() {
    let lightning = lightning();
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 1. + lightning) && near(base, BASE) && lightning > 0. && lightning < 1.,
        "sim {sim}, engine {base}, lightning {lightning}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, matched, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_adds_up_the_nested_objects_as_the_game_does_at_any_ranks() {
    let mut wrong = Vec::new();
    for procs in grid() {
        for shape in shapes() {
            let ranks = [procs.clone(), shape].concat();
            let (game, engine) = (game(&ranks), matched(&ranks));
            if (game - engine).abs() > 0.01 + game.abs() / 10_000. {
                wrong.push(format!("{ranks:?}: game {game:.4}, engine {engine:.4}"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_sim_and_the_engine_add_up_as_the_game_does_on_every_set_the_sim_holds() {
    let sets = held();
    for set in &sets {
        let peak = peak(set);
        assert!(peak < parity::UNCUT, "{set:?}: {peak} objects at once");
    }
    let mut wrong = parity::set_misses(&sets, expected, matched);
    wrong.extend(parity::set_misses(&sets, expected, game));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_node_moving_the_hits_lightning_part_is_a_known_gap() {
    let wrong: Vec<String> = GAPS
        .iter()
        .filter_map(|(ranks, sim, engine_hits)| {
            let got = expected_over(ranks, &mods_split(ranks, ranks));
            let engine = matched(ranks);
            let pinned = near(got, *sim) && near(engine, *engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got:.4}, engine {engine:.4}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
