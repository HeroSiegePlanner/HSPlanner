//! The engine's dummy hits held to the sim's as Ymir's Champion's nodes play: Power of
//! Multitude's axes, the circle Raging Sustain, Slashing Cleavers, Expanding Territory and Rapid
//! Spinning shape, Frosted Blow's blow, Collateral Damage's thrown axes, Chainslicing Tomahawk's
//! chain, Shattering Axes' shards and Scattering Battlegear's thrown axes.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "viking";
const SKILL: &str = "ymirs_champion";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 10] = [
    "chainslicing_tomahawk",
    "collateral_damage",
    "expanding_territory",
    "frosted_blow",
    "power_of_multitude",
    "raging_sustain",
    "rapid_spinning",
    "scattering_battlegear",
    "shattering_axes",
    "slashing_cleavers",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine takes the axes' passes from a dummy anywhere inside their circle, while the sim
/// turns them past the dummy 64 px out: Power of Multitude, Expanding Territory, Rapid Spinning
/// and Raging Sustain change which turns meet it and where an axe ends, winning or losing whole
/// passes and Shattering Axes' shards.
#[rustfmt::skip]
const GAPS: [Gap; 77] = [
    (&[("expanding_territory", 3)], 3.27, 5.54),
    (&[("expanding_territory", 4)], 1.0, 5.54),
    (&[("expanding_territory", 5)], 3.27, 5.54),
    (&[("expanding_territory", 6)], 3.27, 5.54),
    (&[("expanding_territory", 10)], 1.0, 5.54),
    (&[("expanding_territory", 11)], 1.0, 5.54),
    (&[("power_of_multitude", 1)], 3.27, 4.405),
    (&[("power_of_multitude", 3)], 4.405, 3.837),
    (&[("power_of_multitude", 4)], 4.632, 3.724),
    (&[("power_of_multitude", 5)], 4.0267, 3.648),
    (&[("power_of_multitude", 6)], 3.9186, 3.594),
    (&[("power_of_multitude", 7)], 4.405, 3.554),
    (&[("rapid_spinning", 4)], 3.27, 5.54),
    (&[("rapid_spinning", 5)], 3.27, 5.54),
    (&[("rapid_spinning", 6)], 1.0, 5.54),
    (&[("chainslicing_tomahawk", 1), ("expanding_territory", 11)], 1.0, 10.08),
    (&[("chainslicing_tomahawk", 6), ("expanding_territory", 11)], 1.0, 21.43),
    (&[("chainslicing_tomahawk", 1), ("power_of_multitude", 1)], 5.54, 8.945),
    (&[("chainslicing_tomahawk", 1), ("power_of_multitude", 7)], 7.81, 8.094),
    (&[("chainslicing_tomahawk", 6), ("power_of_multitude", 1)], 11.215, 20.295),
    (&[("chainslicing_tomahawk", 6), ("power_of_multitude", 7)], 16.3225, 19.444),
    (&[("chainslicing_tomahawk", 1), ("rapid_spinning", 6)], 1.0, 10.08),
    (&[("chainslicing_tomahawk", 6), ("rapid_spinning", 6)], 1.0, 21.43),
    (&[("collateral_damage", 1), ("expanding_territory", 11)], 1.0, 6.902),
    (&[("collateral_damage", 6), ("expanding_territory", 11)], 1.0, 13.712),
    (&[("collateral_damage", 1), ("power_of_multitude", 1)], 3.951, 5.767),
    (&[("collateral_damage", 1), ("power_of_multitude", 7)], 5.4265, 4.916),
    (&[("collateral_damage", 6), ("power_of_multitude", 1)], 7.356, 12.577),
    (&[("collateral_damage", 6), ("power_of_multitude", 7)], 10.534, 11.726),
    (&[("collateral_damage", 1), ("rapid_spinning", 6)], 1.0, 6.902),
    (&[("collateral_damage", 6), ("rapid_spinning", 6)], 1.0, 13.712),
    (&[("expanding_territory", 11), ("frosted_blow", 1)], 1.0, 5.5627),
    (&[("expanding_territory", 11), ("frosted_blow", 8)], 1.0, 6.9928),
    (&[("expanding_territory", 1), ("power_of_multitude", 1)], 5.54, 4.405),
    (&[("expanding_territory", 1), ("power_of_multitude", 7)], 4.405, 3.554),
    (&[("expanding_territory", 11), ("power_of_multitude", 1)], 1.0, 4.405),
    (&[("expanding_territory", 11), ("power_of_multitude", 7)], 1.2838, 3.554),
    (&[("expanding_territory", 11), ("raging_sustain", 1)], 1.0, 5.54),
    (&[("expanding_territory", 11), ("raging_sustain", 6)], 3.27, 5.54),
    (&[("expanding_territory", 1), ("rapid_spinning", 6)], 1.0, 5.54),
    (&[("expanding_territory", 11), ("rapid_spinning", 1)], 1.0, 5.54),
    (&[("expanding_territory", 11), ("rapid_spinning", 6)], 1.0, 5.54),
    (&[("expanding_territory", 11), ("shattering_axes", 1)], 3.4516, 7.9916),
    (&[("expanding_territory", 11), ("shattering_axes", 6)], 4.3596, 8.8996),
    (&[("expanding_territory", 11), ("slashing_cleavers", 1)], 1.0, 5.54),
    (&[("expanding_territory", 11), ("slashing_cleavers", 8)], 1.0, 5.54),
    (&[("frosted_blow", 1), ("power_of_multitude", 1)], 3.2813, 4.4277),
    (&[("frosted_blow", 1), ("power_of_multitude", 7)], 4.422, 3.5767),
    (&[("frosted_blow", 8), ("power_of_multitude", 1)], 3.9964, 5.8578),
    (&[("frosted_blow", 8), ("power_of_multitude", 7)], 5.4946, 5.0068),
    (&[("frosted_blow", 1), ("rapid_spinning", 6)], 1.0, 5.5627),
    (&[("frosted_blow", 8), ("rapid_spinning", 6)], 1.0, 6.9928),
    (&[("power_of_multitude", 1), ("raging_sustain", 1)], 3.27, 4.405),
    (&[("power_of_multitude", 1), ("raging_sustain", 6)], 5.54, 4.405),
    (&[("power_of_multitude", 7), ("raging_sustain", 1)], 4.405, 3.554),
    (&[("power_of_multitude", 7), ("raging_sustain", 6)], 5.54, 3.554),
    (&[("power_of_multitude", 1), ("rapid_spinning", 1)], 3.27, 4.405),
    (&[("power_of_multitude", 7), ("rapid_spinning", 1)], 4.405, 3.554),
    (&[("power_of_multitude", 7), ("rapid_spinning", 6)], 4.6888, 3.554),
    (&[("power_of_multitude", 1), ("shattering_axes", 1)], 4.4958, 6.8566),
    (&[("power_of_multitude", 1), ("shattering_axes", 6)], 4.9498, 7.7646),
    (&[("power_of_multitude", 7), ("shattering_axes", 1)], 6.8566, 6.0056),
    (&[("power_of_multitude", 7), ("shattering_axes", 6)], 7.7646, 6.9136),
    (&[("power_of_multitude", 1), ("slashing_cleavers", 1)], 3.27, 4.405),
    (&[("power_of_multitude", 7), ("slashing_cleavers", 1)], 4.405, 3.554),
    (&[("power_of_multitude", 7), ("slashing_cleavers", 8)], 5.54, 3.554),
    (&[("raging_sustain", 1), ("rapid_spinning", 6)], 1.0, 5.54),
    (&[("raging_sustain", 6), ("rapid_spinning", 6)], 1.0, 5.54),
    (&[("raging_sustain", 1), ("shattering_axes", 1)], 5.54, 7.9916),
    (&[("raging_sustain", 1), ("shattering_axes", 6)], 5.54, 8.8996),
    (&[("raging_sustain", 6), ("shattering_axes", 1)], 10.4432, 7.9916),
    (&[("raging_sustain", 6), ("shattering_axes", 6)], 12.2592, 8.8996),
    (&[("raging_sustain", 6), ("slashing_cleavers", 1)], 7.81, 5.54),
    (&[("raging_sustain", 6), ("slashing_cleavers", 8)], 7.81, 5.54),
    (&[("rapid_spinning", 6), ("shattering_axes", 1)], 3.4516, 7.9916),
    (&[("rapid_spinning", 6), ("shattering_axes", 6)], 4.3596, 8.8996),
    (&[("rapid_spinning", 6), ("slashing_cleavers", 1)], 1.0, 5.54),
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
fn the_swing_and_two_axe_passes_hit_the_dummy() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 0.01);
}

#[test]
fn an_axe_throws_one_collateral_axe_within_half_a_second() {
    let hits = parity::play(SKILL, &made(&[("collateral_damage", 1)]), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
}

#[test]
fn a_chainslicing_axe_ends_on_its_hit_and_its_chain_comes_back_through_the_dummy() {
    let hits = parity::play(SKILL, &made(&[("chainslicing_tomahawk", 1)]), 1).hits;
    assert_eq!(hits, [2, 47, 49, 52, 56]);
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
