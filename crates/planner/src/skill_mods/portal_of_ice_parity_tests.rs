//! The engine's dummy hits held to the game's as Portal of Ice's nodes play: Spiky Approach's roll
//! at its odds, Hailstorm Orb's objects as the cast makes them, and the rolls every hit makes
//! chained as InheritModifiers lets them: Winter Aparition's flakes over every irandom spot round
//! the enemy, Crystallized Pinnacles' nova on it. Frostbite stays out: the engine deals it as its
//! ailment, not as hits.
use super::{ALL, Blink, Carries, FLAKE_RADIUS, FULL_TURN, Spot, cast};
use crate::skill_effects::Dice;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Placement, Spawn};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "portal_of_ice";
const SPIKY: &str = "spiky_approach";
const ENGULFING: &str = "engulfing_nova";
const HAILSTORM: &str = "hailstorm_orb";
const WINTER: &str = "winter_aparition";
const VOIDPULL: &str = "permafrost_voidpull";
const PINNACLES: &str = "crystallized_pinnacles";
/// px inside an object's reach where its solid round mask surely meets the dummy's 12 px disk.
const SURE_MARGIN: f32 = 3.;
/// Spots replayed in one use, to keep each timeline small.
const BATCH: usize = 2048;

/// The nodes that change what a cast makes or what its hits roll.
const SHAPING: [&str; 6] = [SPIKY, ENGULFING, HAILSTORM, WINTER, VOIDPULL, PINNACLES];

static KNOWN: LazyLock<Mutex<HashMap<String, f32>>> = LazyLock::new(Default::default);

/// `f` of the tree of `mods`, for the first cast.
pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// `spawn` with nothing its hits roll and no frostbite: its hits are the rolling hits.
pub(super) fn bare(spawn: &Spawn) -> Spawn {
    Spawn {
        procs: Vec::new(),
        frostbite: None,
        on_end: spawn.on_end.iter().map(bare).collect(),
        ..spawn.clone()
    }
}

/// Damage-weighted hits a cast is expected to land: its own objects with Spiky Approach at its
/// odds, each hit adding what its rolls make.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    with_mods(&parity::mods(SKILL, ranks), |tree| {
        let made: Vec<Spawn> = cast(tree, &mut Odds).iter().map(bare).collect();
        let rolling = parity::weighted(&parity::play(SKILL, &made, 1));
        rolling * (1. + chained(tree, ALL))
    })
}

/// Hits a rolling hit dealing the whole hit adds through the rolls it carries: each roll's
/// objects roll the others but never their own.
pub(super) fn chained(tree: &Tree, carries: Carries) -> f32 {
    let winter = (carries.winter).then(|| {
        let rest = Carries {
            winter: false,
            ..carries
        };
        winter_hits(tree) * (1. + chained(tree, rest))
    });
    let pinnacle = (carries.pinnacles).then(|| {
        let rest = Carries {
            pinnacles: false,
            ..carries
        };
        pinnacle_hits(tree) * (1. + chained(tree, rest))
    });
    winter.unwrap_or(0.) + pinnacle.unwrap_or(0.)
}

/// Winter Aparition's flake explosions a rolling hit makes at its odds.
pub(super) fn winter_hits(tree: &Tree) -> f32 {
    let Some((chance, _)) = tree.proc(WINTER, "") else {
        return 0.;
    };
    let flakes = Blink::flake_count(tree);
    let blink = Blink::new(tree, 0., Dice::of_cast(0));
    let flake = blink.flake(
        Spot {
            distance: 0.,
            heading: 0.,
        },
        0,
        1.,
        ALL,
    );
    let blast = bare(&flake.on_end[0]);
    chance * flakes as f32 * spread(&blast)
}

/// Crystallized Pinnacles' nova hits a rolling hit makes at its odds.
pub(super) fn pinnacle_hits(tree: &Tree) -> f32 {
    let Some((chance, _)) = tree.proc(PINNACLES, "") else {
        return 0.;
    };
    let blink = Blink::new(tree, 0., Dice::of_cast(0));
    let nova = bare(&blink.pinnacle(1., ALL));
    chance * placed(&nova, &[dummy()])
}

/// Mean damage-weighted hits of `object` made at lengthdir(irandom(96), irandom(360)) from the
/// enemy: sure hits and misses by distance, the edge replayed.
fn spread(object: &Spawn) -> f32 {
    let key = format!("{} {:?}", object.object, object.scale);
    cached(key, || {
        let (sure, reach) = bounds(object);
        let (mut sure_hits, mut edge) = (0_u32, Vec::new());
        for k in 0..=FLAKE_RADIUS.min(reach.ceil() as u32) {
            for heading in 0..=FULL_TURN {
                let [x, y] = crate::skill_mods::pyro::lengthdir(k as f32, heading as f32);
                let spot = [dummy()[0] + x, dummy()[1] + y];
                let off = (spot[0] - dummy()[0]).hypot(spot[1] - dummy()[1]);
                if off <= sure {
                    sure_hits += 1;
                } else if off <= reach {
                    edge.push(spot);
                }
            }
        }
        let edge_hits: f32 = edge.chunks(BATCH).map(|spots| placed(object, spots)).sum();
        let spots = (FLAKE_RADIUS + 1) * (FULL_TURN + 1);
        (sure_hits as f32 + edge_hits) / spots as f32
    })
}

