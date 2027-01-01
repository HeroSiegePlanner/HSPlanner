//! The engine's dummy hits held to the sim's as Sand Gush's nodes play: Gushing Winds at the odds
//! of its roll, the tornadoes' random spreads at their midpoints and Sandstorm's waves over every
//! 4th px and degree of their irandom spots (0.4 % off the whole grid's mean). Desert Cyclones'
//! tornadoes each land once (tested apart), so they are counted from the hits of what holds 421.
use super::{Gush, NEAR, SPREAD, SPREAD_FROM, SPREAD_RANDOM, TURN, WAVES};
use crate::skill_effects::Dice;
use crate::skill_mods::{Tree, parity_tests as parity, pyro};
use crate::skill_sim::Spawn;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const CLASS: &str = "nomad";
const SKILL: &str = "sand_gush";
const DESERTS_SAND: &str = "deserts_sand";
const GUSHING: &str = "gushing_winds";
const GUSTING: &str = "gusting_winds";
const DESERT_STORM: &str = "desert_storm";
const TAMED: &str = "tamed_winds";
const CYCLONES: &str = "desert_cyclones";
const SANDSTORM: &str = "sandstorm";
const SAND_TORNADO: &str = "sand_tornado";
const DUST_DEVILS: &str = "dust_devils";
/// The sim's base and the engine's: the wave on the player, and the left script tornado grazing
/// the dummy 10 px out at the end of its arc at 4 of 32 spreads, against the wave alone.
const BASE: (f32, f32) = (1.125, 1.);
/// The nodes that change what a use lands.
const SHAPING: [&str; 9] = [
    DESERTS_SAND,
    GUSHING,
    GUSTING,
    DESERT_STORM,
    TAMED,
    CYCLONES,
    SANDSTORM,
    SAND_TORNADO,
    DUST_DEVILS,
];
/// Midpoints the tornadoes' random(1.5) spread is replayed at.
const SPREADS: u32 = 32;
/// Px and degrees between the spots replayed of a Sandstorm wave's 65 × 361.
const SPOT_STEP: usize = 4;
/// Spots replayed in one use, to keep each timeline small.
const BATCH: usize = 1024;
/// Nodes that change the script tornadoes, whose rows, each taken alone, miss together where no
/// controller hides them: the tornadoes graze the dummy at the edge of their arc.
const SCRIPT: [&str; 5] = [GUSHING, GUSTING, DESERT_STORM, TAMED, DUST_DEVILS];
/// Ranks, the sim's hits over its base and the engine's over its own: the script pairs at their
/// highest ranks.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 10] = [
    (&[(GUSHING, 3), (GUSTING, 5)], 0.299, 0.2342),
    (&[(GUSHING, 3), (DESERT_STORM, 4)], 0.3555, 0.203),
    (&[(GUSHING, 3), (TAMED, 2)], 0.5258, 0.0467),
    (&[(GUSHING, 3), (DUST_DEVILS, 3)], -0.125, -0.047),
    (&[(GUSTING, 5), (DESERT_STORM, 4)], 0.5938, 0.2812),
    (&[(GUSTING, 5), (TAMED, 2)], -0.0938, 0.125),
    (&[(GUSTING, 5), (DUST_DEVILS, 3)], -0.125, 0.0312),
    (&[(DESERT_STORM, 4), (TAMED, 2)], -0.0312, 0.0938),
    (&[(DESERT_STORM, 4), (DUST_DEVILS, 3)], -0.125, 0.),
    (&[(TAMED, 2), (DUST_DEVILS, 3)], -0.125, -0.1562),
];

static WAVES_KNOWN: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(Default::default);
static TORNADOES_KNOWN: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(Default::default);

/// The irandom spots of a Sandstorm wave replayed: 8 + irandom(64) px out at irandom(360)°.
static SPOTS: LazyLock<Vec<[f32; 2]>> = LazyLock::new(|| {
    let out = (0..=SPREAD).step_by(SPOT_STEP);
    let spots = out.flat_map(|k| (0..=TURN).step_by(SPOT_STEP).map(move |turn| (k, turn)));
    let spot = |(k, turn): (u32, u32)| pyro::lengthdir(NEAR + k as f32, turn as f32);
    spots.map(spot).collect()
});

fn gush(ranks: &[(&str, u32)], lucky: bool) -> Gush {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    Gush::of(&tree, lucky)
}

/// `spawn` without Desert Cyclones' procs, which the cases count from its hits.
fn bare(spawn: Spawn) -> Spawn {
    Spawn {
        procs: Vec::new(),
        ..spawn
    }
}

fn weighted(spawns: Vec<Spawn>) -> f32 {
    let spawns: Vec<Spawn> = spawns.into_iter().map(bare).collect();
    parity::weighted(&parity::play(SKILL, &spawns, 1))
}

/// Mean damage-weighted hits of what `made` makes at each spot, remembered under `key`.
fn over_spots(
    known: &Mutex<HashMap<String, f32>>,
    key: String,
    made: impl Fn([f32; 2]) -> Vec<Spawn>,
) -> f32 {
    if let Some(&mean) = known.lock().unwrap().get(&key) {
        return mean;
    }
    let batch = |spots: &[[f32; 2]]| weighted(spots.iter().flat_map(|&at| made(at)).collect());
    let mean = SPOTS.chunks(BATCH).map(batch).sum::<f32>() / SPOTS.len() as f32;
    known.lock().unwrap().insert(key, mean);
    mean
}

