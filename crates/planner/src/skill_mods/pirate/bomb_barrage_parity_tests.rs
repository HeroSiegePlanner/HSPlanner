//! The engine's dummy hits held to the sim's as Bomb Barrage's nodes play: the bombs thrown
//! round 330 px out along the aim, the dummy standing where they land, the cursor on it.
use super::cast;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "pirate";
const SKILL: &str = "bomb_barrage";
const MOLTEN: &str = "molten_heat_bombs";
const SCATTER: &str = "sharp_scatter";
const CROSSED: &str = "crossed_spot";
const RAIN: &str = "rain_of_bombs";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "bombardation",
    "barrage_blasting_radius",
    "rapid_barrage",
    MOLTEN,
    SCATTER,
    CROSSED,
    "bomb_shower",
    RAIN,
];
/// Sharp Scatter's chance a bomb per rank.
const SCATTER_CHANCE: f32 = 0.04;

/// The engine's base is 6.1, averaged over aims; the sim aims through the dummy.
const AVERAGED: f32 = 0.1;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's rows average over the aim and add up, the sim aims through the dummy: more bombs
/// land bigger blasts, and Radius with Rapid Barrage widen the same blast up to all 25 bombs.
/// Crossed Spot sends every bomb the other nodes add to the cursor, Rain of Bombs drops them on a
/// ring 225 px round it, and Molten Heat's blazes and Sharp Scatter's shreds come with each bomb
/// that lands on the dummy.
const GAPS: [Gap; 129] = [
    (&[("bombardation", 1)], 7.1, 7.7),
    (&[("bombardation", 3)], 10.1, 10.9),
    (&[("bombardation", 4)], 12.1, 12.5),
    (&[("bombardation", 5)], 13.1, 13.5),
    (&[("bombardation", 6)], 14.1, 13.5),
    (&[("bombardation", 7)], 15.1, 13.5),
    (&[("bombardation", 8)], 16.1, 13.5),
    (&[("barrage_blasting_radius", 1)], 10.1, 10.3),
    (&[("barrage_blasting_radius", 2)], 11.1, 12.7),
    (&[("barrage_blasting_radius", 3)], 12.1, 14.1),
    (&[("barrage_blasting_radius", 4)], 13.1, 14.8),
    (&[("barrage_blasting_radius", 5)], 14.1, 15.0),
    (&[("barrage_blasting_radius", 6)], 15.1, 15.0),
    (&[("barrage_blasting_radius", 7)], 15.1, 15.0),
    (&[("barrage_blasting_radius", 8)], 15.1, 15.0),
    (&[("rapid_barrage", 1)], 13.1, 14.45),
    (&[("rapid_barrage", 2)], 15.1, 15.0),
    (&[("rapid_barrage", 3)], 15.1, 15.0),
    (&[("rapid_barrage", 4)], 20.1, 15.0),
    (&[("rapid_barrage", 5)], 23.1, 15.0),
    (&[("rapid_barrage", 6)], 25.1, 15.0),
    (
        &[("bombardation", 1), ("barrage_blasting_radius", 1)],
        12.1,
        11.9,
    ),
    (
        &[("bombardation", 1), ("barrage_blasting_radius", 8)],
        18.1,
        16.6,
    ),
    (
        &[("bombardation", 8), ("barrage_blasting_radius", 1)],
        26.1,
        17.7,
    ),
    (
        &[("bombardation", 8), ("barrage_blasting_radius", 8)],
        39.1,
        22.4,
    ),
    (&[("bombardation", 1), ("rapid_barrage", 1)], 16.1, 16.05),
    (&[("bombardation", 1), ("rapid_barrage", 6)], 30.1, 16.6),
    (&[("bombardation", 8), ("rapid_barrage", 1)], 34.1, 21.85),
    (&[("bombardation", 8), ("rapid_barrage", 6)], 65.1, 22.4),
    (
        &[("bombardation", 1), ("molten_heat_bombs", 1)],
        7.154,
        7.745,
    ),
    (
        &[("bombardation", 1), ("molten_heat_bombs", 8)],
        10.556,
        10.58,
    ),
    (
        &[("bombardation", 8), ("molten_heat_bombs", 1)],
        16.199,
        13.545,
    ),
    (
        &[("bombardation", 8), ("molten_heat_bombs", 8)],
        22.436,
        16.38,
    ),
    (&[("bombardation", 1), ("sharp_scatter", 1)], 8.0667, 8.51),
    (&[("bombardation", 1), ("sharp_scatter", 8)], 14.8333, 14.18),
    (&[("bombardation", 8), ("sharp_scatter", 1)], 18.2, 14.31),
    (&[("bombardation", 8), ("sharp_scatter", 8)], 32.9, 19.98),
    (&[("bombardation", 1), ("crossed_spot", 1)], 18.0, 16.6),
    (&[("bombardation", 1), ("crossed_spot", 6)], 108.0, 91.6),
    (&[("bombardation", 8), ("crossed_spot", 1)], 39.0, 22.4),
    (&[("bombardation", 8), ("crossed_spot", 6)], 234.0001, 97.4),
    (&[("bombardation", 1), ("bomb_shower", 1)], 60.1, 51.7),
    (&[("bombardation", 1), ("bomb_shower", 6)], 60.1, 51.7),
    (&[("bombardation", 8), ("bomb_shower", 1)], 130.1, 57.5),
    (&[("bombardation", 8), ("bomb_shower", 6)], 130.1, 57.5),
    (&[("bombardation", 1), ("rain_of_bombs", 1)], 1.0, 2.6),
    (&[("bombardation", 1), ("rain_of_bombs", 6)], 1.0, 2.6),
    (&[("bombardation", 8), ("rain_of_bombs", 1)], 1.0, 8.4),
    (&[("bombardation", 8), ("rain_of_bombs", 6)], 1.0, 8.4),
    (
        &[("barrage_blasting_radius", 1), ("rapid_barrage", 1)],
        13.1,
        18.65,
    ),
    (
        &[("barrage_blasting_radius", 1), ("rapid_barrage", 6)],
        25.1,
        19.2,
    ),
    (
        &[("barrage_blasting_radius", 8), ("rapid_barrage", 1)],
        15.1,
        23.35,
    ),
    (
        &[("barrage_blasting_radius", 8), ("rapid_barrage", 6)],
        25.1,
        23.9,
    ),
    (
        &[("barrage_blasting_radius", 1), ("molten_heat_bombs", 1)],
        10.145,
        10.345,
    ),
    (
        &[("barrage_blasting_radius", 1), ("molten_heat_bombs", 8)],
        12.98,
        13.18,
    ),
    (
        &[("barrage_blasting_radius", 8), ("molten_heat_bombs", 1)],
        15.145,
        15.045,
    ),
    (
        &[("barrage_blasting_radius", 8), ("molten_heat_bombs", 8)],
        17.98,
        17.88,
    ),
    (
        &[("barrage_blasting_radius", 1), ("sharp_scatter", 1)],
        10.9933,
        11.11,
    ),
    (
        &[("barrage_blasting_radius", 1), ("sharp_scatter", 8)],
        17.2467,
        16.78,
    ),
    (
        &[("barrage_blasting_radius", 8), ("sharp_scatter", 1)],
        16.8,
        15.81,
    ),
    (
        &[("barrage_blasting_radius", 8), ("sharp_scatter", 8)],
        28.7,
        21.48,
    ),
    (
        &[("barrage_blasting_radius", 1), ("crossed_spot", 1)],
        15.0,
        19.2,
    ),
    (
        &[("barrage_blasting_radius", 1), ("crossed_spot", 6)],
        90.0,
        94.2,
    ),
    (
        &[("barrage_blasting_radius", 8), ("crossed_spot", 1)],
        15.0,
        23.9,
    ),
    (
        &[("barrage_blasting_radius", 8), ("crossed_spot", 6)],
        90.0,
        98.9,
    ),
    (
        &[("barrage_blasting_radius", 1), ("bomb_shower", 1)],
        50.1,
        54.3,
    ),
    (
        &[("barrage_blasting_radius", 1), ("bomb_shower", 6)],
        50.1,
        54.3,
    ),
    (
        &[("barrage_blasting_radius", 8), ("bomb_shower", 1)],
        50.1,
        59.0,
    ),
    (
        &[("barrage_blasting_radius", 8), ("bomb_shower", 6)],
        50.1,
        59.0,
    ),
    (
        &[("barrage_blasting_radius", 1), ("rain_of_bombs", 1)],
        1.0,
        5.2,
    ),
    (
        &[("barrage_blasting_radius", 1), ("rain_of_bombs", 6)],
        1.0,
        5.2,
    ),
    (
        &[("barrage_blasting_radius", 8), ("rain_of_bombs", 1)],
        1.0,
        9.9,
    ),
    (
        &[("barrage_blasting_radius", 8), ("rain_of_bombs", 6)],
        1.0,
        9.9,
    ),
    (
        &[("rapid_barrage", 1), ("molten_heat_bombs", 1)],
        13.145,
        14.495,
    ),
    (
        &[("rapid_barrage", 1), ("molten_heat_bombs", 8)],
        15.98,
        17.33,
    ),
    (
        &[("rapid_barrage", 6), ("molten_heat_bombs", 1)],
        25.145,
        15.045,
    ),
    (
        &[("rapid_barrage", 6), ("molten_heat_bombs", 8)],
        27.98,
        17.88,
    ),
    (
        &[("rapid_barrage", 1), ("sharp_scatter", 1)],
        14.1933,
        15.26,
    ),
    (
        &[("rapid_barrage", 1), ("sharp_scatter", 8)],
        21.8467,
        20.93,
    ),
    (&[("rapid_barrage", 6), ("sharp_scatter", 1)], 28.44, 15.81),
    (&[("rapid_barrage", 6), ("sharp_scatter", 8)], 51.82, 21.48),
    (&[("rapid_barrage", 1), ("crossed_spot", 1)], 15.0, 23.35),
    (&[("rapid_barrage", 1), ("crossed_spot", 6)], 90.0, 98.35),
    (&[("rapid_barrage", 6), ("crossed_spot", 1)], 15.0, 23.9),
    (&[("rapid_barrage", 6), ("crossed_spot", 6)], 90.0, 98.9),
    (&[("rapid_barrage", 1), ("bomb_shower", 1)], 50.1, 58.45),
    (&[("rapid_barrage", 1), ("bomb_shower", 6)], 50.1, 58.45),
    (&[("rapid_barrage", 6), ("bomb_shower", 1)], 50.1, 59.0),
    (&[("rapid_barrage", 6), ("bomb_shower", 6)], 100.1, 59.0),
    (&[("rapid_barrage", 1), ("rain_of_bombs", 1)], 1.0, 9.35),
    (&[("rapid_barrage", 1), ("rain_of_bombs", 6)], 1.0, 9.35),
    (&[("rapid_barrage", 6), ("rain_of_bombs", 1)], 1.0, 9.9),
    (&[("rapid_barrage", 6), ("rain_of_bombs", 6)], 1.0, 9.9),
    (
        &[("molten_heat_bombs", 1), ("crossed_spot", 1)],
        15.135,
        15.045,
    ),
    (
        &[("molten_heat_bombs", 1), ("crossed_spot", 6)],
        90.81,
        90.045,
    ),
    (
        &[("molten_heat_bombs", 8), ("crossed_spot", 1)],
        23.64,
        17.88,
    ),
    (
        &[("molten_heat_bombs", 8), ("crossed_spot", 6)],
        141.84,
        92.88,
    ),
    (
        &[("molten_heat_bombs", 1), ("bomb_shower", 1)],
        50.46,
        50.145,
    ),
    (
        &[("molten_heat_bombs", 1), ("bomb_shower", 6)],
        50.46,
        50.145,
    ),
    (
        &[("molten_heat_bombs", 8), ("bomb_shower", 1)],
        73.14,
        52.98,
    ),
    (
        &[("molten_heat_bombs", 8), ("bomb_shower", 6)],
        73.14,
        52.98,
    ),
    (
        &[("molten_heat_bombs", 1), ("rain_of_bombs", 1)],
        1.3,
        1.045,
    ),
    (
        &[("molten_heat_bombs", 1), ("rain_of_bombs", 6)],
        1.3,
        1.045,
    ),
    (&[("molten_heat_bombs", 8), ("rain_of_bombs", 1)], 3.4, 3.88),
    (&[("molten_heat_bombs", 8), ("rain_of_bombs", 6)], 3.4, 3.88),
    (&[("sharp_scatter", 1), ("crossed_spot", 1)], 16.35, 15.81),
    (&[("sharp_scatter", 1), ("crossed_spot", 6)], 98.1, 90.81),
    (&[("sharp_scatter", 8), ("crossed_spot", 1)], 25.8, 21.48),
    (&[("sharp_scatter", 8), ("crossed_spot", 6)], 154.8, 96.48),
    (&[("sharp_scatter", 1), ("bomb_shower", 1)], 53.78, 50.91),
    (&[("sharp_scatter", 1), ("bomb_shower", 6)], 54.14, 50.91),
    (&[("sharp_scatter", 8), ("bomb_shower", 1)], 79.54, 56.58),
    (&[("sharp_scatter", 8), ("bomb_shower", 6)], 82.42, 56.58),
    (&[("sharp_scatter", 1), ("rain_of_bombs", 1)], 1.0, 1.81),
    (&[("sharp_scatter", 1), ("rain_of_bombs", 6)], 1.0, 1.81),
    (&[("sharp_scatter", 8), ("rain_of_bombs", 1)], 1.0, 7.48),
    (&[("sharp_scatter", 8), ("rain_of_bombs", 6)], 1.0, 7.48),
    (&[("crossed_spot", 1), ("bomb_shower", 1)], 74.9999, 59.0),
    (&[("crossed_spot", 1), ("bomb_shower", 6)], 375.0023, 59.0),
    (&[("crossed_spot", 6), ("bomb_shower", 1)], 450.0005, 134.0),
    (&[("crossed_spot", 6), ("bomb_shower", 6)], 2249.9958, 134.0),
    (&[("crossed_spot", 1), ("rain_of_bombs", 1)], 20.4, 9.9),
    (&[("crossed_spot", 1), ("rain_of_bombs", 6)], 46.8, 9.9),
    (&[("crossed_spot", 6), ("rain_of_bombs", 1)], 122.4, 84.9),
    (&[("crossed_spot", 6), ("rain_of_bombs", 6)], 280.8002, 84.9),
    (&[("bomb_shower", 1), ("rain_of_bombs", 1)], 1.0, 45.0),
    (&[("bomb_shower", 1), ("rain_of_bombs", 6)], 1.0, 45.0),
    (&[("bomb_shower", 6), ("rain_of_bombs", 1)], 1.0, 45.0),
    (&[("bomb_shower", 6), ("rain_of_bombs", 6)], 1.0, 45.0),
];

