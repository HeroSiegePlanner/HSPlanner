//! The engine's dummy hits held to the sim's as Black Mass's nodes play: Dark Gathering's waves,
//! Bloated Followers' size, Cult's Migration's speed, The Devil Within's ripples, Eternal
//! Corruption's second run, Protective Circle's ring, Loyal Followers' grid and Cult Bishops'
//! bishop.
use super::{cast, rolls};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "black_mass";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "dark_gathering",
    "bloated_followers",
    "cults_migration",
    "the_devil_within",
    "eternal_corruption",
    "protective_circle",
    "loyal_followers_13",
    "cult_bishops",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's 15 has each wave's one or two cultists on the dummy's line hit once, made on the
/// cursor point; the controller makes them 128 px back along the aim (Step_0 L0x16, L0x22), so
/// they walk the whole of the dummy and its 21-frame tick lands two a crossing.
const SIM_HITS: f32 = 40.;
const ENGINE_HITS: f32 = 15.;

/// Sets where the sim's hits (second) and the engine's (third) part: each set keeps the base's
/// two hits a crossing against the engine's one; faster or bigger cultists cross in fewer or more
/// ticks than the engine's rows; Protective Circle's ring lands 14 a wave, not 34, as its east and
/// west walkers pass above the dummy; Loyal Followers' grid has four cultists on the dummy, each
/// hitting at 0 and every 21 frames of its 300 (15, not 14), and Dark Gathering's bigger grid
/// leaves three there; the bishop carries no Bloated Followers or Cult's Migration row; Eternal
/// Corruption's second grid stands where the first does.
const GAPS: [Gap; 144] = [
    (&[("dark_gathering", 1)], 48.0000, 18.0000),
    (&[("dark_gathering", 2)], 56.0000, 21.0000),
    (&[("dark_gathering", 3)], 64.0000, 24.0000),
    (&[("dark_gathering", 4)], 72.0000, 27.0000),
    (&[("dark_gathering", 5)], 80.0000, 30.0000),
    (&[("dark_gathering", 6)], 88.0000, 33.0000),
    (&[("dark_gathering", 7)], 96.0000, 36.0000),
    (&[("dark_gathering", 8)], 104.0, 39.0000),
    (&[("bloated_followers", 1)], 45.0000, 15.0000),
    (&[("bloated_followers", 2)], 55.0000, 20.0000),
    (&[("bloated_followers", 3)], 55.0000, 20.0000),
    (&[("bloated_followers", 4)], 60.0000, 20.0000),
    (&[("bloated_followers", 5)], 60.0000, 25.0000),
    (&[("bloated_followers", 6)], 60.0000, 25.0000),
    (&[("bloated_followers", 7)], 65.0000, 25.0000),
    (&[("bloated_followers", 8)], 80.0000, 25.0000),
    (&[("cults_migration", 1)], 45.0000, 15.0000),
    (&[("cults_migration", 2)], 30.0000, 15.0000),
    (&[("cults_migration", 3)], 30.0000, 15.0000),
    (&[("cults_migration", 4)], 35.0000, 15.0000),
    (&[("cults_migration", 5)], 30.0000, 15.0000),
    (&[("cults_migration", 6)], 30.0000, 15.0000),
    (&[("cults_migration", 7)], 30.0000, 15.0000),
    (&[("cults_migration", 8)], 30.0000, 15.0000),
    (&[("the_devil_within", 1)], 40.1800, 15.0675),
    (&[("the_devil_within", 2)], 40.7200, 15.2700),
    (&[("the_devil_within", 3)], 41.6200, 15.6075),
    (&[("the_devil_within", 4)], 42.8800, 16.0800),
    (&[("the_devil_within", 5)], 44.5000, 16.6875),
    (&[("the_devil_within", 6)], 46.4800, 17.4300),
    (&[("the_devil_within", 7)], 48.8200, 18.3075),
    (&[("the_devil_within", 8)], 51.5200, 19.3200),
    (&[("eternal_corruption", 1)], 40.8000, 15.3000),
    (&[("eternal_corruption", 2)], 41.6000, 15.6000),
    (&[("eternal_corruption", 3)], 42.4000, 15.9000),
    (&[("eternal_corruption", 4)], 43.2000, 16.2000),
    (&[("eternal_corruption", 5)], 44.0000, 16.5000),
    (&[("eternal_corruption", 6)], 44.8000, 16.8000),
    (&[("eternal_corruption", 7)], 45.6000, 17.1000),
    (&[("eternal_corruption", 8)], 46.4000, 17.4000),
    (&[("protective_circle", 1)], 140.0, 342.0),
    (&[("protective_circle", 2)], 140.0, 342.0),
    (&[("protective_circle", 3)], 140.0, 342.0),
    (&[("protective_circle", 4)], 140.0, 342.0),
    (&[("protective_circle", 5)], 140.0, 342.0),
    (&[("protective_circle", 6)], 140.0, 342.0),
    (&[("loyal_followers_13", 1)], 60.0000, 56.0000),
    (&[("loyal_followers_13", 2)], 60.0000, 56.0000),
    (&[("loyal_followers_13", 3)], 60.0000, 56.0000),
    (&[("loyal_followers_13", 4)], 60.0000, 56.0000),
    (&[("loyal_followers_13", 5)], 60.0000, 56.0000),
    (&[("loyal_followers_13", 6)], 60.0000, 56.0000),
    (
        &[("dark_gathering", 1), ("bloated_followers", 1)],
        54.0000,
        18.0000,
    ),
    (
        &[("dark_gathering", 1), ("bloated_followers", 8)],
        96.0000,
        28.0000,
    ),
    (
        &[("dark_gathering", 8), ("bloated_followers", 1)],
        117.0,
        39.0000,
    ),
    (
        &[("dark_gathering", 8), ("bloated_followers", 8)],
        208.0,
        49.0000,
    ),
    (
        &[("dark_gathering", 1), ("cults_migration", 1)],
        54.0000,
        18.0000,
    ),
    (
        &[("dark_gathering", 1), ("cults_migration", 8)],
        36.0000,
        18.0000,
    ),
    (
        &[("dark_gathering", 8), ("cults_migration", 1)],
        117.0,
        39.0000,
    ),
    (
        &[("dark_gathering", 8), ("cults_migration", 8)],
        78.0000,
        39.0000,
    ),
    (
        &[("dark_gathering", 1), ("the_devil_within", 1)],
        48.2160,
        18.0675,
    ),
    (
        &[("dark_gathering", 1), ("the_devil_within", 8)],
        61.8240,
        22.3200,
    ),
    (
        &[("dark_gathering", 8), ("the_devil_within", 1)],
        104.468,
        39.0675,
    ),
    (
        &[("dark_gathering", 8), ("the_devil_within", 8)],
        133.952,
        43.3200,
    ),
    (
        &[("dark_gathering", 1), ("eternal_corruption", 1)],
        48.9600,
        18.3000,
    ),
    (
        &[("dark_gathering", 1), ("eternal_corruption", 8)],
        55.6800,
        20.4000,
    ),
    (
        &[("dark_gathering", 8), ("eternal_corruption", 1)],
        106.08,
        39.3000,
    ),
    (
        &[("dark_gathering", 8), ("eternal_corruption", 8)],
        120.64,
        41.4000,
    ),
    (
        &[("dark_gathering", 1), ("protective_circle", 1)],
        168.0,
        342.0,
    ),
    (
        &[("dark_gathering", 1), ("protective_circle", 6)],
        168.0,
        342.0,
    ),
    (
        &[("dark_gathering", 8), ("protective_circle", 1)],
        364.0,
        342.0,
    ),
    (
        &[("dark_gathering", 8), ("protective_circle", 6)],
        364.0,
        342.0,
    ),
    (
        &[("dark_gathering", 1), ("loyal_followers_13", 1)],
        60.0000,
        56.0000,
    ),
    (
        &[("dark_gathering", 1), ("loyal_followers_13", 6)],
        60.0000,
        56.0000,
    ),
    (
        &[("dark_gathering", 8), ("loyal_followers_13", 1)],
        45.0000,
        56.0000,
    ),
    (
        &[("dark_gathering", 8), ("loyal_followers_13", 6)],
        45.0000,
        56.0000,
    ),
    (
        &[("bloated_followers", 1), ("cults_migration", 1)],
        45.0000,
        15.0000,
    ),
    (
        &[("bloated_followers", 1), ("cults_migration", 8)],
        30.0000,
        15.0000,
    ),
    (
        &[("bloated_followers", 8), ("cults_migration", 1)],
        65.0000,
        25.0000,
    ),
    (
        &[("bloated_followers", 8), ("cults_migration", 8)],
        45.0000,
        25.0000,
    ),
    (
        &[("bloated_followers", 1), ("the_devil_within", 1)],
        45.2025,
        15.0675,
    ),
    (
        &[("bloated_followers", 1), ("the_devil_within", 8)],
        57.9600,
        19.3200,
    ),
    (
        &[("bloated_followers", 8), ("the_devil_within", 1)],
        80.3600,
        25.0675,
    ),
    (
        &[("bloated_followers", 8), ("the_devil_within", 8)],
        103.04,
        29.3200,
    ),
    (
        &[("bloated_followers", 1), ("eternal_corruption", 1)],
        45.9000,
        15.3000,
    ),
    (
        &[("bloated_followers", 1), ("eternal_corruption", 8)],
        52.2000,
        17.4000,
    ),
    (
        &[("bloated_followers", 8), ("eternal_corruption", 1)],
        81.6000,
        25.3000,
    ),
    (
        &[("bloated_followers", 8), ("eternal_corruption", 8)],
        92.8000,
        27.4000,
    ),
    (
        &[("bloated_followers", 1), ("protective_circle", 1)],
        140.0,
        342.0,
    ),
    (
        &[("bloated_followers", 1), ("protective_circle", 6)],
        140.0,
        342.0,
    ),
    (
        &[("bloated_followers", 8), ("protective_circle", 1)],
        260.0,
        352.0,
    ),
    (
        &[("bloated_followers", 8), ("protective_circle", 6)],
        260.0,
        352.0,
    ),
    (
        &[("bloated_followers", 1), ("loyal_followers_13", 1)],
        30.0000,
        56.0000,
    ),
    (
        &[("bloated_followers", 1), ("loyal_followers_13", 6)],
        30.0000,
        56.0000,
    ),
    (
        &[("bloated_followers", 8), ("loyal_followers_13", 1)],
        30.0000,
        66.0000,
    ),
    (
        &[("bloated_followers", 8), ("loyal_followers_13", 6)],
        30.0000,
        66.0000,
    ),
    (
        &[("bloated_followers", 8), ("cult_bishops", 1)],
        4.0000,
        13.0000,
    ),
    (
        &[("bloated_followers", 8), ("cult_bishops", 6)],
        4.0000,
        13.0000,
    ),
    (
        &[("cults_migration", 1), ("the_devil_within", 1)],
        45.2025,
        15.0675,
    ),
    (
        &[("cults_migration", 1), ("the_devil_within", 8)],
        57.9600,
        19.3200,
    ),
    (
        &[("cults_migration", 8), ("the_devil_within", 1)],
        30.1350,
        15.0675,
    ),
    (
        &[("cults_migration", 8), ("the_devil_within", 8)],
        38.6400,
        19.3200,
    ),
    (
        &[("cults_migration", 1), ("eternal_corruption", 1)],
        45.9000,
        15.3000,
    ),
    (
        &[("cults_migration", 1), ("eternal_corruption", 8)],
        52.2000,
        17.4000,
    ),
    (
        &[("cults_migration", 8), ("eternal_corruption", 1)],
        30.6000,
        15.3000,
    ),
    (
        &[("cults_migration", 8), ("eternal_corruption", 8)],
        34.8000,
        17.4000,
    ),
    (
        &[("cults_migration", 1), ("protective_circle", 1)],
        120.0,
        342.0,
    ),
    (
        &[("cults_migration", 1), ("protective_circle", 6)],
        120.0,
        342.0,
    ),
    (
        &[("cults_migration", 8), ("protective_circle", 1)],
        120.0,
        342.0,
    ),
    (
        &[("cults_migration", 8), ("protective_circle", 6)],
        120.0,
        342.0,
    ),
    (
        &[("cults_migration", 1), ("loyal_followers_13", 1)],
        60.0000,
        56.0000,
    ),
    (
        &[("cults_migration", 1), ("loyal_followers_13", 6)],
        60.0000,
        56.0000,
    ),
    (
        &[("cults_migration", 8), ("loyal_followers_13", 1)],
        60.0000,
        56.0000,
    ),
    (
        &[("cults_migration", 8), ("loyal_followers_13", 6)],
        60.0000,
        56.0000,
    ),
    (
        &[("cults_migration", 8), ("cult_bishops", 1)],
        2.0000,
        3.0000,
    ),
    (
        &[("cults_migration", 8), ("cult_bishops", 6)],
        2.0000,
        3.0000,
    ),
    (
        &[("the_devil_within", 1), ("eternal_corruption", 1)],
        40.9836,
        15.3675,
    ),
    (
        &[("the_devil_within", 1), ("eternal_corruption", 8)],
        46.6088,
        17.4675,
    ),
    (
        &[("the_devil_within", 8), ("eternal_corruption", 1)],
        52.5504,
        19.6200,
    ),
    (
        &[("the_devil_within", 8), ("eternal_corruption", 8)],
        59.7632,
        21.7200,
    ),
    (
        &[("the_devil_within", 1), ("protective_circle", 1)],
        140.63,
        343.539,
    ),
    (
        &[("the_devil_within", 1), ("protective_circle", 6)],
        140.63,
        343.539,
    ),
    (
        &[("the_devil_within", 8), ("protective_circle", 1)],
        180.32,
        440.496,
    ),
    (
        &[("the_devil_within", 8), ("protective_circle", 6)],
        180.32,
        440.496,
    ),
    (
        &[("the_devil_within", 1), ("loyal_followers_13", 1)],
        60.2700,
        56.2520,
    ),
    (
        &[("the_devil_within", 1), ("loyal_followers_13", 6)],
        60.2700,
        56.2520,
    ),
    (
        &[("the_devil_within", 8), ("loyal_followers_13", 1)],
        77.2800,
        72.1280,
    ),
    (
        &[("the_devil_within", 8), ("loyal_followers_13", 6)],
        77.2800,
        72.1280,
    ),
    (
        &[("eternal_corruption", 1), ("protective_circle", 1)],
        142.8,
        342.3,
    ),
    (
        &[("eternal_corruption", 1), ("protective_circle", 6)],
        142.8,
        342.3,
    ),
    (
        &[("eternal_corruption", 8), ("protective_circle", 1)],
        162.4,
        344.4,
    ),
    (
        &[("eternal_corruption", 8), ("protective_circle", 6)],
        162.4,
        344.4,
    ),
    (
        &[("eternal_corruption", 1), ("loyal_followers_13", 1)],
        60.0000,
        56.3000,
    ),
    (
        &[("eternal_corruption", 1), ("loyal_followers_13", 6)],
        60.0000,
        56.3000,
    ),
    (
        &[("eternal_corruption", 8), ("loyal_followers_13", 1)],
        60.0000,
        58.4000,
    ),
    (
        &[("eternal_corruption", 8), ("loyal_followers_13", 6)],
        60.0000,
        58.4000,
    ),
    (
        &[("eternal_corruption", 1), ("cult_bishops", 1)],
        3.0600,
        3.3000,
    ),
    (
        &[("eternal_corruption", 1), ("cult_bishops", 6)],
        3.0600,
        3.3000,
    ),
    (
        &[("eternal_corruption", 8), ("cult_bishops", 1)],
        3.4800,
        5.4000,
    ),
    (
        &[("eternal_corruption", 8), ("cult_bishops", 6)],
        3.4800,
        5.4000,
    ),
    (
        &[("protective_circle", 1), ("loyal_followers_13", 1)],
        60.0000,
        56.0000,
    ),
    (
        &[("protective_circle", 1), ("loyal_followers_13", 6)],
        60.0000,
        56.0000,
    ),
    (
        &[("protective_circle", 6), ("loyal_followers_13", 1)],
        60.0000,
        56.0000,
    ),
    (
        &[("protective_circle", 6), ("loyal_followers_13", 6)],
        60.0000,
        56.0000,
    ),
];

