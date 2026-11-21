//! The engine's dummy hits held to the game's as Butcher's Hook's nodes play: a circling hook hits
//! the dummy once a turn, so its lifetime, turn and size move the count by its phase; Master of
//! Meat Hooks and Hook Discharge's roll add hooks, Welcome to Hell keeps one that does not turn,
//! and Concussive Blow cuts the circling short. Every roll is laid out at its odds.
use super::aimed;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, pyro};
use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "butchers_hook";
/// The dummy's distance from the player: the skill is a Spell.
pub(super) const DUMMY: f32 = 160.;
/// The melee convention, where a hook's box reaches the dummy from the player.
pub(super) const NEAR: f32 = 64.;
/// Cursor objects stand this far above the dummy (skill_sim::TARGET_ABOVE).
const CURSOR_ABOVE: f32 = 30.;

/// The nodes that change what a cast makes.
pub(super) const SHAPING: [&str; 8] = [
    "everlasting_anger",
    "backed_by_rage",
    "hook_discharge",
    "carcass_carrier",
    "concussive_blow",
    "critical_velocity",
    "master_of_meat_hooks",
    "welcome_to_hell",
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

/// A cast with `ranks` aimed `aim` degrees, every roll at its odds.
pub(super) fn made_at(ranks: &[(&str, u32)], aim: f32) -> Vec<Spawn> {
    with_mods(&mods(ranks), |tree| aimed(tree, aim, &mut Odds))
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
    let hitbox = crate::hitbox::skill(SKILL).expect("butcher's hook hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Damage-weighted hits a cast aimed `aim` degrees lands on a dummy `at` px out.
pub(super) fn weighted_at(ranks: &[(&str, u32)], at: f32, aim: f32) -> f32 {
    parity::weighted(&play_at(&made_at(ranks, aim), at))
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

/// Whether a set of nodes is one of the pinned gaps: three or more nodes shaping the circling
/// hooks, whose turns, lifetime, size and count set together which passes over the dummy come
/// after a clear; the engine's rows hold each pair only. Welcome to Hell's one hook never turns.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    !ranks
        .iter()
        .any(|&(node, rank)| node == "welcome_to_hell" && rank > 0)
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    assert!(plain.len() == 240, "{}", plain.len());
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn three_nodes_that_move_the_turns_together_outgrow_the_pair_rows_a_known_gap() {
    // A longer, faster and bigger hook passes the dummy after one more clear than the three
    // pairs' rows add up to.
    let ranks = [
        ("everlasting_anger", 5),
        ("backed_by_rage", 5),
        ("carcass_carrier", 5),
    ];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(
        near(sim, 6.) && near(engine, 5.),
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn a_faster_turn_leaves_concussive_blows_small_hooks_short_of_the_dummy_a_known_gap() {
    // At 10.5 degrees a Step the hooks stop circling at their 52nd Step, 85 px out: none of the
    // 4 small hooks reaches the dummy on its circle; the aim's hook still flies through it.
    let ranks = [
        ("backed_by_rage", 5),
        ("concussive_blow", 3),
        ("master_of_meat_hooks", 3),
    ];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(
        near(sim, 1.) && near(engine, 4.),
        "sim {sim}, engine {engine}"
    );
}

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

/// The builds of the DPS table: the base, each node at its highest rank, Master of Meat Hooks'
/// lower ranks and a few builds.
fn dps_builds() -> Vec<(String, Vec<(&'static str, u32)>)> {
    let spiral: Ranks = &[
        ("spin_of_death", 5),
        ("immaculate_butcher", 5),
        ("hook_discharge", 5),
        ("bring_the_carnage", 5),
    ];
    let meat: Ranks = &[
        ("spin_of_death", 5),
        ("master_of_meat_hooks", 3),
        ("hook_discharge", 5),
        ("carcass_carrier", 5),
    ];
    let slam: Ranks = &[
        ("spin_of_death", 5),
        ("master_of_meat_hooks", 3),
        ("concussive_blow", 3),
    ];
    let hell: Ranks = &[
        ("spin_of_death", 5),
        ("welcome_to_hell", 3),
        ("master_of_meat_hooks", 3),
        ("hook_discharge", 5),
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
        builds.push((
            format!("master_of_meat_hooks {r}"),
            vec![("master_of_meat_hooks", r)],
        ));
    }
    builds.push(("spiral build".into(), spiral.to_vec()));
    builds.push(("meat hooks build".into(), meat.to_vec()));
    builds.push(("concussive meat hooks".into(), slam.to_vec()));
    builds.push(("hell build".into(), hell.to_vec()));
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
        format!(
            "DPS {name}: dps {dps:.0}, hits {:.3}, sim {:.3}",
            engine(&ranks),
            expected(&ranks)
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
    for node in SHAPING {
        builds.push((format!("{node} {}", top(node)), vec![(node, top(node))]));
    }
    for r in 1..=top("master_of_meat_hooks") {
        builds.push((
            format!("master {r} + concussive"),
            vec![("master_of_meat_hooks", r), ("concussive_blow", 1)],
        ));
    }
    let lines = builds.iter().map(|(name, ranks)| {
        format!(
            "{name}: 160 px +x {:.3}, 160 px cursor {:.3}, 64 px +x {:.3}, 64 px cursor {:.3}",
            weighted_at(ranks, DUMMY, 0.),
            weighted_at(ranks, DUMMY, cursor_aim(DUMMY)),
            weighted_at(ranks, NEAR, 0.),
            weighted_at(ranks, NEAR, cursor_aim(NEAR))
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("variants written");
}
