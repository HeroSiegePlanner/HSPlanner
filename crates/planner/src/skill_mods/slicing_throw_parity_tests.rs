//! The engine's dummy hits held to the game's as Slicing Throw's nodes play, every roll laid out at
//! its odds.
use super::aimed;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, pyro};
use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "slicing_throw";
/// The in-zone dummy's distance from the player (the skill is Melee).
pub(super) const DUMMY: f32 = 64.;
/// The engine's old convention: the dummy on the throw line at 160 px.
pub(super) const FAR: f32 = 160.;
/// Cursor objects stand this far above the dummy (skill_sim::TARGET_ABOVE).
const CURSOR_ABOVE: f32 = 30.;
/// The pairs that lose a vortex pass to its late clears (Step_0 L0x2b), for the DPS table.
const LATE_PAIRS: [[(&str, u32); 2]; 8] = [
    [("bladestorm", 2), ("slicing_vortex", 2)],
    [("bladestorm", 4), ("slicing_vortex", 2)],
    [("bladestorm", 4), ("slicing_vortex", 3)],
    [("bladestorm", 6), ("slicing_vortex", 3)],
    [("bladestorm", 8), ("slicing_vortex", 3)],
    [("one_swift_strike", 7), ("slicing_vortex", 5)],
    [("one_swift_strike", 7), ("slicing_vortex", 6)],
    [("one_swift_strike", 8), ("slicing_vortex", 6)],
];

