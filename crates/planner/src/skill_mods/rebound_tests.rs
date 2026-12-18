use super::{
    BOUNCES, CHAIN, CLASS, ELECTRO, JUMPING, KICKBACK, MULTI_NODE, ORBITAL_NODE, REBOMB, SKILL,
    SPEARS, SPLITTING, apply, lightning, weighed,
};
use crate::skill_mods::astropes_gift::BOLT;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The arrow of a use with `ranks`; `weighs` lays its rolls out at their odds.
fn arrow(ranks: &[(&str, u32)], weighs: bool) -> Spawn {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let mut made = if weighs {
        weighed(&tree)
    } else {
        apply(&[], &tree)
    };
    assert_eq!(made.len(), 1);
    made.remove(0)
}

/// Shares of the dummy's hits of a use with `ranks`, every roll landing, in the order they land.
fn shares(ranks: &[(&str, u32)]) -> Vec<f32> {
    let sure = parity::rolled(&arrow(ranks, false), 1.);
    let timeline = parity::play(SKILL, &[sure], 1);
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// What a hit of `spawn` can make, by object.
fn made_by(spawn: &Spawn) -> Vec<&str> {
    let made = spawn.procs.iter().map(|p| p.spawn.object.as_str());
    made.collect()
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &skill_sim::skill(SKILL).expect("rebound").spawn;
    let made = arrow(&[], false);
    assert_eq!(data.len(), 1);
    let data = &data[0];
    assert_eq!(
        (&data.object, data.frame, data.life, data.active_from),
        (&made.object, made.frame, made.life, made.active_from)
    );
    assert!(data.ends_on_contact && made.ends_on_contact);
    let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
    let (want, got) = (want.breakout.expect("out"), got.breakout.expect("out"));
    assert_eq!(want.at, got.at);
    assert!(near(want.speed, got.speed));
}

#[test]
fn the_chain_hits_the_dummy_every_3_frames_of_its_bounces() {
    let (e, p) = (lightning(), 1. - lightning());
    assert!(near(p + 2. * e, 1.89), "{p} + 2 × {e}");
    for rank in 0..=top(JUMPING) {
        let n = (BOUNCES + rank) as usize;
        let mut want = vec![p];
        want.extend(vec![e; 1 + (n + 1) / 3]);
        let ranks: Vec<_> = (rank > 0).then_some((JUMPING, rank)).into_iter().collect();
        let got = shares(&ranks);
        assert_eq!(got.len(), want.len(), "rank {rank}: {got:?}");
        assert!(want.iter().zip(&got).all(|(w, g)| near(*w, *g)), "{got:?}");
    }
}

#[test]
fn rebomb_grows_each_take_and_explodes_with_the_last_damage() {
    let (e, p, a) = (lightning(), 1. - lightning(), 0.24_f32);
    let grown = |takes: i32| e * (1. + a).powi(takes);
    let want = [p, grown(1), grown(4), grown(5), grown(5)];
    let got = shares(&[(REBOMB, 3), (JUMPING, 3)]);
    assert_eq!(got.len(), want.len(), "{got:?}");
    assert!(want.iter().zip(&got).all(|(w, g)| near(*w, *g)), "{got:?}");
}

#[test]
fn the_orbital_circles_the_player_out_of_the_dummys_reach() {
    for rank in 1..=top(ORBITAL_NODE) {
        let got = shares(&[(ORBITAL_NODE, rank), (REBOMB, 3), (KICKBACK, 3)]);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(near(got[0], 1. - lightning()));
    }
}

#[test]
fn every_spear_of_a_fan_hits_once_at_its_own_share() {
    let e = lightning();
    let hits = 1 + (BOUNCES as usize + 1) / 3;
    for rank in 1..=top(MULTI_NODE) {
        let spear = e * (1. - 0.07 * rank as f32);
        let got = shares(&[(MULTI_NODE, rank)]);
        let spears = got.iter().filter(|share| near(**share, spear)).count();
        assert_eq!(got.len(), 1 + hits + hits * rank as usize, "{got:?}");
        assert_eq!(spears, hits * rank as usize, "{got:?}");
    }
}

#[test]
fn kickback_leaves_a_still_spear_on_the_enemy() {
    let made = arrow(&[(KICKBACK, 2)], false);
    let kick = &made.procs[0].spawn.on_end[0];
    let out = kick.orbit.and_then(|orbit| orbit.breakout);
    assert!(out.is_none_or(|out| out.speed == 0.));
    let got = shares(&[(KICKBACK, 2)]);
    assert!(
        near(*got.last().expect("a kick"), lightning() * 1.8),
        "{got:?}"
    );
}

#[test]
fn the_split_and_the_bolt_hold_all_but_their_own_effect() {
    let made = arrow(&[(SPLITTING, 1), (ELECTRO, 1), (MULTI_NODE, 1)], false);
    assert_eq!(made_by(&made)[1..], [CHAIN, BOLT]);
    let chain = &made.procs[0].spawn;
    assert_eq!(made_by(chain), [SPEARS, CHAIN, BOLT]);
    assert_eq!(made_by(&chain.procs[1].spawn), [SPEARS, BOLT]);
    assert_eq!(made_by(&chain.procs[2].spawn), [CHAIN]);
}

#[test]
fn every_roll_laid_out_stays_drawable() {
    let nodes = [JUMPING, SPLITTING, MULTI_NODE, ELECTRO, REBOMB, KICKBACK];
    let all: Vec<(&str, u32)> = nodes.into_iter().map(|node| (node, top(node))).collect();
    let weighted = parity::weighted_apart(SKILL, &[arrow(&all, true)]);
    assert!(weighted > 1.89, "{weighted}");
}
