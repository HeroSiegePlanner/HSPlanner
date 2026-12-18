//! The engine's dummy hits held to the sim's as Pickup Raid's nodes play: the vehicles each case
//! 100 gate lets through driving past the dummy on the cursor, their bullets, buckshot, bombs and
//! fires, and Suicide Squad's blasts and tires. A truck's bullets travel ± 40° at random, so their
//! hits are averaged over the 81 headings instead of the preview's one draw.
use super::{CURSOR, HEADINGS, SPREAD, Shot, apply, bullets, fire};
use crate::skill_homing::{angle_difference, point_direction};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "redneck";
const SKILL: &str = "pickup_raid";
const BULLET: &str = "Redneck_Truck_Bullet_obj";
const BLAST: &str = "Explosion_Item_obj";
const TIRE: &str = "Redneck_Tire_obj";
/// The nodes that change what a use sends or where it goes.
const SHAPING: [&str; 8] = [
    "billy_little_bob",
    "double_barrel",
    "moonshine_miles",
    "suicide_squad",
    "freedom_convoy",
    "drunken_air_raid",
    "tarethiel_mc",
    "v12_engine",
];
/// Aimed straight at the dummy the bullets land 2.38 times on average over their 81 headings,
/// the truck once: the engine's base.
const SIM_HITS: f32 = 3.383;
/// How far a bullet flies, 12 px a frame for 45 frames.
const FLIGHT: f32 = 540.;
/// The dummy's radius and the bullet mask's, with a pixel to spare.
const REACH: f32 = 26.;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Where the engine's rows do not follow the sim: these pairs keep the single-node rows, since a
/// pair row there pulls sampled builds of three to five nodes further from the sim.
const GAPS: [Gap; 12] = [
    (
        &[("billy_little_bob", 1), ("v12_engine", 1)],
        21.2099,
        20.29,
    ),
    (
        &[("billy_little_bob", 1), ("v12_engine", 8)],
        15.4321,
        15.3742,
    ),
    (
        &[("billy_little_bob", 8), ("v12_engine", 1)],
        22.2099,
        24.0856,
    ),
    (
        &[("billy_little_bob", 8), ("v12_engine", 8)],
        17.4321,
        18.2502,
    ),
    (
        &[("moonshine_miles", 1), ("suicide_squad", 1)],
        77.3827,
        90.3827,
    ),
    (
        &[("moonshine_miles", 1), ("suicide_squad", 6)],
        987.3827,
        985.3827,
    ),
    (
        &[("moonshine_miles", 8), ("suicide_squad", 1)],
        182.3827,
        265.3827,
    ),
    (
        &[("moonshine_miles", 8), ("suicide_squad", 6)],
        1092.3827,
        1160.3827,
    ),
    (
        &[("moonshine_miles", 8), ("freedom_convoy", 1)],
        7.4321,
        7.4085,
    ),
    (
        &[("moonshine_miles", 8), ("freedom_convoy", 6)],
        7.1975,
        7.1744,
    ),
    (&[("moonshine_miles", 8), ("tarethiel_mc", 1)], 17.0, 17.01),
    (
        &[("suicide_squad", 6), ("v12_engine", 1)],
        934.2099,
        934.2481,
    ),
];

/// What `ranks` makes of the base use, and the bullets its trucks fire.
fn made(ranks: &[(&str, u32)]) -> (Vec<Spawn>, Vec<Shot>) {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    (apply(base(), &tree), bullets(&tree))
}

fn base() -> &'static [Spawn] {
    &crate::skill_sim::skill(SKILL).expect("skill motion").spawn
}

fn bullet() -> &'static Spawn {
    let bullet = base().iter().find(|spawn| spawn.object == BULLET);
    bullet.expect("the truck's bullet")
}

