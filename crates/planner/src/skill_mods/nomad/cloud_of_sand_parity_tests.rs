//! The engine's dummy hits held to the sim's as Cloud of Sand's nodes play: a throw and the next
//! use's landing take turns, Desert's Echo's uses all throw, and each Sandbender trail is counted
//! over the 61 ways its irandom(60) can send it.
use super::{CASTS, Cloud, TRAIL_SPREAD, TRAIL_SWAY, apply};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

const CLASS: &str = "nomad";
const SKILL: &str = "cloud_of_sand";
const ZEPHYR: &str = "zephyr";
const TWISTERS: &str = "sand_twisters";
const ENDURANCE: &str = "deserts_endurance";
const SANDBENDER: &str = "sandbender";
const DUST_STORM: &str = "dust_storm";
const CLOUD_BENDER: &str = "cloud_bender";
const QUICKSAND: &str = "field_of_quicksand";
const ECHO: &str = "deserts_echo";
/// The cloud through the dummy, then the burst where it lands 32 px past it: the engine's base
/// too.
const BASE: f32 = 1.;
/// Zephyr's lowest rank whose cloud flies past the burst's reach of the dummy by the landing.
const LANDS_PAST: u32 = 3;
/// Field of Quicksand's engine row: the dummy under one vortex of a 96 px ring round a landing
/// 96 px off, where the sim's landing 32 px past the dummy leaves every vortex 64 px off or more.
const QUICKSAND_ROW: [f32; 6] = [2.925, 5.85, 8.775, 9.75, 9.75, 9.75];
/// Desert's Echo's two clouds 4 degrees off the aim graze the dummy; the others pass it by.
const ECHO_SIM: f32 = 2.;
/// The nodes that change what a use lands.
const SHAPING: [&str; 8] = [
    ZEPHYR,
    TWISTERS,
    ENDURANCE,
    SANDBENDER,
    DUST_STORM,
    CLOUD_BENDER,
    QUICKSAND,
    ECHO,
];

/// Ranks, the sim's hits over its base and the engine's over its own: Zephyr's landing and drops
/// under the tornadoes and trails, and Desert's Echo's fan, its trails and the landing it skips.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: [Gap; 6] = [
    (&[(ZEPHYR, 2), (TWISTERS, 8)], 3., 1.),
    (&[(ZEPHYR, 2), (SANDBENDER, 8)], 2.9246, 2.6754),
    (&[(ZEPHYR, 8), (SANDBENDER, 8)], 2.3459, 2.6754),
    (&[(DUST_STORM, 8), (ECHO, 6)], 4., 12.),
    (&[(SANDBENDER, 8), (ECHO, 6)], 28.4656, 14.6754),
    (&[(QUICKSAND, 3), (ECHO, 3)], 2., 6.),
];

fn cloud(ranks: &[(&str, u32)]) -> Cloud {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let fx = skill_sim::skill(SKILL).expect("skill motion");
    Cloud::of(&tree, fx.dummy)
}

fn weighted(spawns: &[Spawn]) -> f32 {
    parity::weighted(&parity::play(SKILL, spawns, 1))
}

/// Damage-weighted hits a throw's trails are expected to land, each over every way it can take.
fn trails(cloud: &Cloud) -> f32 {
    let ways = TRAIL_SPREAD + 1;
    let drops = cloud.clouds().into_iter();
    let drops = drops.flat_map(|(start, heading)| cloud.drops(start, heading));
    let drop = |(frame, at, way): (u32, [f32; 2], f32)| {
        let way = |k: u32| way - TRAIL_SWAY + k as f32;
        let all: Vec<Spawn> = (0..ways).map(|k| cloud.trail(frame, at, way(k))).collect();
        weighted(&all) / ways as f32
    };
    drops.map(drop).sum()
}

/// Damage-weighted hits a use is expected to land: half a throw and half a landing, or a throw
/// with Desert's Echo.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let cloud = cloud(ranks);
    let clouds = cloud.clouds().into_iter();
    let made: Vec<Spawn> = clouds.map(|(start, way)| cloud.cloud(start, way)).collect();
    let throw = weighted(&made) + trails(&cloud);
    if cloud.echoes > 0 {
        throw
    } else {
        (throw + weighted(&cloud.landing())) / 2.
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

/// Whether a set holds a node whose rows stand on another landing than the sim's: Field of
/// Quicksand, Desert's Echo, Zephyr's far landing, or Zephyr moving the landing and drops under
/// Sand Twisters' tornadoes and Sandbender's trails.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let rank = |node: &str| ranks.iter().find(|(id, _)| *id == node).map_or(0, |r| r.1);
    let zephyr = rank(ZEPHYR);
    rank(QUICKSAND) > 0
        || rank(ECHO) > 0
        || zephyr >= LANDS_PAST
        || zephyr > 0 && (rank(TWISTERS) > 0 || rank(SANDBENDER) > 0)
}

#[test]
fn a_throw_and_the_next_uses_landing_take_turns() {
    let hits = |cast| {
        let made = parity::rewritten(CLASS, SKILL, &[], cast, apply);
        parity::play(SKILL, &made, 1).hits
    };
    assert_eq!(CASTS % 2, 0);
    assert_eq!(hits(0).len(), 1);
    assert_eq!(hits(1).len(), 1);
    let (sim, engine) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE) && near(engine, BASE),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let single = |line: &str, node: &str, from: u32| {
        (from..=top(node)).any(|rank| line.starts_with(&format!("{node} r{rank}:")))
    };
    wrong.retain(|line| {
        !single(line, ZEPHYR, LANDS_PAST) && !single(line, QUICKSAND, 1) && !single(line, ECHO, 1)
    });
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
fn zephyrs_cloud_lands_past_the_bursts_reach_a_known_gap() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    for rank in 1..=top(ZEPHYR) {
        let ranks = [(ZEPHYR, rank)];
        let missed = if rank >= LANDS_PAST { -0.5 } else { 0. };
        let (sim, engine) = (sim_over(&ranks), engine_over(&ranks));
        assert!(
            near(sim, missed) && near(engine, 0.),
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn field_of_quicksands_ring_misses_the_dummy_a_known_gap() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    for rank in 1..=top(QUICKSAND) {
        let ranks = [(QUICKSAND, rank)];
        let (sim, engine) = (sim_over(&ranks), engine_over(&ranks));
        let row = QUICKSAND_ROW[rank as usize - 1];
        assert!(
            near(sim, 0.) && near(engine, row),
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
}

#[test]
fn desert_echos_fan_passes_the_dummy_by_a_known_gap() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    for rank in 1..=top(ECHO) {
        let ranks = [(ECHO, rank)];
        let (sim, engine) = (sim_over(&ranks), engine_over(&ranks));
        assert!(
            near(sim, ECHO_SIM) && near(engine, 2. * rank as f32),
            "r{rank}: sim {sim}, engine {engine}"
        );
    }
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
#[ignore = "prints the sim's hits per node rank"]
fn print_the_sims_hits() {
    let (sim_over, engine_over) = (over(expected), over(engine));
    for node in SHAPING {
        let hits: Vec<String> = (1..=top(node))
            .map(|rank| {
                let ranks = [(node, rank)];
                format!("{:.4}/{:.4}", sim_over(&ranks), engine_over(&ranks))
            })
            .collect();
        println!("{node}: {}", hits.join(", "));
    }
}
