//! The engine's dummy hits held to the sim's as Holy Hammer's nodes play. The engine's 0.9 is the
//! spiral's hits averaged over the dummy's distance, so the hammers replay a period of distances
//! about 160 px; the Lightforges replay every irandom offset and the mallets fly to the dummy
//! 160 px out.
use super::cast;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};

type Gap = (&'static [(&'static str, u32)], f32, f32);

const CLASS: &str = "paladin";
const SKILL: &str = "holy_hammer";
const ANVIL: &str = "anvil_smash";
const SMITE: &str = "smite";
const DOUBLE: &str = "double_forge";
const THOR: &str = "thors_revenge";
const COLOSSUS: &str = "colossus_hammer";
const SLAMMING: &str = "slamming_mallet";
const LIGHTNING: &str = "divine_lightning";
const LIGHTFORGE: &str = "returning_lightforge";
const ORBITAL: &str = "orbital_light";
const CHAINING: &str = "chaining_mallet";
const DUMMY: f32 = 160.;
/// A full turn of the spiral widens it 360° × 1.15 px / (4.75° × (1 + 12.5r %)).
const WIDEN: f32 = 1.15;
const SPEED: f32 = 4.75;
const ANVIL_STEP: f32 = 0.125;
/// Distances replayed over a period.
const SAMPLES: u32 = 88;
/// irandom(64) − 32: the Lightforge's offsets across the aim.
const ACROSS: [i32; 2] = [-32, 32];
/// The spiral's own nodes, whose hits hang on the dummy's distance, pinned below.
const SPIRAL: [&str; 4] = [ANVIL, DOUBLE, COLOSSUS, ORBITAL];
/// The nodes replacing the hammers, held to the engine's totals.
const WHOLE: [&str; 2] = [LIGHTFORGE, CHAINING];
/// The first hammer's hit list clears as it crosses the aim, so a passage by the dummy hits
/// twice: averaged over distances a use lands 1.57 where the engine's 0.9 counts one hit a
/// passage, and the spiral's nodes part from the engine's band model.
const SPIRAL_GAPS: [Gap; 9] = [
    (&[], 1.5682, 0.9),
    (&[(ANVIL, 1)], 1.1023, 0.9925),
    (&[(ANVIL, 8)], 1.6932, 1.64),
    (&[(DOUBLE, 1)], 1.6256, 0.945),
    (&[(DOUBLE, 8)], 4.2137, 3.78),
    (&[(COLOSSUS, 1)], 1.7273, 0.9936),
    (&[(COLOSSUS, 8)], 2.4091, 1.647),
    (&[(ORBITAL, 1)], 1.7159, 1.0872),
    (&[(ORBITAL, 6)], 2.8296, 2.0205),
];
/// Anvil Smash moves where the Lightforges turn, landing one offset's pass more or less, and
/// flies the mallets past the dummy sooner, so fewer of Returning Lightforge's wake in time.
const FORGED_GAPS: [Gap; 4] = [
    (&[(LIGHTFORGE, 1), (ANVIL, 2)], 7.6923, 7.7538),
    (&[(LIGHTFORGE, 1), (ANVIL, 5)], 7.8154, 7.7538),
    (&[(LIGHTFORGE, 3), (CHAINING, 1), (ANVIL, 1)], 30., 30.),
    (&[(LIGHTFORGE, 3), (CHAINING, 1), (ANVIL, 8)], 21., 30.),
];
/// The first hammer's hits on a dummy 120 px out, either side of its hit list's clearing.
const TWICE: [u32; 2] = [71, 77];

fn rank(ranks: &[(&str, u32)], node: &str) -> u32 {
    ranks
        .iter()
        .find(|&&(id, _)| id == node)
        .map_or(0, |&(_, r)| r)
}

fn made(ranks: &[(&str, u32)], forged: bool, across: f32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    cast(&tree, forged, || across)
}

