//! The engine's dummy hits held to the sim's as Land Ahoy's nodes play: each ring's explosions
//! swept round its centre, every ball's rolls and the cast's counted at their odds.
use super::{Ring, blasts, cast, rings, strikes};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Placement, Spawn, TARGET_ABOVE};
use std::f32::consts::TAU;

const CLASS: &str = "pirate";
const SKILL: &str = "land_ahoy";
const EXPLOSION: &str = "Explosion_Item_obj";
const BALL: &str = "Pirate_Land_Ahoy_obj";
/// The nodes the sim plays; the rest keep the engine's rows.
const SHAPING: [&str; 8] = [
    "armada",
    "rum_infused_ammo",
    "blunder_bombs",
    "strategic_airstrikes",
    "moab",
    "concentrated_blast_radius",
    "land_annihilation",
    "traveling_bombardment",
];
/// Angles each ring is swept at for its odds of reaching the dummy.
const SWEEP: u32 = 72;
const SWEPT: f32 = 0.02;
const ANALYTIC: f32 = 5.39;

type Gap = (&'static [(&'static str, u32)], f32, f32);

/// MOAB multiplies every hit in the engine but only the rings' in the game, as Strategic
/// Airstrikes' balls are never big. Past rank 6 Blunder Bombs' step and Land Annihilation's reset
/// keep every Concentrated ring 32 px out, bigger explosions leave MOAB less to add, a part cycle
/// of rings counts less than a whole, Traveling Bombardment walks the changed rings past the
/// dummy, and the sweep's 5.375 scaled to 5.39 lifts the hits Land Annihilation always lands.
const GAPS: [Gap; 30] = [
    (&[("armada", 8), ("blunder_bombs", 1)], 63.4544, 67.23),
    (
        &[("armada", 1), ("concentrated_blast_radius", 6)],
        59.2900,
        60.42,
    ),
    (
        &[("armada", 8), ("concentrated_blast_radius", 6)],
        267.3685,
        271.89,
    ),
    (&[("armada", 8), ("land_annihilation", 1)], 21.0586, 21.0),
    (&[("armada", 8), ("land_annihilation", 6)], 9.0251, 9.0),
    (&[("blunder_bombs", 1), ("moab", 8)], 10.1126, 10.2354),
    (&[("blunder_bombs", 8), ("moab", 1)], 15.3594, 15.7364),
    (&[("blunder_bombs", 8), ("moab", 8)], 17.5823, 20.6078),
    (
        &[("blunder_bombs", 1), ("concentrated_blast_radius", 1)],
        16.7967,
        18.25,
    ),
    (
        &[("blunder_bombs", 1), ("concentrated_blast_radius", 6)],
        31.4486,
        32.29,
    ),
    (
        &[("blunder_bombs", 8), ("concentrated_blast_radius", 1)],
        54.1507,
        25.82,
    ),
    (
        &[("blunder_bombs", 8), ("concentrated_blast_radius", 6)],
        99.2763,
        39.86,
    ),
    (
        &[("blunder_bombs", 1), ("traveling_bombardment", 1)],
        3.3426,
        3.82,
    ),
    (
        &[("blunder_bombs", 1), ("traveling_bombardment", 6)],
        3.3426,
        3.82,
    ),
    (
        &[("blunder_bombs", 8), ("traveling_bombardment", 1)],
        3.9137,
        3.82,
    ),
    (
        &[("blunder_bombs", 8), ("traveling_bombardment", 6)],
        3.9137,
        3.82,
    ),
    (&[("strategic_airstrikes", 1), ("moab", 8)], 7.5056, 7.5498),
    (
        &[("strategic_airstrikes", 8), ("moab", 1)],
        13.3194,
        13.6751,
    ),
    (
        &[("strategic_airstrikes", 8), ("moab", 8)],
        15.0656,
        17.9085,
    ),
    (
        &[("moab", 1), ("concentrated_blast_radius", 6)],
        31.5858,
        31.6087,
    ),
    (
        &[("moab", 8), ("concentrated_blast_radius", 6)],
        41.2231,
        41.3937,
    ),
    (&[("moab", 1), ("traveling_bombardment", 1)], 3.9194, 3.9969),
    (&[("moab", 1), ("traveling_bombardment", 6)], 3.9194, 3.9969),
    (&[("moab", 8), ("traveling_bombardment", 1)], 4.6418, 5.2342),
    (&[("moab", 8), ("traveling_bombardment", 6)], 4.6418, 5.2342),
    (
        &[("concentrated_blast_radius", 6), ("land_annihilation", 1)],
        9.0251,
        3.0,
    ),
    (
        &[
            ("concentrated_blast_radius", 1),
            ("traveling_bombardment", 1),
        ],
        2.2702,
        3.82,
    ),
    (
        &[
            ("concentrated_blast_radius", 1),
            ("traveling_bombardment", 6),
        ],
        2.2702,
        3.82,
    ),
    (
        &[
            ("concentrated_blast_radius", 6),
            ("traveling_bombardment", 1),
        ],
        2.2702,
        3.82,
    ),
    (
        &[
            ("concentrated_blast_radius", 6),
            ("traveling_bombardment", 6),
        ],
        2.2702,
        3.82,
    ),
];

