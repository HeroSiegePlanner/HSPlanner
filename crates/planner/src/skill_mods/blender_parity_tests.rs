//! The engine's dummy hits held to the game's as Blender's nodes play, every roll laid out at its
//! odds (flash_freeze::Odds).
use super::aimed;
use crate::skill_attach::Attach;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, pyro};
use crate::skill_orbit::Orbit;
use crate::skill_sim::{SkillFx, Spawn, Timeline, replay_use};
use hsplanner_engine::calc::types::CustomStat;

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "blender";
/// The dummy's distance from the player: the blades reach it (skill-fx's dummy).
pub(super) const DUMMY: f32 = 160.;
/// A melee swing's in-zone distance, for comparison.
pub(super) const NEAR: f32 = 64.;
/// Cursor objects stand this far above the dummy (skill_sim::TARGET_ABOVE).
const CURSOR_ABOVE: f32 = 30.;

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
    let hitbox = crate::hitbox::skill(SKILL).expect("blender hitboxes");
    replay_use(&fx, hitbox, spawns, 1, 0)
}

/// Each blade of `spawns` as a spawn of its own, made where the case or controller makes it.
pub(super) fn alone(spawns: &[Spawn]) -> Vec<Spawn> {
    spawns
        .iter()
        .flat_map(|spawn| {
            let Some(orbit) = spawn.orbit.filter(|orbit| orbit.count > 1) else {
                return vec![spawn.clone()];
            };
            (0..orbit.count)
                .map(|i| Spawn {
                    orbit: Some(Orbit {
                        count: 1,
                        at: orbit.at + 360. * i as f32 / orbit.count as f32,
                        ..orbit
                    }),
                    ..spawn.clone()
                })
                .collect()
        })
        .collect()
}

/// `spawn` with the rolls of its Attachment Malfunction planned by `plan`.
fn planned(spawn: &Spawn, plan: u32) -> Spawn {
    Spawn {
        orbit: spawn.orbit.map(|orbit| Orbit {
            attach: orbit.attach.map(|attach| Attach {
                plan: Some(plan),
                ..attach
            }),
            ..orbit
        }),
        ..spawn.clone()
    }
}

/// Where the objects of a use are, frame by frame.
fn trace(timeline: &Timeline) -> Vec<[f32; 2]> {
    timeline
        .frames
        .iter()
        .flatten()
        .map(|shape| shape.pos)
        .collect()
}

/// Damage-weighted hits of a lone blade with every Attachment Malfunction roll laid out at its
/// odds: each roll that comes is a branch, found by playing it with the next roll planned up.
fn excursions(blade: &Spawn, at: f32) -> f32 {
    let Some(chance) = blade.orbit.and_then(|orbit| orbit.attach).map(|a| a.chance) else {
        return parity::weighted(&play_at(std::slice::from_ref(blade), at));
    };
    let play = |plan: u32| play_at(&[planned(blade, plan)], at);
    fn walk(
        play: &dyn Fn(u32) -> Timeline,
        chance: f32,
        plan: u32,
        rolled: u32,
        base: Timeline,
    ) -> f32 {
        let up = plan | (1 << rolled);
        let probe = play(up);
        if rolled + 1 >= u32::BITS || trace(&probe) == trace(&base) {
            return parity::weighted(&base);
        }
        let stays = walk(play, chance, plan, rolled + 1, base);
        let goes = walk(play, chance, up, rolled + 1, probe);
        (1. - chance) * stays + chance * goes
    }
    walk(&play, chance, 0, 0, play(0))
}

/// Damage-weighted hits a cast lands on a dummy `at` px out, aimed `aim` degrees. With Attachment
/// Malfunction each blade is played alone with its excursions at their odds, and each of its hits
/// adds the microblade group it makes at its odds, whose blades make excursions of their own.
pub(super) fn weighted_at(ranks: &[(&str, u32)], at: f32, aim: f32) -> f32 {
    let made = made_at(ranks, at, aim);
    if made
        .iter()
        .all(|spawn| spawn.orbit.and_then(|o| o.attach).is_none())
    {
        return parity::weighted(&play_at(&made, at));
    }
    let blades = alone(&made);
    let micro = blades.iter().find_map(|blade| blade.procs.first());
    let group: f32 = micro.map_or(0., |proc| {
        let ends = proc.spawn.on_end.iter();
        ends.map(|blade| excursions(blade, at)).sum()
    });
    let carried = |blade: &Spawn| {
        let bare = Spawn {
            procs: Vec::new(),
            ..blade.clone()
        };
        let weighted = excursions(&bare, at);
        let share = bare.share.unwrap_or(1.);
        let hits = if share > 0. { weighted / share } else { 0. };
        weighted + hits * group
    };
    blades.iter().map(carried).sum()
}

