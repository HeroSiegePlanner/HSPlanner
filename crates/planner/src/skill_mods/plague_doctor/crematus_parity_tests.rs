//! The engine's dummy hits held to the game's as Crematus' nodes play: the flames streaming out
//! from the player or turning round it, the container's shots, and the pyres and pustule bursts
//! their hits leave, at the odds a long run of casts gives them.
use super::{CASTS, PUSTULE, PUSTULES, PYRE, PYRE_OBJ, TRIFURCATE, apply, cast};
use crate::skill_mods::parity_tests as parity;
use crate::skill_mods::proc_odds;
use crate::skill_sim::{Placement, Spawn};

const CLASS: &str = "plague_doctor";
const SKILL: &str = "crematus";
const CONTAINER: &str = "toxin_container";
/// Every node whose rows move the engine's hits.
const SHAPING: [&str; 9] = [
    "gas_cilynder",
    TRIFURCATE,
    "toxiamplified_alveoli",
    PYRE,
    PUSTULES,
    "spiraling_cremation",
    "farflames",
    "unstable_contamination",
    CONTAINER,
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sim then engine where the game parts from the engine's rows: a pyre burns 2.5 s, hitting every
/// 0.5 s (6 hits, not 1); 15 stacks burst on the next stacking hit (a cycle of 16, not 15), and the
/// engine's pyres and bursts follow 12 flames whatever Gas Cylinder adds; Spiraling Cremation's
/// flames widen 1.25r px a frame, from rank 3 passing 160 px turned away from the dummy, its side
/// flames hitting too; Unstable Contamination replaces the flames, Gas Cylinder's included; the
/// container's shots start at 0° and turn 35°, so only those pointing down at the dummy 30 px
/// below it hit.
const GAPS: [Gap; 124] = [
    (&[("engulfing_pyre", 1)], 12.5400, 12.0900),
    (&[("engulfing_pyre", 2)], 14.1600, 12.3600),
    (&[("engulfing_pyre", 3)], 16.8600, 12.8100),
    (&[("engulfing_pyre", 4)], 20.6400, 13.4400),
    (&[("engulfing_pyre", 5)], 25.5000, 14.2500),
    (&[("engulfing_pyre", 6)], 31.4400, 15.2400),
    (&[("engulfing_pyre", 7)], 38.4600, 16.4100),
    (&[("engulfing_pyre", 8)], 46.5600, 17.7600),
    (&[("bursting_pustules", 1)], 14.1562, 14.3004),
    (&[("bursting_pustules", 2)], 15.5625, 15.8004),
    (&[("bursting_pustules", 3)], 16.9688, 17.3004),
    (&[("bursting_pustules", 4)], 18.3750, 18.8004),
    (&[("bursting_pustules", 5)], 19.7812, 20.3004),
    (&[("bursting_pustules", 6)], 21.1875, 21.8004),
    (&[("bursting_pustules", 7)], 22.5938, 23.3004),
    (&[("bursting_pustules", 8)], 24.0000, 24.8004),
    (&[("spiraling_cremation", 1)], 12.0000, 10.8000),
    (&[("spiraling_cremation", 2)], 12.0000, 10.8000),
    (&[("spiraling_cremation", 3)], -0.0000, 10.8000),
    (&[("spiraling_cremation", 4)], -0.0000, 10.8000),
    (&[("spiraling_cremation", 5)], -0.0000, 10.8000),
    (&[("spiraling_cremation", 6)], -0.0000, 10.8000),
    (&[("toxin_container", 1)], 4.0000, 9.3000),
    (&[("toxin_container", 2)], 4.0000, 10.7000),
    (&[("toxin_container", 3)], 7.0000, 12.2000),
    (&[("toxin_container", 4)], 7.0000, 13.7000),
    (&[("toxin_container", 5)], 7.0000, 15.1000),
    (&[("toxin_container", 6)], 10.0000, 16.6000),
    (
        &[("gas_cilynder", 1), ("engulfing_pyre", 1)],
        15.6750,
        15.0900,
    ),
    (
        &[("gas_cilynder", 1), ("engulfing_pyre", 8)],
        58.2000,
        20.7600,
    ),
    (
        &[("gas_cilynder", 6), ("engulfing_pyre", 1)],
        31.3500,
        30.0900,
    ),
    (
        &[("gas_cilynder", 6), ("engulfing_pyre", 8)],
        116.4,
        35.7600,
    ),
    (
        &[("gas_cilynder", 1), ("bursting_pustules", 1)],
        17.6953,
        17.3004,
    ),
    (
        &[("gas_cilynder", 1), ("bursting_pustules", 8)],
        30.0000,
        27.8004,
    ),
    (
        &[("gas_cilynder", 6), ("bursting_pustules", 1)],
        35.3906,
        32.3004,
    ),
    (
        &[("gas_cilynder", 6), ("bursting_pustules", 8)],
        60.0000,
        42.8004,
    ),
    (
        &[("gas_cilynder", 1), ("spiraling_cremation", 1)],
        15.0000,
        13.8000,
    ),
    (
        &[("gas_cilynder", 1), ("spiraling_cremation", 6)],
        -0.0000,
        13.8000,
    ),
    (
        &[("gas_cilynder", 6), ("spiraling_cremation", 1)],
        30.0000,
        28.8000,
    ),
    (
        &[("gas_cilynder", 6), ("spiraling_cremation", 6)],
        -0.0000,
        28.8000,
    ),
    (
        &[("gas_cilynder", 1), ("unstable_contamination", 1)],
        -0.0000,
        3.0000,
    ),
    (
        &[("gas_cilynder", 1), ("unstable_contamination", 6)],
        -0.0000,
        3.0000,
    ),
    (
        &[("gas_cilynder", 6), ("unstable_contamination", 1)],
        -0.0000,
        18.0000,
    ),
    (
        &[("gas_cilynder", 6), ("unstable_contamination", 6)],
        -0.0000,
        18.0000,
    ),
    (
        &[("gas_cilynder", 1), ("toxin_container", 1)],
        4.0000,
        12.3000,
    ),
    (
        &[("gas_cilynder", 1), ("toxin_container", 6)],
        10.0000,
        19.6000,
    ),
    (
        &[("gas_cilynder", 6), ("toxin_container", 1)],
        4.0000,
        27.3000,
    ),
    (
        &[("gas_cilynder", 6), ("toxin_container", 6)],
        10.0000,
        34.6000,
    ),
    (
        &[("trifurcate_blow", 1), ("engulfing_pyre", 1)],
        12.5400,
        12.0900,
    ),
    (
        &[("trifurcate_blow", 1), ("engulfing_pyre", 8)],
        46.5600,
        17.7600,
    ),
    (
        &[("trifurcate_blow", 8), ("engulfing_pyre", 1)],
        12.5400,
        12.0900,
    ),
    (
        &[("trifurcate_blow", 8), ("engulfing_pyre", 8)],
        46.5600,
        17.7600,
    ),
    (
        &[("trifurcate_blow", 1), ("bursting_pustules", 1)],
        14.1562,
        14.3004,
    ),
    (
        &[("trifurcate_blow", 1), ("bursting_pustules", 8)],
        24.0000,
        24.8004,
    ),
    (
        &[("trifurcate_blow", 8), ("bursting_pustules", 1)],
        14.1562,
        14.3004,
    ),
    (
        &[("trifurcate_blow", 8), ("bursting_pustules", 8)],
        24.0000,
        24.8004,
    ),
    (
        &[("trifurcate_blow", 1), ("spiraling_cremation", 1)],
        12.3600,
        10.8000,
    ),
    (
        &[("trifurcate_blow", 1), ("spiraling_cremation", 6)],
        0.0000,
        10.8000,
    ),
    (
        &[("trifurcate_blow", 8), ("spiraling_cremation", 1)],
        35.0400,
        10.8000,
    ),
    (
        &[("trifurcate_blow", 8), ("spiraling_cremation", 6)],
        0.0000,
        10.8000,
    ),
    (
        &[("trifurcate_blow", 1), ("toxin_container", 1)],
        4.0000,
        9.3000,
    ),
    (
        &[("trifurcate_blow", 1), ("toxin_container", 6)],
        10.0000,
        16.6000,
    ),
    (
        &[("trifurcate_blow", 8), ("toxin_container", 1)],
        4.0000,
        9.3000,
    ),
    (
        &[("trifurcate_blow", 8), ("toxin_container", 6)],
        10.0000,
        16.6000,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("engulfing_pyre", 1)],
        12.5400,
        12.0900,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("engulfing_pyre", 8)],
        46.5600,
        17.7600,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("engulfing_pyre", 1)],
        12.5400,
        12.0900,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("engulfing_pyre", 8)],
        46.5600,
        17.7600,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("bursting_pustules", 1)],
        14.1562,
        14.3004,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("bursting_pustules", 8)],
        24.0000,
        24.8004,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("bursting_pustules", 1)],
        14.1562,
        14.3004,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("bursting_pustules", 8)],
        24.0000,
        24.8004,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("spiraling_cremation", 1)],
        12.0000,
        10.8000,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("spiraling_cremation", 6)],
        -0.0000,
        10.8000,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("spiraling_cremation", 1)],
        12.0000,
        10.8000,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("spiraling_cremation", 6)],
        -0.0000,
        10.8000,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("toxin_container", 1)],
        5.0000,
        9.3000,
    ),
    (
        &[("toxiamplified_alveoli", 1), ("toxin_container", 6)],
        12.0000,
        16.6000,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("toxin_container", 1)],
        12.0000,
        9.3000,
    ),
    (
        &[("toxiamplified_alveoli", 6), ("toxin_container", 6)],
        28.0000,
        16.6000,
    ),
    (
        &[("engulfing_pyre", 1), ("bursting_pustules", 1)],
        15.1536,
        14.3904,
    ),
    (
        &[("engulfing_pyre", 1), ("bursting_pustules", 8)],
        26.9014,
        24.8904,
    ),
    (
        &[("engulfing_pyre", 8), ("bursting_pustules", 1)],
        58.1332,
        20.0604,
    ),
    (
        &[("engulfing_pyre", 8), ("bursting_pustules", 8)],
        84.5275,
        30.5604,
    ),
    (
        &[("engulfing_pyre", 1), ("spiraling_cremation", 1)],
        12.5400,
        10.8900,
    ),
    (
        &[("engulfing_pyre", 1), ("spiraling_cremation", 6)],
        -0.0000,
        10.8900,
    ),
    (
        &[("engulfing_pyre", 8), ("spiraling_cremation", 1)],
        46.5600,
        16.5600,
    ),
    (
        &[("engulfing_pyre", 8), ("spiraling_cremation", 6)],
        -0.0000,
        16.5600,
    ),
    (&[("engulfing_pyre", 1), ("farflames", 1)], 12.5400, 12.0900),
    (&[("engulfing_pyre", 1), ("farflames", 6)], 12.5400, 12.0900),
    (&[("engulfing_pyre", 8), ("farflames", 1)], 46.5600, 17.7600),
    (&[("engulfing_pyre", 8), ("farflames", 6)], 46.5600, 17.7600),
    (
        &[("engulfing_pyre", 1), ("toxin_container", 1)],
        4.1800,
        9.3698,
    ),
    (
        &[("engulfing_pyre", 1), ("toxin_container", 6)],
        10.4500,
        16.7245,
    ),
    (
        &[("engulfing_pyre", 8), ("toxin_container", 1)],
        15.5200,
        13.7640,
    ),
    (
        &[("engulfing_pyre", 8), ("toxin_container", 6)],
        38.8000,
        24.5680,
    ),
    (
        &[("bursting_pustules", 1), ("spiraling_cremation", 1)],
        14.1562,
        13.1004,
    ),
    (
        &[("bursting_pustules", 1), ("spiraling_cremation", 6)],
        0.0000,
        13.1004,
    ),
    (
        &[("bursting_pustules", 8), ("spiraling_cremation", 1)],
        24.0000,
        23.6004,
    ),
    (
        &[("bursting_pustules", 8), ("spiraling_cremation", 6)],
        0.0000,
        23.6004,
    ),
    (
        &[("bursting_pustules", 1), ("farflames", 1)],
        14.1562,
        14.3004,
    ),
    (
        &[("bursting_pustules", 1), ("farflames", 6)],
        14.1562,
        14.3004,
    ),
    (
        &[("bursting_pustules", 8), ("farflames", 1)],
        24.0000,
        24.8004,
    ),
    (
        &[("bursting_pustules", 8), ("farflames", 6)],
        24.0000,
        24.8004,
    ),
    (
        &[("bursting_pustules", 1), ("toxin_container", 1)],
        4.7188,
        11.0828,
    ),
    (
        &[("bursting_pustules", 1), ("toxin_container", 6)],
        11.7969,
        19.7822,
    ),
    (
        &[("bursting_pustules", 8), ("toxin_container", 1)],
        8.0000,
        19.2203,
    ),
    (
        &[("bursting_pustules", 8), ("toxin_container", 6)],
        20.0000,
        34.3072,
    ),
    (
        &[("spiraling_cremation", 1), ("farflames", 1)],
        12.0000,
        10.8000,
    ),
    (
        &[("spiraling_cremation", 1), ("farflames", 6)],
        12.0000,
        10.8000,
    ),
    (
        &[("spiraling_cremation", 6), ("farflames", 1)],
        -0.0000,
        10.8000,
    ),
    (
        &[("spiraling_cremation", 6), ("farflames", 6)],
        -0.0000,
        10.8000,
    ),
    (
        &[("spiraling_cremation", 1), ("toxin_container", 1)],
        3.0000,
        8.1000,
    ),
    (
        &[("spiraling_cremation", 1), ("toxin_container", 6)],
        8.0000,
        15.4000,
    ),
    (
        &[("spiraling_cremation", 6), ("toxin_container", 1)],
        3.0000,
        8.1000,
    ),
    (
        &[("spiraling_cremation", 6), ("toxin_container", 6)],
        8.0000,
        15.4000,
    ),
    (&[("farflames", 1), ("toxin_container", 1)], 5.0000, 9.3000),
    (
        &[("farflames", 1), ("toxin_container", 6)],
        13.0000,
        16.6000,
    ),
    (&[("farflames", 6), ("toxin_container", 1)], 12.0000, 9.3000),
    (
        &[("farflames", 6), ("toxin_container", 6)],
        28.0000,
        16.6000,
    ),
    (
        &[("unstable_contamination", 1), ("toxin_container", 1)],
        5.0000,
        9.3000,
    ),
    (
        &[("unstable_contamination", 1), ("toxin_container", 6)],
        14.0000,
        16.6000,
    ),
    (
        &[("unstable_contamination", 6), ("toxin_container", 1)],
        14.0000,
        9.3000,
    ),
    (
        &[("unstable_contamination", 6), ("toxin_container", 6)],
        32.0000,
        16.6000,
    ),
];

