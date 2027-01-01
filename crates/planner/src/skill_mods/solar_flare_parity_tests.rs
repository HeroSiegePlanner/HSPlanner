//! The game's dummy hits for the engine's parity tests: the cast's Everburning Fire and Burst of
//! Power rolls and Explosive Flares' proc counted at their odds.
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "exo";
const SKILL: &str = "solar_flare";
const BURNING: &str = "everburning_fire";
const BURST: &str = "burst_of_power";

/// Rings past both maxima that outgrow the preview's 256 live objects; the engine counts them all.
const OUTGROWN: [[(&str, u32); 2]; 3] = [
    [("solar_orbs", 5), ("searing_flares", 6)],
    [("solar_orbs", 6), ("searing_flares", 5)],
    [("solar_orbs", 6), ("searing_flares", 6)],
];

/// The rows count a lucky cast's extra flares at Burst of Power's whole bonus, which the tree's
/// other damage dilutes in the game: how far over the sim that leaves them, at the most.
const UNDILUTED: f32 = 0.1;

type Ranks = Vec<(&'static str, u32)>;

/// The odds, 0 to 1, of `node`'s cast roll in `ranks`.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, _)| *id == node);
    learned.map_or(0., |&rank| parity::cast_odds(CLASS, SKILL, &[rank]))
}

/// The `cast`-th use with its Everburning Fire roll `burning` and Burst of Power roll `burst`.
fn made(ranks: &[(&str, u32)], cast: u64, burning: bool, burst: bool) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, cast, |spawns, tree| {
        super::apply_rolls(spawns, tree, burning, burst)
    })
}

/// `at` over both cast rolls, each coming up with its odds, averaged over a turn of casts.
fn over_rolls(ranks: &[(&str, u32)], at: impl Fn(u64, bool, bool) -> f32) -> f32 {
    let (burning, burst) = (odds(ranks, BURNING), odds(ranks, BURST));
    let turn = crate::skill_mods::casts(SKILL, &crate::skill_mods::Mods::default(), 1);
    let chance = |odds: f32, up: bool| if up { odds } else { 1. - odds };
    let one = |cast: u64| {
        let corners = [(false, false), (true, false), (false, true), (true, true)];
        let corner = |(lit, lucky): (bool, bool)| {
            let weight = chance(burning, lit) * chance(burst, lucky);
            if weight <= 0. {
                0.
            } else {
                weight * at(cast, lit, lucky)
            }
        };
        corners.into_iter().map(corner).sum::<f32>()
    };
    (0..turn).map(one).sum::<f32>() / turn as f32
}

/// Damage-weighted hits a use is expected to land, the cast's rolls and Explosive Flares' proc at
/// their odds.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    over_rolls(ranks, |cast, burning, burst| {
        parity::expected(SKILL, &made(ranks, cast, burning, burst))
    })
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_weighted(CLASS, SKILL, ranks)
}

/// Each of `together` landed by the sim and counted by the engine within 0.01.
fn agree(together: &[Ranks]) {
    let miss = |ranks: &Ranks| {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let off = (sim - engine).abs() >= 0.01;
        off.then(|| format!("{ranks:?}: sim {sim:.4}, engine {engine:.4}"))
    };
    let wrong: Vec<String> = together.iter().filter_map(miss).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Every rank of `a` with every rank of `b`.
fn pairs(a: (&'static str, u32), b: (&'static str, u32)) -> Vec<Ranks> {
    let with = move |at| (1..=b.1 + parity::GRANTED).map(move |bt| vec![(a.0, at), (b.0, bt)]);
    (1..=a.1 + parity::GRANTED).flat_map(with).collect()
}

/// `ranks` without the nodes at rank 0.
fn learned(ranks: &[(&'static str, u32)]) -> Ranks {
    ranks
        .iter()
        .copied()
        .filter(|(_, rank)| *rank > 0)
        .collect()
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    let near = |hits: f32| (hits - 3.).abs() < 1e-4;
    assert!(near(sim) && near(base), "sim {sim}, engine {base}");
    assert_eq!(
        parity::owned(CLASS, SKILL),
        ["explosive_flares", "solars_edge"]
    );
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
    agree(&pairs((BURST, 5), ("solar_fireworks", 4)));
    agree(&pairs((BURST, 5), ("searing_flares", 3)));
}

#[test]
fn the_engine_follows_the_transformations_and_the_flares_they_ring_out() {
    let mut together = Vec::new();
    // Solar Orbs win over Grand Flare, which wins over Sun's Orbit (L0xeb-L0x139).
    for orbs in 0..=3 + parity::GRANTED {
        for grand in 0..=3 + parity::GRANTED {
            for suns in 0..=3 + parity::GRANTED {
                together.push(learned(&[
                    ("solar_orbs", orbs),
                    ("grand_flare", grand),
                    ("suns_orbit", suns),
                ]));
            }
        }
    }
    for ring in [("grand_flare", 3), ("solar_orbs", 3)] {
        together.extend(pairs(ring, ("solar_fireworks", 4)));
        together.extend(pairs(ring, ("searing_flares", 3)));
    }
    together.extend(pairs(("solar_orbs", 3), (BURST, 5)));
    for suns in 1..=3 + parity::GRANTED {
        for fireworks in 0..=4 + parity::GRANTED {
            for searing in 0..=3 + parity::GRANTED {
                together.push(learned(&[
                    ("suns_orbit", suns),
                    ("solar_fireworks", fireworks),
                    ("searing_flares", searing),
                ]));
            }
        }
    }
    together.retain(|ranks| !ranks.is_empty() && !OUTGROWN.iter().any(|c| ranks.as_slice() == c));
    agree(&together);
}

#[test]
fn explosive_flares_go_off_only_on_a_cast_that_burns() {
    let mut together = pairs(("explosive_flares", 5), (BURNING, 5));
    for node in [
        ("grand_flare", 2),
        ("solar_orbs", 3),
        ("suns_orbit", 1),
        ("solar_fireworks", 4),
        ("searing_flares", 2),
    ] {
        together.push(vec![("explosive_flares", 5), (BURNING, 3), node]);
    }
    agree(&together);
}

#[test]
fn burst_of_powers_flares_run_over_the_sim_once_the_tree_dilutes_their_bonus() {
    let mut together = pairs(("grand_flare", 3), (BURST, 5));
    together.extend(pairs(("suns_orbit", 3), (BURST, 5)));
    together.push(vec![("grand_flare", 1), (BURST, 3), ("solar_fireworks", 2)]);
    let miss = |ranks: &Ranks| {
        let over = engine(ranks) / expected(ranks) - 1.;
        let off = !(-0.005..UNDILUTED).contains(&over);
        off.then(|| format!("{ranks:?}: {over:.4}"))
    };
    let wrong: Vec<String> = together.iter().filter_map(miss).collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
