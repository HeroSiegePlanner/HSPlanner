//! The engine's dummy hits held to the sim's as Shockwave's nodes play: Richter Scale's longer
//! line, Land Mass' wider segments, Multi Trail's trails, Cataclysmic Smash's waves, Trembling
//! Trail's rings, Forking Crust's forks, Meteorology's meteors and Afterquake's recast.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_mods::pyro::toward;
use crate::skill_sim::Spawn;

const CLASS: &str = "viking";
const SKILL: &str = "shockwave";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "afterquake",
    "cataclysmic_smash",
    "forking_crust",
    "land_mass",
    "meteorology",
    "multi_trail",
    "richter_scale",
    "trembling_trail",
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
fn the_line_doubles_into_32_segments_c_5_k_of_them_k_steps_out() {
    let made = made(&[]);
    let steps: Vec<(f32, u32, f32)> = made
        .iter()
        .map(|segment| {
            let place = segment.layout[0];
            let out = place.offset[0].hypot(place.offset[1]);
            (out.round(), place.frame, segment.share.unwrap_or(1.))
        })
        .collect();
    let want = [1., 5., 10., 10., 5., 1.];
    let want: Vec<(f32, u32, f32)> = (0..6)
        .map(|k| (52. + 48. * k as f32, 8 * k, want[k as usize]))
        .collect();
    assert_eq!(steps, want);
}

#[test]
fn the_ten_segments_148_px_out_hit_the_dummy_as_the_engine_counts() {
    let timeline = parity::play(SKILL, &made(&[]), 1);
    assert_eq!(parity::weighted(&timeline), 10.);
    assert_eq!(engine(&[]), 10.);
}

#[test]
fn each_segment_rings_eight_waves_and_those_k_steps_on_ring_first_numb_plus_7k_frames_on() {
    let made = made(&[("trembling_trail", 1)]);
    let places: usize = made.iter().map(|s| s.layout.len()).sum();
    let segments: f32 = (made.iter())
        .map(|s| s.share.unwrap_or(1.) * s.layout.len() as f32)
        .sum();
    let mut frames: Vec<u32> = made
        .iter()
        .flat_map(|s| &s.layout)
        .map(|p| p.frame)
        .collect();
    frames.sort_unstable();
    frames.dedup();
    let mut want: Vec<u32> = (0..6).map(|k| 8 * k).collect();
    for ring in [13, 20, 27, 34, 41] {
        want.extend((0..6).map(|j| ring + 8 * j));
    }
    want.sort_unstable();
    want.dedup();
    assert_eq!(places, 6 + 6 * 8 * 6);
    assert_eq!(segments, 32. + 32. * 8. * 32.);
    assert_eq!(frames, want);
}

#[test]
fn forks_leave_the_parent_24_px_out_30_50_or_70_degrees_off_the_line() {
    let made = made(&[("forking_crust", 1)]);
    let parent = made[0].layout[0].offset;
    let aim = toward([0., 0.], parent);
    let forks = made
        .iter()
        .find(|s| s.chance.is_some() && s.layout[0].frame == 8);
    let forks = forks.expect("the forks off the first segment");
    let mut turns: Vec<i32> = (forks.layout.iter())
        .map(|place| {
            let [x, y] = place.offset;
            assert_eq!((x - parent[0]).hypot(y - parent[1]).round(), 24.);
            (toward(parent, place.offset) - aim).round() as i32
        })
        .collect();
    turns.sort_unstable();
    assert_eq!(turns, [-70, -50, -30, 30, 50, 70]);
    assert_eq!((forks.chance, forks.share), (Some(0.08), Some(5. / 3.)));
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
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        if (sim - engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