/// `f` of the tree of `mods`.
pub(super) fn with_mods<T>(mods: &Mods, f: impl FnOnce(&Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    f(&tree)
}

/// The preview's modifiers for `ranks`, its hit split as the engine splits it.
pub(super) fn mods(ranks: &[(&str, u32)]) -> Mods {
    let mods = parity::mods(SKILL, ranks);
    let perf = parity::performance(CLASS, SKILL, ranks, None);
    let hit = Hit::of(
        perf.damage.as_ref(),
        perf.attack_damage.as_ref(),
        Pools::default(),
    );
    let hit = hit.expect("an attack's hit");
    Mods {
        elemental: hit.elemental,
        weapon_bonus: hit.weapon_bonus,
        ..mods
    }
}

/// A cast with `ranks` on the dummy `at` px out, aimed `aim` degrees, every roll at its odds.
pub(super) fn made_at(ranks: &[(&str, u32)], at: f32, aim: f32) -> Vec<Spawn> {
    with_mods(&mods(ranks), |tree| aimed(tree, [at, 0.], aim, &mut Odds))
}

/// One use of `spawns` on a dummy `at` px out.
pub(super) fn play_at(spawns: &[Spawn], at: f32) -> Timeline {
    let fx = SkillFx {
        dummy: at,
        fan: 0.,
        skew: 0.,
        random: false,
        spawn: Vec::new(),
    };
    let hitbox = crate::hitbox::skill(SKILL).expect("slicing throw hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Damage-weighted hits a cast lands on a dummy `at` px out, aimed along +x.
pub(super) fn weighted_at(ranks: &[(&str, u32)], at: f32) -> f32 {
    parity::weighted(&play_at(&made_at(ranks, at, 0.), at))
}

/// Damage-weighted hits a cast lands on the in-zone dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    weighted_at(ranks, DUMMY)
}

pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The aim of a cast at the cursor above a dummy `at` px out.
pub(super) fn cursor_aim(at: f32) -> f32 {
    pyro::toward([0.; 2], [at, -CURSOR_ABOVE])
}

/// The highest rank of `node`, granted ranks included.
pub(super) fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

/// The builds of the DPS table: the base, each node at its highest rank, the transformations'
/// lower ranks and a few builds.
fn dps_builds() -> Vec<(String, Vec<(&'static str, u32)>)> {
    let regards: Ranks = &[
        ("cut_in_half", 5),
        ("daisys_regards", 3),
        ("splitting_chain", 5),
        ("bloody_combustion", 5),
        ("burn_the_corpses", 3),
    ];
    let split: Ranks = &[
        ("cut_in_half", 5),
        ("splitting_blade", 3),
        ("daisys_regards", 3),
    ];
    let vortex: Ranks = &[
        ("cut_in_half", 5),
        ("slicing_vortex", 3),
        ("bladestorm", 5),
        ("daisys_regards", 3),
    ];
    let saws: Ranks = &[
        ("cut_in_half", 5),
        ("bladesaw_massacre", 3),
        ("bladestorm", 5),
        ("daisys_regards", 3),
    ];
    let all: Vec<(&str, u32)> = (parity::nodes(CLASS, SKILL).iter())
        .map(|n| (n.id.as_str(), n.max_rank))
        .collect();
    let mut builds: Vec<(String, Vec<(&str, u32)>)> = vec![("base".into(), Vec::new())];
    for node in parity::nodes(CLASS, SKILL).iter().skip(1) {
        builds.push((
            format!("{} {}", node.id, node.max_rank),
            vec![(node.id.as_str(), node.max_rank)],
        ));
    }
    for node in ["splitting_blade", "slicing_vortex", "bladesaw_massacre"] {
        for r in 1..3 {
            builds.push((format!("{node} {r}"), vec![(node, r)]));
        }
    }
    builds.push(("regards build".into(), regards.to_vec()));
    builds.push(("split build".into(), split.to_vec()));
    builds.push(("vortex build".into(), vortex.to_vec()));
    builds.push(("saw build".into(), saws.to_vec()));
    builds.push(("every node at max".into(), all));
    for [(a, ra), (b, rb)] in LATE_PAIRS {
        builds.push((format!("{a} {ra} + {b} {rb}"), vec![(a, ra), (b, rb)]));
    }
    builds
}

#[test]
#[ignore]
fn dump_the_dps_table() {
    let Ok(path) = std::env::var("HS_DPS_OUT") else {
        return;
    };
    let lines = dps_builds().into_iter().map(|(name, ranks)| {
        let perf = parity::performance(CLASS, SKILL, &ranks, None);
        let dps = perf.combined_dps_max.unwrap_or(0.);
        format!(
            "DPS {name}: dps {dps:.0}, hits {:.3}, sim {:.3}",
            engine(&ranks),
            expected(&ranks)
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("dps written");
}

/// The nodes that change what a cast makes.
pub(super) const SHAPING: [&str; 9] = [
    "one_swift_strike",
    "splitting_chain",
    "burn_the_corpses",
    "bladestorm",
    "bloody_combustion",
    "splitting_blade",
    "slicing_vortex",
    "bladesaw_massacre",
    "daisys_regards",
];

#[test]
#[ignore]
fn dump_the_sims_hits() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let nodes = parity::nodes(CLASS, SKILL).iter();
    let singles = nodes.flat_map(|node| {
        (0..=node.max_rank + parity::GRANTED).map(|r| {
            let ranks = [(node.id.as_str(), r)];
            format!(
                "{{\"single\": \"{}\", \"ra\": {r}, \"sim\": {}, \"engine\": {}}}",
                node.id,
                expected(&ranks),
                engine(&ranks)
            )
        })
    });
    let mut pairs = Vec::new();
    for (i, a) in SHAPING.iter().enumerate() {
        for b in &SHAPING[i + 1..] {
            for ra in 1..=top(a) {
                for rb in 1..=top(b) {
                    let ranks = [(*a, ra), (*b, rb)];
                    pairs.push(format!(
                        "{{\"pair\": [\"{a}\", \"{b}\"], \"ra\": {ra}, \"rb\": {rb}, \"sim\": {}, \"engine\": {}}}",
                        expected(&ranks),
                        engine(&ranks)
                    ));
                }
            }
        }
    }
    let lines: Vec<String> = singles.chain(pairs).collect();
    std::fs::write(path, lines.join("\n")).expect("hits written");
}

/// Whether a set of nodes is one of the two pinned gaps: Splitting Blade with two or more procs
/// (their objects split inside each other's splits), or with Bloody Combustion that only Burn the
/// Corpses burns (no pair row holds the ripple's split); or One Swift Strike with Bladestorm on
/// the vortex (a shorter timer cuts the turns a bigger blade adds).
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let has = |id: &str| ranks.iter().any(|&(node, rank)| node == id && rank > 0);
    let burning = has("daisys_regards") || has("burn_the_corpses");
    let procs = [
        has("splitting_chain"),
        has("daisys_regards"),
        has("bloody_combustion") && burning,
    ];
    let burnt = has("bloody_combustion") && has("burn_the_corpses");
    let splits = has("splitting_blade") && (procs.iter().filter(|p| **p).count() >= 2 || burnt);
    let vortex = has("slicing_vortex") && has("one_swift_strike") && has("bladestorm");
    !has("bladesaw_massacre") && (splits || (vortex && !has("splitting_blade")))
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
    assert!(near(sim, 2.) && near(base, 2.), "sim {sim}, engine {base}");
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
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    assert!(plain.len() > 700, "{}", plain.len());
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn splits_inside_splits_outgrow_the_engines_pair_rows_a_known_gap() {
    // The throw's first hit makes its chain, ripple and pentagram while it still holds [826]:
    // each splits on its own first hit, and what those make split no more but roll the rest.
    // The engine adds each pair's extra once; the cross terms of a third node are left out.
    let ranks = [
        ("splitting_blade", 3),
        ("daisys_regards", 3),
        ("splitting_chain", 5),
    ];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(sim > engine + 1., "sim {sim}, engine {engine}");
    // With every proc the cast passes MAX_LIVE: the sim's own count is cut there.
    let all = [
        ("splitting_blade", 3),
        ("daisys_regards", 3),
        ("splitting_chain", 5),
        ("bloody_combustion", 5),
    ];
    let timeline = play_at(&made_at(&all, DUMMY, 0.), DUMMY);
    let most = timeline.frames.iter().map(Vec::len).max().unwrap_or(0);
    assert_eq!(most, 256);
    // Burn the Corpses' lucky cast burns the dummy from the first hit: that hit's ripple splits.
    let burnt = [
        ("burn_the_corpses", 3),
        ("bloody_combustion", 5),
        ("splitting_blade", 3),
    ];
    let (sim, engine) = (expected(&burnt), self::engine(&burnt));
    assert!(
        near(sim - engine, 0.24 * 0.15 * 10.),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn one_swift_strike_and_bladestorm_reshape_the_vortex_together_a_known_gap() {
    // Bladestorm's blade still meets the dummy on the vortex's wider turns; One Swift Strike's
    // shorter timer turns it home before those: the pairs' rows add up to too much.
    let ranks = [
        ("one_swift_strike", 5),
        ("bladestorm", 5),
        ("slicing_vortex", 3),
    ];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(
        near(sim, 7.) && near(engine, 10.),
        "sim {sim}, engine {engine}"
    );
}

#[test]
#[ignore]
fn dump_the_variants() {
    let Ok(path) = std::env::var("HS_VARIANTS_OUT") else {
        return;
    };
    let mut builds: Vec<(String, Vec<(&str, u32)>)> = vec![("base".into(), Vec::new())];
    for node in ["slicing_vortex", "bladesaw_massacre", "splitting_blade"] {
        for r in 1..=top(node) {
            builds.push((format!("{node} {r}"), vec![(node, r)]));
        }
    }
    builds.push((
        "bladestorm 5 + saws 3".into(),
        vec![("bladestorm", 5), ("bladesaw_massacre", 3)],
    ));
    builds.push((
        "bladestorm 5 + vortex 3".into(),
        vec![("bladestorm", 5), ("slicing_vortex", 3)],
    ));
    let hits =
        |ranks: &[(&str, u32)], at: f32, aim: f32| play_at(&made_at(ranks, at, aim), at).hits.len();
    let lines = builds.iter().map(|(name, ranks)| {
        format!(
            "{name}: 64 px +x {}, 64 px cursor {}, 56 px +x {}, 160 px +x {}, 160 px cursor {}",
            hits(ranks, DUMMY, 0.),
            hits(ranks, DUMMY, cursor_aim(DUMMY)),
            hits(ranks, 56., 0.),
            hits(ranks, FAR, 0.),
            hits(ranks, FAR, cursor_aim(FAR))
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("variants written");
}
