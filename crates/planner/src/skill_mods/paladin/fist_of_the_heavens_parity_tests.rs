//! The engine's dummy hits held to the sim's as Fist of the Heavens' nodes play: the fist landing
//! beside the dummy, Heaven's Wrath's way back, Divine Explosion's blast, Blessed One's nova,
//! Immaculate Warrior's strike, Forceful Salvation's flight and Tiring Combat's orbits.
use super::cast;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_orbit::Orbit;
use crate::skill_sim::Spawn;

type Gap = (&'static [(&'static str, u32)], f32, f32);

const CLASS: &str = "paladin";
const SKILL: &str = "fist_of_the_heavens";
const FAITH: &str = "one_with_the_faith";
const WRATH: &str = "heavens_wrath";
const CRUSADER: &str = "crusader_of_heavens";
const BLESSED: &str = "blessed_one";
const EXPLOSION: &str = "divine_explosion";
const FORCEFUL: &str = "forceful_salvation";
const WARRIOR: &str = "immaculate_warrior";
const TIRING: &str = "tiring_combat";
/// Crusader of Heavens runs the use's loop again 3r % of the time; the engine keeps it in damage.
const AGAIN: f32 = 0.03;
/// Heaven's Wrath's bolts come back 5r % stronger.
const RETURN_STEP: f32 = 0.05;
/// The nodes whose hits part from the engine's layout, pinned below.
const APART: [&str; 4] = [FAITH, WRATH, FORCEFUL, TIRING];
/// The nodes that replace the landing fan, held to the engine's totals.
const WHOLE: [&str; 3] = [BLESSED, WARRIOR, CRUSADER];
/// The fist lands 30 px above the dummy and its fan flies on along the aim, away from it; the
/// engine's main layout, the player above the dummy, flies all 3 bolts through it.
const LANDED: (f32, f32) = (0., 3.);
/// One with the Faith's 5 to 15 bolts beside the dummy; the main layout keeps 3.
const FAN: [f32; 6] = [0., 1., 1., 2., 2., 3.];
/// Heaven's Wrath brings one bolt back through the dummy beside it, all 3 in the main layout.
const RETURNS: (f32, f32) = (1., 3.);
/// Forceful Salvation's fist releases its fan by the dummy on its way out and on its way home,
/// once in the main layout, and Heaven's Wrath with One with the Faith keep the layout apart.
const GAPS: [Gap; 10] = [
    (&[(FORCEFUL, 1)], 2., 1.),
    (&[(FORCEFUL, 6)], 2., 1.),
    (&[(FAITH, 1), (FORCEFUL, 1)], 4., 1.),
    (&[(FAITH, 6), (FORCEFUL, 1)], 7., 1.),
    (&[(WRATH, 8), (FORCEFUL, 1)], 4.8, 5.2),
    (&[(BLESSED, 8), (FORCEFUL, 1)], 4.8, 1.),
    (&[(EXPLOSION, 6), (FORCEFUL, 1)], 20., 10.),
    (&[(FORCEFUL, 1), (CRUSADER, 8)], 2.48, 1.24),
    (&[(FAITH, 1), (WRATH, 1)], 3.15, 8.15),
    (&[(FAITH, 6), (WRATH, 8)], 17., 9.2),
];
/// Tiring Combat's orbits and bolt rings averaged over the dummy's direction, their angles being
/// absolute: about 0.24 hits an orbit 0.4 big and one bolt of a ring made at the orbit, where the
/// engine's orb.py has 0.36 an orbit with a 26 px mask and the whole ring made on the dummy.
const ROUND: [(f32, f32); 6] = [
    (0.5133, 0.8928),
    (0.8583, 1.728),
    (1.2844, 2.9952),
    (1.8556, 4.7972),
    (2.65, 7.378),
    (3.3167, 7.378),
];
/// Turns of the whole use round the player, 5° apart, for the dummy's direction.
const TURNS: u32 = 72;
/// The landing's hit with Blessed One and the warrior's strike, frames into the use.
const NOVA_AT: u32 = 43;
const STRIKE_AT: u32 = 25;

fn made(ranks: &[(&str, u32)], again: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, again)
}

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    ranks
        .iter()
        .find(|&&(id, _)| id == node)
        .map_or(0, |&(_, r)| r)
}

/// Damage-weighted hits a use is expected to land, Crusader of Heavens' second loop at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let again = AGAIN * rank(ranks, CRUSADER) as f32;
    let play = |twice| parity::expected(SKILL, &made(ranks, twice));
    (1. - again) * play(false) + again * play(true)
}