/// `f` on the tree of `ranks` and the skill's ball.
fn with<T>(ranks: &[(&str, u32)], f: impl FnOnce(&Tree, &Spawn) -> T) -> T {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    f(&tree, &base[0])
}

/// The hits of a ball `rho` px round `centre` over the angles it may fall at, its pulse at its
/// odds.
fn swept(tree: &Tree, ball: &Spawn, centre: [f32; 2], rho: f32, big: bool) -> f32 {
    let share = 1. / SWEEP as f32;
    let around = |frame: u32| -> Vec<Placement> {
        let at = |k: u32| {
            let angle = k as f32 * share * TAU;
            let offset = [centre[0] + rho * angle.cos(), centre[1] + rho * angle.sin()];
            Placement { frame, offset }
        };
        (0..SWEEP).map(at).collect()
    };
    let ring: Vec<Spawn> = (blasts(ball, tree, centre, 0, big).into_iter())
        .map(|blast| Spawn {
            layout: around(blast.layout[0].frame),
            share: Some(share),
            ..blast
        })
        .collect();
    parity::expected(SKILL, &ring)
}

/// Hits a use lands at their odds: every ring swept, each ball MOAB's size at its odds, and
/// Strategic Airstrikes' balls on the dummy at the cast's, the two apart.
fn expected(ranks: &[(&str, u32)]) -> [f32; 2] {
    with(ranks, |tree, ball| {
        let rings = rings(tree);
        let ringed = |big: bool| {
            let mut known: Vec<(Ring, f32)> = Vec::new();
            let mut sum = 0.;
            for ring in &rings {
                let key = Ring { balls: 0, ..*ring };
                let found = known.iter().find(|(at, _)| *at == key).map(|&(_, p)| p);
                let p = found.unwrap_or_else(|| {
                    let p = swept(tree, ball, ring.centre, ring.rho, big);
                    known.push((key, p));
                    p
                });
                sum += p * ring.balls as f32;
            }
            sum
        };
        let moab = tree.proc("moab", "").map_or(0., |(chance, _)| chance);
        let big = if moab > 0. { ringed(true) } else { 0. };
        let rung = (1. - moab) * ringed(false) + moab * big;
        let strike = tree.proc("strategic_airstrikes", "").map_or(0., |(c, _)| c);
        let on_dummy = blasts(ball, tree, [0., TARGET_ABOVE], 0, false);
        [
            rung,
            strike * strikes(tree) as f32 * parity::expected(SKILL, &on_dummy),
        ]
    })
}

