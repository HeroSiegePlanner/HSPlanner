use std::borrow::Cow;
use std::collections::HashMap;

use super::conditions::{is_condition_active, is_conditional_key};
pub use super::types::AmountSpec;
use super::types::{SkillSpec, UsePeriodSpec};

pub type StatMap = HashMap<String, f64>;

/// Triggers of a roll the game makes once a use, in its talent case, not on each hit.
const USE_TRIGGERS: [&str; 2] = ["on_cast", "on_attack"];
/// Keeps a duration × rate that lands on a whole number of uses from counting one more.
const USES_EPSILON: f64 = 1e-9;

#[derive(Debug, Clone, Default)]
pub struct SubskillEffect {
    pub base: HashMap<String, f64>,
    pub per_rank: HashMap<String, f64>,
}

#[derive(Debug, Clone)]
pub enum AppliedStateSpec {
    Name(String),
    Full {
        state: String,
        amount: Option<AmountSpec>,
        multiplies: bool,
    },
}

#[derive(Debug, Clone)]
pub struct SubskillProc {
    pub trigger: String,
    pub chance_base: f64,
    pub chance_per_rank: f64,
    pub effects: Option<SubskillEffect>,
    pub applies_states: Vec<AppliedStateSpec>,
    pub duration: Option<f64>,
    /// The node whose chance this proc adds to.
    pub raises: Option<String>,
}

impl SubskillProc {
    fn chance(&self, rank: u32) -> f64 {
        if rank == 0 {
            return 0.0;
        }
        self.chance_base + self.chance_per_rank * f64::from(rank)
    }

    pub fn rolls_once_a_use(&self) -> bool {
        is_use_trigger(&self.trigger)
    }
}

pub fn is_use_trigger(trigger: &str) -> bool {
    USE_TRIGGERS.contains(&trigger)
}

/// Whether a learned node of `skill` rolls a timed state once a use (a proc with a `duration`).
pub fn rolls_timed_states(skill: &SkillSpec, subskill_ranks: &HashMap<String, u32>) -> bool {
    skill.subskills.iter().flatten().any(|node| {
        let learned = subskill_ranks
            .get(&subskill_key(&skill.id, &node.id))
            .is_some_and(|rank| *rank > 0);
        let timed = (node.proc.as_ref())
            .is_some_and(|proc| proc.duration.is_some() && is_use_trigger(&proc.trigger));
        learned && timed
    })
}

