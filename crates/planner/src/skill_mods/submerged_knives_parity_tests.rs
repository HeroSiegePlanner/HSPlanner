//! The engine's dummy hits held to the game's as Submerged Knives' nodes play, every roll laid out
//! at its odds (flash_freeze::Odds). The dummy stands in-zone at 64 px, the knife at the cursor
//! 30 px above it: the knife hits once, Tidal Knives' second knife 56 px on along the +x aim once
//! more, Impaling Horde repeats each; Meat Skewer's impales tick on the dummy, Sudden Chaining's
//! chains hit once at 1 + 0.4r. Each knife is replayed alone with what it makes, so the
//! preview's 256-object cap decides nothing; a Knifehoarder use counts one drop.
use super::{HOARD_DROPS, KNIFE, aimed};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, pyro};
use crate::skill_sim::{Placement, SkillFx, Spawn, Timeline, replay_use};

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "submerged_knives";
/// The in-zone dummy's distance from the player.
pub(super) const DUMMY: f32 = 64.;
const HOARDER: &str = "knifehoarder";
/// Cursor objects stand this far above the dummy (skill_sim::TARGET_ABOVE).
const CURSOR_ABOVE: f32 = 30.;

/// The nodes that change what a cast makes.
pub(super) const SHAPING: [&str; 6] = [
    "impaling_horde",
    "encased_cutters",
    "meat_skewer",
    "tidal_knives",
    "sudden_chaining",
    HOARDER,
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
    let hitbox = crate::hitbox::skill(SKILL).expect("submerged knives hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Each knife of `spawns` on its own, with what its hits make.
pub(super) fn alone(spawns: &[Spawn]) -> Vec<Spawn> {
    let knives = spawns.iter().filter(|spawn| spawn.object == KNIFE);
    knives
        .flat_map(|knife| {
            knife.layout.iter().map(|place| Spawn {
                layout: vec![Placement {
                    frame: 0,
                    offset: place.offset,
                }],
                ..knife.clone()
            })
        })
        .collect()
}

/// Damage-weighted hits a cast lands on a dummy `at` px out, aimed `aim` degrees: each knife
/// played alone; a Knifehoarder cast's per drop.
pub(super) fn weighted_at(ranks: &[(&str, u32)], at: f32, aim: f32) -> f32 {
    let made = made_at(ranks, at, aim);
    let hits: f32 = (alone(&made).iter())
        .map(|knife| parity::weighted(&play_at(std::slice::from_ref(knife), at)))
        .sum();
    let hoards = ranks.iter().any(|&(id, rank)| id == HOARDER && rank > 0);
    if hoards {
        hits / HOARD_DROPS as f32
    } else {
        hits
    }
}

/// Damage-weighted hits a cast lands on the in-zone dummy, aimed along +x.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    weighted_at(ranks, DUMMY, 0.)
}

pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The aim of a cast at the cursor above a dummy `at` px out: the game's player-to-cursor ray.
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
    assert!(near(sim, 1.) && near(base, 1.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let wrong = parity::set_misses(&shaping_pairs(), expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn knifehoarder_drops_its_knives_every_61_frames_not_at_the_use_rate_a_known_gap() {
    // A use toggles the controller on; it drops a knife each 61 frames whatever the cooldown,
    // while the engine counts a drop per use at the cooldown-gated attack rate.
    let rate = |ranks: &[(&str, u32)]| {
        let perf = parity::performance(CLASS, SKILL, ranks, None);
        perf.skill_costs[SKILL].cast_rate_max.expect("a use rate")
    };
    let drops = 60. / f64::from(super::HOARD_EVERY);
    for rank in 1..=top(HOARDER) {
        let ranks = [(HOARDER, rank)];
        assert!(near(expected(&ranks), engine(&ranks)), "r{rank}");
        assert!(
            (rate(&ranks) - drops).abs() > 0.1,
            "r{rank}: {}",
            rate(&ranks)
        );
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

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

/// The builds of the DPS table: the base, each node at its highest rank and a few builds.
fn dps_builds() -> Vec<(String, Vec<(&'static str, u32)>)> {
    let waves: Ranks = &[
        ("impaling_horde", 5),
        ("agravating_wounds", 5),
        ("tidal_knives", 3),
    ];
    let procs: Ranks = &[
        ("impaling_horde", 5),
        ("tidal_knives", 3),
        ("meat_skewer", 5),
        ("sudden_chaining", 3),
    ];
    let hoard: Ranks = &[
        ("impaling_horde", 5),
        ("knifehoarder", 3),
        ("meat_skewer", 5),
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
    builds.push(("waves build".into(), waves.to_vec()));
    builds.push(("procs build".into(), procs.to_vec()));
    builds.push(("hoarder build".into(), hoard.to_vec()));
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
            "DPS {name}: dps {dps:.0}, hits {:.3}, sim {:.3}, rate {rate:.4}",
            engine(&ranks),
            expected(&ranks),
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
    builds.push((
        "tidal_knives 1 encased_cutters 1".into(),
        vec![("tidal_knives", 1), ("encased_cutters", 1)],
    ));
    let lines = builds.iter().map(|(name, ranks)| {
        format!(
            "{name}: 64 px +x {:.3}, 64 px cursor {:.3}, 160 px +x {:.3}, 160 px cursor {:.3}",
            weighted_at(ranks, DUMMY, 0.),
            weighted_at(ranks, DUMMY, cursor_aim(DUMMY)),
            weighted_at(ranks, 160., 0.),
            weighted_at(ranks, 160., cursor_aim(160.))
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("variants written");
}