/// A bullet's hits averaged over its 81 headings; with `culled`, the headings that cannot reach
/// the dummy are not played.
fn bullet_share(shot: Shot, culled: bool) -> f32 {
    let headings = (0..HEADINGS).map(|h| shot.fan + h as f32 - SPREAD);
    let played = headings.filter(|&heading| !culled || reaches(shot, heading));
    let hits = played
        .map(|heading| parity::weighted(&parity::play(SKILL, &[fire(bullet(), shot, heading)], 1)));
    hits.sum::<f32>() / HEADINGS as f32
}

/// Whether a bullet heading `heading` from where `shot` leaves can come within reach of the dummy.
fn reaches(shot: Shot, heading: f32) -> bool {
    let away = (CURSOR[0] - shot.from[0]).hypot(CURSOR[1] - shot.from[1]);
    if away <= REACH {
        return true;
    }
    let off = angle_difference(heading, point_direction(shot.from, CURSOR)).abs();
    away <= FLIGHT + REACH && off <= (REACH / away).asin().to_degrees()
}

/// Damage-weighted hits of a use with `ranks`: its objects replayed apart, its bullets averaged.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (spawns, shots) = made(ranks);
    let rest: Vec<Spawn> = spawns.into_iter().filter(|s| s.object != BULLET).collect();
    let bullets: f32 = shots.into_iter().map(|shot| bullet_share(shot, true)).sum();
    parity::weighted_apart(SKILL, &rest) + bullets
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// The first frame and spot of each `object` laid out among `spawns`, children left out.
fn placed(spawns: &[Spawn], object: &str) -> Vec<(u32, [f32; 2])> {
    let laid = spawns.iter().filter(|s| s.object == object);
    laid.filter_map(|s| s.layout.first().map(|p| (p.frame, p.offset)))
        .collect()
}

#[test]
fn the_truck_and_its_bullets_hit() {
    let (spawns, shots) = made(&[]);
    let rest: Vec<Spawn> = spawns.into_iter().filter(|s| s.object != BULLET).collect();
    let truck = parity::weighted_apart(SKILL, &rest);
    let bullets: f32 = shots.into_iter().map(|shot| bullet_share(shot, true)).sum();
    assert!((truck - 1.).abs() < 1e-3, "truck {truck}");
    assert!(
        (truck + bullets - SIM_HITS).abs() < 0.01,
        "bullets {bullets}"
    );
    assert!((engine(&[]) - SIM_HITS).abs() < 1e-3);
}

#[test]
fn the_bullet_cull_skips_only_headings_that_miss() {
    for ranks in [&[][..], &[("double_barrel", 1)], &[("freedom_convoy", 1)]] {
        let (_, shots) = made(ranks);
        for shot in shots {
            let (all, culled) = (bullet_share(shot, false), bullet_share(shot, true));
            assert!(
                (all - culled).abs() < 1e-6,
                "{ranks:?} {:?}: {all} vs {culled}",
                shot.from
            );
        }
    }
}

#[test]
fn double_barrel_fires_1_plus_r_bullets_a_barrel_8_degrees_apart() {
    let (_, one) = made(&[]);
    let (_, three) = made(&[("double_barrel", 2)]);
    assert_eq!(three.len(), 3 * one.len());
    let fans: Vec<f32> = three.iter().take(3).map(|shot| shot.fan).collect();
    assert_eq!(fans, [-8., 0., 8.]);
}

#[test]
fn two_trucks_drive_48_px_either_side_of_the_cursor_and_blow_up_where_their_life_ends() {
    let (spawns, _) = made(&[("freedom_convoy", 1), ("suicide_squad", 1)]);
    let drives: Vec<&Spawn> = (spawns.iter())
        .filter(|s| s.object == super::TRUCK && !s.ability)
        .collect();
    let lanes: Vec<f32> = drives.iter().map(|s| s.layout[0].offset[1]).collect();
    assert_eq!(lanes, [48., -48.]);
    for drive in drives {
        assert_eq!(
            (drive.life, drive.fade),
            (Some(215), 14),
            "no stop on the cursor"
        );
        let timeline = parity::play(SKILL, std::slice::from_ref(drive), 1);
        let blast = (timeline.frames.iter().flatten())
            .find(|shape| shape.object.name == BLAST)
            .expect("Suicide Squad's blast");
        assert!(blast.pos[0] > CURSOR[0] + 200., "{:?}", blast.pos);
    }
}