/// The engine's hits with Crusader of Heavens' damage folded in.
fn engine(ranks: &[(&str, u32)]) -> f32 {
    let again = AGAIN * rank(ranks, CRUSADER) as f32;
    parity::engine_hits(CLASS, SKILL, ranks) * (1. + again)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// `spawn` turned `by` degrees round the player: its absolute headings and orbit angles.
fn turned(spawn: &Spawn, by: f32) -> Spawn {
    let proc = |proc: &Proc| Proc {
        spawn: turned(&proc.spawn, by),
        ..proc.clone()
    };
    Spawn {
        heading: spawn.heading.map(|heading| heading + by),
        orbit: spawn.orbit.map(|orbit| Orbit {
            at: orbit.at + by,
            ..orbit
        }),
        on_end: spawn.on_end.iter().map(|end| turned(end, by)).collect(),
        procs: spawn.procs.iter().map(proc).collect(),
        ..spawn.clone()
    }
}

/// Hits a use is expected to land on a dummy in any direction.
fn round_about(ranks: &[(&str, u32)]) -> f32 {
    let made = made(ranks, false);
    let at = |turn: u32| {
        let by = 360. * turn as f32 / TURNS as f32;
        let spawns: Vec<Spawn> = made.iter().map(|spawn| turned(spawn, by)).collect();
        parity::expected(SKILL, &spawns)
    };
    (0..TURNS).map(at).sum::<f32>() / TURNS as f32
}

fn pinned(ranks: &[(&str, u32)], got: f32, (sim, engine_hits): (f32, f32)) {
    let engine = engine(ranks);
    assert!(
        (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
        "{ranks:?}: sim {got}, engine {engine}"
    );
}

#[test]
fn the_nova_lands_with_the_fist_and_the_warrior_strikes_once() {
    let hits = |ranks: &[(&str, u32)]| parity::play(SKILL, &made(ranks, false), 1).hits;
    assert_eq!(hits(&[(BLESSED, 1)]), [NOVA_AT]);
    assert_eq!(hits(&[(WARRIOR, 1)]), [STRIKE_AT]);
}

#[test]
fn the_fist_lands_beside_the_dummy_a_known_gap() {
    pinned(&[], expected(&[]), LANDED);
    for (rank, &fan) in (1..).zip(&FAN) {
        pinned(
            &[(FAITH, rank)],
            expected(&[(FAITH, rank)]),
            (fan, LANDED.1),
        );
    }
    for rank in 1..=top(WRATH) {
        let back = 1. + RETURN_STEP * rank as f32;
        let pin = (RETURNS.0 * back, LANDED.1 + RETURNS.1 * back);
        pinned(&[(WRATH, rank)], expected(&[(WRATH, rank)]), pin);
    }
    for (ranks, sim, engine) in GAPS {
        pinned(ranks, expected(ranks), (sim, engine));
    }
}

#[test]
fn tiring_combats_orbits_miss_more_than_the_engine_holds_a_known_gap() {
    for (rank, &pin) in (1..).zip(&ROUND) {
        let ranks = [(TIRING, rank)];
        pinned(&ranks, round_about(&ranks), pin);
    }
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [WRATH, EXPLOSION, TIRING]);
    let mut wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let skipped = |line: &String| APART.iter().chain(&WHOLE).any(|n| line.starts_with(n));
    wrong.retain(|line| !skipped(line));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_nova_and_the_warrior_land_the_engines_totals_with_every_landing_node() {
    let mut sets: Vec<Vec<(&str, u32)>> = Vec::new();
    for node in [BLESSED, WARRIOR] {
        sets.extend((1..=top(node)).map(|rank| vec![(node, rank)]));
    }
    let pairs = [
        (FAITH, BLESSED),
        (FAITH, WARRIOR),
        (WRATH, BLESSED),
        (WRATH, WARRIOR),
        (BLESSED, EXPLOSION),
        (BLESSED, WARRIOR),
        (BLESSED, CRUSADER),
        (EXPLOSION, WARRIOR),
        (FORCEFUL, WARRIOR),
        (WARRIOR, CRUSADER),
    ];
    for (a, b) in pairs {
        for ra in [1, top(a)] {
            sets.extend([1, top(b)].map(|rb| vec![(a, ra), (b, rb)]));
        }
    }
    sets.push(vec![(FAITH, 6), (BLESSED, 8), (EXPLOSION, 6)]);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn divine_explosions_blast_grows_with_the_fan_over_every_landing() {
    let mut over: Vec<Vec<(&str, u32)>> = (0..=top(FAITH)).map(|r| vec![(FAITH, r)]).collect();
    over.push(vec![(WRATH, top(WRATH))]);
    over.push(vec![(CRUSADER, top(CRUSADER))]);
    over.push(vec![(FAITH, top(FAITH)), (WRATH, top(WRATH))]);
    let mut wrong = Vec::new();
    for landing in &over {
        for rank in 1..=top(EXPLOSION) {
            let ranks: Vec<_> = landing.iter().copied().chain([(EXPLOSION, rank)]).collect();
            let sim = expected(&ranks) - expected(landing);
            let engine = engine(&ranks) - engine(landing);
            if (sim - engine).abs() >= 0.01 {
                wrong.push(format!("{ranks:?}: sim {sim:.4}, engine {engine:.4}"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