#[derive(Debug, Clone, Default)]
pub struct SubskillNode {
    pub id: String,
    pub effects: Option<SubskillEffect>,
    pub proc: Option<SubskillProc>,
    pub local: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SubskillOwner {
    pub id: String,
    pub subskills: Vec<SubskillNode>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppliedStateInfo {
    pub state: String,
    pub trigger: String,
    pub chance: f64,
    pub amount: Option<f64>,
    /// The stat each point of which gives the amount.
    pub of: Option<String>,
    pub multiplies: bool,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SubtreeAggregation {
    pub stats: StatMap,
    pub proc_stats: StatMap,
    pub applied_states: Vec<AppliedStateInfo>,
}

/// Public contract: saved builds and share codes depend on the colon delimiter.
pub fn subskill_key(skill_id: &str, subskill_id: &str) -> String {
    format!("{}:{}", skill_id, subskill_id)
}

/// Whether a dummy effect's `requires` holds for the sibling nodes' ranks: `a` takes a learned
/// node, `a=n` one at rank n, `a|b` either, `!a|b` neither, and `&` joins clauses that must all
/// hold.
pub fn requires_hold(requires: Option<&str>, rank: impl Fn(&str) -> u32) -> bool {
    let holds = |id: &str| match id.split_once('=') {
        Some((id, at)) => at.parse().is_ok_and(|at: u32| rank(id) == at),
        None => rank(id) > 0,
    };
    requires.is_none_or(|requires| {
        requires.split('&').all(|clause| {
            let (unless, ids) = clause
                .strip_prefix('!')
                .map_or((false, clause), |ids| (true, ids));
            ids.split('|').any(holds) != unless
        })
    })
}

/// Share of a skill's hits that a state its use rolls (`chance_pct` once a use, lasting `duration`
/// seconds) is up for: the hit's own use and every earlier use the duration still reaches.
pub fn use_roll_uptime(chance_pct: f64, duration: f64, uses_per_sec: f64) -> f64 {
    let chance = (chance_pct / 100.0).clamp(0.0, 1.0);
    let uses = (duration * uses_per_sec.max(0.0) - USES_EPSILON)
        .ceil()
        .max(1.0);
    1.0 - (1.0 - chance).powf(uses)
}

/// `skill` with the use period its learned nodes set: the longest of their `use_frames` dummy
/// effects replaces `usePeriod.extraFrames`, with its `trigger` when it gives one, and makes a
/// skill without a use period a toggle.
pub fn learned_use_period<'a>(
    skill: &'a SkillSpec,
    subskill_ranks: &HashMap<String, u32>,
) -> Cow<'a, SkillSpec> {
    let rank = |id: &str| {
        let key = subskill_key(&skill.id, id);
        subskill_ranks.get(&key).copied().unwrap_or(0)
    };
    let learned = skill.subskills.iter().flatten().filter(|n| rank(&n.id) > 0);
    let set = learned
        .flat_map(|node| {
            let effects = node.dummy.iter().flat_map(|dummy| &dummy.effects);
            effects.map(move |effect| (effect, rank(&node.id)))
        })
        .filter(|(effect, _)| effect.kind == "use_frames")
        .filter(|(effect, _)| requires_hold(effect.requires.as_deref(), rank))
        .map(|(effect, at)| (effect.value_at(at), effect.trigger))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    let Some((frames, trigger)) = set else {
        return Cow::Borrowed(skill);
    };
    let period = (skill.use_period.clone()).unwrap_or_else(UsePeriodSpec::toggle);
    Cow::Owned(SkillSpec {
        use_period: Some(UsePeriodSpec {
            extra_frames: frames,
            trigger: trigger.or(period.trigger),
            ..period
        }),
        ..skill.clone()
    })
}

/// Effective tags after subskill transmutations (removes win over adds).
pub fn effective_skill_tags(
    skill_id: &str,
    base: &[String],
    subskill_ranks: &HashMap<String, u32>,
) -> Vec<String> {
    let Some(changes) = crate::calc::data::subskill_tag_changes(skill_id) else {
        return base.to_vec();
    };
    let mut adds: Vec<&String> = Vec::new();
    let mut removes: Vec<&String> = Vec::new();
    // GetTalentInfo uses the first learned transformation with replacement
    // tags. Blender's node 11 (Nanoblenders) keeps its orbital tags and takes
    // precedence over node 12 (Blenderang). Damage/haste effects still stack.
    let nano_tags = skill_id == "blender"
        && subskill_ranks
            .get(&subskill_key(skill_id, "a_i_empowered_nanoblenders"))
            .copied()
            .unwrap_or(0)
            > 0;
    for (sub_id, ch) in changes {
        if nano_tags && sub_id == "blenderang" {
            continue;
        }
        let key = subskill_key(skill_id, sub_id);
        if subskill_ranks.get(&key).copied().unwrap_or(0) == 0 {
            continue;
        }
        adds.extend(&ch.add);
        removes.extend(&ch.remove);
    }
    let mut tags = base.to_vec();
    for t in adds {
        if !tags.contains(t) {
            tags.push(t.clone());
        }
    }
    tags.retain(|t| !removes.contains(&t));
    tags
}

pub fn aggregate_subskill_stats(
    owner: &SubskillOwner,
    subskill_ranks: &HashMap<String, u32>,
    enemy_conditions: Option<&HashMap<String, bool>>,
) -> SubtreeAggregation {
    let mut stats: StatMap = HashMap::new();
    let mut proc_stats: StatMap = HashMap::new();
    let mut applied_states: Vec<AppliedStateInfo> = Vec::new();

    let rank_of = |id: &str| {
        let rank = subskill_ranks.get(&subskill_key(&owner.id, id));
        rank.copied().unwrap_or(0)
    };
    let raised = |id: &str| -> f64 {
        let procs = (owner.subskills.iter()).filter_map(|sub| Some((sub, sub.proc.as_ref()?)));
        (procs.filter(|(_, proc)| proc.raises.as_deref() == Some(id)))
            .map(|(sub, proc)| proc.chance(rank_of(&sub.id)))
            .sum()
    };

    let mut seconds = 0.0;
    for sub in &owner.subskills {
        let rank = rank_of(&sub.id);
        if rank == 0 {
            continue;
        }
        let rank_f = rank as f64;

        if let Some(effects) = sub.effects.as_ref() {
            // GetTalentCooldown assigns the seconds a node adds, so the last such node counts.
            let of = |map: &StatMap| map.get("cooldown_added").copied().unwrap_or(0.0);
            let added = of(&effects.base) + of(&effects.per_rank) * rank_f;
            if added > 0.0 {
                let replaced = std::mem::replace(&mut seconds, added);
                *stats.entry("cooldown_added".to_string()).or_insert(0.0) -= replaced;
            }
            let has_conditional = effects
                .base
                .keys()
                .chain(effects.per_rank.keys())
                .any(|k| is_conditional_key(k));

            if !has_conditional {
                apply_effect(&mut stats, effects, rank_f, 1.0);
            } else {
                let mut base_unc: HashMap<String, f64> = HashMap::new();
                let mut per_rank_unc: HashMap<String, f64> = HashMap::new();
                let mut base_cond: Vec<(String, f64)> = Vec::new();
                let mut per_rank_cond: Vec<(String, f64)> = Vec::new();

                for (k, v) in &effects.base {
                    if is_conditional_key(k) {
                        base_cond.push((k.clone(), *v));
                    } else {
                        base_unc.insert(k.clone(), *v);
                    }
                }
                for (k, v) in &effects.per_rank {
                    if is_conditional_key(k) {
                        per_rank_cond.push((k.clone(), *v));
                    } else {
                        per_rank_unc.insert(k.clone(), *v);
                    }
                }

                let unc_effect = SubskillEffect {
                    base: base_unc,
                    per_rank: per_rank_unc,
                };
                apply_effect(&mut stats, &unc_effect, rank_f, 1.0);

                for (k, v) in base_cond {
                    if is_condition_active(&k, enemy_conditions) {
                        *stats.entry(k).or_insert(0.0) += v;
                    }
                }
                for (k, v) in per_rank_cond {
                    if is_condition_active(&k, enemy_conditions) {
                        *stats.entry(k).or_insert(0.0) += v * rank_f;
                    }
                }
            }
        }

        if let Some(proc) = sub.proc.as_ref() {
            let chance = proc.chance(rank) + raised(&sub.id);
            let factor = chance / 100.0;

            if let Some(eff) = proc.effects.as_ref() {
                if factor > 0.0 {
                    apply_effect(&mut proc_stats, eff, rank_f, factor);
                }
            }

            for state in &proc.applies_states {
                match state {
                    AppliedStateSpec::Name(s) => {
                        applied_states.push(AppliedStateInfo {
                            state: s.clone(),
                            trigger: proc.trigger.clone(),
                            chance,
                            amount: None,
                            of: None,
                            multiplies: false,
                        });
                    }
                    AppliedStateSpec::Full {
                        state,
                        amount,
                        multiplies,
                    } => {
                        let amt = amount.as_ref().map(|a| a.at(rank));
                        let amt_normalized = amt.filter(|v| *v != 0.0);
                        applied_states.push(AppliedStateInfo {
                            state: state.clone(),
                            trigger: proc.trigger.clone(),
                            chance,
                            amount: amt_normalized,
                            of: amount.as_ref().and_then(|a| a.of.clone()),
                            multiplies: *multiplies,
                        });
                    }
                }
            }
        }
    }

    let mut combined = stats.clone();
    for (k, v) in &proc_stats {
        *combined.entry(k.clone()).or_insert(0.0) += v;
    }

    SubtreeAggregation {
        stats: combined,
        proc_stats,
        applied_states,
    }
}

fn apply_effect(out: &mut StatMap, effect: &SubskillEffect, rank: f64, multiplier: f64) {
    if rank <= 0.0 {
        return;
    }
    for (k, v) in &effect.base {
        *out.entry(k.clone()).or_insert(0.0) += v * multiplier;
    }
    for (k, v) in &effect.per_rank {
        *out.entry(k.clone()).or_insert(0.0) += v * rank * multiplier;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(base: &[(&str, f64)], per_rank: &[(&str, f64)]) -> SubskillEffect {
        SubskillEffect {
            base: base.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
            per_rank: per_rank.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        }
    }

    fn ranks(entries: &[(&str, &str, u32)]) -> HashMap<String, u32> {
        entries
            .iter()
            .map(|(skill, sub, r)| (subskill_key(skill, sub), *r))
            .collect()
    }

    fn enemy(entries: &[(&str, bool)]) -> HashMap<String, bool> {
        entries.iter().map(|(k, v)| (k.to_string(), *v)).collect()
    }

    // ---- subskill_key ----

    #[test]
    fn subskill_key_uses_colon_delimiter() {
        // Saved builds and share codes rely on this exact key.
        assert_eq!(subskill_key("fireball", "burn"), "fireball:burn");
        assert_eq!(subskill_key("", ""), ":");
    }

    // ---- aggregate_subskill_stats ----

    #[test]
    fn aggregate_empty_owner_returns_empty() {
        let owner = SubskillOwner {
            id: "x".into(),
            subskills: vec![],
        };
        let out = aggregate_subskill_stats(&owner, &HashMap::new(), None);
        assert!(out.stats.is_empty());
        assert!(out.proc_stats.is_empty());
        assert!(out.applied_states.is_empty());
    }

    #[test]
    fn aggregate_unallocated_subskills_skipped() {
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                effects: Some(effect(&[("life", 10.0)], &[])),
                ..Default::default()
            }],
        };
        let out = aggregate_subskill_stats(&owner, &HashMap::new(), None);
        assert!(out.stats.is_empty());
    }

    #[test]
    fn aggregate_base_only_effect() {
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                effects: Some(effect(&[("life", 10.0), ("mana", 5.0)], &[])),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 1)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.stats.get("life"), Some(&10.0));
        assert_eq!(out.stats.get("mana"), Some(&5.0));
    }

    #[test]
    fn aggregate_per_rank_scaled_by_rank() {
        // per_rank is multiplied by rank (NOT rank-1 like passive_stats).
        // rank=3, per_rank=5 → 15.
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                effects: Some(effect(&[], &[("life", 5.0)])),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 3)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.stats.get("life"), Some(&15.0));
    }

    #[test]
    fn aggregate_conditional_key_gated_off() {
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                effects: Some(effect(
                    &[("extra_damage_burning", 50.0), ("life", 10.0)],
                    &[],
                )),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 1)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.stats.get("life"), Some(&10.0));
        assert_eq!(out.stats.get("extra_damage_burning"), None);
    }

    #[test]
    fn aggregate_conditional_key_gated_on() {
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                effects: Some(effect(
                    &[("extra_damage_burning", 50.0), ("life", 10.0)],
                    &[("extra_damage_burning", 5.0)],
                )),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 3)]);
        let ec = enemy(&[("burning", true)]);
        let out = aggregate_subskill_stats(&owner, &r, Some(&ec));
        // burning active: base 50 + per_rank 5*3 = 65
        assert_eq!(out.stats.get("extra_damage_burning"), Some(&65.0));
        assert_eq!(out.stats.get("life"), Some(&10.0));
    }

    #[test]
    fn aggregate_proc_chance_and_effects() {
        // chance = 20 + 10*3 = 50; factor = 0.5
        // proc.per_rank life=20 * rank=3 * factor=0.5 = 30
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                proc: Some(SubskillProc {
                    trigger: "on_hit".into(),
                    chance_base: 20.0,
                    chance_per_rank: 10.0,
                    effects: Some(effect(&[], &[("life", 20.0)])),
                    applies_states: vec![],
                    duration: None,
                    raises: None,
                }),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 3)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.proc_stats.get("life"), Some(&30.0));
        assert_eq!(out.stats.get("life"), Some(&30.0));
    }

    #[test]
    fn aggregate_applies_states_string_form() {
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                proc: Some(SubskillProc {
                    trigger: "on_hit".into(),
                    chance_base: 25.0,
                    chance_per_rank: 0.0,
                    effects: None,
                    applies_states: vec![AppliedStateSpec::Name("burning".into())],
                    duration: None,
                    raises: None,
                }),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 2)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.applied_states.len(), 1);
        let info = &out.applied_states[0];
        assert_eq!(info.state, "burning");
        assert_eq!(info.trigger, "on_hit");
        assert_eq!(info.chance, 25.0);
        assert_eq!(info.amount, None);
    }

    #[test]
    fn aggregate_applies_states_full_with_amount() {
        // amount = 5 + 2*3 = 11
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                proc: Some(SubskillProc {
                    trigger: "on_hit".into(),
                    chance_base: 50.0,
                    chance_per_rank: 0.0,
                    effects: None,
                    applies_states: vec![AppliedStateSpec::Full {
                        state: "burning".into(),
                        amount: Some(AmountSpec {
                            base: Some(5.0),
                            per_rank: Some(2.0),
                            ..Default::default()
                        }),
                        multiplies: false,
                    }],
                    duration: None,
                    raises: None,
                }),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 3)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.applied_states[0].amount, Some(11.0));
    }

    #[test]
    fn aggregate_applies_states_zero_amount_collapses_to_none() {
        // TS `amount || undefined` collapses falsy 0 to None.
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                proc: Some(SubskillProc {
                    trigger: "on_hit".into(),
                    chance_base: 50.0,
                    chance_per_rank: 0.0,
                    effects: None,
                    applies_states: vec![AppliedStateSpec::Full {
                        state: "burning".into(),
                        amount: Some(AmountSpec {
                            base: Some(0.0),
                            per_rank: Some(0.0),
                            ..Default::default()
                        }),
                        multiplies: false,
                    }],
                    duration: None,
                    raises: None,
                }),
                ..Default::default()
            }],
        };
        let r = ranks(&[("fireball", "burn", 3)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.applied_states[0].amount, None);
    }

    #[test]
    fn aggregate_combined_stats_adds_proc_on_top() {
        // Deterministic + proc effects on the same key sum in the combined
        // output (matching TS `combined = { ...stats }; for procStats...`).
        let owner = SubskillOwner {
            id: "fireball".into(),
            subskills: vec![SubskillNode {
                id: "burn".into(),
                effects: Some(effect(&[("life", 10.0)], &[])),
                proc: Some(SubskillProc {
                    trigger: "on_hit".into(),
                    chance_base: 100.0,
                    chance_per_rank: 0.0,
                    effects: Some(effect(&[("life", 5.0)], &[])),
                    applies_states: vec![],
                    duration: None,
                    raises: None,
                }),
                local: false,
            }],
        };
        let r = ranks(&[("fireball", "burn", 1)]);
        let out = aggregate_subskill_stats(&owner, &r, None);
        assert_eq!(out.stats.get("life"), Some(&15.0));
        assert_eq!(out.proc_stats.get("life"), Some(&5.0));
    }

    #[test]
    fn a_roll_made_once_a_use_holds_its_state_over_the_uses_its_duration_reaches() {
        // 15% a use, 5 s, 0.8 uses a second: the hit's own use and the three before it.
        let four = 1.0 - 0.85_f64.powi(4);
        assert!((use_roll_uptime(15.0, 5.0, 0.8) - four).abs() < 1e-12);
        // A use rarer than the state lasts still carries its own roll.
        assert!((use_roll_uptime(20.0, 5.0, 1.0 / 6.75) - 0.2).abs() < 1e-12);
        assert_eq!(use_roll_uptime(175.0, 3.0, 2.0), 1.0);
    }

    #[test]
    fn an_amount_by_rank_holds_its_last_value_past_the_table() {
        let table = AmountSpec {
            by_rank: Some(vec![162.5, 400.0]),
            ..Default::default()
        };
        assert_eq!([1, 2, 5].map(|rank| table.at(rank)), [162.5, 400.0, 400.0]);
        let linear = AmountSpec {
            base: Some(5.0),
            per_rank: Some(2.0),
            ..Default::default()
        };
        assert_eq!(linear.at(3), 11.0);
    }

    #[test]
    fn a_projectile_table_holds_its_last_value_past_its_end() {
        use crate::calc::types::SubskillDummyEffect;
        let table = SubskillDummyEffect {
            kind: "set_hits".into(),
            by_rank: Some(vec![9.0]),
            by_projectiles: Some(vec![0.5, 0.75, 1.0]),
            ..Default::default()
        };
        assert_eq!(
            [0.0, 2.0, 7.0].map(|extra| table.value_with(1, extra)),
            [0.5, 1.0, 1.0]
        );
        let by_rank = SubskillDummyEffect {
            by_projectiles: None,
            ..table
        };
        assert_eq!(by_rank.value_with(1, 2.0), 9.0);
    }

    #[test]
    fn a_requirement_can_name_the_rank_a_sibling_must_have() {
        let rank = |id: &str| match id {
            "circle" => 2,
            "comets" => 1,
            _ => 0,
        };
        assert!(requires_hold(Some("circle=2"), rank));
        assert!(!requires_hold(Some("circle=1"), rank));
        assert!(requires_hold(Some("circle=1|circle=2"), rank));
        assert!(requires_hold(Some("!circle=3"), rank));
        assert!(requires_hold(Some("circle=2&comets"), rank));
        assert!(!requires_hold(Some("circle=2&!comets"), rank));
        assert!(!requires_hold(Some("forks"), rank));
        assert!(requires_hold(None, rank));
    }

    #[test]
    fn a_learned_node_sets_the_use_period_its_requires_allow() {
        use crate::calc::types::{
            SkillSpec, SubskillDummyEffect, SubskillDummySpec, SubskillNodeSpec, UsePeriodSpec,
        };
        let frames = |values: &[f64], requires: Option<&str>, trigger| SubskillDummyEffect {
            kind: "use_frames".into(),
            by_rank: Some(values.to_vec()),
            requires: requires.map(Into::into),
            trigger,
            ..Default::default()
        };
        let node = |id: &str, effect| SubskillNodeSpec {
            id: id.into(),
            max_rank: 2,
            dummy: Some(SubskillDummySpec {
                effects: vec![effect],
                ..Default::default()
            }),
            ..Default::default()
        };
        let dash = SkillSpec {
            id: "dash".into(),
            use_period: Some(UsePeriodSpec {
                kind: "charge".into(),
                extra_frames: 22.0,
                trigger: Some(false),
                note: None,
            }),
            subskills: Some(vec![
                node("through", frames(&[50.0], Some("!short"), None)),
                node("short", frames(&[29.0], Some("through"), None)),
                node("leap", frames(&[63.0, 64.0], None, Some(true))),
            ]),
            ..Default::default()
        };
        let period = |learned: &[(&str, u32)]| {
            let r = learned.iter().map(|(id, rank)| ("dash", *id, *rank));
            let spec = learned_use_period(&dash, &ranks(&r.collect::<Vec<_>>()));
            let period = spec.use_period.clone().expect("a use period");
            (period.extra_frames, period.trigger)
        };
        assert_eq!(period(&[]), (22.0, Some(false)));
        assert_eq!(period(&[("through", 1)]), (50.0, Some(false)));
        assert_eq!(period(&[("short", 1)]), (22.0, Some(false)));
        assert_eq!(period(&[("through", 1), ("short", 2)]), (29.0, Some(false)));
        // The longest period learned wins, with its trigger frames.
        assert_eq!(period(&[("through", 1), ("leap", 2)]), (64.0, Some(true)));
        assert!(matches!(
            learned_use_period(&dash, &HashMap::new()),
            std::borrow::Cow::Borrowed(_)
        ));
    }
}
