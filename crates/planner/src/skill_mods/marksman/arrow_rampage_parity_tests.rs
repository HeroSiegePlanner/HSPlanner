//! The engine's dummy hits held to the sim's as Arrow Rampage's nodes play, one node at a time,
//! each over its own base: a use lands its arrows times the share of the cast's offsets whose
//! arrow meets the dummy, times what each hit makes. The base stands as a known gap, so the rows
//! hold ratios to it.
use super::{Cast, Rolls};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

const CLASS: &str = "marksman";
const SKILL: &str = "arrow_rampage";
/// The sim's hits a use and the engine's base, for the user to decide: the engine's 7.15 is the
/// card's midpoint between a turned and an upright mask, while the arrow's box turns with its
/// flight (the controller sets image_angle) and collides as itself, turned: 57 of the 401
/// offsets, the card's 5.69.
const BASE: (f32, f32) = (5.6858, 7.15);
/// Rows are ratios to the base: a thousandth of a use's base hits.
const WITHIN: f32 = 1e-3;
const SIDES: u32 = 4;
/// Nodes whose rows ride Marked for Destruction's arrows.
const UNDER_MARKED: [&str; 6] = [
    "spinning_shrapnel",
    "exploding_arrowhead",
    "blast_wave",
    "bigger_is_better",
    "tricky_tactics",
    "arrow_mayhem",
];
const MARKED: [(&str, u32); 1] = [("marked_for_destruction", 1)];
type Side = Option<u32>;
type Cache<K, V> = LazyLock<Mutex<HashMap<K, V>>>;
/// Hitting arrows of a cast's sweep, by (radius, Marked, size bits).
static MET: Cache<(u32, bool, u32), usize> = LazyLock::new(Default::default);
/// The first hitting arrow of a cast's sweep, by (radius, Marked).
static FIRST: Cache<(u32, bool), (Side, f32)> = LazyLock::new(Default::default);

fn cast(ranks: &[(&str, u32)]) -> Cast {
    let mods = parity::mods(SKILL, ranks);
    Cast::new(&Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    })
}

/// irandom's R + 1 even outcomes across the aim.
fn offsets(cast: &Cast) -> Vec<f32> {
    (0..=cast.radius as u32)
        .map(|k| cast.radius * 0.5 - k as f32)
        .collect()
}

/// A plain cast's one way in, or Marked's four.
fn sides(cast: &Cast) -> Vec<Side> {
    if cast.marked {
        (0..SIDES).map(Some).collect()
    } else {
        vec![None]
    }
}

fn arrow(cast: &Cast, frame: u32, side: Side, off: f32, rolls: Rolls) -> Spawn {
    match side {
        Some(side) => cast.marked_arrow(frame, side, off, rolls),
        None => cast.arrow(frame, off, rolls),
    }
}

/// Arrows meeting the dummy over the cast's offsets from every side, `big` or not, nothing
/// riding them; each sweep one replay, an arrow a frame.
fn met(cast: &Cast, big: bool) -> usize {
    let size = cast.big.filter(|_| big).map_or(1., |(_, size)| size);
    let key = (cast.radius as u32, cast.marked, size.to_bits());
    if let Some(&n) = MET.lock().expect("sweeps").get(&key) {
        return n;
    }
    let bare = Cast { blast: 0., ..*cast };
    let rolls = Rolls {
        big,
        ..Rolls::default()
    };
    let swept = |side| {
        let arrows: Vec<_> = (offsets(cast).into_iter().enumerate())
            .map(|(i, off)| arrow(&bare, i as u32, side, off, rolls))
            .collect();
        let timeline = parity::play(SKILL, &arrows, 1);
        let peak = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
        assert!(peak < parity::UNCUT, "{peak} objects at once");
        timeline.hits.len()
    };
    let n = sides(cast).into_iter().map(swept).sum();
    MET.lock().expect("sweeps").insert(key, n);
    n
}

/// The first side and offset whose lone arrow meets the dummy.
fn first_met(cast: &Cast) -> (Side, f32) {
    let key = (cast.radius as u32, cast.marked);
    if let Some(&found) = FIRST.lock().expect("firsts").get(&key) {
        return found;
    }
    let bare = Cast { blast: 0., ..*cast };
    let meets = |&(side, off): &(Side, f32)| {
        let lone = arrow(&bare, 0, side, off, Rolls::default());
        !parity::play(SKILL, &[lone], 1).hits.is_empty()
    };
    let found = (sides(cast).into_iter())
        .flat_map(|side| offsets(cast).into_iter().map(move |off| (side, off)))
        .find(meets)
        .expect("an arrow meeting the dummy");
    FIRST.lock().expect("firsts").insert(key, found);
    found
}