/// The cast's cultists with Eternal Corruption's roll coming up or not.
fn made(ranks: &[(&str, u32)], again: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, &rolls(&tree, |_| again))
}

/// Eternal Corruption's chance at `ranks`.
fn corruption(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let mut chance = 0.;
    rolls(&tree, |odds| {
        chance = odds;
        false
    });
    chance
}

/// The expected hits of `spawns`, each played on its own: cultists never meet, and two runs of
/// many waves outnumber the replay's cap together.
fn apart(spawns: &[Spawn]) -> f32 {
    let alone = |spawn: &Spawn| parity::expected(SKILL, std::slice::from_ref(spawn));
    spawns.iter().map(alone).sum()
}

/// The cast's expected hits: the ripples' rolls inside each run, the second run at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let once = apart(&made(ranks, false));
    let chance = corruption(ranks);
    if chance <= 0. {
        return once;
    }
    once + chance * (apart(&made(ranks, true)) - once)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn objects(spawns: &[Spawn]) -> Vec<&str> {
    spawns.iter().map(|spawn| spawn.object.as_str()).collect()
}

#[test]
fn ten_waves_of_cultists_walk_through_the_dummy_for_forty_hits() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len() as f32, SIM_HITS, "{hits:?}");
    assert!((expected(&[]) - SIM_HITS).abs() < 1e-3);
    assert!((engine(&[]) - ENGINE_HITS).abs() < 1e-3);
}

