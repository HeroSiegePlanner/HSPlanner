//! The engine's dummy hits held to the sim's as Carrion Worm's nodes play: the worm's burst on
//! the dummy, its echo and chains, and the aura and branches riding its cycle, averaged over the
//! cycles the preview plays in turn.
use super::{CASTS, apply, run};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::{DUMMY_RADIUS, Spawn};

const CLASS: &str = "prophet";
const SKILL: &str = "carrion_worm";
const DUMMY: [f32; 2] = [160., 0.];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 4] = [
    "linked_nervous_systems",
    "pulsating_touch",
    "parasitic_aura",
    "conjured_branches",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's Parasitic Aura and Conjured Branches rows come from a sampled worm path at a
/// 3.51 s cycle; the sim walks the worm's own Step through eight cycles of one run, its playerDir
/// rolls stepped 137°. From rank 4 the aura comes every ceil(45 × (1 − 0.225r)) frames, 5 at
/// rank 4 and every Step from rank 5, and 7 to 9 branches ring the worm, where the engine holds
/// rank 3's. The echo, the aura and the branches inherit the worm's modifiers, so their hits
/// roll Linked Nervous Systems' chain too, where the engine rolls it on the burst alone.
const GAPS: [Gap; 35] = [
    (&[("parasitic_aura", 1)], 2.8750, 3.1100),
    (&[("parasitic_aura", 2)], 6.8125, 6.9000),
    (&[("parasitic_aura", 3)], 14.7812, 15.7100),
    (&[("parasitic_aura", 4)], 55.3750, 15.7100),
    (&[("parasitic_aura", 5)], 339.4375, 15.7100),
    (&[("parasitic_aura", 6)], 407.125, 15.7100),
    (&[("conjured_branches", 1)], 5.0500, 8.5300),
    (&[("conjured_branches", 2)], 7.1625, 11.0800),
    (&[("conjured_branches", 3)], 9.9687, 10.9300),
    (&[("conjured_branches", 4)], 12.4000, 10.9300),
    (&[("conjured_branches", 5)], 15.4375, 10.9300),
    (&[("conjured_branches", 6)], 19.2125, 10.9300),
    (
        &[("linked_nervous_systems", 1), ("pulsating_touch", 8)],
        1.4560,
        1.4400,
    ),
    (
        &[("linked_nervous_systems", 8), ("pulsating_touch", 1)],
        1.3860,
        1.3700,
    ),
    (
        &[("linked_nervous_systems", 8), ("pulsating_touch", 8)],
        1.8480,
        1.7200,
    ),
    (
        &[("linked_nervous_systems", 1), ("parasitic_aura", 1)],
        3.0150,
        3.1500,
    ),
    (
        &[("linked_nervous_systems", 1), ("parasitic_aura", 6)],
        410.7751,
        15.7500,
    ),
    (
        &[("linked_nervous_systems", 8), ("parasitic_aura", 1)],
        3.9950,
        3.4300,
    ),
    (
        &[("linked_nervous_systems", 8), ("parasitic_aura", 6)],
        436.3254,
        16.0300,
    ),
    (
        &[("linked_nervous_systems", 1), ("conjured_branches", 1)],
        5.2100,
        8.5700,
    ),
    (
        &[("linked_nervous_systems", 1), ("conjured_branches", 6)],
        19.4875,
        10.9700,
    ),
    (
        &[("linked_nervous_systems", 8), ("conjured_branches", 1)],
        6.3300,
        8.8500,
    ),
    (
        &[("linked_nervous_systems", 8), ("conjured_branches", 6)],
        21.4125,
        11.2500,
    ),
    (
        &[("pulsating_touch", 1), ("parasitic_aura", 1)],
        2.9250,
        3.1600,
    ),
    (
        &[("pulsating_touch", 1), ("parasitic_aura", 6)],
        407.175,
        15.7600,
    ),
    (
        &[("pulsating_touch", 8), ("parasitic_aura", 1)],
        3.2750,
        3.5100,
    ),
    (
        &[("pulsating_touch", 8), ("parasitic_aura", 6)],
        407.525,
        16.1100,
    ),
    (
        &[("pulsating_touch", 1), ("conjured_branches", 1)],
        5.1000,
        8.5800,
    ),
    (
        &[("pulsating_touch", 1), ("conjured_branches", 6)],
        19.2625,
        10.9800,
    ),
    (
        &[("pulsating_touch", 8), ("conjured_branches", 1)],
        5.4500,
        8.9300,
    ),
    (
        &[("pulsating_touch", 8), ("conjured_branches", 6)],
        19.6125,
        11.3300,
    ),
    (
        &[("parasitic_aura", 1), ("conjured_branches", 1)],
        6.9250,
        10.6400,
    ),
    (
        &[("parasitic_aura", 1), ("conjured_branches", 6)],
        21.0875,
        13.0400,
    ),
    (
        &[("parasitic_aura", 6), ("conjured_branches", 1)],
        411.175,
        23.2400,
    ),
    (
        &[("parasitic_aura", 6), ("conjured_branches", 6)],
        425.3375,
        25.6400,
    ),
];

fn made(ranks: &[(&str, u32)], cast: u64) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    apply(base, &tree)
}