/// The ranks of `node` among `ranks`.
fn only<'a>(ranks: &[(&'a str, u32)], node: &str) -> Vec<(&'a str, u32)> {
    ranks
        .iter()
        .filter(|(id, _)| *id == node)
        .copied()
        .collect()
}

/// The cast's spawns with `ranks`, Trifurcate Blow's roll coming up `tripled`, the enemy free of
/// stacks.
fn made(ranks: &[(&str, u32)], tripled: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, tripled, 0)
    })
}

/// Damage-weighted hits a cast is expected to land, Trifurcate Blow's roll at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let chance = parity::cast_odds(CLASS, SKILL, &only(ranks, TRIFURCATE));
    let at = |tripled| {
        let spawns = made(ranks, tripled);
        if only(ranks, PUSTULES).is_empty() {
            proc_odds::expected(SKILL, &spawns)
        } else {
            bursting(ranks, &spawns)
        }
    };
    let miss = at(false);
    match chance > 0. {
        true => miss + chance * (at(true) - miss),
        false => miss,
    }
}

/// Damage-weighted hits of a cast whose hits pile Bursting Pustules' stacks, at the long run's
/// odds: every 16th stacking hit bursts, and the burst's hit, like the cast's, may leave a pyre
/// whose hits pile stacks again.
fn bursting(ranks: &[(&str, u32)], spawns: &[Spawn]) -> f32 {
    let chance = parity::cast_odds(CLASS, SKILL, &only(ranks, PYRE));
    let (cast_hits, cast_weight) = bare(spawns);
    let lone = |made: Option<&Spawn>, of: fn(&Spawn) -> Vec<Spawn>| {
        made.map_or((0., 0.), |spawn| bare(&of(spawn)))
    };
    let (pyre_hits, pyre_weight) = lone(found(spawns, PYRE_OBJ).as_ref(), |s| vec![at_dummy(s)]);
    let (burst_hits, burst_weight) = lone(found(spawns, PUSTULE).as_ref(), |s| {
        s.on_end.iter().map(at_dummy).collect()
    });
    let cycle = CASTS as f32;
    let stacked =
        cast_hits * (1. + chance * pyre_hits) / (1. - chance * burst_hits * pyre_hits / cycle);
    let bursts = stacked / cycle;
    cast_weight
        + chance * cast_hits * pyre_weight
        + bursts * (burst_weight + chance * burst_hits * pyre_weight)
}

