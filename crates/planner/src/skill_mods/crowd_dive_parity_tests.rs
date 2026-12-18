//! The engine's dummy hits held to the game's as Crowd Dive's nodes play: Uppercuts' rolls at
//! their odds and Flying Fists' fists at every irandom outcome, those whose flight passes the
//! dummy's edge replayed at 24 image angles.
use super::{FIST, FIST_SPEED, SPREAD, Throw, fist, throws};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{DUMMY_RADIUS, Spawn};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub(super) const CLASS: &str = "bard";
pub(super) const SKILL: &str = "crowd_dive";
/// Image angles replayed for a fist on the dummy's edge, 15° apart: irandom(360) has 361.
const FACES: u32 = 24;
/// Ages a fist can hit at: from its activation through its destroyTimer.
const ACTIVE: u32 = 2;
const LAST_AGE: u32 = 47;
/// px a disk pixel nearest a fist may lie short of the dummy's 12 px circle.
const GRID: f32 = 2.;

static KNOWN: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(Default::default);

/// Where a fist starts and heads, and its odds.
type Outcome = ([f32; 2], f32, f32);

pub(super) fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    super::apply(
        &crate::skill_sim::skill(SKILL).expect("skill motion").spawn,
        &tree,
    )
}

/// Damage-weighted hits of a use: the landing with Uppercuts' rolls at their odds, and the fists
/// over every throw's irandoms.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (fists, rest): (Vec<Spawn>, Vec<Spawn>) = made(ranks)
        .into_iter()
        .partition(|spawn| spawn.object == FIST);
    let thrown = if fists.is_empty() {
        0.
    } else {
        fist_hits(&rest[0])
    };
    parity::expected(SKILL, &rest) + thrown
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Mean fists hitting the dummy in a use charged by `mover`.
pub(super) fn fist_hits(mover: &Spawn) -> f32 {
    let key = format!("{} {:?}", mover.speed, mover.life);
    let mut known = KNOWN
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *known
        .entry(key)
        .or_insert_with(|| thrown_hits(&throws(mover)))
}

/// Every fist at its odds: those that surely hit or miss by their closest pass, the rest replayed.
fn thrown_hits(throws: &[Throw]) -> f32 {
    let (sure, reach) = bounds();
    let mut sure_hits = 0.;
    let mut edge = Vec::new();
    for ((start, heading, odds), _) in outcomes(throws).into_iter().zip(0..) {
        let Some((first, last)) = ages(start, heading, reach) else {
            continue;
        };
        let closest = (first..=last)
            .map(|age| from_dummy(along(start, heading, age)))
            .fold(f32::INFINITY, f32::min);
        if closest < sure {
            sure_hits += odds;
        } else {
            let from = along(start, heading, first - ACTIVE);
            edge.push((from, heading, last - first, odds));
        }
    }
    let replayed: f32 = (0..FACES)
        .map(|n| faced(&edge, 360. * n as f32 / FACES as f32))
        .sum();
    sure_hits + replayed / FACES as f32
}

/// The fists of the edge, turned `faces`°, each moved on to where it nears the dummy, replayed
/// together.
fn faced(edge: &[([f32; 2], f32, u32, f32)], faces: f32) -> f32 {
    let spawns: Vec<Spawn> = edge
        .iter()
        .map(|&(start, heading, ages, odds)| {
            let mut made = fist(&at(start), 0., heading, faces);
            made.layout[0].offset = start;
            Spawn {
                life: Some(ACTIVE + ages + 1),
                share: Some(odds),
                ..made
            }
        })
        .collect();
    parity::weighted(&parity::play(SKILL, &spawns, 1))
}

/// A throw from `at` on the use's first frame.
fn at(at: [f32; 2]) -> Throw {
    Throw {
        frame: 0,
        at,
        sweep: 0.,
    }
}

/// Where each throw's fists start and fly, at their odds: the first fistDir off the aim, the
/// second irandom(60) - 30° off it, each flying irandom(60) - 30° off the aim.
fn outcomes(throws: &[Throw]) -> Vec<Outcome> {
    let spread = (2. * SPREAD) as i32;
    let odds = 1. / (spread + 1) as f32;
    let offsets = || (0..=spread).map(|k| (k as f32 - SPREAD, odds));
    let mut outcomes: HashMap<([u32; 2], u32, u32), f32> = HashMap::new();
    let mut add = |throw: &Throw, behind: f32, chance: f32| {
        let start = fist(throw, behind, 0., 0.).layout[0].offset;
        for (heading, flight) in offsets() {
            let key = (start.map(f32::to_bits), heading.to_bits(), 0);
            *outcomes.entry(key).or_default() += chance * flight;
        }
    };
    for throw in throws {
        add(throw, throw.sweep, 1.);
        for (off, chance) in offsets() {
            add(throw, throw.sweep + off, chance);
        }
    }
    let outcome = |((start, heading, _), odds): (([u32; 2], u32, u32), f32)| {
        (start.map(f32::from_bits), f32::from_bits(heading), odds)
    };
    outcomes.into_iter().map(outcome).collect()
}

/// Where a fist from `start` heading `heading`° is `age` frames on.
fn along(start: [f32; 2], heading: f32, age: u32) -> [f32; 2] {
    let (sin, cos) = heading.to_radians().sin_cos();
    let gone = FIST_SPEED * age as f32;
    [start[0] + cos * gone, start[1] - sin * gone]
}

fn from_dummy(at: [f32; 2]) -> f32 {
    let dummy = crate::skill_sim::skill(SKILL).expect("skill motion").dummy;
    (dummy - at[0]).hypot(at[1])
}

/// The first and last ages it can hit at, within `reach` of the dummy.
fn ages(start: [f32; 2], heading: f32, reach: f32) -> Option<(u32, u32)> {
    let near: Vec<u32> = (ACTIVE..=LAST_AGE)
        .filter(|&age| from_dummy(along(start, heading, age)) <= reach)
        .collect();
    Some((*near.first()?, *near.last()?))
}

/// Distances from the dummy within which a fist surely hits it whatever its turn, and past which
/// the sim never looks: its mask's solid disk round the origin, and its reach.
fn bounds() -> (f32, f32) {
    let objects = &crate::hitbox::skill(SKILL).expect("hitboxes").objects;
    let object = objects.iter().find(|o| o.name == FIST).expect(FIST);
    let mask = crate::hitbox::mask(object.mask.as_deref().expect("a mask")).expect("mask rows");
    let on = |x: i32, y: i32| {
        let runs = usize::try_from(y).ok().and_then(|y| mask.rows.get(y));
        runs.is_some_and(|runs| {
            runs.chunks(2)
                .any(|run| i32::from(run[0]) <= x && x < i32::from(run[1]))
        })
    };
    let [ox, oy] = object.origin;
    let gap = |o: f32, p: i32| o - o.clamp(p as f32, p as f32 + 1.);
    let inner = (-2..64)
        .flat_map(|y| (-2..64).map(move |x| (x, y)))
        .filter(|&(x, y)| !on(x, y))
        .map(|(x, y)| gap(ox, x).hypot(gap(oy, y)))
        .fold(f32::INFINITY, f32::min);
    let radius = DUMMY_RADIUS as f32;
    (inner + radius - GRID, object.reach + radius + 1.)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