#[test]
fn the_most_waves_stay_under_the_replay_cap() {
    let most = [(SHAPING[0], top(SHAPING[0])), (SHAPING[3], top(SHAPING[3]))];
    let timeline = parity::play(SKILL, &made(&most, false), 1);
    let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
    assert!(peak < parity::UNCUT, "{peak} objects at once");
}

#[test]
fn eternal_corruption_runs_a_second_controller_fifteen_frames_later() {
    let spawns = made(&[("eternal_corruption", 1)], true);
    let first: Vec<u32> = spawns.iter().map(|spawn| spawn.layout[0].frame).collect();
    assert_eq!(first, [2, 17]);
    assert!((corruption(&[("eternal_corruption", 3)]) - 0.06).abs() < 1e-6);
}

#[test]
fn protective_circle_walks_eight_cultists_in_from_224_px() {
    let spawns = made(&[("protective_circle", 3)], false);
    let headings: Vec<f32> = spawns.iter().filter_map(|spawn| spawn.heading).collect();
    assert_eq!(headings, [0., 45., 90., 135., 180., 225., 270., 315.]);
    let facing = objects(&spawns)
        .iter()
        .map(|name| name.split(':').nth(1))
        .collect::<Vec<_>>();
    let sides = [
        Some("Left"),
        Some("Up_Left"),
        Some("Up"),
        Some("Up_Left"),
        Some("Left"),
    ];
    assert_eq!(facing[..5], sides);
    assert_eq!(facing[5..], [Some("Down_Left"), None, Some("Down_Left")]);
    let [x, y] = spawns[2].layout[9].offset;
    assert!(x.abs() < 1e-3 && (y - 224.).abs() < 1e-3, "{x} {y}");
}