const ATTACHMENT: &str = "attachment_malfunction";
const NANO: &str = "a_i_empowered_nanoblenders";
const BLENDERANG: &str = "blenderang";

/// The nodes that change what a cast makes or how its blades hit.
pub(super) const SHAPING: [&str; 7] = [
    "industrial_sized",
    "ragefueled_energy",
    "extra_cleaver_addon",
    "attachment_malfunction",
    "a_i_empowered_nanoblenders",
    "blenderang",
    "attachable_microblades",
];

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
    assert!(near(sim, 9.) && near(base, 9.), "sim {sim}, engine {base}");
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    let attach = |ranks: &Vec<(&str, u32)>| ranks.iter().any(|(id, _)| *id == ATTACHMENT);
    let plain: Vec<_> = shaping_pairs().into_iter().filter(|r| !attach(r)).collect();
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Attachment Malfunction with every other node that shapes the use but Blenderang (a known gap),
/// at the ranks `ends` picks of each: laying every excursion out is slow.
fn attachment_misses(ends: impl Fn(&str) -> Vec<u32>) -> Vec<String> {
    let partners = SHAPING
        .iter()
        .filter(|id| ![ATTACHMENT, BLENDERANG].contains(id));
    let sets: Vec<Vec<(&str, u32)>> = partners
        .flat_map(|&partner| {
            let ends = &ends;
            ends(ATTACHMENT).into_iter().flat_map(move |ra| {
                ends(partner)
                    .into_iter()
                    .map(move |rb| vec![(ATTACHMENT, ra), (partner, rb)])
            })
        })
        .collect();
    parity::set_misses(&sets, expected, engine)
}

