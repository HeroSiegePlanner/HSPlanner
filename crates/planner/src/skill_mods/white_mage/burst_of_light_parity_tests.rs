//! The engine's dummy hits held to the sim's as Burst of Light's nodes play: Holy Beam's and Total
//! Illumination's fan, Lens Flare's length, Light Within's nova, Light Orb's orb, and the hit rolls
//! of Manabinded Cast, Forking Glare, Blinding Light and Burning Smite, each laid out at its odds.
use super::{cast, rolls};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::Spawn;

const CLASS: &str = "white_mage";
const SKILL: &str = "burst_of_light";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 9] = [
    "manabinded_cast",
    "total_illumination",
    "forking_glare",
    "lens_flare",
    "light_orb",
    "blinding_light",
    "holy_beam",
    "burning_smite",
    "light_within",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part: the sim aims through the
/// dummy, so an odd count of beams puts one on it and an even count two, 6° off, where the engine
/// counts two for every Holy Beam rank and Total Illumination roll; Manabinded Cast rolls on both
/// of a beam's hits, not once a use; Forking Glare rolls on the first hit only; Light Orb's orb
/// hits once and its last beam twice, not once; Burning Smite's wider beams reach the dummy from
/// further round the fan, each hit rolling its fire; Lens Flare and Burning Smite stretch Light
/// Within's nova onto the dummy, and a nova that misses rolls nothing, where the rows add their
/// share whatever it hits.
const GAPS: [Gap; 145] = [
    (&[("manabinded_cast", 1)], 2.0600, 2.0300),
    (&[("manabinded_cast", 2)], 2.1200, 2.0600),
    (&[("manabinded_cast", 3)], 2.1800, 2.0900),
    (&[("manabinded_cast", 4)], 2.2400, 2.1200),
    (&[("manabinded_cast", 5)], 2.3000, 2.1500),
    (&[("manabinded_cast", 6)], 2.3600, 2.1800),
    (&[("manabinded_cast", 7)], 2.4200, 2.2100),
    (&[("manabinded_cast", 8)], 2.4800, 2.2400),
    (&[("total_illumination", 2)], 2.0000, 2.1200),
    (&[("total_illumination", 4)], 2.0000, 2.2400),
    (&[("total_illumination", 6)], 2.0000, 2.3600),
    (&[("total_illumination", 8)], 2.0000, 2.4800),
    (&[("forking_glare", 1)], 2.0600, 2.1200),
    (&[("forking_glare", 2)], 2.1200, 2.2300),
    (&[("forking_glare", 3)], 2.1800, 2.3400),
    (&[("forking_glare", 4)], 2.2400, 2.4500),
    (&[("forking_glare", 5)], 2.3000, 2.5600),
    (&[("forking_glare", 6)], 2.3600, 2.6600),
    (&[("forking_glare", 7)], 2.4200, 2.7500),
    (&[("forking_glare", 8)], 2.4800, 2.8400),
    (&[("light_orb", 1)], 2.0900, 2.0300),
    (&[("light_orb", 2)], 2.1800, 2.0600),
    (&[("light_orb", 3)], 2.2700, 2.0900),
    (&[("light_orb", 4)], 2.3600, 2.1200),
    (&[("light_orb", 5)], 2.4500, 2.1500),
    (&[("light_orb", 6)], 2.5400, 2.1800),
    (&[("light_orb", 7)], 2.6300, 2.2100),
    (&[("light_orb", 8)], 2.7200, 2.2400),
    (&[("holy_beam", 2)], 2.0000, 4.0000),
    (&[("holy_beam", 4)], 2.0000, 4.0000),
    (&[("holy_beam", 6)], 2.0000, 4.0000),
    (
        &[("manabinded_cast", 1), ("total_illumination", 1)],
        2.1218,
        2.0900,
    ),
    (
        &[("manabinded_cast", 1), ("total_illumination", 8)],
        2.0600,
        2.5100,
    ),
    (
        &[("manabinded_cast", 8), ("total_illumination", 1)],
        2.5544,
        2.3000,
    ),
    (
        &[("manabinded_cast", 8), ("total_illumination", 8)],
        2.4800,
        2.7200,
    ),
    (
        &[("manabinded_cast", 1), ("forking_glare", 1)],
        2.1218,
        2.1500,
    ),
    (
        &[("manabinded_cast", 1), ("forking_glare", 8)],
        2.5544,
        2.8700,
    ),
    (
        &[("manabinded_cast", 8), ("forking_glare", 1)],
        2.5544,
        2.3600,
    ),
    (&[("manabinded_cast", 1), ("lens_flare", 1)], 2.0600, 2.0300),
    (&[("manabinded_cast", 1), ("lens_flare", 8)], 2.0600, 2.0300),
    (&[("manabinded_cast", 8), ("lens_flare", 1)], 2.4800, 2.2400),
    (&[("manabinded_cast", 8), ("lens_flare", 8)], 2.4800, 2.2400),
    (&[("manabinded_cast", 1), ("light_orb", 1)], 2.1527, 2.0600),
    (&[("manabinded_cast", 1), ("light_orb", 8)], 2.8016, 2.2700),
    (&[("manabinded_cast", 8), ("light_orb", 1)], 2.5916, 2.2700),
    (&[("manabinded_cast", 8), ("light_orb", 8)], 3.3728, 2.4800),
    (
        &[("manabinded_cast", 1), ("blinding_light", 1)],
        2.0920,
        2.0620,
    ),
    (
        &[("manabinded_cast", 1), ("blinding_light", 8)],
        4.1080,
        4.0780,
    ),
    (
        &[("manabinded_cast", 8), ("blinding_light", 1)],
        2.5120,
        2.2720,
    ),
    (
        &[("manabinded_cast", 8), ("blinding_light", 8)],
        4.5280,
        4.2880,
    ),
    (&[("manabinded_cast", 1), ("holy_beam", 1)], 4.1200, 4.0300),
    (&[("manabinded_cast", 1), ("holy_beam", 6)], 2.0600, 4.0300),
    (&[("manabinded_cast", 8), ("holy_beam", 1)], 4.9600, 4.2400),
    (&[("manabinded_cast", 8), ("holy_beam", 6)], 2.4800, 4.2400),
    (
        &[("manabinded_cast", 1), ("burning_smite", 1)],
        3.4600,
        3.4300,
    ),
    (
        &[("manabinded_cast", 1), ("burning_smite", 6)],
        10.4600,
        10.4300,
    ),
    (
        &[("manabinded_cast", 8), ("burning_smite", 1)],
        3.8800,
        3.6400,
    ),
    (
        &[("manabinded_cast", 8), ("burning_smite", 6)],
        10.8800,
        10.6400,
    ),
    (
        &[("manabinded_cast", 1), ("light_within", 1)],
        0.0000,
        0.0300,
    ),
    (
        &[("manabinded_cast", 8), ("light_within", 1)],
        0.0000,
        0.2400,
    ),
    (
        &[("total_illumination", 1), ("forking_glare", 1)],
        2.1218,
        2.1800,
    ),
    (
        &[("total_illumination", 1), ("forking_glare", 8)],
        2.5544,
        2.9000,
    ),
    (
        &[("total_illumination", 8), ("forking_glare", 1)],
        2.0600,
        2.6000,
    ),
    (
        &[("total_illumination", 8), ("forking_glare", 8)],
        2.4800,
        3.3200,
    ),
    (
        &[("total_illumination", 8), ("lens_flare", 1)],
        2.0000,
        2.4800,
    ),
    (
        &[("total_illumination", 8), ("lens_flare", 8)],
        2.0000,
        2.4800,
    ),
    (
        &[("total_illumination", 1), ("light_orb", 1)],
        2.1500,
        2.0900,
    ),
    (
        &[("total_illumination", 1), ("light_orb", 8)],
        2.7800,
        2.3000,
    ),
    (
        &[("total_illumination", 8), ("light_orb", 1)],
        2.0900,
        2.5100,
    ),
    (
        &[("total_illumination", 1), ("blinding_light", 8)],
        4.1694,
        4.1080,
    ),
    (
        &[("total_illumination", 8), ("blinding_light", 1)],
        2.0320,
        2.5120,
    ),
    (
        &[("total_illumination", 8), ("blinding_light", 8)],
        4.0480,
        4.5280,
    ),
    (
        &[("total_illumination", 1), ("holy_beam", 1)],
        3.9400,
        4.0600,
    ),
    (
        &[("total_illumination", 1), ("holy_beam", 6)],
        2.0600,
        4.0600,
    ),
    (
        &[("total_illumination", 8), ("holy_beam", 1)],
        4.0000,
        4.4800,
    ),
    (
        &[("total_illumination", 8), ("holy_beam", 6)],
        2.0000,
        4.4800,
    ),
    (
        &[("total_illumination", 1), ("burning_smite", 1)],
        3.5020,
        3.4600,
    ),
    (
        &[("total_illumination", 1), ("burning_smite", 6)],
        10.7120,
        10.4600,
    ),
    (
        &[("total_illumination", 8), ("burning_smite", 1)],
        5.0320,
        3.8800,
    ),
    (
        &[("total_illumination", 8), ("burning_smite", 6)],
        30.3680,
        10.8800,
    ),
    (
        &[("total_illumination", 1), ("light_within", 1)],
        0.0000,
        0.0600,
    ),
    (
        &[("total_illumination", 1), ("light_within", 6)],
        1.0000,
        1.0600,
    ),
    (
        &[("total_illumination", 8), ("light_within", 1)],
        0.0000,
        0.4800,
    ),
    (
        &[("total_illumination", 8), ("light_within", 6)],
        1.0000,
        1.4800,
    ),
    (&[("forking_glare", 1), ("lens_flare", 1)], 2.0600, 2.1200),
    (&[("forking_glare", 1), ("lens_flare", 8)], 2.0600, 2.1200),
    (&[("forking_glare", 8), ("lens_flare", 1)], 2.4800, 2.8400),
    (&[("forking_glare", 8), ("lens_flare", 8)], 2.4800, 2.8400),
    (&[("forking_glare", 1), ("light_orb", 8)], 2.8088, 2.3600),
    (&[("forking_glare", 8), ("light_orb", 1)], 2.5988, 2.8700),
    (&[("forking_glare", 8), ("light_orb", 8)], 3.4304, 3.0800),
    (
        &[("forking_glare", 1), ("blinding_light", 1)],
        2.0920,
        2.1520,
    ),
    (
        &[("forking_glare", 1), ("blinding_light", 8)],
        4.1080,
        4.1680,
    ),
    (
        &[("forking_glare", 8), ("blinding_light", 1)],
        2.5120,
        2.8720,
    ),
    (
        &[("forking_glare", 8), ("blinding_light", 8)],
        4.5280,
        4.8880,
    ),
    (&[("forking_glare", 1), ("holy_beam", 6)], 2.0600, 4.1200),
    (&[("forking_glare", 8), ("holy_beam", 1)], 4.9600, 4.8400),
    (&[("forking_glare", 8), ("holy_beam", 6)], 2.4800, 4.8400),
    (
        &[("forking_glare", 1), ("burning_smite", 1)],
        3.4600,
        3.5200,
    ),
    (
        &[("forking_glare", 1), ("burning_smite", 6)],
        10.4600,
        10.5200,
    ),
    (
        &[("forking_glare", 8), ("burning_smite", 1)],
        3.8800,
        4.2400,
    ),
    (
        &[("forking_glare", 8), ("burning_smite", 6)],
        10.8800,
        11.2400,
    ),
    (&[("forking_glare", 1), ("light_within", 1)], 0.0000, 0.1200),
    (&[("forking_glare", 1), ("light_within", 6)], 1.0600, 1.1200),
    (&[("forking_glare", 8), ("light_within", 1)], 0.0000, 0.8400),
    (&[("forking_glare", 8), ("light_within", 6)], 1.4800, 1.8400),
    (&[("lens_flare", 1), ("light_orb", 1)], 2.0900, 2.0300),
    (&[("lens_flare", 1), ("light_orb", 8)], 2.7200, 2.2400),
    (&[("lens_flare", 8), ("light_orb", 1)], 2.0900, 2.0300),
    (&[("lens_flare", 8), ("light_orb", 8)], 2.7200, 2.2400),
    (&[("lens_flare", 1), ("holy_beam", 6)], 2.0000, 4.0000),
    (&[("lens_flare", 8), ("holy_beam", 6)], 2.0000, 4.0000),
    (&[("lens_flare", 8), ("light_within", 1)], 1.0000, 0.0000),
    (&[("light_orb", 1), ("blinding_light", 1)], 2.1234, 2.0620),
    (&[("light_orb", 1), ("blinding_light", 8)], 4.2302, 4.0780),
    (&[("light_orb", 8), ("blinding_light", 1)], 2.7635, 2.2720),
    (&[("light_orb", 8), ("blinding_light", 8)], 5.5053, 4.2880),
    (&[("light_orb", 1), ("holy_beam", 1)], 4.0900, 4.0300),
    (&[("light_orb", 1), ("holy_beam", 6)], 2.0900, 4.0300),
    (&[("light_orb", 8), ("holy_beam", 1)], 4.7200, 4.2400),
    (&[("light_orb", 8), ("holy_beam", 6)], 2.7200, 4.2400),
    (&[("light_orb", 1), ("burning_smite", 1)], 3.5110, 3.4300),
    (&[("light_orb", 1), ("burning_smite", 6)], 10.6160, 10.4300),
    (&[("light_orb", 8), ("burning_smite", 1)], 4.2880, 3.6400),
    (&[("light_orb", 8), ("burning_smite", 6)], 12.1280, 10.6400),
    (&[("light_orb", 1), ("light_within", 1)], 0.0900, 0.0300),
    (&[("light_orb", 1), ("light_within", 6)], 1.0900, 1.0300),
    (&[("light_orb", 8), ("light_within", 1)], 0.7200, 0.2400),
    (&[("light_orb", 8), ("light_within", 6)], 1.7200, 1.2400),
    (&[("blinding_light", 1), ("holy_beam", 1)], 4.0640, 4.0320),
    (&[("blinding_light", 1), ("holy_beam", 6)], 2.0320, 4.0320),
    (&[("blinding_light", 8), ("holy_beam", 1)], 8.0960, 6.0480),
    (&[("blinding_light", 8), ("holy_beam", 6)], 4.0480, 6.0480),
    (&[("holy_beam", 1), ("burning_smite", 1)], 6.8000, 5.4000),
    (&[("holy_beam", 1), ("burning_smite", 6)], 41.6000, 12.4000),
    (&[("holy_beam", 6), ("burning_smite", 1)], 10.2000, 5.4000),
    (&[("holy_beam", 6), ("burning_smite", 6)], 93.6000, 12.4000),
    (&[("holy_beam", 1), ("light_within", 1)], 0.0000, 2.0000),
    (&[("holy_beam", 1), ("light_within", 6)], 1.0000, 3.0000),
    (&[("holy_beam", 6), ("light_within", 1)], 0.0000, 2.0000),
    (&[("holy_beam", 6), ("light_within", 6)], 1.0000, 3.0000),
    (&[("burning_smite", 1), ("light_within", 1)], 1.7000, 1.4000),
    (&[("burning_smite", 1), ("light_within", 6)], 1.7000, 2.4000),
    (&[("burning_smite", 6), ("light_within", 1)], 5.2000, 8.4000),
    (&[("burning_smite", 6), ("light_within", 6)], 5.2000, 9.4000),
];

fn tree_of<T>(ranks: &[(&str, u32)], with: impl FnOnce(&Tree) -> T) -> T {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    with(&tree)
}

/// The cast's objects with Total Illumination's roll coming up or not.
fn made(ranks: &[(&str, u32)], lit: bool) -> Vec<Spawn> {
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    tree_of(ranks, |tree| cast(base, tree, &rolls(tree, |_| lit)))
}

/// Total Illumination's chance at `ranks`.
fn illumination(ranks: &[(&str, u32)]) -> f32 {
    tree_of(ranks, |tree| {
        let mut chance = 0.;
        rolls(tree, |odds| {
            chance = odds;
            false
        });
        chance
    })
}

/// The cast's expected hits: its hit rolls at their odds, Total Illumination's beams at theirs.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let dark = proc_odds::expected(SKILL, &made(ranks, false));
    let chance = illumination(ranks);
    if chance <= 0. {
        return dark;
    }
    dark + chance * (proc_odds::expected(SKILL, &made(ranks, true)) - dark)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Every roll of `spawns` made, so each object their hits can make is there.
fn sure(spawns: &[Spawn]) -> Vec<Spawn> {
    spawns
        .iter()
        .map(|spawn| parity::rolled(spawn, 1.))
        .collect()
}

fn headings(spawns: &[Spawn]) -> Vec<f32> {
    spawns.iter().filter_map(|spawn| spawn.heading).collect()
}

#[test]
fn the_beam_hits_again_after_its_one_clear() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 2, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 0.01);
}

