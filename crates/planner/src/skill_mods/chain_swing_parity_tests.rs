//! The engine's dummy hits held to the game's as Chain Swing's nodes play. On the +x aim the hook
//! lands on the dummy: the hook, the line and the landing's chain hit it once each; Unblessed
//! Path flies the hook past it and its landing out of reach; Warm Welcome's fissure adds one;
//! Hookstorm's hooks circle the leaping player; Centrifugal Force spins it round the hook.
use super::{Cast, aimed};
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, pyro};
use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};
use std::collections::HashMap;

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "chain_swing";
/// The dummy's distance from the player: the brief's 160 px, where the hook lands on it.
pub(super) const DUMMY: f32 = 160.;
/// Where the base hook comes down when nothing stops it: 41 moves of 12 px.
pub(super) const FAR: f32 = 492.;
/// Cursor objects stand this far above the dummy (skill_sim::TARGET_ABOVE).
const CURSOR_ABOVE: f32 = 30.;

/// The nodes that change what a cast makes.
pub(super) const SHAPING: [&str; 7] = [
    "the_huntsman",
    "introduce_fear",
    "unblessed_path",
    "warm_welcome",
    "hookstorm",
    "prey_of_the_day",
    "centrifugal_force",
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

/// A cast with `ranks` on the dummy `at` px out, aimed `aim` degrees.
pub(super) fn made_at(ranks: &[(&str, u32)], at: f32, aim: f32) -> Vec<Spawn> {
    with_mods(&mods(ranks), |tree| aimed(tree, [at, 0.], aim))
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
    let hitbox = crate::hitbox::skill(SKILL).expect("chain swing hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Damage-weighted hits a cast aimed `aim` degrees lands on a dummy `at` px out.
pub(super) fn weighted_at(ranks: &[(&str, u32)], at: f32, aim: f32) -> f32 {
    parity::weighted(&play_at(&made_at(ranks, at, aim), at))
}

/// Damage-weighted hits a cast lands on the dummy at 160 px, aimed along +x.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    weighted_at(ranks, DUMMY, 0.)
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

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

/// Every pair of ranks of the nodes that shape the use.
pub(super) fn shaping_pairs() -> Vec<Vec<(&'static str, u32)>> {
    let mut together = Vec::new();
    for (i, a) in SHAPING.iter().enumerate() {
        for b in &SHAPING[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    together
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(near(sim, 3.) && near(base, 3.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Whether a set of three or more nodes is one the engine's pair rows cannot hold: see the
/// `…_a_known_gap` tests.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let rank = |id: &str| {
        ranks
            .iter()
            .find(|(node, _)| *node == id)
            .map_or(0, |r| r.1)
    };
    let has = |id: &str| rank(id) > 0;
    let far = has("hookstorm") && has("unblessed_path") && rank("the_huntsman") >= 2;
    far && !has("prey_of_the_day") && !has("centrifugal_force")
}

/// Frames from a cast until the player may cast again in the sim, the dummy at 160 px.
pub(super) fn sim_period(ranks: &[(&str, u32)]) -> f32 {
    with_mods(&mods(ranks), |tree| {
        Cast::new(tree, [DUMMY, 0.], 0.).free() as f32
    })
}

/// The engine's frames from a cast until the next one's trigger frames (`usePeriod`).
pub(super) fn engine_period(ranks: &[(&str, u32)]) -> f32 {
    let skills = hsplanner_engine::calc::data::get_skills_by_class(CLASS);
    let spec = skills.iter().find(|s| s.id == SKILL).expect("chain swing");
    let ranks: HashMap<String, u32> = ranks
        .iter()
        .map(|(node, rank)| (format!("{SKILL}:{node}"), *rank))
        .collect();
    let learned = hsplanner_engine::calc::subskill::learned_use_period(spec, &ranks);
    learned
        .use_period
        .as_ref()
        .map_or(0., |p| p.extra_frames as f32)
}

#[test]
fn the_engines_use_period_follows_the_sims_leap() {
    // At 160 px the hook lands at Step 14 and skillsLeap ends the leap 30 Steps later (L0x211).
    let (sim, base) = (sim_period(&[]), engine_period(&[]));
    assert!(
        near(sim, 44.) && near(base, 44.),
        "sim {sim}, engine {base}"
    );
    let mut wrong = parity::misses_past(CLASS, SKILL, sim_period, engine_period, 0.5, 3);
    wrong.extend(parity::set_misses(
        &shaping_pairs(),
        sim_period,
        engine_period,
    ));
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    wrong.extend(parity::set_misses(&sets, sim_period, engine_period));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engines_use_rate_is_the_cooldown_or_the_leap() {
    let rate = |ranks: &[(&str, u32)]| {
        let perf = parity::performance(CLASS, SKILL, ranks, None);
        perf.skill_costs[SKILL].cast_rate_max.expect("a use rate")
    };
    let trigger = hsplanner_engine::calc::skills::trigger_frames(1.75);
    assert!(near(trigger as f32, 14.));
    // The 1 s cooldown outlasts the 14 + 44 frames; Prey of the Day never locks the player.
    for ranks in [&[][..], &[("prey_of_the_day", 1)]] {
        assert!((rate(ranks) - 1.).abs() < 1e-9, "{ranks:?}");
    }
    for ranks in [&[("hookstorm", 1)][..], &[("centrifugal_force", 1)]] {
        let frames = trigger + f64::from(engine_period(ranks));
        assert!((rate(ranks) - 60. / frames).abs() < 1e-9, "{ranks:?}");
    }
}

/// `sim` and `engine` for every node alone and every pair of the nodes that shape the use.
fn dump(var: &str, sim: impl Fn(&[(&str, u32)]) -> f32, engine: impl Fn(&[(&str, u32)]) -> f32) {
    let Ok(path) = std::env::var(var) else {
        return;
    };
    let nodes = parity::nodes(CLASS, SKILL).iter();
    let singles = nodes.flat_map(|node| {
        (0..=node.max_rank + parity::GRANTED).map(|r| {
            let ranks = [(node.id.as_str(), r)];
            format!(
                "{{\"single\": \"{}\", \"ra\": {r}, \"sim\": {}, \"engine\": {}}}",
                node.id,
                sim(&ranks),
                engine(&ranks)
            )
        })
    });
    let pairs = shaping_pairs().into_iter().map(|ranks| {
        let [(a, ra), (b, rb)] = [ranks[0], ranks[1]];
        format!(
            "{{\"pair\": [\"{a}\", \"{b}\"], \"ra\": {ra}, \"rb\": {rb}, \"sim\": {}, \"engine\": {}}}",
            sim(&ranks),
            engine(&ranks)
        )
    });
    let lines: Vec<String> = singles.chain(pairs).collect();
    std::fs::write(path, lines.join("\n")).expect("dump written");
}

#[test]
#[ignore]
fn dump_the_sims_hits() {
    dump("HS_PAIRS_OUT", expected, engine);
}

#[test]
#[ignore]
fn dump_the_sims_periods() {
    dump("HS_PERIODS_OUT", sim_period, engine_period);
}

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

/// The builds of the DPS table: the base, each node at its highest rank, Hookstorm's lower ranks
/// and a few builds.
fn dps_builds() -> Vec<(String, Vec<(&'static str, u32)>)> {
    let storm: Ranks = &[
        ("demonic_chains", 5),
        ("warm_welcome", 3),
        ("hookstorm", 3),
        ("entry_frenzy", 5),
    ];
    let spin: Ranks = &[
        ("demonic_chains", 5),
        ("warm_welcome", 3),
        ("centrifugal_force", 3),
    ];
    let prey: Ranks = &[
        ("demonic_chains", 5),
        ("warm_welcome", 3),
        ("hookstorm", 3),
        ("prey_of_the_day", 3),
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
    for r in 1..3 {
        builds.push((format!("hookstorm {r}"), vec![("hookstorm", r)]));
    }
    builds.push(("hookstorm build".into(), storm.to_vec()));
    builds.push(("centrifugal build".into(), spin.to_vec()));
    builds.push(("prey hookstorm build".into(), prey.to_vec()));
    builds.push((
        "unblessed hookstorm".into(),
        vec![("unblessed_path", 5), ("hookstorm", 3)],
    ));
    builds.push((
        "huntsman hookstorm".into(),
        vec![("the_huntsman", 5), ("hookstorm", 3)],
    ));
    builds.push(("every node at max".into(), all));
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
        let rate = perf.skill_costs[SKILL].cast_rate_max.unwrap_or(0.);
        format!(
            "DPS {name}: dps {dps:.0}, hits {:.3}, sim {:.3}, rate {rate:.4}, period {:.0}",
            engine(&ranks),
            expected(&ranks),
            sim_period(&ranks)
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("dps written");
}

#[test]
#[ignore]
fn dump_the_variants() {
    let Ok(path) = std::env::var("HS_VARIANTS_OUT") else {
        return;
    };
    let mut builds: Vec<(String, Vec<(&str, u32)>)> = vec![("base".into(), Vec::new())];
    for node in parity::nodes(CLASS, SKILL).iter().skip(1) {
        let id = node.id.as_str();
        builds.extend((1..=top(id)).map(|r| (format!("{id} {r}"), vec![(id, r)])));
    }
    let lines = builds.iter().map(|(name, ranks)| {
        format!(
            "{name}: 160 px +x {:.3}, 160 px cursor {:.3}, 64 px +x {:.3}, 480 px +x {:.3}, 480 px cursor {:.3}",
            weighted_at(ranks, DUMMY, 0.),
            weighted_at(ranks, DUMMY, cursor_aim(DUMMY)),
            weighted_at(ranks, 64., 0.),
            weighted_at(ranks, 480., 0.),
            weighted_at(ranks, 480., cursor_aim(480.))
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("variants written");
}