#[test]
fn loyal_followers_stand_a_grid_and_eternal_corruption_doubles_it() {
    let grid = &made(&[("loyal_followers_13", 1)], false)[0];
    assert_eq!((grid.layout.len(), grid.speed), (25, 0.));
    assert_eq!(grid.layout[0].offset, [-63., -55.]);
    assert_eq!(grid.layout[6].offset, [-35., -11.]);
    let doubled = made(
        &[("loyal_followers_13", 1), ("eternal_corruption", 1)],
        true,
    );
    assert_eq!((doubled.len(), doubled[0].layout.len()), (1, 100));
}

#[test]
fn cult_bishops_send_one_big_quick_cultist_from_the_player() {
    let spawns = made(&[("cult_bishops", 1), ("bloated_followers", 2)], false);
    let bishop = &spawns[0];
    assert_eq!(
        (spawns.len(), bishop.target, bishop.scale),
        (1, false, Some([2.4; 2]))
    );
    assert!((bishop.speed - 1.95).abs() < 1e-4, "{}", bishop.speed);
}

#[test]
fn the_devil_within_ripples_three_percent_a_rank_of_the_hits() {
    let spawns = made(&[("the_devil_within", 2)], false);
    let proc = &spawns[0].procs[0];
    assert!((proc.chance - 0.06).abs() < 1e-6);
    assert!(
        proc.spawn
            .share
            .is_some_and(|share| (share - 0.3).abs() < 1e-6)
    );
    let always = parity::play(SKILL, &[parity::rolled(&spawns[0], 1.)], 1);
    assert_eq!(always.hits.len() as f32, 2. * SIM_HITS, "{:?}", always.hits);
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