/// Damage-weighted hits a use is expected to land, over a turn of the run's cycles.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let one = |cast| proc_odds::expected(SKILL, &made(ranks, cast));
    (0..CASTS).map(one).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The hit frames of the `cast`-th use with every roll made.
fn hits(ranks: &[(&str, u32)], cast: u64) -> Vec<u32> {
    let made: Vec<Spawn> = (made(ranks, cast).iter())
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect();
    parity::play(SKILL, &made, 1).hits
}

#[test]
fn the_worm_bursts_once_a_cycle() {
    for cast in 0..CASTS {
        assert_eq!(hits(&[], cast).len(), 1, "cast {cast}");
    }
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn the_worm_attacks_on_the_dummy_after_burrowing_out_and_back() {
    let (route, attacks) = run(DUMMY, CASTS as usize + 3);
    for cycle in attacks.windows(2).skip(1) {
        let [start, end] = [cycle[0], cycle[1]];
        let gap = |at: [f32; 2]| (at[0] - DUMMY[0]).hypot(at[1] - DUMMY[1]);
        assert!(gap(route[end]) <= DUMMY_RADIUS as f32, "{:?}", route[end]);
        let farthest = route[start..end]
            .iter()
            .map(|&at| gap(at))
            .fold(0., f32::max);
        assert!((100. ..=300.).contains(&farthest), "{farthest}");
        assert!(end - start > 38 + 45, "{cycle:?}");
    }
}

#[test]
fn the_echo_bursts_15_frames_after_the_explosion() {
    let hits = hits(&[("pulsating_touch", 1)], 0);
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert_eq!(hits[1] - hits[0], 15, "{hits:?}");
}

#[test]
fn every_burst_hit_makes_a_chain_that_hits_the_dummy_once() {
    let ranks = [("linked_nervous_systems", 1), ("pulsating_touch", 1)];
    assert_eq!(hits(&ranks, 0).len(), 4, "{:?}", hits(&ranks, 0));
}

#[test]
fn the_aura_hits_only_while_the_worm_is_near_the_dummy() {
    let ranks = [("parasitic_aura", 1)];
    let within = |spawn: &Spawn, reach: f32| {
        let live = spawn.route.iter().take(16).skip(2);
        live.into_iter()
            .any(|at| (at[0] - DUMMY[0]).hypot(at[1] - DUMMY[1]) <= reach + DUMMY_RADIUS as f32)
    };
    for cast in 0..CASTS {
        let made = made(&ranks, cast);
        let impulses: Vec<&Spawn> = made.iter().filter(|s| s.route.len() > 1).collect();
        let near = |reach| impulses.iter().filter(|s| within(s, reach)).count();
        let aura = hits(&ranks, cast).len() - 1;
        assert!(
            (near(36.)..=near(51.)).contains(&aura),
            "cast {cast}: {aura}"
        );
    }
}

#[test]
fn the_branches_hit_only_where_their_ring_crosses_the_dummy() {
    let ranks = [("conjured_branches", 1)];
    let spread = 57.5 * 0.5 * std::f32::consts::SQRT_2 + DUMMY_RADIUS as f32 + 1.;
    for cast in 0..CASTS {
        let made = made(&ranks, cast);
        let branch = made.iter().find(|s| s.orbit.is_some()).expect("branches");
        let ring = branch.orbit.expect("orbit").radius;
        let worm = |frame: u32| branch.route[frame as usize];
        for frame in hits(&ranks, cast).into_iter().skip(1) {
            let at = worm(frame);
            let gap = (at[0] - DUMMY[0]).hypot(at[1] - DUMMY[1]);
            assert!(
                (gap - ring).abs() <= spread,
                "cast {cast} frame {frame}: {gap}"
            );
        }
    }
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
