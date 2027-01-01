//! The engine's dummy hits held to the sim's as Rock Fragments' nodes play: the fragments thrown at
//! the dummy where the straight ones land, their explosions, what Arcanastone makes and the
//! Colossus's pieces, Mad Rockslinger's throws averaged over every irandom(360).
use super::{count, fanned, throw};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;

const CLASS: &str = "shaman";
const SKILL: &str = "rock_fragments";
const GROWTH: &str = "fragment_growth";
const MAD: &str = "mad_rockslinger";
/// irandom(360)'s outcomes.
const DIRECTIONS: u32 = 361;
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "multistone_fragments",
    "swift_fragments",
    "accumulating_density",
    "stonegrowth",
    "fragment_growth",
    "arcanastone",
    "elemental_fragments",
    "colossus_stone_fragment",
    "mad_rockslinger",
];

/// Ranks, the sim's hits and the engine's. The engine keeps the dummy where the fragments land
/// however far faster ones fly; the sim's stays 304 px out, where fragments over about 45 %
/// faster pass over it before they sink onto it. The engine's Stonegrowth 0.04 comes from a dummy
/// 160 px out, which the ±15° fragments reach; at 304 px they pass 79 px wide. It gives
/// Arcanastone's 3r % to two explosions however many land, and Elemental Fragments' 6r % by its
/// own rank and without Arcanastone, whose roll it only doubles (PC13 L0x21d needs
/// projEffect[655] > 0); the sim weights the arcane nova's 1 + 15r %. The Colossus's pieces start
/// on the dummy where it lands and sink over it, so they come down 100-170 px out and few of their
/// own pieces flying back land on it (the engine counts 3.5 of them at n = 5). Mad Rockslinger's
/// random throws reach the dummy 5.0 % of the time, not 4.7 %; with it each throw is a colossus
/// under the Colossus, and the engine adds Multistone's fanned hits to its random ones.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 141] = [
    (&[("swift_fragments", 4)], 0.0, 2.0),
    (&[("swift_fragments", 5)], 0.0, 2.0),
    (&[("swift_fragments", 6)], 0.0, 2.0),
    (&[("swift_fragments", 7)], 0.0, 2.0),
    (&[("swift_fragments", 8)], 0.0, 2.0),
    (&[("accumulating_density", 3)], 0.0, 2.0),
    (&[("accumulating_density", 4)], 0.0, 2.0),
    (&[("accumulating_density", 5)], 0.0, 2.0),
    (&[("accumulating_density", 6)], 0.0, 2.0),
    (&[("stonegrowth", 5)], 2.0, 2.04),
    (&[("stonegrowth", 6)], 2.0, 2.04),
    (&[("stonegrowth", 7)], 2.0, 2.04),
    (&[("stonegrowth", 8)], 2.0, 2.04),
    (&[("elemental_fragments", 1)], 2.0, 2.12),
    (&[("elemental_fragments", 2)], 2.0, 2.24),
    (&[("elemental_fragments", 3)], 2.0, 2.36),
    (&[("elemental_fragments", 4)], 2.0, 2.48),
    (&[("elemental_fragments", 5)], 2.0, 2.6),
    (&[("elemental_fragments", 6)], 2.0, 2.72),
    (&[("colossus_stone_fragment", 1)], 1.3, 2.05),
    (&[("colossus_stone_fragment", 2)], 1.6, 3.1),
    (&[("colossus_stone_fragment", 3)], 1.9, 4.15),
    (&[("colossus_stone_fragment", 4)], 2.2, 5.2),
    (&[("colossus_stone_fragment", 5)], 2.5, 6.25),
    (&[("colossus_stone_fragment", 6)], 2.8, 7.3),
    (&[("mad_rockslinger", 1)], 0.4986, 0.47),
    (&[("mad_rockslinger", 2)], 0.7479, 0.7),
    (&[("mad_rockslinger", 3)], 0.9972, 0.94),
    (&[("mad_rockslinger", 4)], 1.2465, 1.18),
    (&[("mad_rockslinger", 5)], 1.4958, 1.41),
    (&[("mad_rockslinger", 6)], 1.7452, 1.65),
    (
        &[("multistone_fragments", 1), ("swift_fragments", 8)],
        0.0,
        2.0,
    ),
    (
        &[("multistone_fragments", 8), ("swift_fragments", 8)],
        0.0,
        5.0,
    ),
    (
        &[("multistone_fragments", 1), ("accumulating_density", 6)],
        0.0,
        2.0,
    ),
    (
        &[("multistone_fragments", 8), ("accumulating_density", 6)],
        0.0,
        5.0,
    ),
    (
        &[("multistone_fragments", 1), ("stonegrowth", 8)],
        2.0,
        2.04,
    ),
    (
        &[("multistone_fragments", 8), ("stonegrowth", 8)],
        5.0,
        5.04,
    ),
    (
        &[("multistone_fragments", 8), ("arcanastone", 1)],
        5.15,
        5.06,
    ),
    (
        &[("multistone_fragments", 8), ("arcanastone", 8)],
        6.2,
        5.48,
    ),
    (
        &[("multistone_fragments", 1), ("elemental_fragments", 1)],
        2.0,
        2.12,
    ),
    (
        &[("multistone_fragments", 1), ("elemental_fragments", 6)],
        2.0,
        2.72,
    ),
    (
        &[("multistone_fragments", 8), ("elemental_fragments", 1)],
        5.0,
        5.12,
    ),
    (
        &[("multistone_fragments", 8), ("elemental_fragments", 6)],
        5.0,
        5.72,
    ),
    (
        &[("multistone_fragments", 1), ("colossus_stone_fragment", 1)],
        1.0,
        2.05,
    ),
    (
        &[("multistone_fragments", 1), ("colossus_stone_fragment", 6)],
        1.0,
        7.3,
    ),
    (
        &[("multistone_fragments", 8), ("colossus_stone_fragment", 1)],
        2.5,
        5.05,
    ),
    (
        &[("multistone_fragments", 8), ("colossus_stone_fragment", 6)],
        10.0,
        10.3,
    ),
    (
        &[("multistone_fragments", 1), ("mad_rockslinger", 1)],
        0.5485,
        0.47,
    ),
    (
        &[("multistone_fragments", 1), ("mad_rockslinger", 6)],
        1.795,
        1.65,
    ),
    (
        &[("multistone_fragments", 8), ("mad_rockslinger", 1)],
        0.8975,
        3.47,
    ),
    (
        &[("multistone_fragments", 8), ("mad_rockslinger", 6)],
        2.144,
        4.65,
    ),
    (
        &[("swift_fragments", 1), ("accumulating_density", 6)],
        0.0,
        2.0,
    ),
    (
        &[("swift_fragments", 8), ("accumulating_density", 1)],
        0.0,
        2.0,
    ),
    (
        &[("swift_fragments", 8), ("accumulating_density", 6)],
        0.0,
        2.0,
    ),
    (&[("swift_fragments", 1), ("stonegrowth", 8)], 2.0, 2.04),
    (&[("swift_fragments", 8), ("stonegrowth", 1)], 0.0, 2.0),
    (&[("swift_fragments", 8), ("stonegrowth", 8)], 0.0, 2.04),
    (&[("swift_fragments", 8), ("fragment_growth", 1)], 0.0, 2.0),
    (&[("swift_fragments", 8), ("fragment_growth", 8)], 0.0, 2.0),
    (&[("swift_fragments", 8), ("arcanastone", 1)], 0.0, 2.06),
    (&[("swift_fragments", 8), ("arcanastone", 8)], 0.0, 2.48),
    (
        &[("swift_fragments", 1), ("elemental_fragments", 1)],
        2.0,
        2.12,
    ),
    (
        &[("swift_fragments", 1), ("elemental_fragments", 6)],
        2.0,
        2.72,
    ),
    (
        &[("swift_fragments", 8), ("elemental_fragments", 1)],
        0.0,
        2.12,
    ),
    (
        &[("swift_fragments", 8), ("elemental_fragments", 6)],
        0.0,
        2.72,
    ),
    (
        &[("swift_fragments", 1), ("colossus_stone_fragment", 1)],
        1.6,
        2.05,
    ),
    (
        &[("swift_fragments", 1), ("colossus_stone_fragment", 6)],
        4.6,
        7.3,
    ),
    (
        &[("swift_fragments", 8), ("colossus_stone_fragment", 1)],
        0.0,
        2.05,
    ),
    (
        &[("swift_fragments", 8), ("colossus_stone_fragment", 6)],
        0.0,
        7.3,
    ),
    (
        &[("swift_fragments", 1), ("mad_rockslinger", 1)],
        0.3601,
        0.47,
    ),
    (
        &[("swift_fragments", 1), ("mad_rockslinger", 6)],
        1.2604,
        1.65,
    ),
    (&[("swift_fragments", 8), ("mad_rockslinger", 1)], 0.0, 0.47),
    (&[("swift_fragments", 8), ("mad_rockslinger", 6)], 0.0, 1.65),
    (
        &[("accumulating_density", 1), ("stonegrowth", 8)],
        2.0,
        2.04,
    ),
    (&[("accumulating_density", 6), ("stonegrowth", 1)], 0.0, 2.0),
    (
        &[("accumulating_density", 6), ("stonegrowth", 8)],
        0.0,
        2.04,
    ),
    (
        &[("accumulating_density", 6), ("fragment_growth", 1)],
        0.0,
        2.0,
    ),
    (
        &[("accumulating_density", 6), ("fragment_growth", 8)],
        0.0,
        2.0,
    ),
    (
        &[("accumulating_density", 6), ("arcanastone", 1)],
        0.0,
        2.06,
    ),
    (
        &[("accumulating_density", 6), ("arcanastone", 8)],
        0.0,
        2.48,
    ),
    (
        &[("accumulating_density", 1), ("elemental_fragments", 1)],
        2.0,
        2.12,
    ),
    (
        &[("accumulating_density", 1), ("elemental_fragments", 6)],
        2.0,
        2.72,
    ),
    (
        &[("accumulating_density", 6), ("elemental_fragments", 1)],
        0.0,
        2.12,
    ),
    (
        &[("accumulating_density", 6), ("elemental_fragments", 6)],
        0.0,
        2.72,
    ),
    (
        &[("accumulating_density", 1), ("colossus_stone_fragment", 1)],
        1.9,
        2.05,
    ),
    (
        &[("accumulating_density", 1), ("colossus_stone_fragment", 6)],
        6.4,
        7.3,
    ),
    (
        &[("accumulating_density", 6), ("colossus_stone_fragment", 1)],
        0.0,
        2.05,
    ),
    (
        &[("accumulating_density", 6), ("colossus_stone_fragment", 6)],
        0.0,
        7.3,
    ),
    (
        &[("accumulating_density", 1), ("mad_rockslinger", 1)],
        0.3324,
        0.47,
    ),
    (
        &[("accumulating_density", 1), ("mad_rockslinger", 6)],
        1.1634,
        1.65,
    ),
    (
        &[("accumulating_density", 6), ("mad_rockslinger", 1)],
        0.0,
        0.47,
    ),
    (
        &[("accumulating_density", 6), ("mad_rockslinger", 6)],
        0.0,
        1.65,
    ),
    (&[("stonegrowth", 8), ("fragment_growth", 1)], 2.0, 2.04),
    (&[("stonegrowth", 8), ("fragment_growth", 8)], 2.0, 2.04),
    (&[("stonegrowth", 8), ("arcanastone", 1)], 2.06, 2.1),
    (&[("stonegrowth", 8), ("arcanastone", 8)], 2.48, 2.52),
    (&[("stonegrowth", 1), ("elemental_fragments", 1)], 2.0, 2.12),
    (&[("stonegrowth", 1), ("elemental_fragments", 6)], 2.0, 2.72),
    (&[("stonegrowth", 8), ("elemental_fragments", 1)], 2.0, 2.16),
    (&[("stonegrowth", 8), ("elemental_fragments", 6)], 2.0, 2.76),
    (
        &[("stonegrowth", 1), ("colossus_stone_fragment", 1)],
        1.3,
        2.05,
    ),
    (
        &[("stonegrowth", 1), ("colossus_stone_fragment", 6)],
        2.8,
        7.3,
    ),
    (
        &[("stonegrowth", 8), ("colossus_stone_fragment", 1)],
        1.3,
        2.09,
    ),
    (
        &[("stonegrowth", 8), ("colossus_stone_fragment", 6)],
        2.8,
        7.34,
    ),
    (&[("stonegrowth", 1), ("mad_rockslinger", 1)], 0.4986, 0.47),
    (&[("stonegrowth", 1), ("mad_rockslinger", 6)], 1.7452, 1.65),
    (&[("stonegrowth", 8), ("mad_rockslinger", 1)], 0.4155, 0.51),
    (&[("stonegrowth", 8), ("mad_rockslinger", 6)], 1.4543, 1.69),
    (
        &[("fragment_growth", 1), ("elemental_fragments", 1)],
        2.0,
        2.12,
    ),
    (
        &[("fragment_growth", 1), ("elemental_fragments", 6)],
        2.0,
        2.72,
    ),
    (
        &[("fragment_growth", 8), ("elemental_fragments", 1)],
        2.0,
        2.12,
    ),
    (
        &[("fragment_growth", 8), ("elemental_fragments", 6)],
        2.0,
        2.72,
    ),
    (
        &[("fragment_growth", 1), ("colossus_stone_fragment", 1)],
        1.3,
        2.05,
    ),
    (
        &[("fragment_growth", 1), ("colossus_stone_fragment", 6)],
        2.8,
        7.3,
    ),
    (
        &[("fragment_growth", 8), ("colossus_stone_fragment", 1)],
        1.588,
        2.05,
    ),
    (
        &[("fragment_growth", 8), ("colossus_stone_fragment", 6)],
        4.528,
        7.3,
    ),
    (
        &[("fragment_growth", 1), ("mad_rockslinger", 1)],
        0.4986,
        0.47,
    ),
    (
        &[("fragment_growth", 1), ("mad_rockslinger", 6)],
        1.7452,
        1.65,
    ),
    (
        &[("fragment_growth", 8), ("mad_rockslinger", 6)],
        1.6753,
        1.65,
    ),
    (
        &[("arcanastone", 1), ("elemental_fragments", 1)],
        2.126,
        2.18,
    ),
    (
        &[("arcanastone", 1), ("elemental_fragments", 6)],
        2.156,
        2.78,
    ),
    (
        &[("arcanastone", 8), ("elemental_fragments", 1)],
        3.008,
        2.6,
    ),
    (
        &[("arcanastone", 8), ("elemental_fragments", 6)],
        3.248,
        3.2,
    ),
    (
        &[("arcanastone", 1), ("colossus_stone_fragment", 1)],
        1.339,
        2.1115,
    ),
    (
        &[("arcanastone", 1), ("colossus_stone_fragment", 6)],
        2.884,
        7.519,
    ),
    (
        &[("arcanastone", 8), ("colossus_stone_fragment", 1)],
        1.612,
        2.542,
    ),
    (
        &[("arcanastone", 8), ("colossus_stone_fragment", 6)],
        3.472,
        9.052,
    ),
    (
        &[("arcanastone", 1), ("mad_rockslinger", 1)],
        0.5136,
        0.4841,
    ),
    (
        &[("arcanastone", 1), ("mad_rockslinger", 6)],
        1.7975,
        1.6995,
    ),
    (
        &[("arcanastone", 8), ("mad_rockslinger", 1)],
        0.6183,
        0.5828,
    ),
    (&[("arcanastone", 8), ("mad_rockslinger", 6)], 2.164, 2.046),
    (
        &[("elemental_fragments", 1), ("colossus_stone_fragment", 1)],
        1.3,
        2.173,
    ),
    (
        &[("elemental_fragments", 1), ("colossus_stone_fragment", 6)],
        2.8,
        7.738,
    ),
    (
        &[("elemental_fragments", 6), ("colossus_stone_fragment", 1)],
        1.3,
        2.788,
    ),
    (
        &[("elemental_fragments", 6), ("colossus_stone_fragment", 6)],
        2.8,
        9.928,
    ),
    (
        &[("elemental_fragments", 6), ("mad_rockslinger", 1)],
        0.4986,
        0.6392,
    ),
    (
        &[("elemental_fragments", 6), ("mad_rockslinger", 6)],
        1.7452,
        2.244,
    ),
    (
        &[("colossus_stone_fragment", 1), ("mad_rockslinger", 1)],
        0.5934,
        0.47,
    ),
    (
        &[("colossus_stone_fragment", 1), ("mad_rockslinger", 6)],
        3.0657,
        1.65,
    ),
    (
        &[("colossus_stone_fragment", 6), ("mad_rockslinger", 1)],
        2.0643,
        0.47,
    ),
    (
        &[("colossus_stone_fragment", 6), ("mad_rockslinger", 6)],
        10.6654,
        1.65,
    ),
];

/// Damage-weighted hits a use is expected to land, Fragment Growth's rolls and Mad Rockslinger's
/// throws averaged.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    let at = |grown: bool| {
        let hits = |headings: &[f32]| {
            proc_odds::expected(SKILL, &throw(base, &tree, headings, &mut || grown))
        };
        if !tree.learned(MAD) {
            return hits(&fanned(count(&tree)));
        }
        let mean = (0..DIRECTIONS).map(|d| hits(&[d as f32])).sum::<f32>() / DIRECTIONS as f32;
        count(&tree) as f32 * mean
    };
    let chance = tree
        .proc(GROWTH, "projectile_size")
        .map_or(0., |(chance, _)| chance);
    let miss = at(false);
    if chance > 0. {
        miss + chance * (at(true) - miss)
    } else {
        miss
    }
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_straight_fragments_land_on_the_dummy() {
    let mods = parity::mods(SKILL, &[]);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    let hits = parity::play(SKILL, &super::apply(base, &tree), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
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
