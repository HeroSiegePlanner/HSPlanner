//! The engine's dummy hits held to the sim's as Plague of Rats' nodes play: the rats sent along
//! the aim, Ratpocalypse's waves, the den's salvos and what a rat stopped on the dummy leaves.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "plague_doctor";
const SKILL: &str = "plague_of_rats";
const SHAPING: [&str; 8] = [
    "horde_of_rats",
    "ratsunami",
    "lab_grown_rats",
    "plaguemausers",
    "plague_carriers",
    "rat_den",
    "spreading_infestation",
    "ratpocalypse",
];

/// The engine's base: the 10° rat reaches the dummy at 48 % of the aims.
const AIM_MEAN: f32 = 1.48;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sim then engine where the game parts from the engine's rows: they average the rats' offsets
/// over the aim (the sim aims through the dummy); a rat stops only where its centre meets the
/// dummy (the 0° rats and every den rat), and only a stopped rat rolls the carriers, 5 hits at
/// 8r % each, Spreading Infestation's r rats coming with that roll and needing Plague Carriers;
/// Rat Den sends nothing from the player and scales with the rats; Ratpocalypse's circle is round
/// the cursor, not through the player, so about 7 rats in 10 cross the dummy.
const GAPS: [Gap; 166] = [
    (&[("horde_of_rats", 1)], 3.0000, 3.4800),
    (&[("horde_of_rats", 2)], 4.0000, 4.4800),
    (&[("horde_of_rats", 3)], 6.0000, 7.4800),
    (&[("horde_of_rats", 4)], 6.0000, 8.4800),
    (&[("horde_of_rats", 5)], 8.0000, 10.4800),
    (&[("horde_of_rats", 6)], 9.0000, 12.4800),
    (&[("ratsunami", 1)], 4.0000, 4.4800),
    (&[("ratsunami", 2)], 5.0000, 6.4800),
    (&[("ratsunami", 3)], 6.0000, 8.4800),
    (&[("ratsunami", 4)], 8.0000, 10.4800),
    (&[("ratsunami", 5)], 10.0000, 12.4800),
    (&[("ratsunami", 6)], 12.0000, 14.4800),
    (&[("lab_grown_rats", 1)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 2)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 3)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 4)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 5)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 6)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 7)], 2.0000, 1.4800),
    (&[("lab_grown_rats", 8)], 2.0000, 1.4800),
    (&[("plaguemausers", 1)], 2.0000, 1.4800),
    (&[("plaguemausers", 2)], 2.0000, 1.4800),
    (&[("plaguemausers", 3)], 2.0000, 1.4800),
    (&[("plaguemausers", 4)], 2.0000, 1.4800),
    (&[("plaguemausers", 5)], 2.0000, 1.4800),
    (&[("plaguemausers", 6)], 2.0000, 1.4800),
    (&[("plaguemausers", 7)], 2.0000, 1.4800),
    (&[("plaguemausers", 8)], 2.0000, 1.4800),
    (&[("plague_carriers", 1)], 2.4000, 1.8800),
    (&[("plague_carriers", 2)], 2.8000, 2.2800),
    (&[("plague_carriers", 3)], 3.2000, 2.6800),
    (&[("plague_carriers", 4)], 3.6000, 3.0800),
    (&[("plague_carriers", 5)], 4.0000, 3.4800),
    (&[("plague_carriers", 6)], 4.4000, 3.8800),
    (&[("plague_carriers", 7)], 4.8000, 4.2800),
    (&[("plague_carriers", 8)], 5.2000, 4.6800),
    (&[("rat_den", 1)], 12.0000, 13.4800),
    (&[("rat_den", 2)], 15.0000, 16.4800),
    (&[("rat_den", 3)], 18.0000, 19.4800),
    (&[("rat_den", 4)], 21.0000, 22.4800),
    (&[("rat_den", 5)], 24.0000, 25.4800),
    (&[("rat_den", 6)], 27.0000, 28.4800),
    (&[("spreading_infestation", 1)], 2.0000, 2.9800),
    (&[("spreading_infestation", 2)], 2.0000, 4.4800),
    (&[("spreading_infestation", 3)], 2.0000, 5.9800),
    (&[("spreading_infestation", 4)], 2.0000, 7.4800),
    (&[("spreading_infestation", 5)], 2.0000, 8.9800),
    (&[("spreading_infestation", 6)], 2.0000, 10.4800),
    (&[("ratpocalypse", 1)], 50.0000, 10.0000),
    (&[("ratpocalypse", 2)], 84.0000, 13.0000),
    (&[("ratpocalypse", 3)], 108.0000, 18.0000),
    (&[("ratpocalypse", 4)], 148.0000, 25.0000),
    (&[("ratpocalypse", 5)], 178.0000, 30.0000),
    (&[("ratpocalypse", 6)], 210.0000, 30.0000),
    (&[("horde_of_rats", 1), ("ratsunami", 1)], 4.0000, 6.4800),
    (&[("horde_of_rats", 1), ("ratsunami", 6)], 12.0000, 16.4800),
    (&[("horde_of_rats", 6), ("ratsunami", 1)], 10.0000, 15.4800),
    (&[("horde_of_rats", 6), ("ratsunami", 6)], 18.0000, 25.4800),
    (
        &[("horde_of_rats", 1), ("lab_grown_rats", 1)],
        3.0000,
        3.4800,
    ),
    (
        &[("horde_of_rats", 1), ("lab_grown_rats", 8)],
        4.0000,
        3.4800,
    ),
    (
        &[("horde_of_rats", 6), ("lab_grown_rats", 1)],
        9.0000,
        12.4800,
    ),
    (
        &[("horde_of_rats", 6), ("lab_grown_rats", 8)],
        13.0000,
        12.4800,
    ),
    (
        &[("horde_of_rats", 1), ("plaguemausers", 1)],
        3.0000,
        3.4800,
    ),
    (
        &[("horde_of_rats", 1), ("plaguemausers", 8)],
        3.0000,
        3.4800,
    ),
    (
        &[("horde_of_rats", 6), ("plaguemausers", 1)],
        9.0000,
        12.4800,
    ),
    (
        &[("horde_of_rats", 6), ("plaguemausers", 8)],
        9.0000,
        12.4800,
    ),
    (
        &[("horde_of_rats", 1), ("plague_carriers", 1)],
        3.8000,
        3.8800,
    ),
    (
        &[("horde_of_rats", 1), ("plague_carriers", 8)],
        9.4000,
        6.6800,
    ),
    (
        &[("horde_of_rats", 6), ("plague_carriers", 1)],
        11.0000,
        12.8800,
    ),
    (
        &[("horde_of_rats", 6), ("plague_carriers", 8)],
        25.0000,
        15.6800,
    ),
    (&[("horde_of_rats", 1), ("rat_den", 1)], 24.0000, 15.4800),
    (&[("horde_of_rats", 1), ("rat_den", 6)], 54.0000, 30.4800),
    (&[("horde_of_rats", 6), ("rat_den", 1)], 84.0000, 24.4800),
    (&[("horde_of_rats", 6), ("rat_den", 6)], 189.0000, 39.4800),
    (
        &[("horde_of_rats", 1), ("spreading_infestation", 1)],
        3.0000,
        4.9800,
    ),
    (
        &[("horde_of_rats", 1), ("spreading_infestation", 6)],
        3.0000,
        12.4800,
    ),
    (
        &[("horde_of_rats", 6), ("spreading_infestation", 1)],
        9.0000,
        13.9800,
    ),
    (
        &[("horde_of_rats", 6), ("spreading_infestation", 6)],
        9.0000,
        21.4800,
    ),
    (
        &[("horde_of_rats", 1), ("ratpocalypse", 1)],
        70.0000,
        12.0000,
    ),
    (
        &[("horde_of_rats", 1), ("ratpocalypse", 6)],
        234.0000,
        32.0000,
    ),
    (
        &[("horde_of_rats", 6), ("ratpocalypse", 1)],
        168.0000,
        21.0000,
    ),
    (
        &[("horde_of_rats", 6), ("ratpocalypse", 6)],
        330.0000,
        41.0000,
    ),
    (&[("ratsunami", 1), ("lab_grown_rats", 1)], 4.0000, 4.4800),
    (&[("ratsunami", 1), ("lab_grown_rats", 8)], 5.0000, 4.4800),
    (&[("ratsunami", 6), ("lab_grown_rats", 1)], 12.0000, 14.4800),
    (&[("ratsunami", 6), ("lab_grown_rats", 8)], 17.0000, 14.4800),
    (&[("ratsunami", 1), ("plaguemausers", 1)], 4.0000, 4.4800),
    (&[("ratsunami", 1), ("plaguemausers", 8)], 4.0000, 4.4800),
    (&[("ratsunami", 6), ("plaguemausers", 1)], 12.0000, 14.4800),
    (&[("ratsunami", 6), ("plaguemausers", 8)], 12.0000, 14.4800),
    (&[("ratsunami", 1), ("plague_carriers", 1)], 4.0000, 4.8800),
    (&[("ratsunami", 1), ("plague_carriers", 8)], 4.0000, 7.6800),
    (
        &[("ratsunami", 6), ("plague_carriers", 1)],
        12.0000,
        14.8800,
    ),
    (
        &[("ratsunami", 6), ("plague_carriers", 8)],
        12.0000,
        17.6800,
    ),
    (&[("ratsunami", 1), ("rat_den", 1)], 28.0000, 16.4800),
    (&[("ratsunami", 1), ("rat_den", 6)], 63.0000, 31.4800),
    (&[("ratsunami", 6), ("rat_den", 1)], 108.0000, 26.4800),
    (&[("ratsunami", 6), ("rat_den", 6)], 243.0000, 41.4800),
    (
        &[("ratsunami", 1), ("spreading_infestation", 1)],
        4.0000,
        5.9800,
    ),
    (
        &[("ratsunami", 1), ("spreading_infestation", 6)],
        4.0000,
        13.4800,
    ),
    (
        &[("ratsunami", 6), ("spreading_infestation", 1)],
        12.0000,
        15.9800,
    ),
    (
        &[("ratsunami", 6), ("spreading_infestation", 6)],
        12.0000,
        23.4800,
    ),
    (&[("ratsunami", 1), ("ratpocalypse", 1)], 78.0000, 13.0000),
    (&[("ratsunami", 1), ("ratpocalypse", 6)], 238.0000, 33.0000),
    (&[("ratsunami", 6), ("ratpocalypse", 1)], 206.0000, 23.0000),
    (&[("ratsunami", 6), ("ratpocalypse", 6)], 366.0000, 43.0000),
    (
        &[("lab_grown_rats", 1), ("plaguemausers", 1)],
        2.0000,
        1.4800,
    ),
    (
        &[("lab_grown_rats", 1), ("plaguemausers", 8)],
        2.0000,
        1.4800,
    ),
    (
        &[("lab_grown_rats", 8), ("plaguemausers", 1)],
        2.0000,
        1.4800,
    ),
    (
        &[("lab_grown_rats", 8), ("plaguemausers", 8)],
        2.0000,
        1.4800,
    ),
    (
        &[("lab_grown_rats", 1), ("plague_carriers", 1)],
        2.4000,
        1.8800,
    ),
    (
        &[("lab_grown_rats", 1), ("plague_carriers", 8)],
        5.2000,
        4.6800,
    ),
    (
        &[("lab_grown_rats", 8), ("plague_carriers", 1)],
        2.4000,
        1.8800,
    ),
    (
        &[("lab_grown_rats", 8), ("plague_carriers", 8)],
        5.2000,
        4.6800,
    ),
    (&[("lab_grown_rats", 1), ("rat_den", 1)], 12.0000, 13.4800),
    (&[("lab_grown_rats", 1), ("rat_den", 6)], 27.0000, 28.4800),
    (&[("lab_grown_rats", 8), ("rat_den", 1)], 12.0000, 13.4800),
    (&[("lab_grown_rats", 8), ("rat_den", 6)], 27.0000, 28.4800),
    (
        &[("lab_grown_rats", 1), ("spreading_infestation", 1)],
        2.0000,
        2.9800,
    ),
    (
        &[("lab_grown_rats", 1), ("spreading_infestation", 6)],
        2.0000,
        10.4800,
    ),
    (
        &[("lab_grown_rats", 8), ("spreading_infestation", 1)],
        2.0000,
        2.9800,
    ),
    (
        &[("lab_grown_rats", 8), ("spreading_infestation", 6)],
        2.0000,
        10.4800,
    ),
    (
        &[("lab_grown_rats", 1), ("ratpocalypse", 1)],
        58.0000,
        10.0000,
    ),
    (
        &[("lab_grown_rats", 1), ("ratpocalypse", 6)],
        240.0000,
        30.0000,
    ),
    (
        &[("lab_grown_rats", 8), ("ratpocalypse", 1)],
        72.0000,
        10.0000,
    ),
    (
        &[("lab_grown_rats", 8), ("ratpocalypse", 6)],
        297.0000,
        30.0000,
    ),
    (
        &[("plaguemausers", 1), ("plague_carriers", 1)],
        2.4000,
        1.8800,
    ),
    (
        &[("plaguemausers", 1), ("plague_carriers", 8)],
        5.2000,
        4.6800,
    ),
    (
        &[("plaguemausers", 8), ("plague_carriers", 1)],
        2.1600,
        1.8800,
    ),
    (
        &[("plaguemausers", 8), ("plague_carriers", 8)],
        3.2800,
        4.6800,
    ),
    (&[("plaguemausers", 1), ("rat_den", 1)], 12.0000, 13.4800),
    (&[("plaguemausers", 1), ("rat_den", 6)], 27.0000, 28.4800),
    (&[("plaguemausers", 8), ("rat_den", 1)], 12.0000, 13.4800),
    (&[("plaguemausers", 8), ("rat_den", 6)], 27.0000, 28.4800),
    (
        &[("plaguemausers", 1), ("spreading_infestation", 1)],
        2.0000,
        2.9800,
    ),
    (
        &[("plaguemausers", 1), ("spreading_infestation", 6)],
        2.0000,
        10.4800,
    ),
    (
        &[("plaguemausers", 8), ("spreading_infestation", 1)],
        2.0000,
        2.9800,
    ),
    (
        &[("plaguemausers", 8), ("spreading_infestation", 6)],
        2.0000,
        10.4800,
    ),
    (
        &[("plaguemausers", 1), ("ratpocalypse", 1)],
        52.0000,
        10.0000,
    ),
    (
        &[("plaguemausers", 1), ("ratpocalypse", 6)],
        212.0000,
        30.0000,
    ),
    (
        &[("plaguemausers", 8), ("ratpocalypse", 1)],
        52.0000,
        10.0000,
    ),
    (
        &[("plaguemausers", 8), ("ratpocalypse", 6)],
        212.0000,
        30.0000,
    ),
    (&[("plague_carriers", 1), ("rat_den", 1)], 16.8000, 13.8800),
    (&[("plague_carriers", 1), ("rat_den", 6)], 37.8000, 28.8800),
    (&[("plague_carriers", 8), ("rat_den", 1)], 50.4000, 16.6800),
    (&[("plague_carriers", 8), ("rat_den", 6)], 113.4, 31.68),
    (
        &[("plague_carriers", 1), ("spreading_infestation", 1)],
        3.0800,
        3.3800,
    ),
    (
        &[("plague_carriers", 1), ("spreading_infestation", 6)],
        9.4800,
        10.8800,
    ),
    (
        &[("plague_carriers", 8), ("spreading_infestation", 1)],
        6.4400,
        6.1800,
    ),
    (
        &[("plague_carriers", 8), ("spreading_infestation", 6)],
        13.0000,
        13.6800,
    ),
    (
        &[("plague_carriers", 1), ("ratpocalypse", 1)],
        57.2000,
        10.4000,
    ),
    (
        &[("plague_carriers", 1), ("ratpocalypse", 6)],
        241.1998,
        30.4000,
    ),
    (
        &[("plague_carriers", 8), ("ratpocalypse", 1)],
        107.6,
        13.2000,
    ),
    (
        &[("plague_carriers", 8), ("ratpocalypse", 6)],
        459.6003,
        33.2000,
    ),
    (
        &[("rat_den", 1), ("spreading_infestation", 1)],
        12.0000,
        14.9800,
    ),
    (
        &[("rat_den", 1), ("spreading_infestation", 6)],
        12.0000,
        22.4800,
    ),
    (
        &[("rat_den", 6), ("spreading_infestation", 1)],
        27.0000,
        29.9800,
    ),
    (
        &[("rat_den", 6), ("spreading_infestation", 6)],
        27.0000,
        37.4800,
    ),
    (&[("rat_den", 1), ("ratpocalypse", 1)], 32.0000, 22.0000),
    (&[("rat_den", 1), ("ratpocalypse", 6)], 132.0000, 42.0000),
    (&[("rat_den", 6), ("ratpocalypse", 1)], 72.0000, 37.0000),
    (&[("rat_den", 6), ("ratpocalypse", 6)], 297.0000, 57.0000),
    (
        &[("spreading_infestation", 1), ("ratpocalypse", 1)],
        50.0000,
        11.5000,
    ),
    (
        &[("spreading_infestation", 1), ("ratpocalypse", 6)],
        210.0000,
        31.5000,
    ),
    (
        &[("spreading_infestation", 6), ("ratpocalypse", 1)],
        50.0000,
        19.0000,
    ),
    (
        &[("spreading_infestation", 6), ("ratpocalypse", 6)],
        210.0000,
        39.0000,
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

/// Each rat on its own: they never meet, and a whole Ratpocalypse leaves the sim no room for
/// what the stopped ones leave.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let alone = |rat: &Spawn| parity::expected(SKILL, std::slice::from_ref(rat));
    made(ranks).iter().map(alone).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_rats_along_the_aim_and_10_degrees_off_it_hit() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - AIM_MEAN).abs() < 1e-3);
}