/// Mean damage-weighted hits of a Sandstorm wave and of its tornadoes.
fn stormed(gush: &Gush) -> f32 {
    let waves = over_spots(&WAVES_KNOWN, gush.max.to_string(), |at| {
        vec![gush.wave(at, 0, true)]
    });
    let key = format!(
        "{} {} {} {} {}",
        gush.count, gush.size, gush.speed, gush.life, gush.share
    );
    let tornadoes = over_spots(&TORNADOES_KNOWN, key, |at| {
        (0..gush.count).map(|i| gush.stormed(i, at, 0)).collect()
    });
    waves + tornadoes
}

/// Damage-weighted hits of the case's script tornadoes, each at the midpoints of its spread.
fn thrown(gush: &Gush) -> f32 {
    let spread = |j: u32| SPREAD_FROM + SPREAD_RANDOM * (j as f32 + 0.5) / SPREADS as f32;
    let all = (0..gush.count).flat_map(|i| (0..SPREADS).map(move |j| (i, spread(j))));
    weighted(all.map(|(i, s)| gush.thrown(i, s)).collect()) / SPREADS as f32
}

/// Damage-weighted hits of the controller's waves and their tornadoes.
fn controlled(gush: &Gush) -> f32 {
    match (gush.every, gush.moves) {
        (None, _) => 0.,
        (Some(_), None) => WAVES as f32 * stormed(gush),
        (Some(_), Some(_)) => {
            let mut dice = Dice::of_cast(0);
            let spots: Vec<[f32; 2]> = (0..WAVES).map(|k| gush.spot(k, &mut dice)).collect();
            weighted(spots.into_iter().flat_map(|at| gush.storm(at, 0)).collect())
        }
    }
}

/// Damage-weighted hits of a cast whose Gushing Winds roll came up `lucky`: the player's wave,
/// and the tornadoes and controller waves with the cyclones their hits send.
fn case(ranks: &[(&str, u32)], lucky: bool) -> f32 {
    let gush = gush(ranks, lucky);
    let own = weighted(vec![gush.wave([0.; 2], 0, false)]);
    let cyclones = 1. + gush.cyclones as f32 * gush.cyclone_share;
    own + cyclones * (thrown(&gush) + controlled(&gush))
}

/// Damage-weighted hits a use is expected to land.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let gushing: Vec<_> = ranks
        .iter()
        .filter(|(id, _)| *id == GUSHING)
        .copied()
        .collect();
    let chance = parity::cast_odds(CLASS, SKILL, &gushing);
    let miss = case(ranks, false);
    if chance > 0. {
        miss + chance * (case(ranks, true) - miss)
    } else {
        miss
    }
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Hits over the base use.
fn over(hits: impl Fn(&[(&str, u32)]) -> f32) -> impl Fn(&[(&str, u32)]) -> f32 {
    let base = hits(&[]);
    move |ranks| hits(ranks) - base
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`, unlearned included.
fn grid(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (0..=top(a)).flat_map(|ra| (0..=top(b)).map(move |rb| (ra, rb)));
    let set = |(ra, rb): (u32, u32)| {
        let learned = [(a, ra), (b, rb)].into_iter().filter(|(_, rank)| *rank > 0);
        learned.collect()
    };
    ranks.map(set).collect()
}

/// Whether a set holds two script nodes without a controller.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let learned = |node: &str| ranks.iter().any(|&(id, rank)| id == node && rank > 0);
    let script = SCRIPT.iter().filter(|&&node| learned(node)).count();
    script >= 2 && !learned(SANDSTORM) && !learned(SAND_TORNADO)
}

#[test]
fn a_use_lands_its_wave_and_now_and_then_a_script_tornado() {
    let (sim, engine) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE.0) && near(engine, BASE.1),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn only_the_nodes_whose_objects_deal_their_own_damage_keep_it_off_the_hit() {
    assert_eq!(parity::owned(CLASS, SKILL), [GUSHING, CYCLONES]);
}

#[test]
fn a_cyclone_lands_once_for_each_hit_that_holds_421() {
    let gush = gush(&[(SANDSTORM, 1), (CYCLONES, 3)], false);
    let share = gush.cyclone_share;
    assert_eq!((gush.cyclones, share), (6, 1.5));
    let wave = gush.wave([10., 0.], 0, true);
    let got = parity::weighted(&parity::play(SKILL, &[wave], 1));
    assert!(near(got, 1. + 6. * share), "{got}");
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            pairs.extend(grid(a, b));
        }
    }
    pairs.retain(|ranks| !a_known_gap(ranks));
    let wrong = parity::set_misses(&pairs, over(expected), over(engine));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_known_gaps_hold() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    let wrong: Vec<String> = GAPS
        .iter()
        .filter_map(|&(ranks, sim, base)| {
            let (now, engine) = (sim_over(ranks), engine_over(ranks));
            let held = near(now, sim) && near(engine, base);
            (!held).then(|| format!("{ranks:?}: sim {now:.4}, engine {engine:.4}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore = "prints the sim's hits per node rank, alone and with the controller"]
fn print_the_sims_hits() {
    let row = |extra: &[(&'static str, u32)]| {
        let base = expected(extra);
        println!("{extra:?}: {base:.4} (engine {:.4})", engine(extra));
        for node in SHAPING {
            if extra.iter().any(|(id, _)| *id == node) {
                continue;
            }
            let values: Vec<String> = (1..=top(node))
                .map(|rank| {
                    let mut ranks = extra.to_vec();
                    ranks.push((node, rank));
                    format!("{:.5}", expected(&ranks) - base)
                })
                .collect();
            println!("  {node}: [{}]", values.join(", "));
        }
    };
    row(&[]);
    row(&[(SANDSTORM, 1)]);
    row(&[(SAND_TORNADO, 1)]);
}
