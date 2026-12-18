//! The engine's dummy hits held to the sim's as Circle of Guardians' nodes play. The engine counts
//! the ring's hits per guardian strike, the dummy on the 64 px ring, and Desert's Army's per cast
//! with the dummy 160 px from the player, so the wall is replayed 96 px further back; both are
//! means over a turn of the ring or of the aim.
use super::{ARMY, CASTS, GUARDIAN, STRIKE, apply};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "illusionist";
const SKILL: &str = "circle_of_guardians";
/// Where the engine's Desert's Army row stands the dummy.
const WALL_DUMMY: f32 = 160.;
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "deserts_army",
    "far_reaching_spears",
    "ancient_sand_goliath",
    "battalion_of_guardians",
    "seven_nation_army",
    "lasting_sand_kingdom",
    "well_trained_troops",
];

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// Sets where the sim's hits (second) and the engine's (third) part by under 4 %: the engine's
/// rows come from 360 places of the dummy on the ring and 360 aims of the wall, the test's sim
/// from 36 (the ring's 0.889 to 0.875, Far Reaching Spears' 0.92 to 0.97 to 0.88 to 0.95), and
/// Desert's Army's row keeps 26.7 to the wall's 25.7 over 36 aims (26.3 over 360).
const GAPS: [Gap; 134] = [
    (&[], 0.8889, 0.875),
    (&[("deserts_army", 1)], 25.6944, 26.7),
    (&[("deserts_army", 2)], 25.6944, 26.7),
    (&[("deserts_army", 3)], 25.6944, 26.7),
    (&[("deserts_army", 4)], 25.6944, 26.7),
    (&[("deserts_army", 5)], 25.6944, 26.7),
    (&[("deserts_army", 6)], 25.6944, 26.7),
    (&[("far_reaching_spears", 1)], 0.9167, 0.8806),
    (&[("far_reaching_spears", 3)], 0.9167, 0.9),
    (&[("far_reaching_spears", 4)], 0.9722, 0.9528),
    (&[("far_reaching_spears", 5)], 0.9722, 0.9528),
    (&[("far_reaching_spears", 6)], 0.9722, 0.9528),
    (&[("far_reaching_spears", 7)], 0.9722, 0.9528),
    (&[("far_reaching_spears", 8)], 0.9722, 0.9528),
    (&[("ancient_sand_goliath", 1)], 0.8889, 0.875),
    (&[("ancient_sand_goliath", 2)], 0.8889, 0.875),
    (&[("ancient_sand_goliath", 3)], 0.8889, 0.875),
    (&[("ancient_sand_goliath", 4)], 0.8889, 0.875),
    (&[("ancient_sand_goliath", 5)], 0.8889, 0.875),
    (&[("ancient_sand_goliath", 6)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 1)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 2)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 3)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 4)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 5)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 6)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 7)], 0.8889, 0.875),
    (&[("battalion_of_guardians", 8)], 0.8889, 0.875),
    (&[("seven_nation_army", 1)], 0.8889, 0.875),
    (&[("seven_nation_army", 2)], 0.8889, 0.875),
    (&[("seven_nation_army", 3)], 0.8889, 0.875),
    (&[("seven_nation_army", 4)], 0.8889, 0.875),
    (&[("seven_nation_army", 5)], 0.8889, 0.875),
    (&[("seven_nation_army", 6)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 1)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 2)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 3)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 4)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 5)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 6)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 7)], 0.8889, 0.875),
    (&[("lasting_sand_kingdom", 8)], 0.8889, 0.875),
    (&[("well_trained_troops", 1)], 0.8889, 0.875),
    (&[("well_trained_troops", 2)], 0.8889, 0.875),
    (&[("well_trained_troops", 3)], 0.8889, 0.875),
    (&[("well_trained_troops", 4)], 0.8889, 0.875),
    (&[("well_trained_troops", 5)], 0.8889, 0.875),
    (&[("well_trained_troops", 6)], 0.8889, 0.875),
    (&[("well_trained_troops", 7)], 0.8889, 0.875),
    (&[("well_trained_troops", 8)], 0.8889, 0.875),
    (
        &[("deserts_army", 1), ("far_reaching_spears", 1)],
        30.6667,
        31.4019,
    ),
    (
        &[("deserts_army", 1), ("far_reaching_spears", 8)],
        56.4444,
        57.9817,
    ),
    (
        &[("deserts_army", 6), ("far_reaching_spears", 1)],
        30.6667,
        31.4019,
    ),
    (
        &[("deserts_army", 6), ("far_reaching_spears", 8)],
        56.7222,
        57.9817,
    ),
    (
        &[("deserts_army", 1), ("ancient_sand_goliath", 1)],
        11.2778,
        11.449,
    ),
    (
        &[("deserts_army", 1), ("ancient_sand_goliath", 6)],
        11.8333,
        12.007,
    ),
    (
        &[("deserts_army", 6), ("ancient_sand_goliath", 1)],
        11.2778,
        11.449,
    ),
    (
        &[("deserts_army", 6), ("ancient_sand_goliath", 6)],
        11.8333,
        12.007,
    ),
    (
        &[("deserts_army", 1), ("battalion_of_guardians", 1)],
        26.3056,
        26.7,
    ),
    (
        &[("deserts_army", 1), ("battalion_of_guardians", 8)],
        25.6944,
        26.7,
    ),
    (
        &[("deserts_army", 6), ("battalion_of_guardians", 1)],
        26.3056,
        26.7,
    ),
    (
        &[("deserts_army", 6), ("battalion_of_guardians", 8)],
        25.6944,
        26.7,
    ),
    (
        &[("deserts_army", 1), ("seven_nation_army", 1)],
        25.6944,
        26.7,
    ),
    (
        &[("deserts_army", 1), ("seven_nation_army", 6)],
        25.6944,
        26.7,
    ),
    (
        &[("deserts_army", 6), ("seven_nation_army", 1)],
        25.6944,
        26.7,
    ),
    (
        &[("deserts_army", 6), ("seven_nation_army", 6)],
        25.6944,
        26.7,
    ),
    (
        &[("deserts_army", 1), ("lasting_sand_kingdom", 1)],
        26.7778,
        26.7,
    ),
    (
        &[("deserts_army", 1), ("lasting_sand_kingdom", 8)],
        26.8333,
        26.7,
    ),
    (
        &[("deserts_army", 6), ("lasting_sand_kingdom", 1)],
        26.7778,
        26.7,
    ),
    (
        &[("deserts_army", 6), ("lasting_sand_kingdom", 8)],
        26.8333,
        26.7,
    ),
    (
        &[("deserts_army", 1), ("well_trained_troops", 1)],
        27.25,
        28.0243,
    ),
    (
        &[("deserts_army", 1), ("well_trained_troops", 8)],
        76.5556,
        78.4366,
    ),
    (
        &[("deserts_army", 6), ("well_trained_troops", 1)],
        27.25,
        28.0243,
    ),
    (
        &[("deserts_army", 6), ("well_trained_troops", 8)],
        76.5556,
        78.4366,
    ),
    (
        &[("far_reaching_spears", 1), ("ancient_sand_goliath", 1)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 1), ("ancient_sand_goliath", 6)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 8), ("ancient_sand_goliath", 1)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 8), ("ancient_sand_goliath", 6)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 1), ("battalion_of_guardians", 1)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 1), ("battalion_of_guardians", 8)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 8), ("battalion_of_guardians", 1)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 8), ("battalion_of_guardians", 8)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 1), ("seven_nation_army", 1)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 1), ("seven_nation_army", 6)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 8), ("seven_nation_army", 1)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 8), ("seven_nation_army", 6)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 1), ("lasting_sand_kingdom", 1)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 1), ("lasting_sand_kingdom", 8)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 8), ("lasting_sand_kingdom", 1)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 8), ("lasting_sand_kingdom", 8)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 1), ("well_trained_troops", 1)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 1), ("well_trained_troops", 8)],
        0.9167,
        0.8806,
    ),
    (
        &[("far_reaching_spears", 8), ("well_trained_troops", 1)],
        0.9722,
        0.9528,
    ),
    (
        &[("far_reaching_spears", 8), ("well_trained_troops", 8)],
        0.9722,
        0.9528,
    ),
    (
        &[("ancient_sand_goliath", 1), ("battalion_of_guardians", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("battalion_of_guardians", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("battalion_of_guardians", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("battalion_of_guardians", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("seven_nation_army", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("seven_nation_army", 6)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("seven_nation_army", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("seven_nation_army", 6)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("lasting_sand_kingdom", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("lasting_sand_kingdom", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("lasting_sand_kingdom", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("lasting_sand_kingdom", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 1), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("ancient_sand_goliath", 6), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 1), ("seven_nation_army", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 1), ("seven_nation_army", 6)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 8), ("seven_nation_army", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 8), ("seven_nation_army", 6)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 1), ("lasting_sand_kingdom", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 1), ("lasting_sand_kingdom", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 8), ("lasting_sand_kingdom", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 8), ("lasting_sand_kingdom", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 1), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 1), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 8), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("battalion_of_guardians", 8), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 1), ("lasting_sand_kingdom", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 1), ("lasting_sand_kingdom", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 6), ("lasting_sand_kingdom", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 6), ("lasting_sand_kingdom", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 1), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 1), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 6), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("seven_nation_army", 6), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("lasting_sand_kingdom", 1), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("lasting_sand_kingdom", 1), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
    (
        &[("lasting_sand_kingdom", 8), ("well_trained_troops", 1)],
        0.8889,
        0.875,
    ),
    (
        &[("lasting_sand_kingdom", 8), ("well_trained_troops", 8)],
        0.8889,
        0.875,
    ),
];

fn made_over(mods: &Mods, cast: u64) -> Vec<Spawn> {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast,
    };
    apply(
        &crate::skill_sim::skill(SKILL).expect("skill motion").spawn,
        &tree,
    )
}

fn made(ranks: &[(&str, u32)], cast: u64) -> Vec<Spawn> {
    made_over(&parity::mods(SKILL, ranks), cast)
}

/// The wall moved back so that the dummy stands where the engine's row has it.
fn at_wall_dummy(spawns: Vec<Spawn>) -> Vec<Spawn> {
    let back = crate::skill_sim::skill(SKILL).expect("skill motion").dummy - WALL_DUMMY;
    let moved = |spawn: Spawn| match spawn.object.starts_with(ARMY) {
        true => Spawn {
            layout: (spawn.layout.iter())
                .map(|place| crate::skill_sim::Placement {
                    offset: [place.offset[0] + back, place.offset[1]],
                    ..*place
                })
                .collect(),
            ..spawn
        },
        false => spawn,
    };
    spawns.into_iter().map(moved).collect()
}

/// Damage-weighted hits a use lands, over a turn of the ring or of the wall's aim.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let mods = parity::mods(SKILL, ranks);
    let one = |cast| parity::expected(SKILL, &at_wall_dummy(made_over(&mods, cast)));
    (0..CASTS).map(one).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

fn of<'a>(spawns: &'a [Spawn], object: &str) -> &'a Spawn {
    (spawns.iter().find(|spawn| spawn.object == object)).expect("spawn")
}

