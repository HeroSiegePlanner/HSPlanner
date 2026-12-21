//! The engine's dummy hits held to the sim's as Summon Raven's nodes play: one raven's attack on
//! the dummy, its screech, the wasps it may shoot instead, and the ring it may circle instead.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "prophet";
const SKILL: &str = "summon_raven";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 3] = ["battle_screech", "honey_stinger", "tempest_of_ravens"];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sim then engine where the game parts from the engine's rows: with Honey Stinger the screech
/// still rolls once an attack (SummonAttackScript runs once), where the engine rolls it for every
/// wasp, and from beside the player its cone reaches the dummy only once it is big enough.
const GAPS: [Gap; 4] = [
    (&[("battle_screech", 1), ("honey_stinger", 1)], 3.0, 3.144),
    (&[("battle_screech", 1), ("honey_stinger", 6)], 8.0, 8.384),
    (&[("battle_screech", 8), ("honey_stinger", 1)], 3.832, 5.496),
    (
        &[("battle_screech", 8), ("honey_stinger", 6)],
        8.832,
        14.656,
    ),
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
    proc_odds::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn rolled(ranks: &[(&str, u32)]) -> crate::skill_sim::Timeline {
    let spawns: Vec<Spawn> = made(ranks).iter().map(|s| parity::rolled(s, 1.)).collect();
    parity::play(SKILL, &spawns, 1)
}

#[test]
fn one_raven_attack_hits() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn battle_screechs_cone_on_the_raven_hits_the_dummy_once() {
    let hits = rolled(&[("battle_screech", 3)]).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
}

#[test]
fn honey_stinger_shoots_two_and_a_rank_of_wasps_each_hitting_once() {
    let hits = rolled(&[("honey_stinger", 2)]).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
}

#[test]
fn tempests_ring_never_reaches_the_dummy() {
    let hits = rolled(&[("tempest_of_ravens", 3)]).hits;
    assert!(hits.is_empty(), "{hits:?}");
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
