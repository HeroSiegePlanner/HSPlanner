//! The engine's dummy hits held to the sim's as Shadow Bolt's nodes shape the bolt: Inner
//! Corruption's size, Warlock's Might's speed, Shadow Flame's nova, Shadow Beams' beams, Shadows
//! Grasp's hands and Shadow Cascade's bolts, each cascade roll laid out at its odds.
use super::apply;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_motion::Accel;
use crate::skill_sim::{Placement, Spawn, Timeline};
use std::collections::HashMap;

const CLASS: &str = "white_mage";
const SKILL: &str = "shadow_bolt";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 6] = [
    "inner_corruption",
    "warlocks_might",
    "shadow_flame",
    "shadow_beams",
    "shadows_grasp",
    "shadow_cascade",
];
/// Cascade branches less likely than this are left out of a use's expected hits.
const UNLIKELY: f32 = 1e-6;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part: a faster bolt (Warlock's
/// Might) lands 1 or 2 hits as its frames fall against the 15-frame clears, not the row's fixed
/// drop; Shadow Flame's nova hits once and lays no beam; the hands (Shadows Grasp) land 1 or 2
/// hits as their steps fall, not 1.6; cascade bolts start on the dummy, and those a hand makes
/// stand still (deltaSpeed 0) and hit every 15 frames, so with the hands the cascade runs far
/// past the row.
const GAPS: [Gap; 69] = [
    (&[("inner_corruption", 4)], 3.0000, 4.0000),
    (&[("warlocks_might", 3)], 1.0000, 2.0000),
    (&[("warlocks_might", 5)], 2.0000, 1.0000),
    (&[("warlocks_might", 6)], 2.0000, 1.0000),
    (&[("warlocks_might", 7)], 2.0000, 1.0000),
    (&[("warlocks_might", 8)], 2.0000, 1.0000),
    (&[("shadows_grasp", 1)], 1.0000, 1.6000),
    (&[("shadows_grasp", 2)], 1.0000, 1.6000),
    (&[("shadows_grasp", 3)], 1.0000, 1.6000),
    (&[("shadows_grasp", 4)], 1.0000, 1.6000),
    (&[("shadows_grasp", 5)], 1.0000, 1.6000),
    (&[("shadows_grasp", 6)], 1.0000, 1.6000),
    (&[("shadow_cascade", 2)], 3.4780, 3.5300),
    (&[("shadow_cascade", 3)], 3.8708, 4.0100),
    (&[("shadow_cascade", 4)], 4.3840, 4.7600),
    (&[("shadow_cascade", 5)], 5.0312, 6.1700),
    (&[("shadow_cascade", 6)], 5.8260, 6.1700),
    (
        &[("inner_corruption", 1), ("warlocks_might", 8)],
        2.0000,
        1.0000,
    ),
    (
        &[("inner_corruption", 8), ("warlocks_might", 1)],
        4.0000,
        3.0000,
    ),
    (
        &[("inner_corruption", 8), ("shadow_flame", 1)],
        2.0000,
        3.0000,
    ),
    (
        &[("inner_corruption", 8), ("shadow_flame", 6)],
        2.0000,
        3.0000,
    ),
    (
        &[("inner_corruption", 8), ("shadow_beams", 1)],
        6.0000,
        5.5000,
    ),
    (
        &[("inner_corruption", 8), ("shadow_beams", 6)],
        16.0000,
        13.0000,
    ),
    (
        &[("inner_corruption", 1), ("shadows_grasp", 1)],
        2.0000,
        1.6000,
    ),
    (
        &[("inner_corruption", 1), ("shadows_grasp", 6)],
        2.0000,
        1.6000,
    ),
    (
        &[("inner_corruption", 8), ("shadows_grasp", 1)],
        1.0000,
        2.6000,
    ),
    (
        &[("inner_corruption", 8), ("shadows_grasp", 6)],
        1.0000,
        2.6000,
    ),
    (
        &[("inner_corruption", 1), ("shadow_cascade", 6)],
        5.8260,
        6.1700,
    ),
    (
        &[("inner_corruption", 8), ("shadow_cascade", 6)],
        7.4227,
        7.1700,
    ),
    (
        &[("warlocks_might", 1), ("shadow_flame", 1)],
        2.0000,
        1.0000,
    ),
    (
        &[("warlocks_might", 1), ("shadow_flame", 6)],
        2.0000,
        1.0000,
    ),
    (
        &[("warlocks_might", 8), ("shadow_flame", 1)],
        2.0000,
        0.0000,
    ),
    (
        &[("warlocks_might", 8), ("shadow_flame", 6)],
        2.0000,
        0.0000,
    ),
    (
        &[("warlocks_might", 1), ("shadow_beams", 1)],
        3.0000,
        3.5000,
    ),
    (
        &[("warlocks_might", 1), ("shadow_beams", 6)],
        8.0000,
        11.0000,
    ),
    (
        &[("warlocks_might", 8), ("shadow_beams", 1)],
        3.0000,
        2.5000,
    ),
    (
        &[("warlocks_might", 8), ("shadow_beams", 6)],
        8.0000,
        10.0000,
    ),
    (
        &[("warlocks_might", 1), ("shadows_grasp", 1)],
        1.0000,
        0.6000,
    ),
    (
        &[("warlocks_might", 1), ("shadows_grasp", 6)],
        1.0000,
        0.6000,
    ),
    (
        &[("warlocks_might", 8), ("shadows_grasp", 1)],
        1.0000,
        0.0000,
    ),
    (
        &[("warlocks_might", 8), ("shadows_grasp", 6)],
        1.0000,
        0.0000,
    ),
    (
        &[("warlocks_might", 1), ("shadow_cascade", 1)],
        2.2684,
        2.2000,
    ),
    (
        &[("warlocks_might", 1), ("shadow_cascade", 6)],
        4.7690,
        5.1700,
    ),
    (
        &[("warlocks_might", 8), ("shadow_cascade", 1)],
        2.1125,
        1.2000,
    ),
    (
        &[("warlocks_might", 8), ("shadow_cascade", 6)],
        3.0500,
        4.1700,
    ),
    (&[("shadow_flame", 1), ("shadow_beams", 1)], 2.5000, 3.0000),
    (&[("shadow_flame", 1), ("shadow_beams", 6)], 5.0000, 8.0000),
    (&[("shadow_flame", 6), ("shadow_beams", 1)], 2.5000, 3.0000),
    (&[("shadow_flame", 6), ("shadow_beams", 6)], 5.0000, 8.0000),
    (&[("shadow_flame", 1), ("shadows_grasp", 1)], 2.0000, 1.6000),
    (&[("shadow_flame", 1), ("shadows_grasp", 6)], 2.0000, 1.6000),
    (&[("shadow_flame", 6), ("shadows_grasp", 1)], 2.0000, 1.6000),
    (&[("shadow_flame", 6), ("shadows_grasp", 6)], 2.0000, 1.6000),
    (
        &[("shadow_flame", 1), ("shadow_cascade", 1)],
        2.1759,
        2.2000,
    ),
    (
        &[("shadow_flame", 1), ("shadow_cascade", 6)],
        4.4390,
        5.1700,
    ),
    (
        &[("shadow_flame", 6), ("shadow_cascade", 1)],
        2.1759,
        2.2000,
    ),
    (
        &[("shadow_flame", 6), ("shadow_cascade", 6)],
        4.4390,
        5.1700,
    ),
    (&[("shadow_beams", 1), ("shadows_grasp", 1)], 1.5000, 2.4000),
    (&[("shadow_beams", 1), ("shadows_grasp", 6)], 1.5000, 2.4000),
    (&[("shadow_beams", 6), ("shadows_grasp", 1)], 4.0000, 6.4000),
    (&[("shadow_beams", 6), ("shadows_grasp", 6)], 4.0000, 6.4000),
    (
        &[("shadow_beams", 1), ("shadow_cascade", 1)],
        4.7884,
        4.7000,
    ),
    (
        &[("shadow_beams", 1), ("shadow_cascade", 6)],
        8.7390,
        7.6700,
    ),
    (
        &[("shadow_beams", 6), ("shadow_cascade", 1)],
        12.7690,
        12.2000,
    ),
    (
        &[("shadow_beams", 6), ("shadow_cascade", 6)],
        23.3040,
        15.1700,
    ),
    (
        &[("shadows_grasp", 1), ("shadow_cascade", 1)],
        4.0588,
        1.8000,
    ),
    (
        &[("shadows_grasp", 1), ("shadow_cascade", 6)],
        34.4138,
        4.7700,
    ),
    (
        &[("shadows_grasp", 6), ("shadow_cascade", 1)],
        4.0588,
        1.8000,
    ),
    (
        &[("shadows_grasp", 6), ("shadow_cascade", 6)],
        34.4138,
        4.7700,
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
    let mut memo = HashMap::new();
    let alone = made(ranks).into_iter().flat_map(|spawn| apart(&spawn));
    alone.map(|spawn| odds(&spawn, 1., &mut memo)).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// A spawn as one spawn per placement, so that each makes one object.
fn apart(spawn: &Spawn) -> Vec<Spawn> {
    if spawn.layout.is_empty() {
        return vec![spawn.clone()];
    }
    let one = |place: &Placement| Spawn {
        layout: vec![*place],
        ..spawn.clone()
    };
    spawn.layout.iter().map(one).collect()
}

/// Damage-weighted hits one object `spawn` makes is expected to land: each of its hits rolls the
/// cascade, whose bolts start where it stands and whose odds weigh what they land in turn.
fn odds(spawn: &Spawn, weight: f32, memo: &mut HashMap<String, f32>) -> f32 {
    let Some(cascade) = spawn.procs.iter().find(|proc| proc.spawn.ends_creator) else {
        return parity::weighted(&play(spawn));
    };
    let chance = cascade.chance;
    let rest = Spawn {
        procs: (spawn.procs.iter())
            .filter(|proc| !proc.spawn.ends_creator)
            .cloned()
            .collect(),
        ..spawn.clone()
    };
    let bare = Spawn {
        procs: Vec::new(),
        on_touch: Vec::new(),
        ..spawn.clone()
    };
    let own = play(&bare).hits;
    let path = play(&Spawn {
        ends_on_contact: false,
        ..bare
    });
    let born = spawn
        .layout
        .first()
        .map_or(spawn.frame, |place| place.frame);
    let mut total = 0.;
    let mut alive = 1.;
    for (k, &frame) in own.iter().enumerate() {
        let landed = if k + 1 == own.len() {
            parity::weighted(&play(&rest))
        } else {
            let cut = Spawn {
                life: Some(frame - born + 1),
                ..rest.clone()
            };
            parity::weighted(&play(&cut))
        };
        let odds_here = alive * chance;
        let made = (std::iter::once(&cascade.spawn).chain(&cascade.spawn.with))
            .filter(|_| weight * odds_here >= UNLIKELY)
            .map(|bolt| {
                let child = placed(bolt, &path, frame);
                let key = format!("{:p}{:?}", bolt, (child.layout[0].offset, child.heading));
                if let Some(&known) = memo.get(&key) {
                    return known;
                }
                let value = odds(&child, weight * odds_here, memo);
                memo.insert(key, value);
                value
            })
            .sum::<f32>();
        total += odds_here * (landed + made);
        alive *= 1. - chance;
        if k + 1 == own.len() {
            total += alive * landed;
        }
    }
    if own.is_empty() {
        return parity::weighted(&play(&rest));
    }
    total
}

/// A cascade bolt made as `path`'s object hits at `frame`, laid out where and as fast as the game
/// makes it.
fn placed(bolt: &Spawn, path: &Timeline, frame: u32) -> Spawn {
    let at = |frame: u32| {
        path.frames
            .get(frame as usize)
            .and_then(|shapes| shapes.first())
    };
    let shape = at(frame).expect("the object where it hits");
    let speed = at(frame + 1).map_or(0., |next| {
        (next.pos[0] - shape.pos[0]).hypot(next.pos[1] - shape.pos[1])
    });
    let angle = shape.angle + bolt.veer.unwrap_or(0.);
    let (sin, cos) = angle.to_radians().sin_cos();
    let offset = [
        shape.pos[0] + cos * bolt.offset,
        shape.pos[1] - sin * bolt.offset,
    ];
    Spawn {
        layout: vec![Placement {
            frame: frame + 1,
            offset,
        }],
        heading: Some(angle),
        veer: None,
        offset: 0.,
        of_speed: false,
        speed: if bolt.accel.is_some() {
            bolt.speed
        } else {
            speed
        },
        accel: bolt.accel.map(|accel| Accel {
            from: speed,
            ..accel
        }),
        ..bolt.clone()
    }
}

fn play(spawn: &Spawn) -> Timeline {
    parity::play(SKILL, std::slice::from_ref(spawn), 1)
}

#[test]
fn the_bolt_hits_the_dummy_it_crosses_three_times() {
    let hits = parity::play(SKILL, &made(&[]), 1).hits;
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!((engine(&[]) - expected(&[])).abs() < 1e-3);
}

#[test]
fn shadow_flame_bursts_the_bolt_into_its_nova_on_the_first_hit() {
    let timeline = parity::play(SKILL, &made(&[("shadow_flame", 1)]), 1);
    assert_eq!(timeline.hits.len(), 2, "{:?}", timeline.hits);
    let novas = timeline.frames.iter().flatten();
    let nova = novas.filter(|shape| shape.object.name == "White_Mage_Shadow_Bolt_Flame_obj");
    assert!(
        nova.map(|shape| shape.scale[0])
            .all(|scale| (scale - 1.2).abs() < 1e-4)
    );
}

#[test]
fn each_bolt_hit_lays_a_beam_that_reaches_the_dummy() {
    let timeline = parity::play(SKILL, &made(&[("shadow_beams", 2)]), 1);
    assert_eq!(timeline.hits.len(), 6, "{:?}", timeline.hits);
    assert!((parity::weighted(&timeline) - 6.).abs() < 1e-4);
}

#[test]
fn shadows_grasp_lays_ten_hands_45_px_and_9_frames_apart() {
    let hands = &made(&[("shadows_grasp", 1)])[0];
    let at: Vec<_> = (hands.layout.iter())
        .map(|place| (place.frame, place.offset[0]))
        .collect();
    assert_eq!(
        at,
        (0..10)
            .map(|k| (9 * k, 20. + 45. * k as f32))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        parity::play(SKILL, &made(&[("shadows_grasp", 1)]), 1)
            .hits
            .len(),
        1
    );
}

#[test]
fn each_cascade_makes_three_bolts_and_ends_the_one_that_hit() {
    let bolt = &made(&[("shadow_cascade", 1)])[0];
    let cascade = &bolt.procs[0];
    let turns: Vec<_> = (std::iter::once(&cascade.spawn).chain(&cascade.spawn.with))
        .map(|child| child.veer)
        .collect();
    assert_eq!(turns, [Some(0.), Some(-12.), Some(12.)]);
    assert!(cascade.spawn.ends_creator && (cascade.chance - 0.05).abs() < 1e-6);
    assert!(expected(&[("shadow_cascade", 1)]) > 3.);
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