/// Damage-weighted hits of `object` made at each of `spots`, its own share left out. A still
/// object on the still dummy hits on its first check or never, so it ends a frame into its
/// deadly frames.
fn placed(object: &Spawn, spots: &[[f32; 2]]) -> f32 {
    let layout = spots.iter().map(|&offset| Placement { frame: 0, offset });
    let life = match (object.deadly, object.grow) {
        (Some(deadly), _) => deadly + 2,
        (None, _) => object.active_from.unwrap_or(2) + 1,
    };
    let spawn = Spawn {
        layout: layout.collect(),
        at_enemy: false,
        share: None,
        life: Some(life),
        fade: 0,
        ..object.clone()
    };
    parity::weighted(&parity::play(SKILL, &[spawn], 1))
}

/// Distances from the dummy within which `object` surely hits it and beyond which it cannot.
fn bounds(object: &Spawn) -> (f32, f32) {
    let objects = &crate::hitbox::skill(SKILL).expect("hitboxes").objects;
    let found = objects.iter().find(|o| o.name == object.object);
    let reach = found.expect("a hitbox").reach;
    let widest = object.scale.map_or(1., |[x, y]| x.max(y));
    let sure = (reach - SURE_MARGIN) * widest + 12. - SURE_MARGIN;
    (sure, reach * widest + 13.)
}

fn dummy() -> [f32; 2] {
    [crate::skill_mods::pyro::cursor(SKILL)[0], 0.]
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

pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
}

/// The highest rank of `node`, granted ranks included.
pub(super) fn top(node: &str) -> u32 {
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

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let mut together = Vec::new();
    for (i, a) in SHAPING.iter().enumerate() {
        for b in &SHAPING[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    let wrong = parity::set_misses(&together, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore]
fn dump_the_sims_rows() {
    let Ok(path) = std::env::var("HS_ROWS_OUT") else {
        return;
    };
    let mut lines = Vec::new();
    for node in [SPIKY, HAILSTORM] {
        for r in 1..=top(node) {
            let sim = expected(&[(node, r)]) - expected(&[]);
            lines.push(format!(
                "{{\"node\": \"{node}\", \"rank\": {r}, \"hits\": {sim}}}"
            ));
        }
    }
    for node in [WINTER, PINNACLES] {
        for r in 1..=top(node) {
            let ranks = [(node, r)];
            let per_hit = with_mods(&parity::mods(SKILL, &ranks), |tree| {
                if node == WINTER {
                    winter_hits(tree)
                } else {
                    pinnacle_hits(tree)
                }
            });
            lines.push(format!(
                "{{\"node\": \"{node}\", \"rank\": {r}, \"per_hit\": {per_hit}}}"
            ));
        }
    }
    std::fs::write(path, lines.join("\n")).expect("rows written");
}

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

#[test]
#[ignore]
fn dump_the_dps_table() {
    let Ok(path) = std::env::var("HS_DPS_OUT") else {
        return;
    };
    let procs: Ranks = &[(WINTER, 3), (PINNACLES, 3), (VOIDPULL, 3)];
    let orb: Ranks = &[(HAILSTORM, 3), (WINTER, 3), (PINNACLES, 3)];
    let all: Ranks = &[
        (SPIKY, 5),
        (ENGULFING, 5),
        (HAILSTORM, 3),
        (WINTER, 3),
        (VOIDPULL, 3),
        (PINNACLES, 3),
    ];
    let builds: [(&str, Ranks); 16] = [
        ("base", &[]),
        ("cold_enhanced_warp 5", &[("cold_enhanced_warp", 5)]),
        ("spiky_approach 5", &[(SPIKY, 5)]),
        ("engulfing_nova 5", &[(ENGULFING, 5)]),
        ("blink_faster 5", &[("blink_faster", 5)]),
        ("corrosive_frostbite 5", &[("corrosive_frostbite", 5)]),
        ("shredding_chillstep 5", &[("shredding_chillstep", 5)]),
        ("icecold_bloodthirst 5", &[("icecold_bloodthirst", 5)]),
        ("hailstorm_orb 3", &[(HAILSTORM, 3)]),
        ("winter_aparition 3", &[(WINTER, 3)]),
        ("permafrost_voidpull 3", &[(VOIDPULL, 3)]),
        ("crystallized_pinnacles 3", &[(PINNACLES, 3)]),
        ("spiky 5, hailstorm 3", &[(SPIKY, 5), (HAILSTORM, 3)]),
        ("proc build", procs),
        ("orb build", orb),
        ("all shaping", all),
    ];
    let lines = builds.map(|(name, ranks)| {
        let perf = parity::performance(CLASS, SKILL, ranks, None);
        let dps = perf.combined_dps_max.unwrap_or(0.);
        let casts = perf.skill_costs.get(SKILL).and_then(|c| c.cast_rate_max);
        format!(
            "{name}: dps {dps:.0}, hits {:.3}, sim {:.3}, casts/s {:.3}",
            parity::engine_hits(CLASS, SKILL, ranks),
            expected(ranks),
            casts.unwrap_or(0.)
        )
    });
    std::fs::write(path, lines.join("\n")).expect("dps written");
}