/// Hits and damage-weighted hits of `spawns` played with no procs.
fn bare(spawns: &[Spawn]) -> (f32, f32) {
    let spawns: Vec<Spawn> = spawns.iter().map(stripped).collect();
    let timeline = parity::play(SKILL, &spawns, 1);
    let hits = timeline.effects.damage.iter().filter(|d| !d.frost).count();
    (hits as f32, parity::weighted(&timeline))
}

fn stripped(spawn: &Spawn) -> Spawn {
    let all = |spawns: &[Spawn]| spawns.iter().map(stripped).collect();
    Spawn {
        procs: Vec::new(),
        on_low: all(&spawn.on_low),
        on_end: all(&spawn.on_end),
        ..spawn.clone()
    }
}

/// The spawn of the first proc anywhere in `spawns` that makes `object`.
fn found(spawns: &[Spawn], object: &str) -> Option<Spawn> {
    spawns.iter().find_map(|spawn| {
        let mut made = spawn.procs.iter().map(|proc| &proc.spawn);
        made.find(|s| s.object == object)
            .cloned()
            .or_else(|| found(&spawn.on_low, object))
            .or_else(|| found(&spawn.on_end, object))
    })
}

/// `spawn` made on the dummy as the use starts.
fn at_dummy(spawn: &Spawn) -> Spawn {
    let dummy = crate::skill_sim::skill(SKILL).expect("skill motion").dummy;
    Spawn {
        layout: vec![Placement {
            frame: 0,
            offset: [dummy, 0.],
        }],
        at_enemy: false,
        ..spawn.clone()
    }
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn every_flame_hits_once() {
    let hits = parity::play(SKILL, &made(&[], false), 1).hits;
    assert_eq!(hits.len(), 12, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn a_turn_of_casts_bursts_once_every_sixteen_stacking_hits() {
    let ranks = [(PUSTULES, 1)];
    let (stacking, _) = bare(&made(&ranks, false));
    let bursts: usize = (0..CASTS)
        .map(|n| {
            let spawns = parity::rewritten(CLASS, SKILL, &ranks, n, apply);
            let timeline = parity::play(SKILL, &spawns, 1);
            timeline
                .effects
                .damage
                .iter()
                .filter(|d| d.share > 2.)
                .count()
        })
        .sum();
    assert_eq!(bursts as f32, stacking);
}

#[test]
fn the_container_shoots_only_once_it_has_landed() {
    let hits = parity::play(SKILL, &made(&[(CONTAINER, 1)], false), 1).hits;
    assert!(
        !hits.is_empty() && hits.iter().all(|&frame| frame > 56),
        "{hits:?}"
    );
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
