//! The engine's dummy hits held to the sim's as Fast Slices' nodes play, every roll laid out at its
//! odds (flash_freeze::Odds). The engine's base is a mean over the combo's three uses, so each set
//! is replayed over one cycle with the dummy 160 px out on the aim.
use super::{CASTS, RING, SLASH, used};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

const CLASS: &str = "demon_slayer";
const SKILL: &str = "fast_slices";
const STRIKE: &str = "Projectile_Player_obj";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 7] = [
    "wide_slice",
    "demons_heart",
    "ferocious_slice",
    "flaming_blades",
    "detonation_slice",
    "shadow_daggers",
    "high_strike",
];

fn made(ranks: &[(&str, u32)], cast: u64) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast,
    };
    used(&tree, &mut Odds)
}

/// Damage-weighted hits a use lands, over one cycle of the combo.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let one = |cast| parity::weighted(&parity::play(SKILL, &made(ranks, cast), 1));
    (0..CASTS).map(one).sum::<f32>() / CASTS as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Where and when each `object` of a use is made.
fn placed(spawns: &[Spawn], object: &str) -> Vec<(u32, [f32; 2])> {
    let of = spawns.iter().filter(|spawn| spawn.object == object);
    let place = |spawn: &Spawn| {
        spawn
            .layout
            .iter()
            .map(|p| (p.frame, p.offset))
            .collect::<Vec<_>>()
    };
    of.flat_map(place).collect()
}

#[test]
fn the_combo_charges_twice_then_leaps_and_swings_where_each_ends() {
    assert_eq!(placed(&made(&[], 0), STRIKE), [(5, [68., 0.])]);
    let second = made(&[], 1);
    assert_eq!(placed(&second, STRIKE), [(5, [136., 0.])]);
    assert_eq!(placed(&second, SLASH), [(4, [200., 0.]), (4, [200., 0.])]);
    let faces: Vec<_> = (second.iter().filter(|s| s.object == SLASH))
        .map(|s| s.faces)
        .collect();
    assert_eq!(faces, [Some(20.), Some(-20.)]);
    let leap = made(&[], 2);
    assert_eq!(placed(&leap, RING), [(21, [248., 0.])]);
    assert_eq!(placed(&leap, STRIKE), [(22, [200., 0.])]);
    assert_eq!(placed(&made(&[], 3), STRIKE), placed(&made(&[], 0), STRIKE));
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
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
