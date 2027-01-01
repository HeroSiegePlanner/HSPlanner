//! The engine's dummy hits held to the sim's as Leaping Charge's nodes play: the bursts the leap
//! leaves on its way to the dummy, Skipping Claws' volleys, Trail of Agony's trails and the leap
//! Shuriken of Claws' throw pulls the player into.
use super::{apply, flight, pulled_length};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Placement, Spawn};

const CLASS: &str = "prophet";
const SKILL: &str = "leaping_charge";
const WIDE: &str = "wide_slashing";
const CLAWS: &str = "skipping_claws";
const TRAIL: &str = "trail_of_agony";
const SHURIKEN: &str = "shuriken_of_claws";
const CLAW: &str = "Prophet_Leaping_Charge_Claw_obj";
const THROWN: &str = "Prophet_Leaping_Charge_Shuriken_obj";
const MARK: &str = "Prophet_Leaping_Charge_Trail_obj";
/// The cast's leap: from the player's (x, y + 6) to the dummy 160 px out.
const CAST_LEAP: f32 = 160.1;
const DUMMY: f32 = 160.;
/// A burst's 32 px mask plus the dummy's 12 px circle.
const BURST_REACH: f32 = 44.;
const THROW_SPEED: f32 = 10.;
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 4] = [WIDE, CLAWS, TRAIL, SHURIKEN];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// The engine's Skipping Claws rows aim from the player's (x, y + 6), 2.15° above the dummy's
/// centre, where the preview aims through it: an odd volley (3, 5 or 7 claws) lands only its middle
/// claw, the next ones 12° off the aim passing 1 px clear of the dummy, and an even one its inner
/// two at ±6°. The engine counts two of three claws, and past rank 3 its rows hold rank 3's. It has
/// no Wide Slashing row, though case 428 grows the bursts by 15r % (L0x319, L0x380): from rank 7
/// the second burst reaches the dummy too. Its Shuriken of Claws rows add the shuriken's hit to the
/// cast's leap, where the cast throws the shuriken instead and leaps only when the shuriken's
/// destroyTimer pulls the player 618 px after it: 75 px a frame, laying one burst and one trail on
/// the dummy. Every run of the case throws Skipping Claws' volley, so a cast with the shuriken
/// throws two, the first (1 + 0.45r) stronger (L0x34b), where the engine counts one.
const GAPS: [Gap; 30] = [
    (&[("wide_slashing", 7)], 3.0000, 2.0000),
    (&[("wide_slashing", 8)], 3.0000, 2.0000),
    (&[("skipping_claws", 2)], 3.3600, 4.7200),
    (&[("skipping_claws", 4)], 3.7200, 5.0800),
    (&[("skipping_claws", 5)], 5.8000, 5.0800),
    (&[("skipping_claws", 6)], 4.0800, 5.0800),
    (&[("shuriken_of_claws", 1)], 2.4500, 3.4500),
    (&[("shuriken_of_claws", 2)], 2.9000, 3.9000),
    (&[("shuriken_of_claws", 3)], 3.3500, 4.3500),
    (&[("shuriken_of_claws", 4)], 3.8000, 4.8000),
    (&[("shuriken_of_claws", 5)], 4.2500, 5.2500),
    (&[("shuriken_of_claws", 6)], 4.7000, 5.7000),
    (
        &[("wide_slashing", 1), ("skipping_claws", 6)],
        4.0800,
        5.0800,
    ),
    (
        &[("wide_slashing", 8), ("skipping_claws", 1)],
        5.3600,
        4.3600,
    ),
    (
        &[("wide_slashing", 8), ("trail_of_agony", 1)],
        8.0000,
        7.0000,
    ),
    (
        &[("wide_slashing", 8), ("trail_of_agony", 6)],
        8.0000,
        7.0000,
    ),
    (
        &[("wide_slashing", 1), ("shuriken_of_claws", 1)],
        2.4500,
        3.4500,
    ),
    (
        &[("wide_slashing", 1), ("shuriken_of_claws", 6)],
        4.7000,
        5.7000,
    ),
    (
        &[("wide_slashing", 8), ("shuriken_of_claws", 1)],
        4.4500,
        3.4500,
    ),
    (
        &[("wide_slashing", 8), ("shuriken_of_claws", 6)],
        6.7000,
        5.7000,
    ),
    (
        &[("skipping_claws", 6), ("trail_of_agony", 1)],
        9.0800,
        10.0800,
    ),
    (
        &[("skipping_claws", 6), ("trail_of_agony", 6)],
        9.0800,
        10.0800,
    ),
    (
        &[("skipping_claws", 1), ("shuriken_of_claws", 1)],
        8.2320,
        5.8100,
    ),
    (
        &[("skipping_claws", 1), ("shuriken_of_claws", 6)],
        15.7920,
        8.0600,
    ),
    (
        &[("skipping_claws", 6), ("shuriken_of_claws", 1)],
        7.5460,
        6.5300,
    ),
    (
        &[("skipping_claws", 6), ("shuriken_of_claws", 6)],
        14.4760,
        8.7800,
    ),
    (
        &[("trail_of_agony", 1), ("shuriken_of_claws", 1)],
        5.4500,
        8.4500,
    ),
    (
        &[("trail_of_agony", 1), ("shuriken_of_claws", 6)],
        7.7000,
        10.7000,
    ),
    (
        &[("trail_of_agony", 6), ("shuriken_of_claws", 1)],
        5.4500,
        8.4500,
    ),
    (
        &[("trail_of_agony", 6), ("shuriken_of_claws", 6)],
        7.7000,
        10.7000,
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
fn the_last_two_bursts_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_leap_lays_a_burst_each_time_it_has_flown_32_px() {
    let cast = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn[0].layout;
    let laid = flight(CAST_LEAP, 0);
    assert_eq!(laid.len(), cast.len());
    for (laid, cast) in laid.iter().zip(cast) {
        assert_eq!(laid.frame, cast.frame);
        assert!(
            (laid.offset[0] - cast.offset[0]).abs() < 0.05,
            "{:?}",
            laid.offset
        );
        assert!(
            (laid.offset[1] - cast.offset[1]).abs() < 1e-3,
            "{:?}",
            laid.offset
        );
    }
    let pulled: Vec<u32> = flight(pulled_length(), 0).iter().map(|p| p.frame).collect();
    assert_eq!(pulled, (1..=8).collect::<Vec<_>>());
}

#[test]
fn skipping_claws_fans_1_plus_r_claws_12_degrees_apart() {
    let fan: Vec<f32> = (made(&[(CLAWS, 2)]).iter())
        .filter(|s| s.object == CLAW)
        .filter_map(|s| s.heading)
        .collect();
    assert_eq!(fan, [-12., 0., 12.]);
    let hits = parity::play(SKILL, &made(&[(CLAWS, 1)]), 1).hits;
    assert_eq!(hits.len(), 2 + 2, "{hits:?}");
}

#[test]
fn trail_of_agony_leaves_a_trail_under_the_player_at_each_burst() {
    let spawns = made(&[(TRAIL, 1)]);
    let trails = spawns
        .iter()
        .find(|s| s.object == MARK)
        .expect("the trails");
    let xs: Vec<f32> = trails.layout.iter().map(|p| p.offset[0]).collect();
    let under = [38.9, 77.8, 116.7, 155.6];
    assert!(
        xs.iter().zip(under).all(|(x, u)| (x - u).abs() < 1e-3),
        "{xs:?}"
    );
    let hits = parity::play(SKILL, &spawns, 1).hits;
    assert_eq!(hits.len(), 2 + 5, "{hits:?}");
}

#[test]
fn the_shuriken_flies_through_the_dummy_and_pulls_the_player_618_px_after_it() {
    let timeline = parity::play(SKILL, &made(&[(SHURIKEN, 1)]), 1);
    let mut throw = (timeline.frames.iter().flatten()).filter(|s| s.object.name == THROWN);
    let end = throw.next_back().expect("the throw").pos;
    assert!(
        (end[0] - pulled_length()).abs() < 1e-3 && pulled_length() == 618.,
        "{end:?}"
    );
    assert_eq!(timeline.hits.len(), 2, "{:?}", timeline.hits);
    let near = |length: f32| {
        let bursts = flight(length, 0);
        let near = |p: &&Placement| (p.offset[0] - DUMMY).hypot(p.offset[1]) < BURST_REACH;
        bursts.iter().filter(near).count()
    };
    let frame = |k: f32| pulled_length() + k * THROW_SPEED;
    assert!([-1., 0., 1.].map(frame).into_iter().all(|l| near(l) == 1));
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