fn play_at(spawns: &[Spawn], at: f32) -> Timeline {
    let fx = SkillFx {
        dummy: at,
        fan: 0.,
        skew: 0.,
        random: false,
        spawn: Vec::new(),
    };
    let hitbox = crate::hitbox::skill(SKILL).expect("holy hammer hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Damage-weighted hits `spawns` land on a dummy `at` px out, their rolls at their odds.
fn expected_at(spawns: &[Spawn], at: f32) -> f32 {
    let play = |chance: f32| {
        let rolled: Vec<Spawn> = spawns.iter().map(|s| parity::rolled(s, chance)).collect();
        parity::weighted(&play_at(&rolled, at))
    };
    match parity::odds(spawns) {
        Some(chance) => play(0.) + chance * (play(1.) - play(0.)),
        None => play(1.),
    }
}

/// The spiral's radial period with `ranks`.
fn period(ranks: &[(&str, u32)]) -> f32 {
    let speed = SPEED * (1. + ANVIL_STEP * rank(ranks, ANVIL) as f32);
    360. * WIDEN / speed
}

/// Hits of a use with Double Forge's roll come up or not: the mallets on the dummy 160 px out,
/// the Lightforges over their offsets, the hammers over a period of distances about it.
fn rolled_use(ranks: &[(&str, u32)], forged: bool) -> f32 {
    if rank(ranks, CHAINING) > 0 {
        return expected_at(&made(ranks, forged, 0.), DUMMY);
    }
    if rank(ranks, LIGHTFORGE) > 0 {
        let offsets = ACROSS[0]..=ACROSS[1];
        let count = offsets.clone().count() as f32;
        let at = |off: i32| expected_at(&made(ranks, forged, off as f32), DUMMY);
        return offsets.map(at).sum::<f32>() / count;
    }
    let spawns = made(ranks, forged, 0.);
    let period = period(ranks);
    let at = |k: u32| DUMMY - period / 2. + period * (k as f32 + 0.5) / SAMPLES as f32;
    (0..SAMPLES)
        .map(|k| expected_at(&spawns, at(k)))
        .sum::<f32>()
        / SAMPLES as f32
}

/// Damage-weighted hits a use is expected to land, Double Forge's roll at its odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let odds = match rank(ranks, DOUBLE) {
        0 => 0.,
        r => parity::cast_odds(CLASS, SKILL, &[(DOUBLE, r)]),
    };
    let missed = rolled_use(ranks, false);
    if odds == 0. {
        return missed;
    }
    missed + odds * (rolled_use(ranks, true) - missed)
}

/// The sim's hits in the engine's base: the spiral's per-hit rows over the sim's own base.
fn scaled(ranks: &[(&str, u32)]) -> f32 {
    expected(ranks) * engine(&[]) / expected(&[])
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

fn pinned(ranks: &[(&str, u32)], (sim, engine_hits): (f32, f32)) {
    let (got, engine) = (expected(ranks), engine(ranks));
    assert!(
        (got - sim).abs() < 1e-3 && (engine - engine_hits).abs() < 1e-3,
        "{ranks:?}: sim {got}, engine {engine}"
    );
}

#[test]
fn the_first_hammer_hits_twice_as_its_hit_list_clears_on_the_aim() {
    let hammer = made(&[], false, 0.);
    assert_eq!(play_at(&hammer, 120.).hits, TWICE);
    assert!(play_at(&hammer, DUMMY).hits.is_empty());
}

#[test]
fn the_spirals_nodes_hang_on_the_dummys_distance_a_known_gap() {
    for (ranks, sim, engine) in SPIRAL_GAPS {
        pinned(ranks, (sim, engine));
    }
}

#[test]
fn anvil_smash_moves_the_forged_hits_a_known_gap() {
    for (ranks, sim, engine) in FORGED_GAPS {
        pinned(ranks, (sim, engine));
    }
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [THOR, LIGHTNING]);
    let mut wrong = parity::misses_past(CLASS, SKILL, scaled, engine, 0.01, parity::GRANTED);
    let skipped = |line: &String| SPIRAL.iter().chain(&WHOLE).any(|n| line.starts_with(n));
    wrong.retain(|line| !skipped(line));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_lightforges_and_mallets_land_the_engines_totals_with_every_node() {
    let mut sets: Vec<Vec<(&str, u32)>> = Vec::new();
    for whole in WHOLE {
        sets.extend((1..=top(whole)).map(|r| vec![(whole, r)]));
        let others = [
            SMITE, DOUBLE, THOR, COLOSSUS, SLAMMING, LIGHTNING, ORBITAL, ANVIL,
        ];
        for other in others {
            for rw in [1, top(whole)] {
                sets.extend([1, top(other)].map(|ro| vec![(whole, rw), (other, ro)]));
            }
        }
    }
    for rl in 1..=top(LIGHTFORGE) {
        sets.extend((1..=top(CHAINING)).map(|rc| vec![(LIGHTFORGE, rl), (CHAINING, rc)]));
        sets.extend([1, top(DOUBLE)].map(|rd| vec![(LIGHTFORGE, rl), (CHAINING, 1), (DOUBLE, rd)]));
    }
    sets.push(vec![(LIGHTFORGE, 1), (COLOSSUS, 1), (ORBITAL, 1)]);
    sets.push(vec![
        (LIGHTFORGE, 6),
        (DOUBLE, 8),
        (ORBITAL, 6),
        (SLAMMING, 8),
    ]);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn double_forges_hammers_add_to_the_volleys_own() {
    let hits = |ranks: &[(&str, u32)], n| parity::engine_volley_hits(CLASS, SKILL, ranks, n);
    let forged = &[(DOUBLE, 5)];
    let alone = hits(forged, None) - hits(&[], None);
    let geared = hits(forged, Some(3)) - hits(&[], Some(3));
    // The engine rounds the proc's expected hammers into the volley, up to half a hammer off.
    assert!(
        (geared - alone).abs() <= 0.45,
        "alone {alone}, with gear hammers {geared}"
    );
}
