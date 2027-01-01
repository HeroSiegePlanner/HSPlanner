//! Nodes whose percent the game multiplies by a count (a volley's shots, the entities one of them
//! stands for, stacks), and nodes that keep only a share of the hit (`damage *= field × 0.01`).
use std::collections::HashMap;

use super::skills::{r_max, r_min, rg, StatMap};
use super::subskill::subskill_key;
use super::types::{CountSpec, SkillSpec};

const RETAINED: &str = "retained_damage_percent";
/// The stats that add to a count.
const COUNTED: [&str; 5] = [
    "projectile_count",
    "trail_count",
    "summon_max_amount",
    "sentry_max_amount",
    "max_skill_stacks",
];
/// The percents a count multiplies on a node that keeps no share of the hit.
const PERCENTS: [&str; 7] = [
    "conversion_max_mana",
    "conversion_skill_damage",
    "conversion_vitality",
    "of_total_damage",
    "subtree_damage",
    "subtree_damage_more",
    "subtree_damage_on_proc",
];

/// What the learned transformations make of a skill.
#[derive(Default)]
pub(crate) struct Transformed {
    /// The skill's scoped stats, when a transformation changes them.
    pub scoped: Option<StatMap>,
    /// Shots folded into the one projectile.
    pub volley: Option<f64>,
    /// The one entity stands for all the build could field.
    pub lone: bool,
}

/// `projectiles` and `entities`: what the build adds to the skill's own counts.
pub(crate) fn transformed(
    spec: &SkillSpec,
    subskill_ranks: &HashMap<String, u32>,
    scoped: &StatMap,
    projectiles: f64,
    entities: f64,
) -> Transformed {
    let rank = |id: &str| (subskill_ranks.get(&subskill_key(&spec.id, id)).copied()).unwrap_or(0);
    let counted = |count: &CountSpec| {
        let nodes = spec.subskills.iter().flatten();
        let added: f64 = (nodes.filter(|node| count.nodes.contains(&node.id)))
            .flat_map(|node| COUNTED.map(|key| node.planner_stat(key, rank(&node.id))))
            .sum();
        let items = match (count.items, count.entities) {
            (false, _) => 0.0,
            (true, false) => projectiles,
            (true, true) => entities,
        };
        count.base + added + items
    };
    let mut out = Transformed::default();
    let mut kept = 100.0;
    for node in spec.subskills.iter().flatten() {
        let rank = rank(&node.id);
        let count = node.dummy.as_ref().and_then(|dummy| dummy.count.as_ref());
        let share = node.planner_stat(RETAINED, rank);
        if rank == 0 || (share <= 0.0 && count.is_none()) {
            continue;
        }
        let times = count.map_or(1.0, |count| {
            let times = counted(count) * (1.0 + count.growth * f64::from(rank) / 100.0);
            if count.share {
                times.recip()
            } else {
                times
            }
        });
        out.lone |= count.is_some_and(|count| count.entities);
        let changed = out.scoped.get_or_insert_with(|| scoped.clone());
        if share <= 0.0 {
            for key in PERCENTS {
                let more = node.planner_stat(key, rank) * (times - 1.0);
                if more != 0.0 {
                    let held = rg(changed, key);
                    changed.insert(key.into(), (r_min(held) + more, r_max(held) + more));
                }
            }
            continue;
        }
        kept *= share / 100.0 * times;
        changed.insert(RETAINED.into(), (kept, kept));
        if count.is_some_and(|count| !count.entities) {
            out.volley = Some(times);
        }
    }
    out
}
