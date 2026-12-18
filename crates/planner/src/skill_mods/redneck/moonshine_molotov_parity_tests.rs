//! The engine's dummy hits held to the sim's as Moonshine Molotov's nodes play: the bottle's
//! flame and spills, Gas Leak's flames on the way, the bounces, the circle and the second volley.
use super::apply_rolled;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const CLASS: &str = "redneck";
const SKILL: &str = "moonshine_molotov";
const FLAME: &str = "Redneck_Fire_obj";
const SMALL_FLAME: &str = "Redneck_Fire_Small_obj";
const GAS_FLAME: &str = "Redneck_Fire_obj:Redneck_Oil_Flame_Small_spr";
const DUMMY: [f32; 2] = [160., 0.];
const CURSOR: [f32; 2] = [160., -30.];
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "double_bourbon",
    "gas_leak",
    "wider_flames",
    "redeeming_flames",
    "bottle_flip",
    "resilient_liquid",
    "set_the_world_on_fire",
    "blazing_trail_of_flames",
];

fn made(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        apply_rolled(spawns, tree, lucky)
    })
}

fn play(ranks: &[(&str, u32)], lucky: bool) -> Timeline {
    parity::play(SKILL, &made(ranks, lucky), 1)
}

/// Hits a cast is expected to land, Double Bourbon's second volley at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let at = |lucky| parity::expected(SKILL, &made(ranks, lucky));
    let miss = at(false);
    miss + parity::cast_odds(CLASS, SKILL, ranks) * (at(true) - miss)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Where each `object` is made, by the frame it is made on.
