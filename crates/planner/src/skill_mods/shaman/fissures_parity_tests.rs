//! The engine's dummy hits held to the sim's as Fissures' nodes play: the zone's pulses and
//! ticks, its growth and falling damage, and the objects its hits make.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "fissures";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "trembling_earth",
    "frequent_shaking",
    "enlargening_earthquake",
    "manual_quake",
    "field_of_landmass",
    "earth_crack",
    "comet_fall",
    "electrocharged_fissures",
    "natural_disaster",
];

/// Ranks, the sim's hits and the engine's. The engine counts a hit a pulse plus what Frequent
/// Shaking's shorter tick fits into the first 0.2 s, where the zone hits on its ticks, each a
/// tick and the wait for its next contact check after the last, and goes on the Step after its
/// last pulse, which can come before the next tick. It adds each node's row to the others' where
/// the game combines them: Manual Quake leaves one pulse whatever Trembling Earth and Enlargening
/// Earthquake add (L0x33b), Enlargening's falling damage weighs down every pulse the others add,
/// and the procs' rows count the base use's ten hits where each hit of a longer or faster zone
/// rolls them too.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 64] = [
    (&[("frequent_shaking", 3)], 10.0, 11.0),
    (&[("frequent_shaking", 4)], 10.0, 11.0),
    (&[("frequent_shaking", 5)], 10.0, 11.0),
    (&[("frequent_shaking", 8)], 11.0, 12.0),
    (
        &[("trembling_earth", 1), ("frequent_shaking", 8)],
        12.0,
        13.0,
    ),
    (
        &[("trembling_earth", 8), ("frequent_shaking", 8)],
        23.0,
        24.0,
    ),
    (
        &[("trembling_earth", 1), ("enlargening_earthquake", 1)],
        14.3201,
        13.71,
    ),
    (
        &[("trembling_earth", 1), ("enlargening_earthquake", 6)],
        10.8026,
        11.77,
    ),
    (
        &[("trembling_earth", 8), ("enlargening_earthquake", 1)],
        21.6627,
        24.71,
    ),
    (
        &[("trembling_earth", 8), ("enlargening_earthquake", 6)],
        11.0018,
        22.77,
    ),
    (&[("trembling_earth", 1), ("manual_quake", 1)], 1.0, 2.0),
    (&[("trembling_earth", 1), ("manual_quake", 6)], 1.0, 2.0),
    (&[("trembling_earth", 8), ("manual_quake", 1)], 1.0, 13.0),
    (&[("trembling_earth", 8), ("manual_quake", 6)], 1.0, 13.0),
    (&[("trembling_earth", 1), ("earth_crack", 1)], 11.33, 11.3),
    (&[("trembling_earth", 1), ("earth_crack", 8)], 13.64, 13.4),
    (&[("trembling_earth", 8), ("earth_crack", 1)], 22.66, 22.3),
    (&[("trembling_earth", 8), ("earth_crack", 8)], 27.28, 24.4),
    (&[("trembling_earth", 1), ("comet_fall", 1)], 11.33, 11.3),
    (&[("trembling_earth", 1), ("comet_fall", 8)], 13.64, 13.4),
    (&[("trembling_earth", 8), ("comet_fall", 1)], 22.66, 22.3),
    (&[("trembling_earth", 8), ("comet_fall", 8)], 27.28, 24.4),
    (
        &[("trembling_earth", 1), ("electrocharged_fissures", 1)],
        12.1,
        12.0,
    ),
    (
        &[("trembling_earth", 1), ("electrocharged_fissures", 6)],
        17.6,
        17.0,
    ),
    (
        &[("trembling_earth", 8), ("electrocharged_fissures", 1)],
        24.2,
        23.0,
    ),
    (
        &[("trembling_earth", 8), ("electrocharged_fissures", 6)],
        35.2,
        28.0,
    ),
    (
        &[("trembling_earth", 1), ("natural_disaster", 1)],
        13.2,
        13.0,
    ),
    (
        &[("trembling_earth", 1), ("natural_disaster", 6)],
        24.2,
        23.0,
    ),
    (
        &[("trembling_earth", 8), ("natural_disaster", 1)],
        26.4,
        24.0,
    ),
    (
        &[("trembling_earth", 8), ("natural_disaster", 6)],
        48.4,
        34.0,
    ),
    (
        &[("frequent_shaking", 8), ("enlargening_earthquake", 1)],
        13.7136,
        14.71,
    ),
    (
        &[("frequent_shaking", 8), ("enlargening_earthquake", 6)],
        11.772,
        12.77,
    ),
    (&[("frequent_shaking", 8), ("manual_quake", 1)], 2.0, 3.0),
    (&[("frequent_shaking", 8), ("manual_quake", 6)], 2.0, 3.0),
    (
        &[("frequent_shaking", 8), ("field_of_landmass", 1)],
        11.0,
        12.0,
    ),
    (
        &[("frequent_shaking", 8), ("field_of_landmass", 8)],
        11.0,
        12.0,
    ),
    (&[("frequent_shaking", 8), ("earth_crack", 1)], 11.33, 12.3),
    (&[("frequent_shaking", 8), ("earth_crack", 8)], 13.64, 14.4),
    (&[("frequent_shaking", 8), ("comet_fall", 1)], 11.33, 12.3),
    (&[("frequent_shaking", 8), ("comet_fall", 8)], 13.64, 14.4),
    (
        &[("frequent_shaking", 8), ("electrocharged_fissures", 1)],
        12.1,
        13.0,
    ),
    (
        &[("frequent_shaking", 8), ("electrocharged_fissures", 6)],
        17.6,
        18.0,
    ),
    (
        &[("frequent_shaking", 8), ("natural_disaster", 1)],
        13.2,
        14.0,
    ),
    (
        &[("frequent_shaking", 8), ("natural_disaster", 6)],
        24.2,
        24.0,
    ),
    (
        &[("enlargening_earthquake", 1), ("manual_quake", 1)],
        1.0,
        3.71,
    ),
    (
        &[("enlargening_earthquake", 1), ("manual_quake", 6)],
        1.0,
        3.71,
    ),
    (
        &[("enlargening_earthquake", 6), ("manual_quake", 1)],
        1.0,
        1.77,
    ),
    (
        &[("enlargening_earthquake", 6), ("manual_quake", 6)],
        1.0,
        1.77,
    ),
    (
        &[("enlargening_earthquake", 1), ("earth_crack", 1)],
        13.095,
        13.01,
    ),
    (
        &[("enlargening_earthquake", 1), ("earth_crack", 8)],
        15.7649,
        15.11,
    ),
    (
        &[("enlargening_earthquake", 6), ("earth_crack", 1)],
        11.0952,
        11.07,
    ),
    (
        &[("enlargening_earthquake", 6), ("earth_crack", 8)],
        13.3573,
        13.17,
    ),
    (
        &[("enlargening_earthquake", 1), ("comet_fall", 1)],
        13.095,
        13.01,
    ),
    (
        &[("enlargening_earthquake", 1), ("comet_fall", 8)],
        15.7649,
        15.11,
    ),
    (
        &[("enlargening_earthquake", 6), ("comet_fall", 1)],
        11.0952,
        11.07,
    ),
    (
        &[("enlargening_earthquake", 6), ("comet_fall", 8)],
        13.3573,
        13.17,
    ),
    (
        &[
            ("enlargening_earthquake", 1),
            ("electrocharged_fissures", 1),
        ],
        13.985,
        13.71,
    ),
    (
        &[
            ("enlargening_earthquake", 1),
            ("electrocharged_fissures", 6),
        ],
        20.3418,
        18.71,
    ),
    (
        &[
            ("enlargening_earthquake", 6),
            ("electrocharged_fissures", 1),
        ],
        11.8492,
        11.77,
    ),
    (
        &[
            ("enlargening_earthquake", 6),
            ("electrocharged_fissures", 6),
        ],
        17.2353,
        16.77,
    ),
    (
        &[("enlargening_earthquake", 1), ("natural_disaster", 1)],
        15.2563,
        14.71,
    ),
    (
        &[("enlargening_earthquake", 1), ("natural_disaster", 6)],
        27.97,
        24.71,
    ),
    (
        &[("enlargening_earthquake", 6), ("natural_disaster", 1)],
        12.9264,
        12.77,
    ),
    (
        &[("enlargening_earthquake", 6), ("natural_disaster", 6)],
        23.6985,
        22.77,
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

#[test]
fn the_zone_hits_the_dummy_on_each_of_its_ten_ticks() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 10, "{hits:?}");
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
