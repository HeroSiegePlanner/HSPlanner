//! The engine's dummy hits held to the sim's as Summon Damned Legion's nodes play: one legion's
//! strike, Profane Zeal's second strike with its own Vile Shock roll, Vile Shock's shocks, Damned
//! Sharpshooter's bolt and its explosion and the Abomination's blast once in 180 / 69 strikes;
//! Crimson Aura's pulse, which follows the legion's life, not its strikes, is left out.
use super::{AURA, BLAST, BOLT, Rolls, SHOCK, STRIKE, rolled};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "necromancer";
const SKILL: &str = "summon_damned_legion";
const PROFANE_ZEAL: &str = "profane_zeal";
const VILE_SHOCK: &str = "vile_shock";
const SHARPSHOOTER: &str = "damned_sharpshooter";
const ABOMINATION: &str = "abombination";
const CRIMSON_AURA: &str = "crimson_aura";
/// burstShotChance and vileShockChance a rank.
const BURST_PER_RANK: f32 = 0.04;
const SHOCK_PER_RANK: f32 = 0.03;
/// The abomination lives 180 frames and strikes every 69, so one strike in 180 / 69 is its last.
const LAST: f32 = 69. / 180.;
/// The nodes that change what a strike lands.
const SHAPING: [&str; 4] = [PROFANE_ZEAL, VILE_SHOCK, SHARPSHOOTER, ABOMINATION];

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    ranks.iter().find(|(id, _)| *id == node).map_or(0, |r| r.1)
}

/// A node's highest rank with the ranks gear can grant past it.
fn top(node: &str) -> u32 {
    let nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .filter(|n| n.id == node)
        .map(|n| n.max_rank + parity::GRANTED)
        .sum()
}

fn made(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        rolled(spawns, tree, rolls)
    })
}

fn sure(ranks: &[(&str, u32)], rolls: Rolls) -> f32 {
    parity::weighted(&parity::play(SKILL, &made(ranks, rolls), 1))
}

/// Damage-weighted hits a strike is expected to land, each of its four rolls at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let burst = BURST_PER_RANK * rank(ranks, PROFANE_ZEAL) as f32;
    let shock = SHOCK_PER_RANK * rank(ranks, VILE_SHOCK) as f32;
    let last = if rank(ranks, ABOMINATION) > 0 {
        LAST
    } else {
        0.
    };
    let odds = [burst, shock, shock, last];
    let at = |set: usize| {
        let came = |i: usize| set & (1 << i) != 0;
        let chance: f32 = (0..odds.len())
            .map(|i| if came(i) { odds[i] } else { 1. - odds[i] })
            .product();
        let rolls = Rolls {
            burst: came(0),
            shock: came(1),
            second_shock: came(2),
            last: came(3),
        };
        if chance > 0. {
            chance * sure(ranks, rolls)
        } else {
            0.
        }
    };
    (0..1 << odds.len()).map(at).sum()
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

const BURST: Rolls = Rolls {
    burst: true,
    shock: false,
    second_shock: false,
    last: false,
};
const SHOCKS: Rolls = Rolls {
    burst: true,
    shock: true,
    second_shock: true,
    last: false,
};
const LAST_STRIKE: Rolls = Rolls {
    burst: false,
    shock: false,
    second_shock: false,
    last: true,
};

#[test]
fn a_legion_strikes_the_dummy_once() {
    let once = sure(&[], Rolls::default());
    assert!(near(once, 1.), "{once}");
    assert!(near(engine(&[]), 1.), "engine {}", engine(&[]));
}

#[test]
fn profane_zeals_burst_strikes_again_16_px_further() {
    let made = made(&[(PROFANE_ZEAL, 1)], BURST);
    let strikes = made.iter().filter(|s| s.object == STRIKE);
    let at: Vec<[f32; 2]> = strikes.map(|s| s.layout[0].offset).collect();
    let apart = [at[0][0] - at[1][0], at[0][1] - at[1][1]];
    assert!(
        at.len() == 2 && near(apart[0], 16.) && near(apart[1], 0.),
        "{at:?}"
    );
    assert!(near(sure(&[(PROFANE_ZEAL, 1)], BURST), 2.));
}

#[test]
fn the_first_two_of_vile_shocks_six_shocks_reach_the_dummy() {
    let shocked = Rolls {
        burst: false,
        ..SHOCKS
    };
    let made = made(&[(VILE_SHOCK, 5)], shocked);
    let shocks = made.iter().filter(|s| s.object == SHOCK);
    assert!(shocks.clone().count() == 1 && shocks.clone().all(|s| s.layout.len() == 6));
    // The strike and two shocks of 1 + 0.35 × 5.
    assert!(near(sure(&[(VILE_SHOCK, 5)], shocked), 6.5));
}

#[test]
fn each_burst_strike_rolls_its_own_vile_shock() {
    let ranks = [(PROFANE_ZEAL, 1), (VILE_SHOCK, 1)];
    let made = made(&ranks, SHOCKS);
    assert_eq!(made.iter().filter(|s| s.object == SHOCK).count(), 2);
    assert!(near(sure(&ranks, SHOCKS), 2. + 4. * 1.35));
}

#[test]
fn the_sharpshooters_bolt_and_its_explosion_land_in_place_of_the_strike() {
    let made = made(&[(SHARPSHOOTER, 1)], Rolls::default());
    assert!(made.iter().all(|s| s.object != STRIKE));
    assert_eq!(made.iter().filter(|s| s.object == BOLT).count(), 1);
    assert!(near(sure(&[(SHARPSHOOTER, 1)], Rolls::default()), 2.));
}

#[test]
fn the_abominations_blast_lands_once_in_180_over_69_strikes() {
    let made = made(&[(ABOMINATION, 3)], LAST_STRIKE);
    let blast = made.iter().find(|s| s.object == BLAST).expect("a blast");
    assert!(
        blast
            .scale
            .is_some_and(|[x, y]| near(x, 2. * 1.99) && x == y)
    );
    assert!(near(sure(&[(ABOMINATION, 1)], LAST_STRIKE), 2.));
    assert!(near(expected(&[(ABOMINATION, 1)]), 1. + LAST));
}

#[test]
fn crimson_auras_pulse_follows_the_legions_life_not_its_strikes() {
    let made = made(&[(CRIMSON_AURA, 5)], Rolls::default());
    let aura = made.iter().find(|s| s.object == AURA).expect("an aura");
    assert_eq!(aura.share, Some(0.));
    assert!(near(sure(&[(CRIMSON_AURA, 5)], Rolls::default()), 1.));
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_strike() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn every_set_of_three_shaping_nodes_follows_the_sim() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
