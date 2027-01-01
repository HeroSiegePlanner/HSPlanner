//! The engine's dummy hits held to the sim's as Chainsaw Massacre's nodes play: the whirls along
//! the charge, its closing ring and Raging Sawblades' rings, the helpers, and the nodes that change
//! the charge's time, speed, turn or size.
use super::apply;
use crate::skill_mods::{charge, parity_tests as parity};
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "chainsaw_massacre";
const PLAYER: &str = "Player_obj";
const WHIRL: &str = "Viking_Whirlwind_obj";
const RING: &str = "Redneck_Chainsaw_Massacre_Hit_obj";
const HELPER: &str = "Redneck_Chainsaw_Massacre_Helper_obj";
const WOODS: &str = "saw_through_the_woods";
const FINAL: &str = "final_stand";
const OPTIMAL: &str = "optimal_working_hours";
const OVERTIME: &str = "overtime";
const LOGGING: &str = "logging_machine";
const SICK: &str = "calling_in_sick";
const HELPERS: &str = "loggers_lil_helpers";
const RAGING: &str = "raging_sawblades";
const STANDSTILL: &str = "standstill_focus";
const EXPERTISE: &str = "woodcutters_expertise";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 10] = [
    WOODS, FINAL, OPTIMAL, OVERTIME, LOGGING, SICK, HELPERS, RAGING, STANDSTILL, EXPERTISE,
];

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, apply)
}

fn play(ranks: &[(&str, u32)]) -> Timeline {
    parity::play(SKILL, &made(ranks), 1)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    parity::weighted(&play(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn made_of(spawns: &[Spawn], object: &str) -> Vec<u32> {
    let of = spawns.iter().filter(|s| s.object == object);
    of.map(|s| s.frame).collect()
}

fn mover(spawns: &[Spawn]) -> &Spawn {
    spawns
        .iter()
        .find(|s| s.object == PLAYER)
        .expect("the charge")
}

/// The most the charge turns on each of its Steps.
fn turns(spawns: &[Spawn]) -> Vec<f32> {
    let path = charge::path(mover(spawns));
    let turn = |w: &[([f32; 2], f32)]| {
        let d = (w[1].1 - w[0].1).rem_euclid(360.);
        d.min(360. - d)
    };
    path.windows(2).take(300).map(turn).collect()
}

#[test]
fn whirls_come_every_twenty_two_steps_and_the_ring_on_the_last() {
    let spawns = made(&[]);
    let whirls: Vec<u32> = (0..14).map(|k| 1 + 22 * k).collect();
    assert_eq!(made_of(&spawns, WHIRL), whirls);
    assert_eq!(made_of(&spawns, RING), [301]);
    assert_eq!(mover(&spawns).life, Some(302));
}

#[test]
fn the_turn_eases_from_eight_degrees_to_four_and_woodcutters_expertise_holds_fifteen() {
    let eased = turns(&made(&[]));
    let most = |k: usize| (8. - 0.035 * (k + 2) as f32).max(4.);
    let at_most = |(k, &t): (usize, &f32)| (t - most(k)).abs() < 1e-3;
    assert!(eased.iter().enumerate().all(|(k, &t)| t <= most(k) + 1e-3));
    assert!(
        eased
            .iter()
            .enumerate()
            .any(|(k, t)| k < 60 && at_most((k, t)))
    );
    assert!(
        eased
            .iter()
            .enumerate()
            .any(|(k, t)| k > 120 && at_most((k, t)))
    );
    let held = turns(&made(&[(EXPERTISE, 1)]));
    assert!(held.iter().any(|&t| t > 14.9) && held.iter().all(|&t| t <= 15.001));
}

#[test]
fn what_it_makes_follows_the_player() {
    let timeline = play(&[]);
    let at = |frame: usize, object: &str| {
        let shapes = timeline.frames[frame].iter();
        shapes
            .filter(|s| s.object.name == object)
            .map(|s| s.pos)
            .next_back()
    };
    let player = at(30, PLAYER).expect("the player");
    let whirl = at(30, WHIRL).expect("the whirl made on Step 23");
    assert!((player[0] - whirl[0]).hypot(player[1] - whirl[1]) < 0.01);
}

#[test]
fn optimal_working_hours_halves_the_time_and_grows_the_damage_each_second() {
    let spawns = made(&[(OPTIMAL, 1)]);
    assert_eq!(made_of(&spawns, WHIRL).len(), 7);
    assert_eq!(made_of(&spawns, RING), [151]);
    let ring = spawns.iter().find(|s| s.object == RING).expect("the ring");
    assert!((ring.share.unwrap_or(1.) - 1.15f32.powi(2)).abs() < 1e-4);
}

#[test]
fn raging_sawblades_rings_the_player_each_time_its_countdown_runs_out() {
    let spawns = made(&[(RAGING, 1), (FINAL, 2)]);
    assert_eq!(made_of(&spawns, RING), [77, 154, 231, 301]);
    let shares = spawns.iter().filter(|s| s.object == RING);
    assert!(shares.into_iter().all(|s| s.share == Some(3.)));
}

#[test]
fn loggers_lil_helpers_circle_the_player_ever_farther_and_faster() {
    let spawns = made(&[(HELPERS, 3)]);
    let orbits = spawns.iter().filter(|s| s.object == HELPER);
    let circles: Vec<_> = orbits
        .filter_map(|s| s.orbit.map(|o| (o.radius, o.speed, o.at)))
        .collect();
    assert_eq!(circles, [(32., 8., 0.), (64., 16., 120.), (96., 24., 240.)]);
}

#[test]
fn standstill_focus_creeps_the_player_one_px_a_step() {
    let spawns = made(&[(STANDSTILL, 1)]);
    let path = charge::path(mover(&spawns));
    let gone = path[10].0[0].hypot(path[10].0[1]);
    assert!((gone - 10.).abs() < 0.01, "{gone}");
}

fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

fn sets() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = Vec::new();
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for ra in [1, top(a)] {
                sets.extend([1, top(b)].map(|rb| vec![(a, ra), (b, rb)]));
            }
        }
    }
    sets
}

#[test]
#[ignore]
fn print_sweep() {
    println!("base {:.4} {:.4}", expected(&[]), engine(&[]));
    for ranks in sets() {
        let (sim, engine) = (expected(&ranks), engine(&ranks));
        println!("(&{ranks:?}, {sim:.4}, {engine:.4}),");
    }
}

#[test]
fn the_engine_follows_each_node_and_every_pair_of_the_nodes_that_shape_the_use() {
    let mut wrong = Vec::new();
    for ranks in &sets() {
        let (sim, engine) = (expected(ranks), engine(ranks));
        if (sim - engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
