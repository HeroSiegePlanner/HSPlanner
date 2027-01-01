//! The engine's dummy hits held to the sim's as Omnislash's nodes play: 1 + max_bounces
//! jumps onto the lone dummy, 12 frames apart, and what each strike makes there.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "samurai";
const SKILL: &str = "omnislash";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "extra_cut",
    "lucky_strikes",
    "thirst_for_death",
    "emperors_orders",
    "rain_of_chaos",
    "poison_coated_daggers",
    "thunder_slashes",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's Lucky Strikes sets 2 hits, where it halves Extra Cut's and Thirst for Death's
/// bounces as well. Rain of Chaos' meteor is a Player_Ability_Parent_obj: it hits only through the
/// Explosion_Item_obj its landing makes, which deals the strike's damage once ([518] is true, PC08
/// L0x210, meteor Step_0); the engine counts 2 a strike.
const GAPS: [Gap; 38] = [
    (&[("rain_of_chaos", 1)], 8.0, 12.0),
    (&[("rain_of_chaos", 2)], 8.0, 12.0),
    (&[("rain_of_chaos", 3)], 8.0, 12.0),
    (&[("rain_of_chaos", 4)], 8.0, 12.0),
    (&[("rain_of_chaos", 5)], 8.0, 12.0),
    (&[("rain_of_chaos", 6)], 8.0, 12.0),
    (&[("extra_cut", 1), ("lucky_strikes", 1)], 4.0, 2.0),
    (&[("extra_cut", 1), ("lucky_strikes", 6)], 4.0, 2.0),
    (&[("extra_cut", 8), ("lucky_strikes", 1)], 7.0, 2.0),
    (&[("extra_cut", 8), ("lucky_strikes", 6)], 7.0, 2.0),
    (&[("extra_cut", 1), ("rain_of_chaos", 1)], 14.0, 21.0),
    (&[("extra_cut", 1), ("rain_of_chaos", 6)], 14.0, 21.0),
    (&[("extra_cut", 8), ("rain_of_chaos", 1)], 28.0, 42.0),
    (&[("extra_cut", 8), ("rain_of_chaos", 6)], 28.0, 42.0),
    (&[("lucky_strikes", 1), ("thirst_for_death", 1)], 3.0, 2.0),
    (&[("lucky_strikes", 1), ("thirst_for_death", 8)], 6.0, 2.0),
    (&[("lucky_strikes", 6), ("thirst_for_death", 1)], 3.0, 2.0),
    (&[("lucky_strikes", 6), ("thirst_for_death", 8)], 6.0, 2.0),
    (&[("lucky_strikes", 1), ("rain_of_chaos", 1)], 4.0, 6.0),
    (&[("lucky_strikes", 1), ("rain_of_chaos", 6)], 4.0, 6.0),
    (&[("lucky_strikes", 6), ("rain_of_chaos", 1)], 4.0, 6.0),
    (&[("lucky_strikes", 6), ("rain_of_chaos", 6)], 4.0, 6.0),
    (&[("thirst_for_death", 1), ("rain_of_chaos", 1)], 10.0, 15.0),
    (&[("thirst_for_death", 1), ("rain_of_chaos", 6)], 10.0, 15.0),
    (&[("thirst_for_death", 8), ("rain_of_chaos", 1)], 24.0, 36.0),
    (&[("thirst_for_death", 8), ("rain_of_chaos", 6)], 24.0, 36.0),
    (&[("emperors_orders", 1), ("rain_of_chaos", 1)], 8.16, 12.16),
    (&[("emperors_orders", 1), ("rain_of_chaos", 6)], 8.16, 12.16),
    (&[("emperors_orders", 8), ("rain_of_chaos", 1)], 9.28, 13.28),
    (&[("emperors_orders", 8), ("rain_of_chaos", 6)], 9.28, 13.28),
    (
        &[("rain_of_chaos", 1), ("poison_coated_daggers", 1)],
        28.0,
        32.0,
    ),
    (
        &[("rain_of_chaos", 1), ("poison_coated_daggers", 6)],
        28.0,
        32.0,
    ),
    (
        &[("rain_of_chaos", 6), ("poison_coated_daggers", 1)],
        28.0,
        32.0,
    ),
    (
        &[("rain_of_chaos", 6), ("poison_coated_daggers", 6)],
        28.0,
        32.0,
    ),
    (&[("rain_of_chaos", 1), ("thunder_slashes", 1)], 10.0, 14.0),
    (&[("rain_of_chaos", 1), ("thunder_slashes", 6)], 20.0, 24.0),
    (&[("rain_of_chaos", 6), ("thunder_slashes", 1)], 10.0, 14.0),
    (&[("rain_of_chaos", 6), ("thunder_slashes", 6)], 20.0, 24.0),
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_chain_hits_the_dummy_at_every_jump() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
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