fn made_at(timeline: &Timeline, object: &str) -> Vec<(usize, [f32; 2])> {
    let frames = timeline.frames.iter().enumerate();
    let born = frames.flat_map(|(f, frame)| frame.iter().map(move |shape| (f, shape)));
    born.filter(|(_, shape)| shape.object.name == object && shape.age == 1)
        .map(|(f, shape)| (f, shape.pos))
        .collect()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_flame_ticks_on_the_dummy() {
    let timeline = play(&[], false);
    assert_eq!(timeline.hits.len(), 4, "{:?}", timeline.hits);
    let flames = made_at(&timeline, FLAME);
    assert_eq!(flames.len(), 1);
    assert!(distance(flames[0].1, CURSOR) < 0.01, "{flames:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn the_spills_fly_120_degrees_apart_from_the_bottle_s_way_each_faster_than_the_last() {
    let timeline = play(&[], false);
    let aim = (-CURSOR[1]).atan2(CURSOR[0]).to_degrees();
    let landed: Vec<(f32, f32)> = made_at(&timeline, SMALL_FLAME)
        .iter()
        .map(|(_, at)| {
            let [x, y] = [at[0] - CURSOR[0], at[1] - CURSOR[1]];
            ((-y).atan2(x).to_degrees() - aim, x.hypot(y))
        })
        .collect();
    assert_eq!(landed.len(), 3, "{landed:?}");
    for (i, (turn, _)) in landed.iter().enumerate() {
        let off = (turn - 120. * i as f32).rem_euclid(360.);
        assert!(off.min(360. - off) < 0.01, "{landed:?}");
    }
    assert!(
        landed.windows(2).all(|pair| pair[1].1 > pair[0].1),
        "{landed:?}"
    );
}

#[test]
fn redeeming_flames_adds_a_spill_per_rank() {
    let timeline = play(&[("redeeming_flames", 2)], false);
    assert_eq!(made_at(&timeline, SMALL_FLAME).len(), 5);
}

#[test]
fn wider_flames_and_resilient_liquid_grow_every_flame_and_keep_it_longer() {
    let made = made(&[("wider_flames", 2), ("resilient_liquid", 2)], false);
    let flames = [&made[0].on_end[0], &made[0].on_end[1].on_end[0]];
    for flame in flames {
        assert_eq!(flame.grow.and_then(|grow| grow.max), Some(1.3));
        assert_eq!((flame.life, flame.fade), (Some(144), 18));
    }
    assert_eq!(play(&[("resilient_liquid", 2)], false).hits.len(), 5);
}

#[test]
fn gas_leak_drops_a_flame_each_time_the_bottle_is_over_32_px_past_the_last() {
    let timeline = play(&[("gas_leak", 1)], false);
    let reach = CURSOR[0].hypot(CURSOR[1]);
    let flown: Vec<f32> = made_at(&timeline, GAS_FLAME)
        .iter()
        .map(|(_, at)| at[0].hypot(at[1]))
        .collect();
    let every = 7. * reach / 34.;
    let want: Vec<f32> = (1..=4).map(|n| n as f32 * every).collect();
    assert_eq!(flown.len(), want.len(), "{flown:?}");
    assert!(flown.iter().zip(&want).all(|(a, b)| (a - b).abs() < 0.01));
}

#[test]
fn bottle_flip_bounces_the_bottle_once_onto_the_dummy() {
    let timeline = play(&[("bottle_flip", 1)], false);
    let flames = made_at(&timeline, FLAME);
    assert_eq!(flames.len(), 2, "{flames:?}");
    assert!(distance(flames[0].1, CURSOR) < 0.01);
    assert!(distance(flames[1].1, DUMMY) < 0.01, "{flames:?}");
    assert_eq!(flames[1].0 - flames[0].0, 14 + 1);
    assert_eq!(timeline.hits.len(), 8);
}

#[test]
fn blazing_trail_of_flames_bounces_on_away_from_the_dummy_and_turns_the_aim_off() {
    let timeline = play(&[("bottle_flip", 1), ("blazing_trail_of_flames", 1)], false);
    let flames = made_at(&timeline, FLAME);
    assert_eq!(flames.len(), 1 + 1 + 3, "{flames:?}");
    let off: Vec<f32> = flames.iter().map(|(_, at)| distance(*at, DUMMY)).collect();
    assert!(off.windows(2).all(|pair| pair[1] > pair[0]), "{off:?}");
    let aim = CURSOR[1].atan2(CURSOR[0]);
    let along = |at: [f32; 2]| (at[1].atan2(at[0]) - aim).abs() < 1e-3;
    assert!(flames.iter().all(|(_, at)| along(*at)), "{flames:?}");
}

#[test]
fn set_the_world_on_fire_throws_1_plus_4r_bottles_round_the_player() {
    let timeline = play(&[("set_the_world_on_fire", 2)], false);
    let flames = made_at(&timeline, FLAME);
    let reach = CURSOR[0].hypot(CURSOR[1]);
    assert_eq!(flames.len(), 9, "{flames:?}");
    assert!(
        flames
            .iter()
            .all(|(_, at)| (at[0].hypot(at[1]) - reach).abs() < 0.01)
    );
    let mut sorted: Vec<f32> = flames
        .iter()
        .map(|(_, at)| (-at[1]).atan2(at[0]).to_degrees().rem_euclid(360.))
        .collect();
    sorted.sort_by(f32::total_cmp);
    assert!(
        sorted
            .windows(2)
            .all(|pair| (pair[1] - pair[0] - 40.).abs() < 0.01)
    );
}

#[test]
fn double_bourbon_throws_the_volley_again_9_frames_later() {
    assert_eq!(made(&[("double_bourbon", 1)], false).len(), 1);
    let again = made(&[("double_bourbon", 1)], true);
    assert_eq!(again.iter().map(|s| s.frame).collect::<Vec<_>>(), [0, 9]);
    let flames = made_at(&play(&[("double_bourbon", 1)], true), FLAME);
    assert_eq!(flames.len(), 2);
    assert_eq!(flames[1].0 - flames[0].0, 9);
    assert!(distance(flames[1].1, CURSOR) < 0.01);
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
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (expected(ranks), engine(ranks));
        if (sim - engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
