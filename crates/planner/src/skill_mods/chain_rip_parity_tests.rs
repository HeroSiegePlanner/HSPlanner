//! The engine's dummy hits held to the game's as Chain Rip's nodes play. On a lone dummy the hook
//! lands its one hit on the way out and Carcass Rip's hook one more; Chainfueled Hunting's chains
//! replace both and land one each that its fan sends past the dummy. No node rolls a hit: the
//! once-a-cast rolls leave the dummy ailments only, and every hit deals the whole physical part.
use super::{aimed, cast};
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, pyro};
use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "chain_rip";
pub(super) const CARCASS: &str = "carcass_rip";
pub(super) const CHAINFUELED: &str = "chainfueled_hunting";
/// The in-zone dummy's distance from the player.
pub(super) const DUMMY: f32 = 64.;
/// Cursor objects stand this far above the dummy (skill_sim::TARGET_ABOVE).
const CURSOR_ABOVE: f32 = 30.;

/// The nodes that change what a cast makes.
const SHAPING: [&str; 5] = [
    "ranged_suffering",
    "rocket_propelled_chains",
    "chains_attached",
    CHAINFUELED,
    CARCASS,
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
    let hitbox = crate::hitbox::skill(SKILL).expect("chain rip hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Damage-weighted hits a cast lands on the in-zone dummy.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let made = with_mods(&mods(ranks), |tree| cast(tree, [DUMMY, 0.]));
    parity::expected(SKILL, &made)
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

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

#[test]
#[ignore]
fn dump_the_dps_table() {
    let Ok(path) = std::env::var("HS_DPS_OUT") else {
        return;
    };
    let hook: Ranks = &[
        ("chains_of_hatred", 5),
        ("chains_attached", 3),
        ("chains_unchained", 5),
        (CARCASS, 3),
        ("they_never_know_what_hit_them", 5),
    ];
    let chains: Ranks = &[
        ("chains_of_hatred", 5),
        ("chains_attached", 3),
        ("chains_unchained", 5),
        (CHAINFUELED, 3),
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
        builds.push((format!("{CHAINFUELED} {r}"), vec![(CHAINFUELED, r)]));
    }
    builds.push(("hook build".into(), hook.to_vec()));
    builds.push(("chainfueled build".into(), chains.to_vec()));
    builds.push(("every node at max".into(), all));
    let lines = builds.iter().map(|(name, ranks)| {
        let perf = parity::performance(CLASS, SKILL, ranks, None);
        let dps = perf.combined_dps_max.unwrap_or(0.);
        format!(
            "DPS {name}: dps {dps:.0}, hits {:.3}, sim {:.3}",
            engine(ranks),
            expected(ranks)
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("dps written");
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
    let fans = (1..=top(CHAINFUELED)).flat_map(|r| {
        [56., DUMMY, 160.].into_iter().flat_map(move |at| {
            [0., cursor_aim(at)].map(|aim| {
                let made = made_at(&[(CHAINFUELED, r)], at, aim);
                format!(
                    "{{\"fan\": {r}, \"at\": {at}, \"aim\": {aim}, \"hits\": {}}}",
                    play_at(&made, at).hits.len()
                )
            })
        })
    });
    let lines: Vec<String> = singles.chain(fans).collect();
    std::fs::write(path, lines.join("\n")).expect("hits written");
}
