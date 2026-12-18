//! The gate on the preview's subskills: every node whose engine rows change a previewed skill's
//! hits is read by the skill's module or tests, or moves the preview's replay, or is skipped here
//! with the game's reason.
use super::TABLES;
use super::parity_tests as parity;
use crate::skill_preview::CLASSES;
use hsplanner_engine::calc::data;
use hsplanner_engine::calc::types::{SubskillDummySpec, SubskillNodeSpec};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/skill_mods");
/// The least change in hits a use that counts as a node moving them.
const MOVED: f32 = 1e-3;

/// Nodes the preview leaves on the engine's rows, as (skill, node, the game's reason).
const SKIPPED: &[(&str, &str, &str)] = &[
    (
        "zeal",
        "rapid_striking",
        "it adds a strike a rank to the series before Zeal's 1 s pause, so it changes how often \
         Zeal is used, not what a use hits; the engine folds the longer series into its hits_mult",
    ),
    (
        "odins_fury",
        "roaring_carnage",
        "it throws the enemies it hits into the air and on landing deals 75 %/r of all the damage \
         they took while airborne, so its hit is a share of whatever else lands in the lift, not \
         a hit of the burst's own",
    ),
    (
        "berserk",
        "graaaaagh",
        "it blasts only when a swing finds the Berserk stacks full and then empties them, so it \
         goes off once in the stack cycle of 8 + 3/r of Berserker's Insanity swings, not in a \
         use; the engine spreads the blast over the cycle as a share of each use",
    ),
    (
        "whirlwind",
        "airborne",
        "its Universal_Damage_Return_obj throws the enemies the wedge hits into the air and on \
         landing deals 40 %/r of all the damage they took while airborne, so its hit is a share \
         of whatever else lands in the lift, not a hit of the sweep's own",
    ),
    (
        "shockwave",
        "earthen_maelstrom",
        "its 6r more numb runs the doubling line to 2^11 segments a trail from rank 1, and every \
         segment turns max(20, 45 - 4 x its own count of turns) on as it makes the next, so no \
         two of them sit on one spot; from rank 2 a segment's 21 frames end before it has made \
         its numb's children, millions of objects past what the preview plays",
    ),
    (
        "charge",
        "forceful_grab",
        "it grabs the monsters on the charge's path and drags them along through the run, a pull \
         the fixed dummy cannot follow, and its damage lands only when the charge crashes into \
         terrain",
    ),
    (
        "crushing_lance",
        "annihilating_salvo",
        "S11 has its lances rain down around the landing spot, a layout the Sep 16 exe does not \
         have yet, so how many fall and how far out is unread",
    ),
    (
        "chainsaw_slash",
        "gas_to_the_chainsaws",
        "it refreshes a saw already stuck to the enemy instead of making one and blasts from its \
         tenth refresh on, so its hits follow how many attacks land on one enemy within the saw's \
         2 s",
    ),
    (
        "twisters",
        "winds_trajectory",
        "its twister turns to instance_nth_nearest(2), the next enemy past the one hit, which a \
         lone dummy does not have (ProjectileCollision13Shaman [649])",
    ),
    (
        "spirit_wolves",
        "ravaging_strike",
        "it fires only on an enemy that already bleeds (ProjectileCollision13Shaman [668], \
         EnemyGetBuff 3), and nothing applies a bite's own bleed before its collision list runs, so \
         it needs an earlier bite",
    ),
    (
        "storm_totem",
        "static_duality",
        "its 3r % roll makes a second, short-lived totem that shoots on its own alarm (Alarm_1 \
         L0x8-L0x1a): more shots a second, as Storm Master's totems, not more hits a shot",
    ),
    (
        "fire_totem",
        "multiplying_fire",
        "its 5r % roll on a hit makes another, short-lived totem at the enemy that shoots on its \
         own alarm (ProjectileCollision13Shaman [678]): more shots a second, as Fire Master's \
         totems, not more hits a shot",
    ),
    (
        "storm_totem",
        "connected_by_storm",
        "the cast links the new totem to the last one still standing (TalentsShaman \
         L0x4ca-L0x4d1), and one totem has none",
    ),
];

/// A file's text, or every file's in a folder.
fn read_all(path: &Path) -> String {
    match fs::read_dir(path) {
        Ok(entries) => entries
            .flatten()
            .map(|entry| read_all(&entry.path()))
            .collect(),
        Err(_) => fs::read_to_string(path).unwrap_or_default(),
    }
}

/// The text of a modelled `skill`'s own files: its module, its tests and its folder.
fn sources(class: &str, skill: &str) -> String {
    if !TABLES.into_iter().flatten().any(|(id, ..)| *id == skill) {
        return String::new();
    }
    let own = |name: &str| {
        name == skill || name == format!("{skill}.rs") || name.starts_with(&format!("{skill}_"))
    };
    [Path::new(ROOT).join(class), Path::new(ROOT).to_path_buf()]
        .iter()
        .filter_map(|dir| fs::read_dir(dir).ok())
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(own)
        })
        .map(|path| read_all(&path))
        .collect()
}

/// Mean damage-weighted hits of the uses the preview replays with only `ranks` learned.
fn replayed(skill: &str, ranks: &[(&str, u32)]) -> f32 {
    let Some(uses) = crate::skill_sim::uses(skill, &parity::mods(skill, ranks)) else {
        return 0.;
    };
    uses.iter().map(parity::weighted).sum::<f32>() / uses.len().max(1) as f32
}

/// Whether the node's engine rows may change the hits a use, its extra projectiles included.
fn counts(node: &SubskillNodeSpec) -> bool {
    let projectiles =
        |dummy: &SubskillDummySpec| dummy.effects.iter().any(|e| e.kind == "projectiles");
    node.counts_dummy_hits() || node.dummy.as_ref().is_some_and(projectiles)
}

/// Previewed nodes whose engine rows change the hits while the preview never reads them, by
/// class.
fn unmodelled() -> BTreeMap<&'static str, Vec<String>> {
    let mut out: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for class in CLASSES {
        for skill in data::get_skills_by_class(class) {
            let id = skill.id.as_str();
            if crate::skill_sim::skill(id).is_none() {
                continue;
            }
            let source = sources(class, id);
            let mut base = None;
            for node in skill.subskills.iter().flatten().filter(|node| counts(node)) {
                let named = source.contains(&format!("\"{}\"", node.id));
                let skipped = SKIPPED.iter().any(|&(s, n, _)| s == id && n == node.id);
                if named || skipped {
                    continue;
                }
                let (engine, sim) = *base.get_or_insert_with(|| {
                    (parity::engine_hits(class, id, &[]), replayed(id, &[]))
                });
                let ranks = [(node.id.as_str(), node.max_rank)];
                let engine_moves = (parity::engine_hits(class, id, &ranks) - engine).abs() > MOVED;
                if engine_moves && (replayed(id, &ranks) - sim).abs() <= MOVED {
                    out.entry(class)
                        .or_default()
                        .push(format!("{id}/{}", node.id));
                }
            }
        }
    }
    out
}

#[test]
fn every_node_that_changes_hits_moves_the_preview_or_is_skipped_with_a_reason() {
    let open = unmodelled();
    assert!(open.is_empty(), "{open:#?}");
}

#[test]
#[ignore]
fn print_unmodelled_nodes() {
    for (class, nodes) in unmodelled() {
        println!("{class} {}: {nodes:?}", nodes.len());
    }
}