#[test]
fn the_engine_follows_attachment_malfunction_with_each_node_at_its_highest_learnable_rank() {
    let learnable = |id: &str| top(id) - parity::GRANTED;
    let wrong = attachment_misses(|id| {
        if id == ATTACHMENT {
            vec![1, top(id)]
        } else {
            vec![learnable(id)]
        }
    });
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
#[ignore]
fn the_engine_follows_attachment_malfunction_with_each_node_at_every_pair_of_ranks() {
    let wrong = attachment_misses(|id| (1..=top(id)).collect());
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Whether a set holds a third node the products and pair rows leave a pass or a fraction of one
/// to: an excursion that turns a throw (Attachment Malfunction with Blenderang), excursions with
/// two more of Extra Cleaver Addon, Industrial Sized, Ragefueled Energy and the nanoblenders, or
/// Industrial Sized's bigger cleaver on more thrown blades or on the nanoblenders' fuller or
/// longer-lived groups.
fn a_known_gap(ranks: &[(&str, u32)]) -> bool {
    let has = |id: &str| ranks.iter().any(|&(node, rank)| node == id && rank > 0);
    let (industrial, ragefueled) = (has("industrial_sized"), has("ragefueled_energy"));
    let (extra, nano, thrown) = (has("extra_cleaver_addon"), has(NANO), has(BLENDERANG));
    let others = [extra, industrial, ragefueled, nano];
    let two_others = others.iter().filter(|&&n| n).count() >= 2;
    let excursions = has(ATTACHMENT) && ((thrown && !nano) || two_others);
    let grown = industrial && ((extra && thrown && !nano) || (nano && (extra || ragefueled)));
    excursions || grown
}

#[test]
fn the_engine_follows_every_set_of_the_nodes_that_shape_the_use_but_the_known_gaps() {
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let plain: Vec<Vec<(&str, u32)>> = sets.into_iter().filter(|s| !a_known_gap(s)).collect();
    assert_eq!(plain.len(), 64);
    let wrong = parity::set_misses(&plain, expected, engine);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn attachment_malfunction_turns_a_blenderang_throw_a_known_gap() {
    // Step_0 L0x1f-L0x20 fly a thrown blade's centre along direction, which an excursion
    // overwrites (L0x2a, L0x34): the game's throw turns toward the excursion and then home past
    // the player. The sim keeps the throw on the aim and the engine adds nothing for the pair.
    let ranks = [(ATTACHMENT, 5), (BLENDERANG, 3)];
    let (sim, engine) = (expected(&ranks), engine(&ranks));
    assert!(
        near(engine, 4.) && sim > engine,
        "sim {sim}, engine {engine}"
    );
}

#[test]
fn a_third_node_leaves_a_pass_to_the_products_and_pair_rows_a_known_gap() {
    // Industrial Sized's bigger cleaver lands one more pass of six thrown blades.
    let thrown = [
        ("industrial_sized", 5),
        ("extra_cleaver_addon", 2),
        (BLENDERANG, 3),
    ];
    let (sim, engine) = (expected(&thrown), self::engine(&thrown));
    assert!(
        near(sim, 13.) && near(engine, 12.),
        "sim {sim}, engine {engine}"
    );
    // The nanoblenders' longer-lived groups: Industrial Sized's passes no longer add up.
    let nano = [
        ("industrial_sized", 5),
        ("ragefueled_energy", 5),
        ("extra_cleaver_addon", 2),
        (NANO, 3),
    ];
    let (sim, engine) = (expected(&nano), self::engine(&nano));
    assert!(
        near(sim, 142.) && near(engine, 147.),
        "sim {sim}, engine {engine}"
    );
    // Excursions of fuller nanoblender groups.
    let excursions = [("extra_cleaver_addon", 2), (ATTACHMENT, 5), (NANO, 3)];
    let (sim, engine) = (expected(&excursions), self::engine(&excursions));
    assert!(
        near(sim, 95.5) && near(engine, 92.25),
        "sim {sim}, engine {engine}"
    );
}

/// The engine's hits per use with `duration` % of Skill Duration from outside the subtree.
fn engine_longer(ranks: &[(&str, u32)], duration: f32) -> f32 {
    let custom = [CustomStat {
        stat_key: "skill_duration".into(),
        value: duration.to_string(),
    }];
    let perf = parity::performance_with(CLASS, SKILL, ranks, None, &custom);
    perf.hits_per_cast.map_or(1., |hits| hits.1) as f32
}

#[test]
fn build_skill_duration_scales_the_engines_hits_a_pass_every_0_55_s_a_known_gap() {
    // hitModel: the destroyTimer's 5 s at a pass every 0.55 s, as the base's 9 hits. The spin
    // speeds up 0.0095 deg a Step, so a longer life adds more passes than that ratio does.
    for (duration, sim, engine) in [(8., 10., 10.), (25., 12., 11.), (50., 15., 14.)] {
        let got = (expected_longer(&[], duration), engine_longer(&[], duration));
        assert!(
            near(got.0, sim) && near(got.1, engine),
            "+{duration} %: {got:?}"
        );
    }
    // Ragefueled Energy's own Skill Duration stays in its rows, out of the ratio.
    let ragefueled = [("ragefueled_energy", 5)];
    assert!(near(engine_longer(&ragefueled, 0.), 14.));
    assert!(near(engine_longer(&ragefueled, 25.), 14. * 11. / 9.));
    // The throw comes home long before any destroyTimer, yet the ratio scales its hits.
    let thrown = [(BLENDERANG, 3)];
    assert!(near(expected_longer(&thrown, 50.), 4.));
    assert!(near(engine_longer(&thrown, 50.), 4. * 14. / 9.));
}

#[test]
#[ignore]
fn dump_the_sets() {
    let Ok(path) = std::env::var("HS_SETS_OUT") else {
        return;
    };
    let sets = parity::proc_sets(CLASS, SKILL, &SHAPING);
    let lines = sets.iter().map(|ranks| {
        let (sim, engine) = (expected(ranks), engine(ranks));
        let off = (sim - engine).abs() > 0.01 + sim.abs() / 1000.;
        format!("{off} {ranks:?}: sim {sim:.4}, engine {engine:.4}")
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("sets written");
}

#[test]
#[ignore]
fn dump_the_sims_hits() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let at: f32 = std::env::var("HS_DUMMY_AT").map_or(DUMMY, |v| v.parse().expect("a distance"));
    let sim = |ranks: &[(&str, u32)]| weighted_at(ranks, at, 0.);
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

/// Damage-weighted hits a cast lands on the dummy, aimed along +x.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    weighted_at(ranks, DUMMY, 0.)
}

/// The same with `duration` % of Skill Duration from outside the subtree.
fn expected_longer(ranks: &[(&str, u32)], duration: f32) -> f32 {
    let mods = Mods {
        duration_pct: duration,
        ..mods(ranks)
    };
    let made = with_mods(&mods, |tree| aimed(tree, [DUMMY, 0.], 0., &mut Odds));
    parity::weighted(&play_at(&made, DUMMY))
}

#[test]
#[ignore]
fn dump_the_durations() {
    let Ok(path) = std::env::var("HS_DURATIONS_OUT") else {
        return;
    };
    let lines = dps_builds().into_iter().map(|(name, ranks)| {
        let at = [0., 8., 25., 50., 100.].map(|d| format!("{:.3}", expected_longer(&ranks, d)));
        format!("{name}: {}", at.join(" "))
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("durations written");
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
fn dump_the_variants() {
    let Ok(path) = std::env::var("HS_VARIANTS_OUT") else {
        return;
    };
    let mut builds: Vec<(String, Vec<(&str, u32)>)> = vec![("base".into(), Vec::new())];
    for node in parity::nodes(CLASS, SKILL).iter().skip(1) {
        let id = node.id.as_str();
        builds.push((format!("{id} {}", top(id)), vec![(id, top(id))]));
    }
    for r in 1..=top(BLENDERANG) {
        builds.push((format!("blenderang {r}"), vec![(BLENDERANG, r)]));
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

/// Learned nodes and their ranks.
type Ranks = &'static [(&'static str, u32)];

/// The builds of the DPS table: the base, each node at its highest rank, the transformations'
/// lower ranks and a few builds.
fn dps_builds() -> Vec<(String, Vec<(&'static str, u32)>)> {
    let cleavers: Ranks = &[
        ("sharpened_cleavers", 5),
        ("industrial_sized", 5),
        ("ragefueled_energy", 5),
        ("extra_cleaver_addon", 2),
        ("obsidian_blades", 5),
    ];
    let nano: Ranks = &[
        ("a_i_empowered_nanoblenders", 3),
        ("extra_cleaver_addon", 2),
        ("industrial_sized", 5),
        ("ragefueled_energy", 5),
    ];
    let rang: Ranks = &[
        ("blenderang", 3),
        ("sharpened_cleavers", 5),
        ("industrial_sized", 5),
        ("extra_cleaver_addon", 2),
    ];
    let micro: Ranks = &[
        ("attachable_microblades", 3),
        ("extra_cleaver_addon", 2),
        ("ragefueled_energy", 5),
        ("attachment_malfunction", 5),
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
    for (node, below) in [
        ("extra_cleaver_addon", 2),
        ("a_i_empowered_nanoblenders", 3),
        ("blenderang", 3),
    ] {
        for r in 1..below {
            builds.push((format!("{node} {r}"), vec![(node, r)]));
        }
    }
    builds.push(("cleaver build".into(), cleavers.to_vec()));
    builds.push(("nano build".into(), nano.to_vec()));
    builds.push(("blenderang build".into(), rang.to_vec()));
    builds.push(("microblade build".into(), micro.to_vec()));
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
        let blades = perf
            .attack_damage
            .as_ref()
            .map_or(0, |a| a.projectile_count);
        format!(
            "DPS {name}: dps {dps:.0}, hits {:.3}, blades {blades}, rate {rate:.4}, sim {:.3}",
            engine(&ranks),
            expected(&ranks),
        )
    });
    std::fs::write(path, lines.collect::<Vec<_>>().join("\n")).expect("dps written");
}
