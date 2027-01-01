//! The engine's dummy hits held to the sim's as Thorned Roots' nodes play: the root segments
//! growing along the aim through the dummy, Gigathorn's ring and Hungering Hive Mind's explosions.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "prophet";
const SKILL: &str = "thorned_roots";
const PATHS: &str = "natures_path";
const GIGATHORN: &str = "gigathorn";
const HIVE: &str = "hungering_hive_mind";
const ROOTS: &str = "Prophet_Roots_obj";
const THROWN: &str = "Prophet_Thorned_Roots_Gigathorn_obj:Thrown";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 4] = ["magnitude_of_roots", PATHS, GIGATHORN, HIVE];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's Nature's Path rows aim from the player's (x, y + 6), 2.15° above the dummy's
/// centre, where the preview aims through it: an even count of paths puts two 7° off the aim, each
/// hitting twice, and an odd one leaves the middle path's two. Its Magnitude of Roots rows halve
/// the Gigathorn's 13 hits for the path's wider spacing, though the ring's 12 roots 48 px round
/// the landing all still reach the dummy, and its Nature's Path row adds a path's hit to the
/// Gigathorn, which case 417 throws instead of the paths (L0xcb jumps past the path loop). Its
/// Hungering Hive Mind row explodes every hit, the Gigathorn's too, where only the roots' Create_0
/// arms projEffect[151].
const GAPS: [Gap; 24] = [
    (&[("natures_path", 1)], 4.0000, 3.0000),
    (&[("natures_path", 2)], 2.0000, 3.0000),
    (&[("natures_path", 3)], 4.0000, 3.0000),
    (&[("natures_path", 4)], 2.0000, 3.0000),
    (&[("natures_path", 5)], 4.0000, 3.0000),
    (&[("natures_path", 6)], 2.0000, 3.0000),
    (
        &[("magnitude_of_roots", 1), ("natures_path", 1)],
        4.0000,
        3.0000,
    ),
    (
        &[("magnitude_of_roots", 1), ("natures_path", 6)],
        2.0000,
        3.0000,
    ),
    (
        &[("magnitude_of_roots", 8), ("natures_path", 1)],
        2.0000,
        1.5000,
    ),
    (
        &[("magnitude_of_roots", 8), ("natures_path", 6)],
        3.0000,
        1.5000,
    ),
    (
        &[("magnitude_of_roots", 8), ("gigathorn", 1)],
        13.0000,
        6.5000,
    ),
    (
        &[("magnitude_of_roots", 8), ("gigathorn", 6)],
        13.0000,
        6.5000,
    ),
    (&[("natures_path", 1), ("gigathorn", 1)], 13.0000, 14.0000),
    (&[("natures_path", 1), ("gigathorn", 6)], 13.0000, 14.0000),
    (&[("natures_path", 6), ("gigathorn", 1)], 13.0000, 14.0000),
    (&[("natures_path", 6), ("gigathorn", 6)], 13.0000, 14.0000),
    (
        &[("natures_path", 1), ("hungering_hive_mind", 1)],
        10.4000,
        6.2000,
    ),
    (
        &[("natures_path", 1), ("hungering_hive_mind", 6)],
        22.4000,
        12.2000,
    ),
    (
        &[("natures_path", 6), ("hungering_hive_mind", 1)],
        5.2000,
        6.2000,
    ),
    (
        &[("natures_path", 6), ("hungering_hive_mind", 6)],
        11.2000,
        12.2000,
    ),
    (
        &[("gigathorn", 1), ("hungering_hive_mind", 1)],
        32.2000,
        33.8000,
    ),
    (
        &[("gigathorn", 1), ("hungering_hive_mind", 6)],
        68.2000,
        72.8000,
    ),
    (
        &[("gigathorn", 6), ("hungering_hive_mind", 1)],
        32.2000,
        33.8000,
    ),
    (
        &[("gigathorn", 6), ("hungering_hive_mind", 6)],
        68.2000,
        72.8000,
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
    parity::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn two_segments_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn natures_path_grows_its_paths_14_degrees_apart() {
    let paths = made(&[(PATHS, 2)]);
    let turns: Vec<f32> = paths.iter().filter_map(|p| p.heading).collect();
    assert_eq!(turns, [-14., 0., 14.]);
    let [x, y] = paths[2].layout[0].offset;
    assert!((x - 64. * 14_f32.to_radians().cos()).abs() < 1e-3, "{x}");
    assert!((y + 64. * 14_f32.to_radians().sin()).abs() < 1e-3, "{y}");
}

#[test]
fn the_gigathorn_lands_past_the_dummy_and_rings_it_with_12_roots() {
    let timeline = parity::play(SKILL, &made(&[(GIGATHORN, 1)]), 1);
    let mut flight = (timeline.frames.iter().flatten()).filter(|s| s.object.name == THROWN);
    let landed = flight.next_back().expect("the throw").pos;
    assert!((landed[0] - 185.75).abs() < 0.1, "{landed:?}");
    let ring: Vec<f32> = (timeline.frames.iter().flatten())
        .filter(|s| s.object.name == ROOTS && s.age == 1)
        .map(|s| (s.pos[0] - landed[0]).hypot(s.pos[1] - landed[1]))
        .filter(|&d| d < 60.)
        .collect();
    assert_eq!(ring.len(), 12);
    assert!(ring.iter().all(|d| (d - 48.).abs() < 0.1), "{ring:?}");
    assert_eq!(timeline.hits.len(), 13, "{:?}", timeline.hits);
}

#[test]
fn every_root_explodes_on_its_first_hit_but_the_gigathorn_does_not() {
    let hits = parity::play(SKILL, &made(&[(HIVE, 1)]), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
    let ringed = parity::play(SKILL, &made(&[(HIVE, 1), (GIGATHORN, 1)]), 1).hits;
    assert_eq!(ringed.len(), 13 + 12, "{ringed:?}");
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