#[test]
fn holy_beam_fans_its_beams_twelve_degrees_about_the_aim() {
    let beams = made(&[("holy_beam", 1)], false);
    assert_eq!(headings(&beams), [-18., -6., 6., 18.]);
    let hits = parity::play(SKILL, &beams, 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
}

#[test]
fn total_illumination_adds_its_beams_only_when_it_comes_up() {
    let ranks = [("total_illumination", 2)];
    assert_eq!(headings(&made(&ranks, true)), [-12., 0., 12.]);
    assert_eq!(made(&ranks, false).len(), 1);
    assert!((illumination(&ranks) - 0.06).abs() < 1e-6);
}

#[test]
fn light_within_grows_one_nova_on_the_player_that_reaches_the_dummy_at_rank_three() {
    let nova = |rank| made(&[("light_within", rank)], false);
    let reach = |rank: u32| {
        let spawns = nova(rank);
        let grow = spawns[0].grow.expect("nova grows");
        grow.max.expect("to its reach") * 32.
    };
    assert!((reach(3) - 153.6).abs() < 1e-3);
    assert_eq!(nova(3).len(), 1);
    assert_eq!(parity::play(SKILL, &nova(2), 1).hits.len(), 0);
    assert_eq!(parity::play(SKILL, &nova(3), 1).hits.len(), 1);
}

#[test]
fn forking_glare_lays_one_beam_on_the_lone_dummy_from_the_first_hit() {
    let beams = made(&[("forking_glare", 1)], false);
    let fork = &beams[0].procs[0];
    assert!(fork.once);
    assert!((fork.chance - 0.03).abs() < 1e-6);
    assert!(fork.spawn.at_enemy && fork.spawn.heading == Some(0.));
    let hits = parity::play(SKILL, &sure(&beams), 1).hits;
    assert_eq!(hits.len(), 4, "{hits:?}");
}

#[test]
fn light_orb_ends_in_a_beam_from_the_player() {
    let made = made(&[("light_orb", 1)], false);
    let orb = &made[1];
    assert!((orb.chance.expect("rolled") - 0.03).abs() < 1e-6);
    let last = &orb.on_end[0];
    assert!(last.at_player && last.along);
    let timeline = parity::play(SKILL, &sure(&made[1..]), 1);
    let late = timeline.hits.iter().filter(|&&frame| frame > 90).count();
    assert_eq!(late, 2, "{:?}", timeline.hits);
}

#[test]
fn burning_smite_sets_heavenly_fire_ticking_on_the_dummy_and_widens_the_beam() {
    let beams = made(&[("burning_smite", 1)], false);
    assert_eq!(beams[0].scale, Some([1., 2.]));
    let fire = &beams[0].procs[0];
    assert!((fire.chance - 0.1).abs() < 1e-6);
    let hits = parity::play(SKILL, &sure(&beams), 1).hits;
    assert_eq!(hits.len(), 2 + 2 * 7, "{hits:?}");
}

#[test]
fn blinding_light_returns_forty_percent_a_rank_of_the_hit() {
    let beams = made(&[("blinding_light", 2)], false);
    let back = &beams[0].procs[0];
    assert!((back.chance - 0.08).abs() < 1e-6);
    assert!(
        back.spawn
            .share
            .is_some_and(|share| (share - 0.8).abs() < 1e-6)
    );
}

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