#[test]
fn the_rats_wake_three_frames_apart() {
    let frames: Vec<u32> = made(&[("horde_of_rats", 1)])
        .iter()
        .map(|rat| rat.layout[0].frame)
        .collect();
    assert_eq!(frames, [0, 3, 6, 9, 12, 15]);
}

#[test]
fn the_den_sends_four_salvos_at_rank_one_whose_rats_all_hit() {
    let spawns = made(&[("rat_den", 1)]);
    let hits = parity::play(SKILL, &spawns, 1).hits;
    assert_eq!(spawns.len(), 1 + 4 * 3);
    assert_eq!(hits.len(), 12, "{hits:?}");
}

#[test]
fn only_the_rat_whose_centre_meets_the_dummy_leaves_carriers_on_it() {
    let hits = |rat: &Spawn| {
        let sure = parity::rolled(rat, 1.);
        parity::play(SKILL, &[sure], 1).hits.len()
    };
    let rats = made(&[("plague_carriers", 1)]);
    assert_eq!(rats.iter().map(hits).collect::<Vec<_>>(), [6, 1, 0]);
}

#[test]
fn a_ratpocalypse_wave_wakes_six_frames_after_the_last() {
    let spawns = made(&[("ratpocalypse", 1)]);
    assert_eq!(spawns.len(), 9 * 8);
    let last = spawns.last().expect("a rat").layout[0].frame;
    assert_eq!(last, 6 * 8);
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn every_node_at_its_top_rank_keeps_the_preview() {
    for node in SHAPING {
        let mods = parity::mods(SKILL, &[(node, top(node))]);
        assert!(crate::skill_sim::uses(SKILL, &mods).is_some(), "{node}");
    }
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
