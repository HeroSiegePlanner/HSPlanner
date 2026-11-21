//! The engine's dummy hits held to the game's as Freezing Leap's nodes play: Echoing Frostquake's
//! roll laid out at its odds (Odds), every other node's objects as the cast makes them.
use super::cast;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "jotunn";
pub(super) const SKILL: &str = "freezing_leap";
const GRAND: &str = "grand_impact";
const CONCENTRATED: &str = "concentrated_detonation";
const ECHOING: &str = "echoing_frostquake";
const TERRITORY: &str = "frosted_territory";
const SUPERHERO: &str = "superhero_landing";
const SEISMIC: &str = "seismic_icequake";
const STAMPEDE: &str = "tectonic_stampede";
const FROSTBENDING: &str = "frostbending_leap";

/// The nodes that change what a cast makes or where its objects reach the dummy.
const SHAPING: [&str; 8] = [
    GRAND,
    CONCENTRATED,
    ECHOING,
    TERRITORY,
    SUPERHERO,
    SEISMIC,
    STAMPEDE,
    FROSTBENDING,
];
/// The nodes whose objects' hits hang on the leap's size: the pairs the engine's rows cover.
const GEOMETRY: [&str; 6] = [
    GRAND,
    CONCENTRATED,
    TERRITORY,
    SUPERHERO,
    STAMPEDE,
    FROSTBENDING,
];

/// `f` of the base spawns and the tree of `mods`, for the first cast.
pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&[Spawn], &Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("freezing leap").spawn;
    f(base, &tree)
}

/// Damage-weighted hits a cast is expected to land, Echoing Frostquake's echo at its odds.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let made = with_mods(&parity::mods(SKILL, ranks), |spawns, tree| {
        cast(spawns, tree, &mut Odds)
    });
    parity::weighted(&parity::play(SKILL, &made, 1))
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
#[ignore]
fn dump_the_sims_pairs() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let mut lines = Vec::new();
    for node in SHAPING {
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

#[test]
fn the_engine_follows_every_set_that_grows_the_leap_without_tectonic_stampede() {
    // The slab tops out at 16 hits once [71] reaches 1.3 and the fans' hits move only at granted
    // ranks, so the size-up nodes' rows do not add up past the pairs.
    let growing: Vec<&'static str> = SHAPING
        .into_iter()
        .filter(|node| ![CONCENTRATED, STAMPEDE].contains(node))
        .collect();
    let wrong = parity::set_misses(&parity::proc_sets(CLASS, SKILL, &growing), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

/// Sets the pair rows cannot follow: Tectonic Stampede's cascade with two other size changes
/// (its pieces shift by floor(48 x [71]) px), and Concentrated Detonation's shrink partly undone by
/// a node that grows [71] (its rows hold only alone). The sim's and the engine's hits.
const GAPS: [(Ranks, f32, f32); 3] = [
    (&[(GRAND, 5), (STAMPEDE, 3), (FROSTBENDING, 3)], 2., 3.),
    (
        &[(GRAND, 5), (CONCENTRATED, 5), (TERRITORY, 5), (STAMPEDE, 3)],
        23.,
        19.5,
    ),
    (
        &[(CONCENTRATED, 5), (TERRITORY, 5), (FROSTBENDING, 3)],
        21.,
        18.5,
    ),
];

#[test]
fn three_size_changes_or_a_shrink_undone_are_a_known_gap() {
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
fn dump_the_dps_table() {
    let Ok(path) = std::env::var("HS_DPS_OUT") else {
        return;
    };
    let area: Ranks = &[
        (GRAND, 5),
        (ECHOING, 5),
        (TERRITORY, 5),
        (SUPERHERO, 3),
        (SEISMIC, 3),
        (FROSTBENDING, 3),
    ];
    let stampede: Ranks = &[
        (CONCENTRATED, 3),
        (TERRITORY, 5),
        (SUPERHERO, 3),
        (SEISMIC, 3),
        (STAMPEDE, 3),
    ];
    let builds: [(&str, Ranks); 17] = [
        ("base", &[]),
        ("leap_force 5", &[("leap_force", 5)]),
        ("grand_impact 5", &[(GRAND, 5)]),
        ("concentrated_detonation 5", &[(CONCENTRATED, 5)]),
        ("echoing_frostquake 5", &[(ECHOING, 5)]),
        ("frosted_territory 5", &[(TERRITORY, 5)]),
        ("superhero_landing 3", &[(SUPERHERO, 3)]),
        ("seismic_icequake 3", &[(SEISMIC, 3)]),
        ("tectonic_stampede 3", &[(STAMPEDE, 3)]),
        ("frostbending_leap 3", &[(FROSTBENDING, 3)]),
        ("territory 5, grand 5", &[(TERRITORY, 5), (GRAND, 5)]),
        (
            "territory 5, frostbending 3",
            &[(TERRITORY, 5), (FROSTBENDING, 3)],
        ),
        (
            "superhero 3, concentrated 5",
            &[(SUPERHERO, 3), (CONCENTRATED, 5)],
        ),
        ("stampede 3, grand 5", &[(STAMPEDE, 3), (GRAND, 5)]),
        ("seismic 3, echoing 5", &[(SEISMIC, 3), (ECHOING, 5)]),
        ("area build", area),
        ("stampede build", stampede),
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

#[test]
#[ignore]
fn print_the_sets_of_three_or_more() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    println!(
        "{} of {} sets off\n{}",
        wrong.len(),
        sets.len(),
        wrong.join("\n")
    );
}