/// The swept rings scaled to the engine's 5.39, which is worked out from the ring distances,
/// and the airstrikes, which land on the dummy.
fn as_counted(ranks: &[(&str, u32)]) -> f32 {
    let [rung, struck] = expected(ranks);
    rung * ANALYTIC / expected(&[])[0] + struck
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_two_inner_rings_reach_the_dummy() {
    let [rung, _] = expected(&[]);
    assert!((ANALYTIC - rung).abs() < SWEPT, "{rung}");
    assert!((engine(&[]) - ANALYTIC).abs() < 1e-3);
}

#[test]
fn every_ball_sits_on_its_ring_and_explodes_where_it_lands() {
    let ranks = [("armada", 1), ("traveling_bombardment", 2), ("moab", 3)];
    with(&ranks, |tree, ball| {
        let made = cast(std::slice::from_ref(ball), tree, true, &mut || true);
        let explosions: Vec<_> = (made.iter())
            .filter(|s| s.object == EXPLOSION && s.chance.is_none())
            .collect();
        let rings = rings(tree);
        let struck = strikes(tree) as usize;
        let balls: u32 = rings.iter().map(|ring| ring.balls).sum();
        assert_eq!(explosions.len(), struck + balls as usize);
        let mut blasts = explosions[struck..].iter();
        for ring in &rings {
            for blast in blasts.by_ref().take(ring.balls as usize) {
                let [x, y] = blast.layout[0].offset;
                let out = (x - ring.centre[0]).hypot(y - ring.centre[1]);
                assert!((out - ring.rho).abs() < 0.01, "{ring:?}: {out}");
            }
        }
        let timeline = parity::play(SKILL, &made, 1);
        let shown = |name: &str| {
            let has = |frame: &Vec<crate::skill_sim::Shape>| {
                frame.iter().any(|shape| shape.object.name == name)
            };
            timeline.frames.iter().position(has)
        };
        let falling = |frame: &Vec<crate::skill_sim::Shape>| {
            frame.iter().filter(|s| s.object.name == BALL).count()
        };
        let drawn = timeline.frames.first().map_or(0, falling);
        let first_landing = (timeline.frames.iter()).position(|frame| falling(frame) < drawn);
        assert_eq!(shown(EXPLOSION), first_landing);
    });
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let mut wrong = parity::misses_past(CLASS, SKILL, as_counted, engine, SWEPT, parity::GRANTED);
    wrong.retain(|line| SHAPING.iter().any(|node| line.starts_with(node)));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn the_engine_follows_every_pair_of_the_nodes_that_shape_the_use() {
    let mut pairs = Vec::new();
    for (i, &a) in SHAPING.iter().enumerate() {
        for &b in &SHAPING[i + 1..] {
            for (ra, rb) in [1, top(a)]
                .into_iter()
                .flat_map(|ra| [(ra, 1), (ra, top(b))])
            {
                pairs.push(vec![(a, ra), (b, rb)]);
            }
        }
    }
    let gap = |ranks: &[(&str, u32)]| GAPS.iter().find(|(set, ..)| *set == ranks);
    let mut wrong = Vec::new();
    for ranks in &pairs {
        let (sim, engine) = (as_counted(ranks), engine(ranks));
        let (want_sim, want_engine) = gap(ranks).map_or((sim, sim), |&(_, s, e)| (s, e));
        if (sim - want_sim).abs() > SWEPT || (engine - want_engine).abs() > SWEPT {
            wrong.push(format!("(&{ranks:?}, {sim:.4}, {engine:.4}),"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore]
fn print_rows() {
    let base = as_counted(&[]);
    for node in SHAPING {
        let rows: Vec<String> = (1..=top(node))
            .map(|rank| format!("{:.4}", as_counted(&[(node, rank)]) - base))
            .collect();
        println!("{node}: [{}]", rows.join(", "));
    }
}