#[test]
fn suicide_squad_blows_the_truck_up_on_the_cursor_with_8r_tires_dealing_1_plus_3r() {
    let (spawns, _) = made(&[("suicide_squad", 2)]);
    let drive = (spawns.iter())
        .find(|s| s.object == super::TRUCK && !s.ability)
        .expect("the truck");
    assert_eq!(drive.fade, 0);
    let tires: Vec<f32> = (drive.on_end.iter())
        .filter(|s| s.object == TIRE)
        .map(|s| s.heading.unwrap_or(f32::NAN))
        .collect();
    assert_eq!(tires.len(), 16);
    assert!((tires[1] - 22.5).abs() < 1e-4);
    assert!(drive.on_end.iter().all(|s| s.share == Some(7.)));
    let timeline = parity::play(SKILL, std::slice::from_ref(drive), 1);
    let blast = (timeline.frames.iter().flatten())
        .find(|shape| shape.object.name == BLAST)
        .expect("the blast");
    let off = (blast.pos[0] - CURSOR[0]).hypot(blast.pos[1] - CURSOR[1]);
    assert!(off < 8., "{:?}", blast.pos);
}

#[test]
fn two_of_freedom_convoy_drunken_air_raid_and_tarethiel_mc_send_nothing() {
    let pairs = [
        [("freedom_convoy", 1), ("drunken_air_raid", 1)],
        [("freedom_convoy", 1), ("tarethiel_mc", 1)],
        [("drunken_air_raid", 1), ("tarethiel_mc", 1)],
    ];
    for ranks in pairs {
        let (spawns, shots) = made(&ranks);
        assert!(spawns.is_empty() && shots.is_empty(), "{ranks:?}");
        assert_eq!(parity::weighted(&parity::play(SKILL, &spawns, 1)), 0.);
    }
}

#[test]
fn billy_little_bob_adds_a_motorcycle_whose_salvos_aim_at_the_dummy_every_31_frames() {
    let (spawns, _) = made(&[("billy_little_bob", 1)]);
    let salvos = placed(&spawns, "Redneck_Buckshot_obj");
    let frames: Vec<u32> = salvos.iter().step_by(2).map(|(frame, _)| *frame).collect();
    assert_eq!(frames, [25, 56, 87, 118, 149, 180, 211]);
    assert!(
        placed(&spawns, super::TRUCK).len() == 2,
        "the truck comes too"
    );
}

#[test]
fn moonshine_miles_adds_a_plane_whose_body_and_bombs_aimed_at_the_dummy_hit_it() {
    let (spawns, _) = made(&[("moonshine_miles", 1)]);
    let (bombs, rest): (Vec<Spawn>, Vec<Spawn>) =
        (spawns.into_iter()).partition(|s| s.object == "Redneck_Plane_Bomb_obj");
    assert_eq!(bombs.len(), 16, "two bombs in each of 8 salvos");
    assert!(
        bombs.iter().all(|bomb| bomb.ability),
        "bombs hit only through their landing"
    );
    let aimed = parity::weighted_apart(SKILL, &bombs);
    assert!(
        (aimed - 50.).abs() < 1e-3,
        "5 salvos of 2, each a blast and 4 ticks: {aimed}"
    );
    let plane: Vec<Spawn> = (rest.into_iter())
        .filter(|s| s.object == "Redneck_Pickup_Plane_obj")
        .collect();
    assert_eq!(parity::weighted_apart(SKILL, &plane), 1.);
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
