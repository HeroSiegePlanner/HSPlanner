//! The engine's dummy hits held to the game's as Blizzard's nodes play: every flake's irandom spot
//! round where its controller is enumerated at its odds, the flake's explosion and Frost Flurries'
//! nova replayed where they may reach the dummy, Winter Echoes' second blizzard and Crackling Ice
//! at their odds. Frostbite stays out: the engine deals it as its ailment, not as hits.
use super::{CRACKLING, Cast, Drop, FULL_TURN, SKILL};
use crate::skill_mods::{Tree, parity_tests as parity};
use crate::skill_sim::{Placement, Spawn};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub(super) const CLASS: &str = "jotunn";
/// Spots replayed in one use, to keep each timeline small.
const BATCH: usize = 2048;
/// px inside an object's reach where a solid round mask surely meets the dummy's 12 px disk.
const SURE_MARGIN: f32 = 3.;

/// The nodes that move the flakes' hits: their count, radius, controller, novas and growth.
const GEOMETRY: [&str; 8] = [
    "eternal_winter",
    "frost_domain",
    "tracking_snowinds",
    "winter_echoes",
    "snowstorm_maelstrom",
    "frost_flurries",
    "frigid_eruption",
    "snowmageddon",
];

/// Learned ranks, the sim's hits and the engine's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
/// Three or more nodes that move the flakes together: the engine adds up the pairs' rows (known
/// gap). Snowmageddon's growth plays with the flake count and the radius at once, so it is off the
/// most with two of them.
const GAPS: [Gap; 3] = [
    (
        &[
            ("eternal_winter", 5),
            ("tracking_snowinds", 5),
            ("winter_echoes", 5),
        ],
        21.4904,
        21.1112,
    ),
    (
        &[
            ("eternal_winter", 5),
            ("frost_domain", 5),
            ("snowmageddon", 3),
        ],
        27.2628,
        23.4467,
    ),
    (
        &[
            ("frigid_eruption", 3),
            ("frost_flurries", 3),
            ("snowmageddon", 3),
        ],
        9.7331,
        8.973,
    ),
];

static KNOWN: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(Default::default);

/// `f` of the cast with `ranks`.
pub(super) fn with_cast<T>(ranks: &[(&str, u32)], f: impl FnOnce(&Cast) -> T) -> T {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("blizzard").spawn[0];
    f(&Cast::new(base, &tree))
}

/// Damage-weighted hits a cast is expected to land: each controller at its odds, each flake's
/// spot and Crackling Ice roll at theirs.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    with_cast(ranks, |cast| {
        let odds = [1., cast.echo_odds()];
        let starts = cast.starts(2);
        let one = |(start, odds): ([f32; 2], f32)| {
            if odds > 0. {
                odds * controller(cast, start)
            } else {
                0.
            }
        };
        starts.into_iter().zip(odds).map(one).sum()
    })
}

/// Damage-weighted hits of the controller starting at `start`.
fn controller(cast: &Cast, start: [f32; 2]) -> f32 {
    let drops = cast.drops(start);
    let share = cast
        .crackle()
        .map_or(1., |(chance, share)| 1. + chance * (share - 1.));
    let radius = cast.radius as u32;
    let flakes: f32 = drops.iter().map(|drop| landed(cast, drop, radius)).sum();
    let boulder = drops
        .last()
        .filter(|_| cast.swell.0 > 0.)
        .map_or(0., |drop| boulder(cast, drop));
    share * (flakes + boulder)
}

/// A flake's explosion and nova over every spot it may land on round its controller.
fn landed(cast: &Cast, drop: &Drop, radius: u32) -> f32 {
    let flake = cast.flake(drop, [0., 0.], 1., None);
    flake
        .on_end
        .iter()
        .map(|object| spread(object, drop.at, radius))
        .sum()
}

/// Snowmageddon's boulder: its explosion where the last flake's controller is.
fn boulder(cast: &Cast, drop: &Drop) -> f32 {
    let boulder = cast.boulder(drop, 1., None);
    let blast = boulder.on_end.first().expect("an explosion");
    placed(blast, &[drop.at])
}

/// Mean damage-weighted hits of `object` made at lengthdir(irandom(radius), irandom(360)) from
/// `centre`: sure hits and misses by distance, the edge replayed.
fn spread(object: &Spawn, centre: [f32; 2], radius: u32) -> f32 {
    let key = format!(
        "{} {:?} {:?} {centre:?} {radius}",
        object.object,
        object.scale,
        object.grow.map(|g| g.max)
    );
    cached(key, || {
        let (sure, reach) = bounds(object);
        let dummy = dummy();
        let (mut sure_hits, mut edge) = (0_u32, Vec::new());
        let apart = from(centre, dummy);
        let near = (apart - reach).floor().max(0.) as u32;
        for k in near..=radius.min((apart + reach).ceil() as u32) {
            for heading in 0..=FULL_TURN {
                let [x, y] = super::pyro::lengthdir(k as f32, heading as f32);
                let spot = [centre[0] + x, centre[1] + y];
                let off = from(spot, dummy);
                if off <= sure {
                    sure_hits += 1;
                } else if off <= reach {
                    edge.push(spot);
                }
            }
        }
        let edge_hits: f32 = edge.chunks(BATCH).map(|spots| placed(object, spots)).sum();
        let spots = (radius + 1) * (FULL_TURN + 1);
        (sure_hits as f32 + edge_hits) / spots as f32
    })
}

