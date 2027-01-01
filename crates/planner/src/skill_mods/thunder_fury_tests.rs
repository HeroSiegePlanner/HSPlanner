use super::{ARC_NODE, BOLT, BOLT_LIFE, BOLT_SPEED, HIT_AGE, LEAPING, REACH, SKILL, apply};
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{self, Spawn};

const CLASS: &str = "amazon";
/// A made-up split, the bolt's lightning part a quarter of the hit.
const LIGHTNING: f32 = 0.25;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// The arrow of a use with `ranks`, the hit split at LIGHTNING.
fn arrow(ranks: &[(&str, u32)]) -> Spawn {
    let mods = Mods {
        elemental: LIGHTNING,
        ..parity::mods(SKILL, ranks)
    };
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let mut made = apply(&[], &tree);
    assert_eq!(made.len(), 1);
    made.remove(0)
}

/// Shares of the dummy's hits of a use with `ranks`, in the order they land.
fn shares(ranks: &[(&str, u32)]) -> Vec<f32> {
    let timeline = parity::play(SKILL, &[arrow(ranks)], 1);
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

/// How many of `shares` deal `share`.
fn dealing(shares: &[f32], share: f32) -> usize {
    shares.iter().filter(|s| near(**s, share)).count()
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

fn bolt(ranks: &[(&str, u32)]) -> Spawn {
    let arrow = arrow(ranks);
    let bolt = arrow
        .procs
        .iter()
        .map(|p| &p.spawn)
        .find(|s| s.object == BOLT);
    bolt.expect("the arrow's bolt").clone()
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &skill_sim::skill(SKILL).expect("thunder fury").spawn;
    let made = arrow(&[]);
    assert_eq!(data.len(), 1);
    let data = &data[0];
    assert_eq!(
        (&data.object, data.frame, data.life, data.active_from),
        (&made.object, made.frame, made.life, made.active_from)
    );
    assert!(data.ends_on_contact && made.ends_on_contact);
}

#[test]
fn the_arrow_deals_the_physical_part_and_its_bolt_the_lightning_part_once() {
    let got = shares(&[]);
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        near(got[0], 1. - LIGHTNING) && near(got[1], LIGHTNING),
        "{got:?}"
    );
}

#[test]
fn arc_lightning_lets_two_bolts_and_one_a_rank_out_of_each_carrier_the_arrows_dealing_nothing() {
    for rank in 1..=top(ARC_NODE) {
        let arcs = 2 + rank as usize;
        let got = shares(&[(ARC_NODE, rank)]);
        let (lightning, nothing) = (dealing(&got, LIGHTNING), dealing(&got, 0.));
        assert_eq!((lightning, nothing), (1 + arcs, arcs), "r{rank}: {got:?}");
    }
}

#[test]
fn leaping_thunder_chains_off_the_bolt_and_each_of_its_arcs() {
    assert_eq!(dealing(&shares(&[(LEAPING, 1)]), LIGHTNING), 2);
    for rank in 1..=top(ARC_NODE) {
        let arcs = 2 + rank as usize;
        let got = shares(&[(ARC_NODE, rank), (LEAPING, top(LEAPING))]);
        assert_eq!(dealing(&got, LIGHTNING), 2 * (1 + arcs), "r{rank}: {got:?}");
    }
}

#[test]
fn the_bolt_flies_faster_with_thunders_reach_and_fades_once_it_lets_arcs_out() {
    for rank in 0..=top(REACH) {
        let ranks: Vec<_> = [(REACH, rank)].into_iter().filter(|r| r.1 > 0).collect();
        let speed = bolt(&ranks).orbit.and_then(|o| o.breakout).map(|b| b.speed);
        let want = BOLT_SPEED * (1. + 0.15 * rank as f32);
        assert!(speed.is_some_and(|s| near(s, want)), "r{rank}: {speed:?}");
    }
    assert_eq!(bolt(&[]).life, Some(BOLT_LIFE));
    assert_eq!(bolt(&[(ARC_NODE, 1)]).life, Some(HIT_AGE));
}
