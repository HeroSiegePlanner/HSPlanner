//! The engine's dummy hits held to the sim's as Twisters' nodes play: the twisters swaying out
//! along the aim, each stopped by the dummy it touches.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "shaman";
const SKILL: &str = "twisters";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "twisted_winds",
    "twistering_multitude",
    "explosive_gust",
    "windstruck",
    "upward_spiral",
    "splitting_twister",
];

/// Ranks, the sim's hits and the engine's: the engine averages each twister's hit over 120 aims
/// about the dummy's unround mask, the sim plays the aim straight at it. Windstruck's and Upward
/// Spiral's bolts roll on every twister hit, so their rows carry that base. Splitting Twister's
/// 3 + Twistering Multitude's r children are made 8 px out from the enemy its single twister hits
/// (L0xf7 places them at the colliding enemy), so each touches the dummy as it activates; the
/// engine keeps the one twister's hit.
type Gap = (&'static [(&'static str, u32)], f32, f32);

const GAPS: [Gap; 97] = [
    (&[("twisted_winds", 3)], 2.0, 2.17),
    (&[("twisted_winds", 4)], 2.0, 2.32),
    (&[("twisted_winds", 5)], 2.0, 2.09),
    (&[("twisted_winds", 6)], 2.0, 2.09),
    (&[("twistering_multitude", 1)], 1.0, 1.36),
    (&[("twistering_multitude", 2)], 1.0, 1.72),
    (&[("twistering_multitude", 3)], 2.0, 2.72),
    (&[("twistering_multitude", 4)], 3.0, 3.72),
    (&[("twistering_multitude", 5)], 3.0, 3.72),
    (&[("twistering_multitude", 6)], 3.0, 3.72),
    (&[("twistering_multitude", 7)], 4.0, 3.72),
    (&[("twistering_multitude", 8)], 5.0, 3.72),
    (&[("explosive_gust", 1)], 2.0, 2.72),
    (&[("explosive_gust", 2)], 2.0, 2.72),
    (&[("explosive_gust", 3)], 2.0, 2.72),
    (&[("explosive_gust", 4)], 2.0, 2.72),
    (&[("explosive_gust", 5)], 2.0, 2.72),
    (&[("explosive_gust", 6)], 2.0, 2.72),
    (
        &[("twisted_winds", 1), ("twistering_multitude", 8)],
        5.0,
        4.36,
    ),
    (
        &[("twisted_winds", 6), ("twistering_multitude", 1)],
        3.0,
        2.09,
    ),
    (
        &[("twisted_winds", 6), ("twistering_multitude", 8)],
        4.0,
        4.45,
    ),
    (&[("twisted_winds", 6), ("explosive_gust", 1)], 4.0, 4.18),
    (&[("twisted_winds", 6), ("explosive_gust", 6)], 4.0, 4.18),
    (
        &[("twistering_multitude", 1), ("explosive_gust", 1)],
        2.0,
        2.72,
    ),
    (
        &[("twistering_multitude", 1), ("explosive_gust", 6)],
        2.0,
        2.72,
    ),
    (
        &[("twistering_multitude", 8), ("explosive_gust", 1)],
        10.0,
        7.44,
    ),
    (
        &[("twistering_multitude", 8), ("explosive_gust", 6)],
        10.0,
        7.44,
    ),
    (&[("windstruck", 1)], 1.0345, 1.4069),
    (&[("windstruck", 2)], 1.078, 1.4661),
    (&[("windstruck", 3)], 1.1305, 1.5375),
    (&[("windstruck", 4)], 1.192, 1.6211),
    (&[("windstruck", 5)], 1.2625, 1.717),
    (&[("windstruck", 6)], 1.342, 1.8251),
    (&[("windstruck", 7)], 1.4305, 1.9455),
    (&[("windstruck", 8)], 1.528, 2.0781),
    (&[("upward_spiral", 1)], 1.0345, 1.4069),
    (&[("upward_spiral", 2)], 1.078, 1.4661),
    (&[("upward_spiral", 3)], 1.1305, 1.5375),
    (&[("upward_spiral", 4)], 1.192, 1.6211),
    (&[("upward_spiral", 5)], 1.2625, 1.717),
    (&[("upward_spiral", 6)], 1.342, 1.8251),
    (&[("upward_spiral", 7)], 1.4305, 1.9455),
    (&[("upward_spiral", 8)], 1.528, 2.0781),
    (&[("splitting_twister", 1)], 4.0, 1.0),
    (&[("splitting_twister", 2)], 4.0, 1.0),
    (&[("splitting_twister", 3)], 4.0, 1.0),
    (&[("splitting_twister", 4)], 4.0, 1.0),
    (&[("splitting_twister", 5)], 4.0, 1.0),
    (&[("splitting_twister", 6)], 4.0, 1.0),
    (&[("twisted_winds", 1), ("windstruck", 1)], 2.069, 2.0469),
    (&[("twisted_winds", 1), ("windstruck", 8)], 3.056, 2.7181),
    (&[("twisted_winds", 6), ("windstruck", 1)], 2.069, 2.1369),
    (&[("twisted_winds", 6), ("windstruck", 8)], 3.056, 2.8081),
    (&[("twisted_winds", 1), ("upward_spiral", 1)], 2.069, 2.0469),
    (&[("twisted_winds", 1), ("upward_spiral", 8)], 3.056, 2.7181),
    (&[("twisted_winds", 6), ("upward_spiral", 1)], 2.069, 2.1369),
    (&[("twisted_winds", 6), ("upward_spiral", 8)], 3.056, 2.8081),
    (&[("twisted_winds", 1), ("splitting_twister", 1)], 4.0, 1.64),
    (&[("twisted_winds", 1), ("splitting_twister", 6)], 4.0, 1.64),
    (&[("twisted_winds", 6), ("splitting_twister", 1)], 0.0, 1.73),
    (&[("twisted_winds", 6), ("splitting_twister", 6)], 4.0, 1.73),
    (
        &[("twistering_multitude", 1), ("windstruck", 1)],
        1.0345,
        1.4069,
    ),
    (
        &[("twistering_multitude", 1), ("windstruck", 8)],
        1.528,
        2.0781,
    ),
    (
        &[("twistering_multitude", 8), ("windstruck", 1)],
        5.1725,
        3.7669,
    ),
    (
        &[("twistering_multitude", 8), ("windstruck", 8)],
        7.64,
        4.4381,
    ),
    (
        &[("twistering_multitude", 1), ("upward_spiral", 1)],
        1.0345,
        1.4069,
    ),
    (
        &[("twistering_multitude", 1), ("upward_spiral", 8)],
        1.528,
        2.0781,
    ),
    (
        &[("twistering_multitude", 8), ("upward_spiral", 1)],
        5.1725,
        3.7669,
    ),
    (
        &[("twistering_multitude", 8), ("upward_spiral", 8)],
        7.64,
        4.4381,
    ),
    (
        &[("twistering_multitude", 1), ("splitting_twister", 1)],
        5.0,
        1.0,
    ),
    (
        &[("twistering_multitude", 1), ("splitting_twister", 6)],
        5.0,
        1.0,
    ),
    (
        &[("twistering_multitude", 8), ("splitting_twister", 1)],
        12.0,
        3.36,
    ),
    (
        &[("twistering_multitude", 8), ("splitting_twister", 6)],
        12.0,
        3.36,
    ),
    (&[("explosive_gust", 1), ("windstruck", 1)], 2.0345, 2.8138),
    (&[("explosive_gust", 1), ("windstruck", 8)], 2.528, 4.1562),
    (&[("explosive_gust", 6), ("windstruck", 1)], 2.0345, 2.8138),
    (&[("explosive_gust", 6), ("windstruck", 8)], 2.528, 4.1562),
    (
        &[("explosive_gust", 1), ("upward_spiral", 1)],
        2.0345,
        2.8138,
    ),
    (
        &[("explosive_gust", 1), ("upward_spiral", 8)],
        2.528,
        4.1562,
    ),
    (
        &[("explosive_gust", 6), ("upward_spiral", 1)],
        2.0345,
        2.8138,
    ),
    (
        &[("explosive_gust", 6), ("upward_spiral", 8)],
        2.528,
        4.1562,
    ),
    (&[("explosive_gust", 1), ("splitting_twister", 1)], 5.0, 2.0),
    (&[("explosive_gust", 1), ("splitting_twister", 6)], 5.0, 2.0),
    (&[("explosive_gust", 6), ("splitting_twister", 1)], 5.0, 2.0),
    (&[("explosive_gust", 6), ("splitting_twister", 6)], 5.0, 2.0),
    (&[("windstruck", 1), ("upward_spiral", 1)], 1.069, 1.4538),
    (&[("windstruck", 1), ("upward_spiral", 8)], 1.5625, 2.125),
    (&[("windstruck", 8), ("upward_spiral", 1)], 1.5625, 2.125),
    (&[("windstruck", 8), ("upward_spiral", 8)], 2.056, 2.7962),
    (
        &[("windstruck", 1), ("splitting_twister", 1)],
        4.0345,
        1.0345,
    ),
    (
        &[("windstruck", 1), ("splitting_twister", 6)],
        4.0345,
        1.0345,
    ),
    (&[("windstruck", 8), ("splitting_twister", 1)], 4.528, 1.528),
    (&[("windstruck", 8), ("splitting_twister", 6)], 4.528, 1.528),
    (
        &[("upward_spiral", 1), ("splitting_twister", 1)],
        4.0345,
        1.0345,
    ),
    (
        &[("upward_spiral", 1), ("splitting_twister", 6)],
        4.0345,
        1.0345,
    ),
    (
        &[("upward_spiral", 8), ("splitting_twister", 1)],
        4.528,
        1.528,
    ),
    (
        &[("upward_spiral", 8), ("splitting_twister", 6)],
        4.528,
        1.528,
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
    crate::skill_mods::proc_odds::expected(SKILL, &made(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The engine's mean over 120 aims: the twister at 0° always hits, the one at +10° 36 % of the
/// time, the one at +20° never (see GAPS).
const ENGINE_HITS: f32 = 1.36;

#[test]
fn the_twister_straight_ahead_alone_reaches_the_dummy() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 1, "{hits:?}");
    assert!((engine(&[]) - ENGINE_HITS).abs() < 1e-3);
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