/// Damage-weighted hits of `object` made at each of `spots`, its own share left out. It ends once
/// it can hit no more: past its deadly frames, or a frame into them when it never grows, as a
/// still object on the still dummy hits on its first check or never.
fn placed(object: &Spawn, spots: &[[f32; 2]]) -> f32 {
    let layout = spots.iter().map(|&offset| Placement { frame: 0, offset });
    let (life, fade) = match (object.deadly, object.grow) {
        (Some(deadly), _) => (Some(deadly + 2), 0),
        (None, None) => (Some(object.active_from.unwrap_or(2) + 1), 0),
        (None, Some(_)) => (object.life, object.fade),
    };
    let spawn = Spawn {
        layout: layout.collect(),
        target: false,
        share: None,
        frostbite: None,
        life,
        fade,
        ..object.clone()
    };
    parity::weighted(&parity::play(SKILL, &[spawn], 1))
}

/// Distances from the dummy within which `object` surely hits it and beyond which it cannot: its
/// solid round mask at the widest it gets while it can hit.
fn bounds(object: &Spawn) -> (f32, f32) {
    let objects = &crate::hitbox::skill(SKILL).expect("hitboxes").objects;
    let found = objects.iter().find(|o| o.name == object.object);
    let reach = found.expect("a hitbox").reach;
    let far = [dummy()[0], dummy()[1] - 4000.];
    let away = Spawn {
        layout: vec![Placement {
            frame: 0,
            offset: far,
        }],
        target: false,
        ..object.clone()
    };
    let timeline = parity::play(SKILL, &[away], 1);
    let shapes = timeline
        .frames
        .iter()
        .flatten()
        .filter(|shape| shape.active);
    let widest = shapes.map(|shape| shape.scale[0]).fold(0., f32::max);
    let sure = (reach - SURE_MARGIN) * widest + 12. - SURE_MARGIN;
    (sure, reach * widest + 13.)
}

fn dummy() -> [f32; 2] {
    [super::pyro::cursor(SKILL)[0], 0.]
}

fn from(pos: [f32; 2], to: [f32; 2]) -> f32 {
    (pos[0] - to[0]).hypot(pos[1] - to[1])
}

/// Expectations already worked out, by what they depend on.
fn cached(key: String, work: impl FnOnce() -> f32) -> f32 {
    if let Some(known) = KNOWN.lock().expect("cache").get(&key) {
        return *known;
    }
    let value = work();
    KNOWN.lock().expect("cache").insert(key, value);
    value
}

/// The engine's damage-weighted hits, with Crackling Ice's averaged cold skill damage as the
/// factor it folds into the hit.
fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
        * parity::engine_skill_roll(CLASS, SKILL, ranks, CRACKLING)
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

/// `a` and `b` both at rank 1, then both at their highest rank.
fn sampled_pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let max = |node: &str| top(node) - parity::GRANTED;
    vec![vec![(a, 1), (b, 1)], vec![(a, max(a)), (b, max(b))]]
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Each of `together` whose hits differ between the sim and the engine.
fn misses(together: &[Vec<(&str, u32)>]) -> Vec<String> {
    parity::set_misses(together, expected, engine)
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, 7.3096) && near(base, 7.3096),
        "sim {sim}, engine {base}"
    );
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_move_the_flakes() {
    let mut together = Vec::new();
    for (i, a) in GEOMETRY.iter().enumerate() {
        for b in &GEOMETRY[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A lucky flake deals 1 + 40r% of its hit in its explosion, nova and boulder alike: the engine's
/// averaged factor scales every other node's hits as the sim's odds do.
#[test]
fn crackling_ice_raises_every_other_nodes_hits_alike() {
    let together: Vec<Vec<(&str, u32)>> = GEOMETRY
        .iter()
        .flat_map(|node| sampled_pairs(CRACKLING, node))
        .collect();
    let wrong = misses(&together);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn three_nodes_together_are_the_pairs_rows_added_up_a_known_gap() {
    let off: Vec<String> = GAPS
        .iter()
        .filter_map(|(ranks, sim, engine_hits)| {
            let (got, engine) = (expected(ranks), engine(ranks));
            let pinned = near(got, *sim) && near(engine, *engine_hits);
            (!pinned).then(|| format!("{ranks:?}: sim {got}, engine {engine}"))
        })
        .collect();
    assert!(off.is_empty(), "\n{}", off.join("\n"));
}

#[test]
#[ignore]
fn dump_the_sims_pairs() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let mut lines = Vec::new();
    for node in GEOMETRY {
        for r in 0..=top(node) {
            let sim = expected(&[(node, r)]);
            lines.push(format!(
                "{{\"single\": \"{node}\", \"ra\": {r}, \"sim\": {sim}}}"
            ));
        }
    }
    for (i, a) in GEOMETRY.iter().enumerate() {
        for b in &GEOMETRY[i + 1..] {
            for ranks in pairs(a, b) {
                let sim = expected(&ranks);
                let [(a, ra), (b, rb)] = [ranks[0], ranks[1]];
                lines.push(format!(
                    "{{\"a\": \"{a}\", \"ra\": {ra}, \"b\": \"{b}\", \"rb\": {rb}, \"sim\": {sim}}}"
                ));
            }
        }
    }
    std::fs::write(path, lines.join("\n")).expect("pairs written");
}