fn made(ranks: &[(&str, u32)], odds: [f32; 2]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, Some(odds))
}

/// The sim's hits of a use whose rolls all come up as `odds` say, each bomb played alone, as the
/// bombs a use queues up outgrow the room the sim keeps.
fn hits(ranks: &[(&str, u32)], odds: [f32; 2]) -> f32 {
    parity::weighted_apart(SKILL, &made(ranks, odds))
}

/// Molten Heat's and Sharp Scatter's chances a bomb with `ranks`.
fn chances(ranks: &[(&str, u32)]) -> [f32; 2] {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let molten = tree.proc(MOLTEN, "fire_skill_damage");
    [
        molten.map_or(0., |(chance, _)| chance),
        SCATTER_CHANCE * mods.rank(SCATTER) as f32,
    ]
}

/// The sim's hits a use is expected to land, each node's rolls adding up apart.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let none = hits(ranks, [0., 0.]);
    let [molten, scatter] = chances(ranks);
    let rolled = |chance: f32, odds| {
        if chance > 0. {
            chance * (hits(ranks, odds) - none)
        } else {
            0.
        }
    };
    none + rolled(molten, [1., 0.]) + rolled(scatter, [0., 1.])
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The sim's hits with the 0.1 the engine's base 6.1 adds, averaged over the aim, while the bombs
/// follow the aim.
fn as_counted(ranks: &[(&str, u32)]) -> f32 {
    let cursor = ranks.iter().any(|(id, _)| [CROSSED, RAIN].contains(id));
    expected(ranks) + if cursor { 0. } else { AVERAGED }
}

#[test]
fn six_of_the_twenty_five_bombs_land_on_the_dummy() {
    let hits = parity::play(SKILL, &made(&[], [0., 0.]), 1).hits;
    assert_eq!(hits.len(), 6, "{hits:?}");
    assert!((engine(&[]) - as_counted(&[])).abs() < 1e-3);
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
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                sets.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &sets {
        let (sim, engine) = (as_counted(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Each node's sim hits over the base, rank by rank, for the engine's rows.
#[test]
#[ignore]
fn print_rows() {
    let base = as_counted(&[]);
    for &node in &SHAPING {
        let rows: Vec<String> = (1..=top(node))
            .map(|r| format!("{:.4}", as_counted(&[(node, r)]) - base))
            .collect();
        println!("ROW {node}: [{}]", rows.join(", "));
    }
}