/// Damage-weighted hits one hitting arrow lands with what it makes, its rolls at their odds (a
/// chance past 100 % always comes up).
fn per_hit(cast: &Cast) -> f32 {
    let (side, off) = first_met(cast);
    let one =
        |rolls| parity::weighted(&parity::play(SKILL, &[arrow(cast, 0, side, off, rolls)], 1));
    let bare = one(Rolls::default());
    let gain = |chance: f32, rolls| chance.min(1.) * (one(rolls) - bare);
    let shrapnel = gain(
        cast.shrapnel,
        Rolls {
            shrapnel: true,
            ..Rolls::default()
        },
    );
    if cast.marked {
        return bare + shrapnel;
    }
    let tricky = cast.tricky.map_or(0., |odds| {
        let rolls = Rolls {
            tricky: true,
            ..Rolls::default()
        };
        gain(odds.chance, rolls)
    });
    let mayhem = cast.mayhem.map_or(0., |odds| {
        let rolls = Rolls {
            mayhem: true,
            ..Rolls::default()
        };
        gain(odds.chance, rolls)
    });
    bare + shrapnel + tricky + mayhem
}

/// Damage-weighted hits a use is expected to land: its arrows times the share of the offsets
/// whose arrow meets the dummy, Bigger is Better's at its odds, times what each hit lands.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let cast = cast(ranks);
    let plain = met(&cast, false) as f32;
    let met = match cast.big.filter(|_| !cast.marked) {
        Some((chance, _)) => plain + chance.min(1.) * (met(&cast, true) as f32 - plain),
        None => plain,
    };
    cast.ticks as f32 * met / (cast.radius + 1.) * per_hit(&cast)
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// Hits over `layout`'s: the engine's rows hold ratios to a base the user has yet to settle.
fn over(
    layout: &'static [(&'static str, u32)],
    hits: impl Fn(&[(&str, u32)]) -> f32,
) -> impl Fn(&[(&str, u32)]) -> f32 {
    let base = hits(layout);
    move |ranks| {
        let ranks: Vec<_> = layout.iter().chain(ranks).copied().collect();
        hits(&ranks) / base
    }
}

fn top(id: &str) -> u32 {
    let node = parity::nodes(CLASS, SKILL)
        .iter()
        .find(|node| node.id == id);
    node.map_or(0, |node| node.max_rank) + parity::GRANTED
}

#[test]
fn a_plain_casts_arrows_cross_the_dummy_on_a_window_of_their_offsets() {
    let cast = cast(&[]);
    assert_eq!((cast.ticks, cast.radius), (40, 400.));
    assert!(met(&cast, false) > 0);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim_over_its_base() {
    let (sim, engine) = (over(&[], expected), over(&[], engine));
    let wrong = parity::misses_past(CLASS, SKILL, sim, engine, WITHIN, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn marked_for_destructions_arrows_carry_the_rows_that_ride_them() {
    let (sim, engine) = (over(&MARKED, expected), over(&MARKED, engine));
    let mut wrong = Vec::new();
    for node in UNDER_MARKED.into_iter().chain(["fiery_rain_of_arrows"]) {
        for rank in 1..=top(node) {
            let ranks = [(node, rank)];
            let (sim, engine) = (sim(&ranks), engine(&ranks));
            if (sim - engine).abs() >= WITHIN {
                wrong.push(format!("{node} r{rank}: sim {sim:.4}, engine {engine:.4}"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_base_keeps_its_engine_row_a_known_gap() {
    let (got, engine) = (expected(&[]), engine(&[]));
    assert!(
        (got - BASE.0).abs() < 1e-3 && (engine - BASE.1).abs() < 1e-3,
        "sim {got}, engine {engine}"
    );
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use_over_its_base() {
    let shaping: Vec<&str> = UNDER_MARKED
        .into_iter()
        .chain(["marked_for_destruction", "fiery_rain_of_arrows"])
        .collect();
    let mut pairs = Vec::new();
    for (i, &a) in shaping.iter().enumerate() {
        for &b in &shaping[i + 1..] {
            let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
            pairs.extend(ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]));
        }
    }
    let wrong = parity::set_misses(&pairs, over(&[], expected), over(&[], engine));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