#[test]
fn a_guardian_strikes_in_place_or_charges_to_half_its_range() {
    let near = made(&[], 0);
    assert_eq!(of(&near, GUARDIAN).layout[0].offset, [64., 0.]);
    assert_eq!(of(&near, STRIKE).layout[0].frame, 52);
    let far = made(&[], CASTS / 2);
    let [x, y] = of(&far, GUARDIAN).layout[0].offset;
    assert!((x - 9.).abs() < 1e-3 && y.abs() < 1e-3, "{x}, {y}");
    let strike = of(&far, STRIKE);
    assert_eq!(strike.layout[0].frame, 52 + 7);
    assert_eq!(strike.layout[0].offset, [x, y - 32.]);
}

#[test]
fn the_strike_reaches_with_the_guardians_attack_range() {
    let scale = |ranks| of(&made(ranks, 0), STRIKE).scale.expect("scale");
    assert!((scale(&[])[0] - (62. / 75. + 0.25)).abs() < 1e-5);
    let spears = scale(&[("far_reaching_spears", 2)]);
    assert!((spears[0] - (62. * 1.3 / 75. + 0.25)).abs() < 1e-5);
    let goliath = scale(&[("ancient_sand_goliath", 1)]);
    assert!((goliath[0] - (93. / 75. + 0.25)).abs() < 1e-5);
    assert!((goliath[1] - 1.875).abs() < 1e-5);
    let idle = |ranks| (made(ranks, 0).into_iter()).find(|s| s.object.ends_with(":Idle"));
    assert!(idle(&[("ancient_sand_goliath", 1)]).is_none());
    let nation = [("ancient_sand_goliath", 1), ("seven_nation_army", 1)];
    assert_eq!(idle(&nation).expect("idle").layout.len(), 2);
}

