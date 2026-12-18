//! The engine's dummy hits held to the sim's as Poison Nova's nodes play: the ring's aimed
//! projectile, Toxic Twist's spirals, Poison Cloud's cloud, Virulent Blink's nova over the dummy,
//! Center of Epidemy's returns at their odds and Puppet Master's second nova at the dummy; eight
//! sets of three and Poison Cloud's extra clouds, known gaps.
use super::rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "poison_nova";
const HOLLOW: &str = "hollow_fangs";
const CONJURER: &str = "conjurers_might";
const PRESENCE: &str = "overwhelming_presence";
const TWIST: &str = "toxic_twist";
const CLOUD: &str = "poison_cloud";
const BLINK: &str = "virulent_blink";
const EPIDEMY: &str = "center_of_epidemy";
const PUPPET: &str = "puppet_master";
/// The nodes that change what a use lands.
const SHAPING: [&str; 8] = [
    HOLLOW, CONJURER, PRESENCE, TWIST, CLOUD, BLINK, EPIDEMY, PUPPET,
];
/// The ring's own count, and one extra spell projectile from gear on top.
const RING: u32 = 5;
const XSP: u32 = 1;
/// The engine's volley with that projectile: it counts the ring as one, Poison Nova setting no
/// baseProjectiles.
const VOLLEY: u32 = 1 + XSP;
/// Sets of three nodes whose pairs' rows don't add up: Center of Epidemy's returns, whose lines
/// more projectiles, spirals and Puppet Master's nova move; Conjurer's Might's spirals over the
/// dummy with more projectiles; Overwhelming Presence's bigger boxes with more projectiles,
/// spirals or over the dummy; Hollow Fangs' share of the cloud Virulent Blink sets on the dummy.
const GAPPED: [[&str; 3]; 8] = [
    [EPIDEMY, HOLLOW, TWIST],
    [EPIDEMY, HOLLOW, BLINK],
    [EPIDEMY, PUPPET, BLINK],
    [CONJURER, TWIST, BLINK],
    [HOLLOW, PRESENCE, TWIST],
    [HOLLOW, PRESENCE, BLINK],
    [HOLLOW, CLOUD, BLINK],
    [PRESENCE, TWIST, BLINK],
];
/// The sets of three or more shaping nodes that hold none.
const PLAIN: usize = 206;
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 8] = [
    (&[(HOLLOW, 1), (TWIST, 1), (EPIDEMY, 1)], 2.08, 2.),
    (&[(HOLLOW, 1), (BLINK, 1), (EPIDEMY, 1)], 1.08, 1.16),
    (&[(BLINK, 1), (EPIDEMY, 1), (PUPPET, 1)], 6.24, 6.16),
    (
        &[(HOLLOW, 1), (CONJURER, 1), (TWIST, 1), (BLINK, 1)],
        2.,
        3.,
    ),
    (&[(HOLLOW, 5), (PRESENCE, 5), (TWIST, 5)], 6., 4.),
    (&[(HOLLOW, 3), (PRESENCE, 3), (BLINK, 1)], 3., 2.),
    (&[(HOLLOW, 1), (CLOUD, 1), (BLINK, 1)], 8., 6.),
    (&[(PRESENCE, 1), (TWIST, 1), (BLINK, 1)], 2., 3.),
];

/// A use whose ring holds `extra` projectiles past the build's.
fn made(ranks: &[(&str, u32)], extra: u32) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, extra)
    })
}

/// Damage-weighted hits a use is expected to land, Center of Epidemy's returns at their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::expected(SKILL, &made(ranks, 0))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn hits(ranks: &[(&str, u32)]) -> Vec<u32> {
    parity::play(SKILL, &made(ranks, 0), 1).hits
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

/// Whether a set holds three nodes whose pairs' rows don't add up.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let holds = |node: &&str| ranks.iter().any(|(id, _)| id == node);
    GAPPED.iter().any(|three| three.iter().all(holds))
}

#[test]
fn the_ring_lands_its_aimed_projectile_and_the_spirals_twice() {
    assert_eq!(hits(&[]), [42]);
    assert_eq!(hits(&[(TWIST, 1)]), [76, 91]);
    assert_eq!(hits(&[(BLINK, 1)]), [2]);
    assert!(near(engine(&[]), 1.), "engine {}", engine(&[]));
}

#[test]
fn a_poison_cloud_reaches_the_dummy_from_rank_2() {
    assert!(hits(&[(CLOUD, 1)]).is_empty());
    assert_eq!(hits(&[(CLOUD, 2)]), [15]);
    assert!(near(expected(&[(CLOUD, 2)]), 11.));
}

#[test]
fn puppet_masters_nova_reaches_the_dummy_from_rank_5() {
    assert_eq!(hits(&[(PUPPET, 4)]), [42]);
    assert_eq!(hits(&[(PUPPET, 5)]).len(), 1 + RING as usize);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn an_extra_projectile_widens_the_ring_but_a_second_cloud_is_a_known_gap() {
    let volley = |ranks: &[(&str, u32)]| {
        let sim = parity::expected(SKILL, &made(ranks, XSP));
        let engine = parity::engine_volley_hits(CLASS, SKILL, ranks, Some(VOLLEY));
        (sim, engine)
    };
    let follow: [&[(&str, u32)]; 5] = [
        &[],
        &[(TWIST, 1)],
        &[(BLINK, 1)],
        &[(PUPPET, 5)],
        &[(TWIST, 1), (PUPPET, 5)],
    ];
    for ranks in follow {
        let (sim, engine) = volley(ranks);
        assert!(near(sim, engine), "{ranks:?}: sim {sim}, engine {engine}");
    }
    let (sim, engine) = volley(&[(CLOUD, 3)]);
    assert!(
        near(sim, 32.) && near(engine, 16.),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    assert_eq!(plain.len(), PLAIN);
}

#[test]
fn three_nodes_whose_pairs_rows_dont_add_up_a_known_gap() {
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
