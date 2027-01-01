use super::super::demonspawn::EXPLOSION;
use super::parity::{DUMMY, SKILL, with_mods};
use super::{BONE, CHAIN, HOMING, RAIN, cast};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

/// Rolls as a cast does: every proc at its own chance.
struct Rolled;

impl Fate for Rolled {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
}

fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    with_mods(&parity::mods(SKILL, ranks), |tree| {
        cast(tree, [DUMMY, 0.], &Rolled)
    })
}

fn hits(spawns: &[Spawn]) -> usize {
    parity::play(SKILL, spawns, 1).hits.len()
}

/// Where each bone heads: its flight's or its layout's.
fn headings(spawns: &[Spawn]) -> Vec<f32> {
    let heading = |s: &Spawn| {
        s.orbit
            .map_or_else(|| s.heading.expect("heading"), |o| o.at)
    };
    spawns.iter().map(heading).collect()
}

/// The objects a hit of `spawn` makes, each with what its own hits make.
fn tree(spawn: &Spawn) -> Vec<(String, Vec<String>)> {
    let made = spawn.procs.iter().map(|proc| &proc.spawn);
    made.map(|child| {
        let grand = child.procs.iter().map(|p| p.spawn.object.clone());
        (child.object.clone(), grand.collect())
    })
    .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("bone barrage").spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life),
            (&made.object, made.frame, made.life)
        );
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && want.turns && got.turns);
        let (want_from, got_from) = (want.drift.expect("drift"), got.drift.expect("drift"));
        assert!(near(want_from.from[0], got_from.from[0]));
        assert!(near(want_from.from[1], got_from.from[1]));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
    }
}

#[test]
fn twenty_bones_sway_out_six_frames_apart_and_all_reach_the_dummy() {
    let spawns = made(&[]);
    let frames: Vec<u32> = spawns.iter().map(|spawn| spawn.frame).collect();
    assert_eq!(frames, (0..20).map(|i| 1 + 6 * i).collect::<Vec<_>>());
    let sway = [-12., -6., 0., 6., 0., 6.];
    assert!(
        headings(&spawns)
            .iter()
            .zip(sway)
            .all(|(&got, want)| near(got, want))
    );
    assert_eq!(hits(&spawns), 20);
}

#[test]
fn skeletal_stock_adds_three_bones_a_rank() {
    assert_eq!(made(&[("skeletal_stock", 2)]).len(), 26);
}

#[test]
fn nova_of_bones_throws_every_bone_at_once_round_a_full_circle() {
    let spawns = made(&[("nova_of_bones", 1)]);
    assert!(spawns.iter().all(|spawn| spawn.frame == 1));
    let ring = (0..20).map(|i| 18. * i as f32);
    assert!(
        headings(&spawns)
            .iter()
            .zip(ring)
            .all(|(&got, want)| near(got, want))
    );
    assert!(
        spawns
            .iter()
            .all(|s| s.share.is_some_and(|x| near(x, 0.35)))
    );
}

#[test]
fn master_of_boneology_homes_every_bone_at_half_its_damage_a_rank() {
    let spawns = made(&[("master_of_boneology", 1)]);
    assert!(spawns.iter().all(|s| s.object == HOMING));
    assert!(spawns.iter().all(|s| s.share.is_some_and(|x| near(x, 0.5))));
    assert_eq!(hits(&spawns), 20);
    let swirled = made(&[("master_of_boneology", 1), ("barraging_boneswirl", 1)]);
    assert!(swirled.iter().all(|s| s.object == BONE));
}

#[test]
fn barraging_boneswirl_circles_the_player_short_of_the_dummy() {
    let spawns = made(&[("barraging_boneswirl", 1)]);
    assert_eq!(spawns.len(), 23);
    assert!(
        spawns
            .iter()
            .all(|s| s.orbit.is_some_and(|o| o.drift.is_none()))
    );
    assert_eq!(hits(&spawns), 0);
}

#[test]
fn hell_on_earth_drops_a_rain_on_the_dummy_that_breaks_into_a_bone_a_rank() {
    let spawns = made(&[("hell_on_earth", 3), ("nova_of_bones", 1)]);
    let [rain] = spawns.as_slice() else {
        panic!("{} spawns", spawns.len());
    };
    assert!(rain.object == RAIN && rain.ability);
    assert_eq!(rain.layout[0].offset, [DUMMY, 0.]);
    assert_eq!(rain.on_end.len(), 3);
    assert_eq!(hits(&spawns), 3);
}

#[test]
fn a_bone_explodes_and_chains_and_its_chain_only_explodes() {
    let spawns = made(&[("explosive_density", 1), ("bone_pong", 1)]);
    let held = vec![
        (EXPLOSION.to_string(), vec![]),
        (CHAIN.to_string(), vec![EXPLOSION.to_string()]),
    ];
    assert!(spawns.iter().all(|spawn| tree(spawn) == held));
    let chances: Vec<f32> = spawns[0].procs.iter().map(|p| p.chance).collect();
    assert!(near(chances[0], 0.03) && near(chances[1], 0.03));
    let chain = &spawns[0].procs[1].spawn;
    assert_eq!(chain.life, Some(5));
    assert!(chain.share.is_some_and(|share| near(share, 1.15)));
    let rain = made(&[("hell_on_earth", 1), ("bone_pong", 1)]);
    assert!(rain[0].procs.is_empty());
    assert_eq!(tree(&rain[0].on_end[0]), [(CHAIN.to_string(), vec![])]);
}