#[test]
fn deserts_army_marches_a_wall_of_every_guardian_counted_twice() {
    let wall = |ranks, cast| (made(ranks, cast).into_iter()).find(|s| s.object.starts_with(ARMY));
    let army = wall(&[("deserts_army", 1)], 0).expect("wall");
    assert_eq!(army.object, format!("{ARMY}:Right"));
    let across: Vec<f32> = army.layout.iter().map(|place| place.offset[1]).collect();
    assert_eq!(across, [-128., -96., -64., -32., 0., 32., 64., 96., 128.]);
    assert_eq!((army.life, army.tick, army.speed), (Some(180), 15., 0.75));
    let more = wall(&[("deserts_army", 1), ("seven_nation_army", 1)], 0).expect("wall");
    assert_eq!(more.layout.len(), 13);
    let quick = wall(&[("deserts_army", 1), ("well_trained_troops", 5)], 0).expect("wall");
    assert!((quick.tick - 7.5).abs() < 1e-5);
    assert!(wall(&[], 0).is_none());
}

#[test]
fn the_wall_keeps_the_unturned_mask_of_its_aims_eighth() {
    let army = |cast| {
        let made = made(&[("deserts_army", 1)], cast);
        let army = (made.into_iter()).find(|s| s.object.starts_with(ARMY));
        army.map(|army| (army.object, army.faces)).expect("wall")
    };
    assert_eq!(army(2), (format!("{ARMY}:Right"), Some(-20.)));
    assert_eq!(army(3), (format!("{ARMY}:Up_Right"), Some(-30.)));
    assert_eq!(army(9), (format!("{ARMY}:Up"), Some(-90.)));
    assert_eq!(army(33), (format!("{ARMY}:Down_Right"), Some(-330.)));
    assert_eq!(army(34), (format!("{ARMY}:Right"), Some(-340.)));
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
    let mut sets = vec![vec![]];
    for &a in &SHAPING {
        sets.extend((1..=top(a)).map(|r| vec![(a, r)]));
    }
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                sets.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &sets {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > 0.01 || (engine - want_engine).abs() > 0.01 {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
