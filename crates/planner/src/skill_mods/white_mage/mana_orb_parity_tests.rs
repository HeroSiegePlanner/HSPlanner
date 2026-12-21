//! The engine's dummy hits held to the sim's as Mana Orb's nodes play: Energy Charges' longer orb,
//! Amplified Magic's quicker pulses, Heaven's Aid's orbs at their odds, Energy Orbit's circling
//! orbs, Chosen One's orb on the player, Hauling Manawell's flying orb, Compacting Power's
//! shrinking, strengthening pulses and Mage's Might's bigger orb and pulses.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "mana_orb";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "energy_charges",
    "amplified_magic",
    "heavens_aid",
    "energy_orbit",
    "chosen_one",
    "hauling_manawell",
    "compacting_power",
    "mages_might",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part: the engine adds Energy
/// Charges' and Amplified Magic's rows, where a longer orb pulses more often; Heaven's Aid's orb
/// lives 3 s, three pulses, where its row counts five; Energy Orbit's orbs turn 366° between
/// pulses, so a pulse near the dummy is followed by ones 6° further off, where its row has them
/// reach the dummy a fifth of the time; Chosen One's orb on the player and Hauling Manawell's
/// flying orb reach no dummy their rows count, and Compacting Power's rows count other pulses;
/// Mage's Might has no row, where its bigger pulses reach the dummy from Energy Orbit's circle.
const GAPS: [Gap; 109] = [
    (&[("heavens_aid", 1)], 5.3000, 5.5000),
    (&[("heavens_aid", 2)], 5.6000, 6.0000),
    (&[("heavens_aid", 3)], 5.9000, 6.5000),
    (&[("heavens_aid", 4)], 6.2000, 7.0000),
    (&[("heavens_aid", 5)], 6.5000, 7.5000),
    (&[("heavens_aid", 6)], 6.8000, 8.0000),
    (&[("heavens_aid", 7)], 7.1000, 8.5000),
    (&[("heavens_aid", 8)], 7.4000, 9.0000),
    (&[("energy_orbit", 1)], 3.0000, 7.0000),
    (&[("energy_orbit", 2)], 0.0000, 8.0000),
    (&[("energy_orbit", 3)], 3.0000, 9.0000),
    (&[("energy_orbit", 4)], 4.0000, 9.0000),
    (&[("energy_orbit", 5)], 3.0000, 9.0000),
    (&[("energy_orbit", 6)], 5.0000, 9.0000),
    (&[("hauling_manawell", 1)], 0.0000, 1.0000),
    (&[("hauling_manawell", 2)], 0.0000, 1.0000),
    (&[("compacting_power", 1)], 6.6330, 7.9000),
    (&[("compacting_power", 3)], 14.7757, 17.5500),
    (&[("compacting_power", 5)], 39.5805, 48.5000),
    (
        &[("energy_charges", 1), ("amplified_magic", 8)],
        25.0000,
        22.0000,
    ),
    (
        &[("energy_charges", 8), ("amplified_magic", 1)],
        12.0000,
        11.0000,
    ),
    (
        &[("energy_charges", 8), ("amplified_magic", 8)],
        49.0000,
        27.0000,
    ),
    (&[("energy_charges", 1), ("heavens_aid", 1)], 6.3600, 6.5000),
    (
        &[("energy_charges", 1), ("heavens_aid", 8)],
        8.8800,
        10.0000,
    ),
    (
        &[("energy_charges", 8), ("heavens_aid", 1)],
        11.6600,
        11.5000,
    ),
    (
        &[("energy_charges", 8), ("heavens_aid", 8)],
        16.2800,
        15.0000,
    ),
    (
        &[("energy_charges", 1), ("energy_orbit", 1)],
        3.0000,
        8.0000,
    ),
    (
        &[("energy_charges", 1), ("energy_orbit", 6)],
        6.0000,
        10.0000,
    ),
    (
        &[("energy_charges", 8), ("energy_orbit", 1)],
        3.0000,
        13.0000,
    ),
    (
        &[("energy_charges", 8), ("energy_orbit", 6)],
        10.0000,
        15.0000,
    ),
    (&[("energy_charges", 1), ("chosen_one", 1)], 0.0000, 1.0000),
    (&[("energy_charges", 1), ("chosen_one", 6)], 0.0000, 1.0000),
    (&[("energy_charges", 8), ("chosen_one", 1)], 0.0000, 6.0000),
    (&[("energy_charges", 8), ("chosen_one", 6)], 0.0000, 6.0000),
    (
        &[("energy_charges", 1), ("hauling_manawell", 1)],
        0.0000,
        2.0000,
    ),
    (
        &[("energy_charges", 1), ("hauling_manawell", 6)],
        1.0000,
        2.0000,
    ),
    (
        &[("energy_charges", 8), ("hauling_manawell", 1)],
        0.0000,
        7.0000,
    ),
    (
        &[("energy_charges", 8), ("hauling_manawell", 6)],
        1.0000,
        7.0000,
    ),
    (
        &[("energy_charges", 1), ("compacting_power", 1)],
        7.8983,
        8.9000,
    ),
    (
        &[("energy_charges", 1), ("compacting_power", 6)],
        80.4961,
        81.5000,
    ),
    (
        &[("energy_charges", 8), ("compacting_power", 1)],
        15.0258,
        13.9000,
    ),
    (
        &[("energy_charges", 8), ("compacting_power", 6)],
        303.6007,
        86.5000,
    ),
    (
        &[("amplified_magic", 1), ("heavens_aid", 1)],
        5.3000,
        5.5000,
    ),
    (
        &[("amplified_magic", 1), ("heavens_aid", 8)],
        7.4000,
        9.0000,
    ),
    (
        &[("amplified_magic", 8), ("heavens_aid", 1)],
        26.0400,
        21.5000,
    ),
    (
        &[("amplified_magic", 8), ("heavens_aid", 8)],
        61.3200,
        25.0000,
    ),
    (
        &[("amplified_magic", 1), ("energy_orbit", 1)],
        2.0000,
        7.0000,
    ),
    (
        &[("amplified_magic", 1), ("energy_orbit", 6)],
        4.0000,
        9.0000,
    ),
    (
        &[("amplified_magic", 8), ("energy_orbit", 1)],
        6.0000,
        23.0000,
    ),
    (
        &[("amplified_magic", 8), ("energy_orbit", 6)],
        19.0000,
        25.0000,
    ),
    (
        &[("amplified_magic", 8), ("chosen_one", 1)],
        0.0000,
        16.0000,
    ),
    (
        &[("amplified_magic", 8), ("chosen_one", 6)],
        0.0000,
        16.0000,
    ),
    (
        &[("amplified_magic", 1), ("hauling_manawell", 1)],
        0.0000,
        1.0000,
    ),
    (
        &[("amplified_magic", 8), ("hauling_manawell", 1)],
        0.0000,
        17.0000,
    ),
    (
        &[("amplified_magic", 8), ("hauling_manawell", 6)],
        2.0000,
        17.0000,
    ),
    (
        &[("amplified_magic", 1), ("compacting_power", 6)],
        100.8152,
        80.5000,
    ),
    (
        &[("amplified_magic", 8), ("compacting_power", 1)],
        21.8245,
        23.9000,
    ),
    (
        &[("amplified_magic", 8), ("compacting_power", 6)],
        582.6301,
        96.5000,
    ),
    (&[("heavens_aid", 1), ("energy_orbit", 1)], 3.1800, 7.5000),
    (&[("heavens_aid", 1), ("energy_orbit", 6)], 5.3000, 9.5000),
    (&[("heavens_aid", 8), ("energy_orbit", 1)], 4.4400, 11.0000),
    (&[("heavens_aid", 8), ("energy_orbit", 6)], 7.4000, 13.0000),
    (&[("heavens_aid", 1), ("chosen_one", 1)], 0.0000, 0.5000),
    (&[("heavens_aid", 1), ("chosen_one", 6)], 0.0000, 0.5000),
    (&[("heavens_aid", 8), ("chosen_one", 1)], 0.0000, 4.0000),
    (&[("heavens_aid", 8), ("chosen_one", 6)], 0.0000, 4.0000),
    (
        &[("heavens_aid", 1), ("hauling_manawell", 1)],
        0.0000,
        1.5000,
    ),
    (
        &[("heavens_aid", 1), ("hauling_manawell", 6)],
        1.0600,
        1.5000,
    ),
    (
        &[("heavens_aid", 8), ("hauling_manawell", 1)],
        0.0000,
        5.0000,
    ),
    (
        &[("heavens_aid", 8), ("hauling_manawell", 6)],
        1.4800,
        5.0000,
    ),
    (
        &[("heavens_aid", 1), ("compacting_power", 1)],
        7.0471,
        8.4000,
    ),
    (
        &[("heavens_aid", 1), ("compacting_power", 6)],
        86.5777,
        81.0000,
    ),
    (
        &[("heavens_aid", 8), ("compacting_power", 1)],
        9.9459,
        11.9000,
    ),
    (
        &[("heavens_aid", 8), ("compacting_power", 6)],
        129.1492,
        84.5000,
    ),
    (&[("heavens_aid", 1), ("mages_might", 1)], 5.3000, 5.5000),
    (&[("heavens_aid", 1), ("mages_might", 8)], 5.3000, 5.5000),
    (&[("heavens_aid", 8), ("mages_might", 1)], 7.4000, 9.0000),
    (&[("heavens_aid", 8), ("mages_might", 8)], 7.4000, 9.0000),
    (&[("energy_orbit", 1), ("chosen_one", 1)], 0.0000, 2.0000),
    (&[("energy_orbit", 1), ("chosen_one", 6)], 0.0000, 2.0000),
    (&[("energy_orbit", 6), ("chosen_one", 1)], 0.0000, 4.0000),
    (&[("energy_orbit", 6), ("chosen_one", 6)], 0.0000, 4.0000),
    (
        &[("energy_orbit", 1), ("hauling_manawell", 1)],
        0.0000,
        3.0000,
    ),
    (
        &[("energy_orbit", 1), ("hauling_manawell", 6)],
        2.0000,
        3.0000,
    ),
    (
        &[("energy_orbit", 6), ("hauling_manawell", 1)],
        10.0000,
        5.0000,
    ),
    (
        &[("energy_orbit", 6), ("hauling_manawell", 6)],
        13.0000,
        5.0000,
    ),
    (
        &[("energy_orbit", 1), ("compacting_power", 1)],
        3.1216,
        9.9000,
    ),
    (
        &[("energy_orbit", 1), ("compacting_power", 6)],
        10.9801,
        82.5000,
    ),
    (
        &[("energy_orbit", 6), ("compacting_power", 1)],
        5.4163,
        11.9000,
    ),
    (
        &[("energy_orbit", 6), ("compacting_power", 6)],
        73.7955,
        84.5000,
    ),
    (&[("energy_orbit", 1), ("mages_might", 1)], 4.0000, 7.0000),
    (&[("energy_orbit", 1), ("mages_might", 8)], 5.0000, 7.0000),
    (&[("energy_orbit", 6), ("mages_might", 1)], 5.0000, 9.0000),
    (&[("energy_orbit", 6), ("mages_might", 8)], 14.0000, 9.0000),
    (
        &[("chosen_one", 1), ("hauling_manawell", 1)],
        0.0000,
        1.0000,
    ),
    (
        &[("chosen_one", 1), ("hauling_manawell", 6)],
        0.0000,
        1.0000,
    ),
    (
        &[("chosen_one", 6), ("hauling_manawell", 1)],
        0.0000,
        1.0000,
    ),
    (
        &[("chosen_one", 6), ("hauling_manawell", 6)],
        0.0000,
        1.0000,
    ),
    (
        &[("chosen_one", 1), ("compacting_power", 1)],
        0.0000,
        2.9000,
    ),
    (
        &[("chosen_one", 1), ("compacting_power", 6)],
        1.0000,
        75.5000,
    ),
    (
        &[("chosen_one", 6), ("compacting_power", 1)],
        0.0000,
        2.9000,
    ),
    (
        &[("chosen_one", 6), ("compacting_power", 6)],
        1.0000,
        75.5000,
    ),
    (
        &[("hauling_manawell", 1), ("compacting_power", 1)],
        0.0000,
        3.9000,
    ),
    (
        &[("hauling_manawell", 1), ("compacting_power", 6)],
        1.0000,
        76.5000,
    ),
    (
        &[("hauling_manawell", 6), ("compacting_power", 1)],
        1.0000,
        3.9000,
    ),
    (
        &[("hauling_manawell", 6), ("compacting_power", 6)],
        1.0000,
        76.5000,
    ),
    (
        &[("hauling_manawell", 1), ("mages_might", 1)],
        0.0000,
        1.0000,
    ),
    (
        &[("compacting_power", 1), ("mages_might", 1)],
        6.6330,
        7.9000,
    ),
    (
        &[("compacting_power", 1), ("mages_might", 8)],
        6.6330,
        7.9000,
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

fn hits(spawns: &[Spawn]) -> Vec<u32> {
    parity::play(SKILL, spawns, 1).hits
}

#[test]
fn each_of_the_five_pulses_hits_once() {
    assert_eq!(hits(&made(&[])), [33, 94, 155, 216, 277]);
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn heavens_aid_orbs_pulse_three_times_by_the_dummy() {
    let made = made(&[("heavens_aid", 1)]);
    let sure: Vec<Spawn> = made.iter().map(|orb| parity::rolled(orb, 1.)).collect();
    assert_eq!(hits(&sure).len(), 5 + 5 * 3);
    assert!((expected(&[("heavens_aid", 1)]) - (5. + 0.02 * 15.)).abs() < 1e-3);
}

#[test]
fn energy_orbit_brings_a_pulse_round_six_degrees_later_each_time() {
    let made = made(&[("energy_orbit", 1)]);
    let alone = |orb: &Spawn| hits(std::slice::from_ref(orb)).len();
    assert_eq!(made.iter().map(alone).collect::<Vec<_>>(), [0, 3]);
}

#[test]
fn chosen_one_keeps_the_pulses_on_the_player() {
    assert!(hits(&made(&[("chosen_one", 1)])).is_empty());
}

#[test]
fn hauling_manawell_keeps_the_pulses_on_the_orb_flying_off() {
    let made = made(&[("hauling_manawell", 1)]);
    let first = &made[0].trail.as_ref().expect("pulses").spawn;
    assert_eq!((made[0].speed, first.speed), (2., 2.));
    assert_eq!(first.heading, made[0].heading);
    assert!(hits(&made).is_empty());
}

#[test]
fn compacting_power_shrinks_each_pulse_and_raises_its_damage() {
    let made = made(&[("compacting_power", 1)]);
    let trails = std::iter::successors(made[0].trail.as_deref(), |t| t.next.as_deref());
    let pulses: Vec<_> = trails.map(|trail| &trail.spawn).collect();
    assert_eq!(pulses.len(), 6);
    for (k, pulse) in (0..).zip(pulses) {
        let max = pulse.grow.and_then(|grow| grow.max).expect("max scale");
        assert!((max - 0.75 * 1.25 * 0.9_f32.powi(k)).abs() < 1e-5);
        assert!((pulse.share.expect("share") - 1.04_f32.powi(k)).abs() < 1e-5);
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
