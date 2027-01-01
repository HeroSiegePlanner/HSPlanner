use super::skills::calculation::{
    number, range, scalar, scoped_inputs, stat_inputs, CalculationStep,
};
use std::collections::{HashMap, HashSet};

use serde::Serialize;

use super::data;
use super::defense::{DefenseInsight, EhpResult};
use super::granted_damage::{self, GrantedHit};
use super::rank::normalize_skill_name;
use super::skill_cost::SkillCost;
use super::skills::{
    ailment, compute_attack_skill_damage, compute_skill_damage, conversion, r_max, rg, total_stat,
    AttackKind, AttackSkillDamageBreakdown, AttackSkillInput, AttackSkillScaling, BonusSource,
    DamageFormula, DamageRow, Ranged, Skill as CalcSkill, SkillDamageBreakdown, SkillInput,
    StatMap, Weapon,
};
use super::stats::{
    augment_burst_key, compute_build_stats, AugmentUptimeScope, BuildStatsInput, ComputedStats,
    CrushingBlowScope, UseRateScope, CRUSHING_BLOW_KEY,
};
use super::subskill::{is_use_trigger, rolls_timed_states, subskill_key};
use super::types::{
    augment_toggle_key, AppliedStateValue, AugmentCalc, CustomStat, Inventory, SkillActivationKind,
    SkillKind, SkillSpec, TreeSocketContent,
};

/// A build can never execute the whole life bar; 90% keeps the multiplier finite.
const EXECUTE_MAX_PCT: f64 = 90.0;

/// Item and augment procs fire on this ICD even when their listed cooldown is shorter.
const ITEM_PROC_ICD_SECS: f64 = 1.5;

/// One game frame: a curse never ticks faster.
const FRAME_SECS: f64 = 1.0 / 60.0;

/// Config default when a build predates the per-kind rate knobs.
pub const DEFAULT_ENTITY_RATE: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
pub struct BuildPerformanceDeps<'a> {
    pub class_id: Option<&'a str>,
    pub level: u32,
    pub allocated_attrs: &'a HashMap<String, u32>,
    pub inventory: &'a Inventory,
    pub skill_ranks: &'a HashMap<String, u32>,
    pub subskill_ranks: &'a HashMap<String, u32>,
    pub active_aura_id: Option<&'a str>,
    pub active_buffs: &'a HashMap<String, bool>,
    pub custom_stats: &'a [CustomStat],
    pub allocated_tree_nodes: &'a HashSet<u32>,
    pub tree_socketed: &'a HashMap<u32, TreeSocketContent>,
    pub main_skill_id: Option<&'a str>,
    pub enemy_conditions: &'a HashMap<String, bool>,
    pub player_conditions: &'a HashMap<String, bool>,
    pub skill_projectiles: &'a HashMap<String, u32>,
    pub enemy_resistances: &'a HashMap<String, f64>,
    pub proc_toggles: &'a HashMap<String, bool>,
    pub kills_per_sec: f64,
    /// Attacks/casts per second of the entity itself, keyed by lowercase entity
    /// tag ("sentry", "summon", "guardian"). The game never exposes the base
    /// values, so they are Config knobs - one per kind, they are not the same
    /// thing.
    pub entity_rates: &'a HashMap<String, f64>,
    pub stack_counts: &'a HashMap<String, u32>,
    pub granted_skill_ranks: Option<&'a HashMap<String, Ranged>>,
    pub difficulty: Option<&'a str>,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildPerformance {
    #[serde(skip)]
    pub(crate) calculation: Vec<CalculationStep>,
    #[serde(skip)]
    pub(crate) calculation_sources: super::stats::SourceMap,
    pub attributes: HashMap<String, Ranged>,
    pub stats: HashMap<String, Ranged>,
    pub damage: Option<SkillDamageBreakdown>,
    pub attack_damage: Option<AttackSkillDamageBreakdown>,
    pub hit_dps_min: Option<f64>,
    pub hit_dps_max: Option<f64>,
    pub avg_hit_dps_min: Option<f64>,
    pub avg_hit_dps_max: Option<f64>,
    pub proc_dps_min: f64,
    pub proc_dps_max: f64,
    pub ailment_dps_min: Option<f64>,
    pub ailment_dps_max: Option<f64>,
    pub combined_dps_min: Option<f64>,
    pub combined_dps_max: Option<f64>,
    /// Factor already folded into `combined_dps_*`. Exported so a consumer that
    /// re-sums the DPS parts can reapply it instead of dropping execute.
    pub execute_mult: f64,
    pub active_skill_name: Option<String>,
    pub stats_combined: HashMap<String, Ranged>,
    pub diminished_raw: HashMap<String, Ranged>,
    pub item_skill_bonuses: HashMap<String, Ranged>,
    pub rank_bonuses: HashMap<String, Ranged>,
    /// How many entities the skill fields (1 + Maximum Sentry/Summon/Guardian
    /// Amount). Already folded into the DPS; exported so views can show it.
    pub entity_count: Option<Ranged>,
    /// How many times one cast hits the same target. Already folded into the DPS;
    /// exported so views can show it. `None` when the skill hits once.
    pub hits_per_cast: Option<Ranged>,
    pub ehp: EhpResult,
    pub defense_insights: Vec<DefenseInsight>,
    pub skill_costs: HashMap<String, SkillCost>,
}

fn skill_spec_to_calc_skill(spec: &SkillSpec) -> CalcSkill {
    let to_formula = |f: super::types::DamageFormulaSpec| DamageFormula {
        base: f.base,
        per_level: f.per_level,
    };
    CalcSkill {
        name: normalize_skill_name(&spec.name),
        tags: spec.tags.clone().unwrap_or_default(),
        damage_type: spec.damage_type.clone(),
        other_damage_types: spec.other_damage_types.clone(),
        summon_hit: spec.summon_hit.clone(),
        base_cooldown: spec.base_cooldown.unwrap_or(0.0),
        damage_formula: spec.damage_formula.map(to_formula),
        damage_per_rank: spec.damage_per_rank.as_ref().map(|rows| {
            rows.iter()
                .map(|r| DamageRow {
                    min: r.min,
                    max: r.max,
                })
                .collect()
        }),
        bonus_sources: (spec.bonus_sources.as_ref())
            .filter(|_| spec.form_raises().is_none())
            .map(|sources| {
                sources
                    .iter()
                    .filter_map(|b| match b.per.as_str() {
                        "attribute_point" => Some(BonusSource::AttributePoint {
                            source: normalize_skill_name(&b.source),
                            stat: b.stat.clone(),
                            value: b.value,
                        }),
                        "skill_level" => Some(BonusSource::SkillLevel {
                            source: normalize_skill_name(&b.source),
                            stat: b.stat.clone(),
                            value: b.value,
                        }),
                        _ => None,
                    })
                    .collect()
            })
            .unwrap_or_default(),
        attack_kind: spec.attack_kind.map(|k| match k {
            super::types::AttackKindSpec::Attack => AttackKind::Attack,
            super::types::AttackKindSpec::Spell => AttackKind::Spell,
        }),
        attack_scaling: spec.attack_scaling.as_ref().map(|s| AttackSkillScaling {
            weapon_bonus_scaling: s.weapon_bonus_scaling,
            weapon_subtree_scales_full_hit: s.weapon_subtree_scales_full_hit,
            weapon_percent: s.weapon_percent,
            crit_pool: s.crit_pool,
            weapon_elements: s.weapon_elements,
            percents_of: s.percents_of.as_deref().map(normalize_skill_name),
            bonus_stacks: s.bonus_stacks,
            weapon_damage_pct: s.weapon_damage_pct.map(to_formula),
            attack_rating_pct: s.attack_rating_pct.map(to_formula),
            critical_chance: s.critical_chance.map(to_formula),
            critical_damage: s.critical_damage.map(to_formula),
        }),
    }
}

/// Hits one target takes from a volley. A fan or arc lands only a couple of
/// its projectiles on a single enemy (`single_target_hit_cap`), and a wave
/// proc repeats the whole volley (`extra_volleys_pct`, already chance-weighted).
/// ReturnExtraSpellProjectiles: floor(n × (1 + pct/100)) when pct > 0, then + flat.
fn extra_spell_projectiles(count: u32, stats: &StatMap) -> u32 {
    let pct = r_max(rg(stats, "extra_spell_projectiles_pct"));
    let flat = r_max(rg(stats, "additional_spell_projectile"));
    let scaled = if pct > 0.0 {
        (count as f64 * (1.0 + pct / 100.0)).floor()
    } else {
        count as f64
    };
    (scaled + flat).max(0.0) as u32
}

fn effective_projectile_count(
    base: u32,
    subtree_stat: &dyn Fn(&str) -> f64,
    spell_extra: Option<&StatMap>,
) -> u32 {
    let transformed_count = subtree_stat("primary_projectile_count") as u32;
    let base = if transformed_count > 0 {
        transformed_count
    } else {
        base
    };
    let boosted = base + subtree_stat("projectile_count") as u32;
    let boosted = spell_extra.map_or(boosted, |stats| extra_spell_projectiles(boosted, stats));
    let cap = subtree_stat("single_target_hit_cap") as u32;
    let capped = if cap > 0 { boosted.min(cap) } else { boosted };
    // Whole hits; go f64 if a 1-projectile skill ever takes a wave node
    (capped as f64 * (1.0 + subtree_stat("extra_volleys_pct") / 100.0)).round() as u32
}

/// Hits a Player_Damage_Parent_obj child with a tick lands on a target that stays
/// inside it (METODA rule 20, tools/tick_hits.py). Step_0 checks collision before
/// the tick: a check runs every frame until contact, then every 3 frames; the tick
/// starts at 0, so the first call only reloads it and the first map clear comes
/// ceil(T) frames after activation, the next every ceil(T) + 1 frames.
/// `active` = frames from activation (deadly, 2 frames after creation) to destruction.
pub(crate) fn tick_hits(active: u32, tick_frames: f64, first_overlap: u32, max_ticks: u32) -> u32 {
    let (mut tick, mut cooldown, mut hit_map, mut hits, mut ticks) =
        (0.0_f64, 0u32, false, 0u32, 0u32);
    let mut deadly = true;
    for f in 0..active {
        cooldown = cooldown.saturating_sub(1);
        if deadly && cooldown == 0 && f >= first_overlap {
            cooldown = 3;
            if !hit_map {
                hits += 1;
                hit_map = true;
            }
        }
        let mut clear = false;
        if deadly && tick_frames > 0.0 {
            if tick > 0.0 {
                tick -= 1.0;
                if tick <= 0.0 {
                    ticks += 1;
                    if max_ticks > 0 && ticks >= max_ticks {
                        deadly = false;
                    } else {
                        clear = true;
                    }
                }
            } else {
                tick = tick_frames;
            }
        }
        if clear {
            hit_map = false;
        }
    }
    hits
}

/// Hits one target takes per cast. The damage object clears its hit list on its
/// tick (rule 20 count, `tick_hits`). Objects the game kills by animation or alarm
/// have no extracted lifetime and count as a single hit.
/// Allocated subskills' effects on the dummy hit model (dps_cards).
#[derive(Debug, Default)]
struct SubskillDummyAdjustment {
    /// Transformation: replaces the base hits per use.
    set_hits: Option<f64>,
    extra_per_use: f64,
    /// Fraction added per base hit (on-hit procs, splits).
    extra_per_hit: f64,
    hits_mult: f64,
    /// Extra projectiles whose hits an `extra_hits` effect already counts.
    covered_projectiles: f64,
    steps: Vec<String>,
}

/// `extra`: the use's projectiles past the skill's base count, items and nodes included.
fn subskill_dummy_adjustment(
    spec: &SkillSpec,
    subskill_ranks: &HashMap<String, u32>,
    weapon_kind: &str,
    extra: f64,
) -> SubskillDummyAdjustment {
    let mut adj = SubskillDummyAdjustment {
        hits_mult: 1.0,
        ..Default::default()
    };
    let mut chains = Chains::default();
    let mut cascade = false;
    let mut apart = false;
    for node in spec.subskills.iter().flatten() {
        let Some(dummy) = node
            .dummy
            .as_ref()
            .filter(|_| super::stats::attributes::node_weapon_ok(&spec.id, &node.id, weapon_kind))
        else {
            continue;
        };
        let rank = subskill_ranks
            .get(&subskill_key(&spec.id, &node.id))
            .copied()
            .unwrap_or(0);
        if rank == 0 {
            continue;
        }
        let covers = dummy
            .effects
            .iter()
            .any(|e| e.kind == "extra_hits" && e.replaces_projectile_hits);
        // Card hit numbers already include the node's own extra projectiles.
        if node.counts_dummy_hits() && !covers {
            adj.covered_projectiles += node.planner_stat("projectile_count", rank);
        }
        let rank_of = |id: &str| {
            subskill_ranks
                .get(&subskill_key(&spec.id, id))
                .copied()
                .unwrap_or(0)
        };
        for e in &dummy.effects {
            if !super::subskill::requires_hold(e.requires.as_deref(), rank_of) {
                continue;
            }
            let v = e.value_with(rank, extra);
            let proc = |hits| ChainProc {
                hits,
                base_only: e.base_only,
                absolute: e.absolute,
                count: e.count_at(rank),
                rolls: None,
            };
            let applied = match e.kind.as_str() {
                "set_hits" => {
                    adj.set_hits = Some(v);
                    true
                }
                "cascade" => {
                    cascade = true;
                    false
                }
                "chain_apart" => {
                    apart = true;
                    false
                }
                "hits_mult" if e.chain => {
                    join(
                        &mut chains.every_hit,
                        &node.id,
                        proc(v - 1.0),
                        e.rolls.as_deref(),
                    );
                    true
                }
                "extra_hits" if e.chain => {
                    join(&mut chains.per_hit, &node.id, proc(v), e.rolls.as_deref());
                    true
                }
                "extra_hits" if e.per.as_deref() != Some("hit") && e.rolls.is_some() => {
                    let rolls = e.rolls.as_deref().unwrap_or_default();
                    chains.sources.push((v, e.count_at(rank), rolls));
                    true
                }
                "hits_mult" => {
                    adj.hits_mult *= v;
                    true
                }
                "extra_hits" if e.per.as_deref() == Some("hit") => {
                    adj.extra_per_hit += v;
                    true
                }
                "extra_hits" => {
                    adj.extra_per_use += v;
                    true
                }
                "projectiles" if covers => {
                    adj.covered_projectiles += v;
                    false
                }
                _ => false,
            };
            if applied {
                adj.steps.push(format!(
                    "{} r{}: {} {}{} [{}]",
                    node.name,
                    rank,
                    e.kind,
                    number(v),
                    e.per
                        .as_deref()
                        .map(|p| format!(" per {}", p))
                        .unwrap_or_default(),
                    dummy.confidence.as_deref().unwrap_or("?")
                ));
            }
        }
    }
    if let Some(hits) = super::rebound::hits(spec, subskill_ranks).filter(|_| cascade) {
        adj.set_hits = Some(hits);
        adj.steps
            .push(format!("{} cascade: {}", spec.name, number(hits)));
    }
    let chain = spec.dummy_hits.as_ref().and_then(|d| d.chain);
    chains.apply(&mut adj, chain, apart);
    adj
}

/// One chain proc: the hits a rolling hit adds through it, whether only the skill's own objects
/// roll it, whether the cast fixes its damage, the hits its objects roll on (its hits when unset)
/// and the procs its objects may roll (bits; all the rest when unset).
#[derive(Debug, Clone, Copy, Default)]
struct ChainProc {
    hits: f64,
    base_only: bool,
    absolute: bool,
    count: Option<f64>,
    rolls: Option<u64>,
}

/// A learned chain proc: its node, its values and the procs its rows say its objects roll.
type Entry<'a> = (&'a str, ChainProc, Option<&'a [String]>);

/// The learned chain procs of a use: per base hit, as multipliers of every hit, and per-use
/// objects (their hits, their count and the per-hit procs they roll).
#[derive(Default)]
struct Chains<'a> {
    per_hit: Vec<Entry<'a>>,
    every_hit: Vec<Entry<'a>>,
    sources: Vec<(f64, Option<f64>, &'a [String])>,
}

impl Chains<'_> {
    /// `chain`: the base's chain share; `apart`, a node sets it rolling the procs on its own.
    fn apply(&self, adj: &mut SubskillDummyAdjustment, chain: Option<f64>, apart: bool) {
        let all = |list: &[Entry]| (1u64 << list.len()) - 1;
        let per_hit = resolved(&self.per_hit);
        let rolled = chain_hits(&per_hit, all(&self.per_hit));
        // A base with a chain is one hit and its chain.
        match chain {
            None => adj.extra_per_hit += rolled,
            Some(_) if apart => adj.extra_per_use += 2.0 * rolled,
            Some(share) => adj.extra_per_use += riding(&per_hit, share) - share,
        }
        adj.hits_mult *= 1.0 + chain_hits(&resolved(&self.every_hit), all(&self.every_hit));
        for &(hits, count, rolls) in &self.sources {
            let (relative, absolute) = chain_parts(&per_hit, bits(&self.per_hit, rolls));
            adj.extra_per_use += hits * (1.0 + relative) + count.unwrap_or(hits) * absolute;
        }
    }
}

/// Hits a base hit adds through `procs` with its chain of `share` rolled after them, so what each
/// makes from the hit makes a chain too.
fn riding(procs: &[ChainProc], share: f64) -> f64 {
    let chain = ChainProc {
        hits: share,
        absolute: true,
        count: Some(1.0),
        ..ChainProc::default()
    };
    let all: Vec<ChainProc> = procs.iter().copied().chain([chain]).collect();
    chain_hits(&all, (1u64 << all.len()) - 1)
}

/// The bits of the procs in `list` that `ids` names.
fn bits(list: &[Entry], ids: &[String]) -> u64 {
    (list.iter().enumerate())
        .filter(|(_, (id, ..))| ids.iter().any(|known| known == id))
        .fold(0, |mask, (i, _)| mask | (1u64 << i))
}

/// The procs of `list`, each with the procs its objects roll turned into bits.
fn resolved(list: &[Entry]) -> Vec<ChainProc> {
    let with_rolls = |(_, proc, rolls): &Entry| ChainProc {
        rolls: rolls.map(|ids| bits(list, ids)),
        ..*proc
    };
    list.iter().map(with_rolls).collect()
}

/// `proc` joins the procs of `node`, adding to its other learned rows.
fn join<'a>(
    procs: &mut Vec<Entry<'a>>,
    node: &'a str,
    proc: ChainProc,
    rolls: Option<&'a [String]>,
) {
    match procs.iter_mut().find(|(id, ..)| *id == node) {
        Some((_, known, known_rolls)) => {
            known.hits += proc.hits;
            known.count = match (known.count, proc.count) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            };
            *known_rolls = known_rolls.or(rolls);
        }
        None => procs.push((node, proc, rolls)),
    }
}

/// Hits one rolling hit adds through the chain procs `rollable` (a bit each) leaves it.
fn chain_hits(procs: &[ChainProc], rollable: u64) -> f64 {
    let (relative, absolute) = chain_parts(procs, rollable);
    relative + absolute
}

/// The hits one rolling hit adds through `rollable`: those scaled by its damage, and those an
/// absolute proc deals whatever rolled it. What a proc makes rolls the rest of `rollable` but the
/// skill-only procs and any outside its own `rolls`, as InheritModifiers drops its own roll.
fn chain_parts(procs: &[ChainProc], rollable: u64) -> (f64, f64) {
    let skill_only = (procs.iter().enumerate())
        .filter(|(_, p)| p.base_only)
        .fold(0, |mask, (i, _)| mask | (1u64 << i));
    let rolled = (0..procs.len()).filter(|&i| rollable & (1u64 << i) != 0);
    rolled.fold((0.0, 0.0), |(relative, absolute), i| {
        let p = procs[i];
        let left = rollable & !(1u64 << i) & !skill_only & p.rolls.unwrap_or(u64::MAX);
        let (child_relative, child_absolute) = chain_parts(procs, left);
        let own = p.hits * (1.0 + child_relative);
        let counted = p.count.unwrap_or(p.hits) * child_absolute;
        if p.absolute {
            (relative, absolute + own + counted)
        } else {
            (relative + own, absolute + counted)
        }
    })
}

fn hits_per_cast(spec: Option<&SkillSpec>, duration_bonus: Ranged) -> Ranged {
    let Some(model) = spec.and_then(|s| s.hit_model.as_ref()) else {
        return (1.0, 1.0);
    };
    let (Some(tick), Some(lifetime)) = (model.tick_frequency, model.lifetime) else {
        return (1.0, 1.0);
    };
    if tick <= 0.0 || lifetime <= 0.0 {
        return (1.0, 1.0);
    }
    // An object always lands at least one hit, even below -100% duration.
    // A destroyTimer that runs out sets alarm[10] = 1; Alarm_10 starts the fade 2 frames later.
    let fade_delay = if model.fade_frames > 0 { 2.0 } else { 0.0 };
    let hits = |bonus: f64| {
        let life_frames = (lifetime * (1.0 + bonus / 100.0) * 60.0).round()
            + fade_delay
            + f64::from(model.fade_frames);
        let active = (life_frames - 2.0).max(1.0) as u32;
        (tick_hits(active, tick * 60.0, 0, 0) as f64).max(1.0)
    };
    (hits(duration_bonus.0), hits(duration_bonus.1))
}

/// A refreshing curse (Static Shock): ticks per second × the uptime recasts keep; copies only refresh it.
fn curse_dps(
    spec: &SkillSpec,
    scoped: &StatMap,
    duration_bonus: Ranged,
    tick: Ranged,
    uses: Ranged,
) -> Option<(Ranged, CalculationStep)> {
    let (every, lasts) = spec.dot_tick_seconds.zip(spec.effect_duration)?;
    let pulse = rg(scoped, "aura_pulse_speed");
    let dps = |tick: f64, pulse: f64, bonus: f64, uses: f64| {
        let period = (every * (1.0 - pulse / 100.0)).max(FRAME_SECS);
        let uptime = (lasts * (1.0 + bonus / 100.0) * uses).clamp(0.0, 1.0);
        tick / period * uptime
    };
    let total = (
        dps(tick.0, pulse.0, duration_bonus.0, uses.0),
        dps(tick.1, pulse.1, duration_bonus.1, uses.1),
    );
    let step = CalculationStep::new(
        "Curse damage over time",
        format!(
            "{} per tick / ({}s × (1 − {}% Aura Pulse Speed / 100)) × min(1, {}s × (1 + {}% duration / 100) × {} uses/s); recasts refresh the curse",
            range(tick),
            number(every),
            range(pulse),
            number(lasts),
            range(duration_bonus),
            range(uses)
        ),
        total,
    );
    Some((total, step))
}

/// Attack entities use their own action rate. A declared cooldown gates player
/// attacks just as it gates spells; weapon attack speed does not shorten it.
fn attack_action_rate_override(
    spec: &SkillSpec,
    tags: &[String],
    stats: &StatMap,
    scoped: &StatMap,
    entity_rates: &HashMap<String, f64>,
) -> Option<Ranged> {
    if let Some(kind) = super::affix_tags::entity_tag_for(tags) {
        let rate = super::skill_cost::entity_rate(kind, tags, stats, entity_rates);
        return Some((rate.min.max(0.0), rate.max.max(0.0)));
    }
    if let Some(rate) = super::skill_cost::game_use_rate(spec, stats, scoped) {
        return Some(rate);
    }
    let cooldown = super::skill_cost::effective_cooldown(spec, scoped)?;
    let haste = rg(stats, "skill_haste");
    let gate = super::skill_cost::cooldown_rate(spec, cooldown, haste);
    if spec.id == "blender" {
        return Some(gate);
    }
    let base = rg(stats, "attacks_per_second");
    let ias = total_stat(stats, "increased_attack_speed");
    let rate = |b: f64, i: f64| super::skills::attack_rate(b.max(0.0), i).max(0.0);
    Some((
        gate.0.min(rate(base.0, ias.0)),
        gate.1.min(rate(base.1, ias.1)),
    ))
}

/// Trigger cadence is independent of the damage dealt by the triggered skill.
/// Incoming-hit/block events have no supplied rate yet and retain their legacy
/// one-event/s estimate; outgoing events use the modeled build's own cadence.
fn proc_trigger_rate(trigger: &str, actions: Ranged, contacts: Ranged, kills: f64) -> Ranged {
    match trigger {
        "on_hit" => contacts,
        "on_cast" | "on_attack" => actions,
        "on_kill" => (kills.max(0.0), kills.max(0.0)),
        _ => (1.0, 1.0),
    }
}

fn global_proc_trigger_rate(
    trigger: &str,
    activation: Option<SkillActivationKind>,
    actions: Ranged,
    contacts: Ranged,
    kills: f64,
) -> Ranged {
    let eligible_actions = match (trigger, activation) {
        ("on_cast", Some(SkillActivationKind::Cast))
        | ("on_attack", Some(SkillActivationKind::Attack)) => actions,
        _ => (0.0, 0.0),
    };
    proc_trigger_rate(trigger, eligible_actions, contacts, kills)
}

/// Share of time each switched-on augment buff is up: procs per second (capped by
/// the item-proc cooldown) × its duration. Only buffs below full uptime are listed.
fn augment_buff_uptimes(
    deps: &BuildPerformanceDeps<'_>,
    activation: Option<SkillActivationKind>,
    actions: Ranged,
    contacts: Ranged,
) -> HashMap<String, Ranged> {
    let mut out = HashMap::new();
    for eq in deps.inventory.values() {
        let Some(aug_ref) = eq.augment.as_ref() else {
            continue;
        };
        // A full-stack burst: one stack per hit fills it, then it lasts its duration.
        if let Some(aug) = data::get_augment(&aug_ref.id) {
            let tier = aug.tier(aug_ref.level);
            if let (Some(stacks), Some(duration)) = (
                aug.burst_stacks,
                tier.filter(|t| t.burst.is_some())
                    .and_then(|t| t.proc_duration_sec),
            ) {
                let uptime = |hits: f64| {
                    if hits > 0.0 {
                        duration / (stacks / hits + duration)
                    } else {
                        0.0
                    }
                };
                out.insert(
                    augment_burst_key(&aug.id),
                    (uptime(contacts.0), uptime(contacts.1)),
                );
            }
        }
        let Some(aug) = data::get_augment(&aug_ref.id).filter(|a| a.calc == AugmentCalc::Toggle)
        else {
            continue;
        };
        let on = deps
            .player_conditions
            .get(&augment_toggle_key(&aug.id))
            .copied()
            .unwrap_or(false);
        let Some(tier) = aug.tier(aug_ref.level).filter(|_| on) else {
            continue;
        };
        let (Some(chance), Some(duration)) = (tier.proc_chance, tier.proc_duration_sec) else {
            continue;
        };
        if !matches!(
            aug.trigger.as_str(),
            "on_attack" | "on_cast" | "on_strike" | "on_hit" | "on_spell_hit" | "on_kill"
        ) {
            continue;
        }
        let rate = augment_trigger_rate(
            &aug.trigger,
            activation,
            actions,
            contacts,
            deps.kills_per_sec,
        );
        let interval = aug.proc_cooldown.unwrap_or(0.0).max(ITEM_PROC_ICD_SECS);
        let stacks = tier.meta.get("max_stacks").copied().unwrap_or(1.0);
        let uptime = |rate: f64| {
            let one = ((rate * chance / 100.0).min(1.0 / interval) * duration).min(1.0);
            stacked_uptime(one, stacks)
        };
        let uptime = (uptime(rate.0), uptime(rate.1));
        if uptime.0 < 1.0 || uptime.1 < 1.0 {
            out.insert(aug.id.clone(), uptime);
        }
    }
    out
}

/// Mean share of a refreshing buff: every further stack needs another proc inside the window.
fn stacked_uptime(one: f64, stacks: f64) -> f64 {
    let stacks = stacks.max(1.0) as i32;
    (1..=stacks).map(|k| one.powi(k)).sum::<f64>() / f64::from(stacks)
}

/// Strike and attack procs need an attack skill; spell-hit and cast procs a cast.
fn augment_trigger_rate(
    trigger: &str,
    activation: Option<SkillActivationKind>,
    actions: Ranged,
    contacts: Ranged,
    kills: f64,
) -> Ranged {
    let attack = activation == Some(SkillActivationKind::Attack);
    let cast = activation == Some(SkillActivationKind::Cast);
    match trigger {
        "on_attack" if attack => actions,
        "on_cast" if cast => actions,
        "on_strike" | "on_hit" if attack => contacts,
        "on_spell_hit" if cast => contacts,
        "on_kill" => (kills.max(0.0), kills.max(0.0)),
        _ => (0.0, 0.0),
    }
}

/// The equipped weapon's own damage roll.
fn equipped_weapon(deps: &BuildPerformanceDeps<'_>) -> Option<Weapon> {
    let base = data::get_item(&deps.inventory.get("weapon")?.base_id)?;
    Some(Weapon {
        name: base.name.clone(),
        damage_min: base.damage_min?,
        damage_max: base.damage_max?,
    })
}

/// The steps behind a proc's own hit, each named after the proc.
fn nested_steps<'a>(
    proc: &'a str,
    steps: &'a [CalculationStep],
) -> impl Iterator<Item = CalculationStep> + 'a {
    steps.iter().map(move |step| {
        CalculationStep::new(
            format!("{proc} · {}", step.label()),
            step.expression(),
            step.value(),
        )
    })
}

fn proc_trigger_assumption(trigger: &str) -> &'static str {
    match trigger {
        "on_hit" | "on_cast" | "on_attack" | "on_kill" => "",
        _ => " (estimate: incoming event rate is not configured)",
    }
}

/// The rolls one contact of the main skill makes to apply ailments. A roll made once a use
/// counts as the chance each of its `contacts_per_use` would need. A node whose damage
/// belongs to a separate object burns with that object, not with the skill's own hits.
fn subtree_applications(
    spec: &SkillSpec,
    subskill_ranks: &HashMap<String, u32>,
    enemy_conditions: &HashMap<String, bool>,
    stats: &StatMap,
    contacts_per_use: f64,
    built_in: Option<ailment::Application>,
) -> Vec<ailment::Application> {
    let separate = |id: &str| {
        let node = spec.subskills.iter().flatten().find(|node| node.id == id);
        let states = node.and_then(|node| node.proc.as_ref()?.applies_states.as_ref());
        (states.into_iter().flatten())
            .any(|state| matches!(state, AppliedStateValue::Full { off_target, .. } if *off_target))
    };
    let mut owner = super::stats::skill_spec_to_subskill_owner(spec);
    owner.subskills.retain(|node| !separate(&node.id));
    let agg =
        super::subskill::aggregate_subskill_stats(&owner, subskill_ranks, Some(enemy_conditions));
    let (raises, shares): (Vec<_>, Vec<_>) =
        (agg.applied_states.into_iter()).partition(|applied| applied.multiplies);
    let raised = |state: &str| {
        let of_state = raises.iter().filter(|raise| raise.state == state);
        1.0 + (of_state.filter_map(|raise| Some(raise.amount? * raise.chance.min(100.0))))
            .sum::<f64>()
            / 1e4
    };
    (shares.into_iter())
        .filter_map(|applied| {
            let once = (applied.chance / 100.0).clamp(0.0, 1.0);
            let chance = if is_use_trigger(&applied.trigger) && contacts_per_use > 0.0 {
                1.0 - (1.0 - once).powf(1.0 / contacts_per_use)
            } else {
                once
            };
            let of = (applied.of).map_or(1.0, |key| stats.get(&key).map_or(0.0, |v| v.1));
            Some(ailment::Application {
                state: applied.state,
                chance,
                share: applied.amount? * of / 100.0,
            })
        })
        .chain(built_in)
        .map(|roll| ailment::Application {
            share: roll.share * raised(&roll.state),
            ..roll
        })
        .collect()
}

struct ProcContext<'a> {
    computed: &'a ComputedStats,
    deps: BuildPerformanceDeps<'a>,
    skill_ranks_by_name: &'a HashMap<String, f64>,
    skills_by_name: &'a HashMap<String, CalcSkill>,
    all_class_skills: &'a [SkillSpec],
    empty_scoped: &'a StatMap,
}

fn append_subskill_notes(
    skill: &SkillSpec,
    ranks: &HashMap<String, u32>,
    steps: &mut Vec<CalculationStep>,
) {
    for node in skill.subskills.as_deref().unwrap_or(&[]) {
        if ranks
            .get(&subskill_key(&skill.id, &node.id))
            .copied()
            .unwrap_or(0)
            > 0
        {
            if let Some(note) = node.calculation_note.as_deref() {
                // The dps_cards dummy model now counts these contacts.
                let note = if node.counts_dummy_hits()
                    && note.contains("excluded from displayed DPS")
                {
                    format!("{} Superseded: the dps_cards dummy model counts these contacts (see Subskill dummy effects).", note)
                } else {
                    note.to_string()
                };
                steps.push(CalculationStep::new(
                    format!("Model note · {}", node.name),
                    note,
                    (0.0, 0.0),
                ));
            }
        }
    }
    if matches!(skill.id.as_str(), "envenom" | "toxic_remains") {
        steps.push(CalculationStep::new("Amazon proc estimate", "The configured trigger and target-contact coverage have not yet been verified in the executable. Proc DPS remains provisional.", (0.0, 0.0)));
    }
    if skill.id == "spearnage" {
        steps.push(CalculationStep::new("Spearnage physical estimate", "The elemental damage formula is verified. The physical base/bonus composition and repeated spear contacts still require verification; combined DPS remains provisional.", (0.0, 0.0)));
    }
}

/// Item proc rows shown in the Config view.
pub fn item_cast_toggle_key(base_id: &str, target_name_norm: &str) -> String {
    format!("cast:{base_id}:{target_name_norm}")
}

enum ProcTargetDamage {
    Elemental(SkillDamageBreakdown),
    Attack(AttackSkillDamageBreakdown),
}

impl ProcTargetDamage {
    fn avg_min(&self) -> i64 {
        match self {
            Self::Elemental(damage) => damage.avg_min,
            Self::Attack(damage) => damage.combined_avg_min,
        }
    }

    fn avg_max(&self) -> i64 {
        match self {
            Self::Elemental(damage) => damage.avg_max,
            Self::Attack(damage) => damage.combined_avg_max,
        }
    }

    fn calculation(&self) -> &[CalculationStep] {
        match self {
            Self::Elemental(damage) => damage.calculation(),
            Self::Attack(damage) => damage.calculation(),
        }
    }
}

/// What the learned nodes make of `spec`, its projectile setting and its entities counted.
fn transformed_skill(
    spec: &SkillSpec,
    deps: &BuildPerformanceDeps<'_>,
    scoped: &StatMap,
    stats: &StatMap,
) -> super::transformation::Transformed {
    let own = spec.base_projectiles.unwrap_or(1);
    let set = deps.skill_projectiles.get(&spec.id).copied();
    let tags = spec.tags.as_deref().unwrap_or_default();
    let entities = super::affix_tags::sum_for(super::types::AffixEffect::MaxAmount, tags, stats).1;
    super::transformation::transformed(
        spec,
        deps.subskill_ranks,
        scoped,
        f64::from(set.unwrap_or(own)) - f64::from(own),
        entities.max(0.0),
    )
}

fn proc_target_damage(
    ctx: &ProcContext<'_>,
    target_name_norm: &str,
    rank_override: Option<f64>,
) -> Option<ProcTargetDamage> {
    let target_spec = ctx
        .all_class_skills
        .iter()
        .find(|s| normalize_skill_name(&s.name) == target_name_norm)
        .or_else(|| {
            // An explicit item cast can invoke a skill from another class.
            // Class and subtree procs still require a skill in their own class.
            rank_override?;
            data::data()
                .skills_by_class
                .values()
                .flatten()
                .find(|s| normalize_skill_name(&s.name) == target_name_norm)
        })?;
    let foreign = ctx.deps.class_id != Some(target_spec.class_id.as_str());
    let rank = match rank_override {
        Some(r) => r,
        None => match ctx
            .deps
            .skill_ranks
            .get(&target_spec.id)
            .copied()
            .unwrap_or(0)
        {
            0 => return None,
            r => r as f64,
        },
    };
    // Rebuild the target's context from the original inputs. Subtracting a
    // finalized main-skill bonus cannot reverse attribute scaling, diminishing
    // returns or other derived stats, and would leak them into the target.
    let target_computed = (foreign || ctx.deps.main_skill_id != Some(target_spec.id.as_str()))
        .then(|| compute_stats_for_skill(&ctx.deps, (!foreign).then_some(target_spec.id.as_str())));
    let computed = target_computed.as_ref().unwrap_or(ctx.computed);
    let scoped = if foreign {
        ctx.empty_scoped
    } else {
        computed
            .skill_scoped
            .get(&target_spec.id)
            .unwrap_or(ctx.empty_scoped)
    };
    let transformed = if foreign {
        Default::default()
    } else {
        transformed_skill(target_spec, &ctx.deps, scoped, &computed.stats)
    };
    let scoped = transformed.scoped.as_ref().unwrap_or(scoped);
    let subtree_stat = |key: &str| -> f64 { r_max(rg(scoped, key)).max(0.0) };
    let mut target_calc = skill_spec_to_calc_skill(target_spec);
    if !foreign {
        target_calc.tags = super::subskill::effective_skill_tags(
            &target_spec.id,
            &target_calc.tags,
            ctx.deps.subskill_ranks,
        );
    }
    let (conversions, conversion_steps) =
        conversion::resolve_with_calculation(scoped, &computed.attributes, &computed.stats);
    let hit_scoped = conversions.settle(scoped);
    let input = SkillInput {
        skill: &target_calc,
        allocated_rank: rank,
        attributes: &computed.attributes,
        stats: &computed.stats,
        skill_ranks_by_name: ctx.skill_ranks_by_name,
        item_skill_bonuses: &computed.item_skill_bonuses,
        enemy_conditions: ctx.deps.enemy_conditions,
        enemy_resistances: ctx.deps.enemy_resistances,
        skills_by_name: ctx.skills_by_name,
        projectile_count: match transformed.volley {
            Some(_) => 1,
            None => effective_projectile_count(
                ctx.deps
                    .skill_projectiles
                    .get(&target_spec.id)
                    .copied()
                    .unwrap_or_else(|| target_spec.base_projectiles.unwrap_or(1)),
                &subtree_stat,
                target_spec
                    .uses_extra_spell_projectiles
                    .then_some(&computed.stats),
            ),
        },
        of_total_damage: r_max(rg(scoped, "of_total_damage")),
        scoped: &hit_scoped,
        conversion_flat: conversions.flat,
        conversion_skill_damage_pct: conversions.skill_damage_pct,
    };
    let mut damage = match rank_override {
        Some(rank) => super::skills::damage::compute_skill_damage_at_rank(&input, rank),
        None => compute_skill_damage(&input),
    };
    let mut context_steps = Vec::new();
    if !foreign {
        append_subskill_notes(target_spec, ctx.deps.subskill_ranks, &mut context_steps);
    }
    if let Some(damage) = damage
        .as_mut()
        .filter(|_| target_spec.class_id == "amazon" && subtree_stat("wave_count") > 0.0)
    {
        let waves = 1.0 + subtree_stat("wave_count");
        damage.avg_min = (damage.avg_min as f64 * waves).floor() as i64;
        damage.avg_max = (damage.avg_max as f64 * waves).floor() as i64;
        context_steps.push(CalculationStep::new("Amazon proc wave contact estimate", "Assumes one target contact per wave; each hit keeps its own damage, while expected proc damage counts all waves", (waves, waves)));
    }
    scoped_inputs(&mut context_steps, scoped);
    context_steps.extend(conversion_steps);
    if target_calc.attack_kind == Some(AttackKind::Attack) {
        let weapon = equipped_weapon(&ctx.deps);
        let attack_input = AttackSkillInput {
            action_rate_override: Some((1.0, 1.0)),
            skill: &target_calc,
            allocated_rank: rank,
            attributes: &computed.attributes,
            stats: &computed.stats,
            skill_ranks_by_name: ctx.skill_ranks_by_name,
            skills_by_name: ctx.skills_by_name,
            item_skill_bonuses: &computed.item_skill_bonuses,
            enemy_conditions: ctx.deps.enemy_conditions,
            enemy_resistances: ctx.deps.enemy_resistances,
            weapon: weapon.as_ref(),
            poison_breakdown: damage.as_ref(),
            scoped: &hit_scoped,
            projectile_count: input.projectile_count,
            of_total_damage: input.of_total_damage,
            conversion_flat: if damage.is_some() {
                0.0
            } else {
                conversions.flat
            },
        };
        let mut attack = match rank_override {
            Some(rank) => {
                super::skills::attack::compute_attack_skill_damage_at_rank(&attack_input, rank)
            }
            None => compute_attack_skill_damage(&attack_input),
        }?;
        if let Some(damage) = damage {
            context_steps.extend(damage.calculation);
        }
        attack.calculation.splice(0..0, context_steps);
        return Some(ProcTargetDamage::Attack(attack));
    }
    let mut damage = damage?;
    damage.calculation.splice(0..0, context_steps);
    Some(ProcTargetDamage::Elemental(damage))
}

fn compute_stats_for_skill(
    deps: &BuildPerformanceDeps<'_>,
    main_skill_id: Option<&str>,
) -> ComputedStats {
    let stats_input = BuildStatsInput {
        class_id: deps.class_id,
        level: deps.level,
        allocated_attrs: deps.allocated_attrs,
        inventory: deps.inventory,
        skill_ranks: deps.skill_ranks,
        active_aura_id: deps.active_aura_id,
        active_buffs: deps.active_buffs,
        custom_stats: deps.custom_stats,
        allocated_tree_nodes: deps.allocated_tree_nodes,
        tree_socketed: deps.tree_socketed,
        player_conditions: deps.player_conditions,
        subskill_ranks: deps.subskill_ranks,
        enemy_conditions: deps.enemy_conditions,
        stack_counts: deps.stack_counts,
        granted_skill_ranks: deps.granted_skill_ranks,
        main_skill_id,
        difficulty: deps.difficulty,
        entity_rates: deps.entity_rates,
    };
    compute_build_stats(&stats_input)
}

pub fn compute_build_performance(deps: &BuildPerformanceDeps<'_>) -> BuildPerformance {
    performance_from_stats(deps, compute_stats_for_skill(deps, deps.main_skill_id))
}

/// Native callers retain the primary stat result for its source breakdown.
/// The legacy entry point follows this same calculation path.
pub(crate) fn performance_from_stats(
    deps: &BuildPerformanceDeps<'_>,
    computed: ComputedStats,
) -> BuildPerformance {
    let all_class_skills: &[SkillSpec] = match deps.class_id {
        Some(cid) => data::get_skills_by_class(cid),
        None => &[],
    };
    let active_skill: Option<&SkillSpec> = deps.main_skill_id.and_then(|mid| {
        all_class_skills
            .iter()
            .filter(|s| s.kind == SkillKind::Active || s.pulse_frames.is_some())
            .find(|s| s.id == mid)
    });
    let learned = active_skill.map(|s| super::subskill::learned_use_period(s, deps.subskill_ranks));
    let active_skill: Option<&SkillSpec> = learned.as_deref();
    let unavailable_reason = active_skill.and_then(|s| {
        super::skills::requirements::unmet_requirement(
            s,
            deps.inventory,
            deps.subskill_ranks,
            computed
                .stats
                .get("skill_restrictions_removed")
                .is_some_and(|v| v.1 > 0.0),
        )
    });
    let active_rank = active_skill
        .filter(|_| unavailable_reason.is_none())
        .and_then(|s| deps.skill_ranks.get(&s.id).copied())
        .unwrap_or(0);

    let item_skill_bonuses = &computed.item_skill_bonuses;
    let skill_ranks_by_name: HashMap<String, f64> = all_class_skills
        .iter()
        .map(|s| {
            (
                normalize_skill_name(&s.name),
                deps.skill_ranks.get(&s.id).copied().unwrap_or(0) as f64,
            )
        })
        .collect();
    let skills_by_name: HashMap<String, CalcSkill> = all_class_skills
        .iter()
        .map(|s| (normalize_skill_name(&s.name), skill_spec_to_calc_skill(s)))
        .collect();

    // Skill-scoped subtree values never enter the shared stat map; the stats
    // pass parks them here, already scoped to the main skill.
    let empty_scoped: StatMap = StatMap::new();
    let main_scoped: &StatMap = deps
        .main_skill_id
        .and_then(|id| computed.skill_scoped.get(id))
        .unwrap_or(&empty_scoped);
    let transformed = active_skill.map_or_else(Default::default, |s| {
        transformed_skill(s, deps, main_scoped, &computed.stats)
    });
    let volley = transformed.volley;
    let main_scoped = transformed.scoped.as_ref().unwrap_or(main_scoped);
    let subtree_stat = |key: &str| -> f64 { r_max(rg(main_scoped, key)).max(0.0) };
    // Subskills whose hits the dps_cards dummy model counts, or whose damage the game keeps
    // to their own objects, drop the planner's of_total_damage stand-in.
    let weapon_kind = super::stats::equipped_weapon_kind(deps.inventory);
    let dummy_replaced = |key: &str| -> f64 {
        active_skill
            .filter(|s| s.dummy_hits.is_some())
            .map_or(0.0, |s| {
                s.subskills
                    .iter()
                    .flatten()
                    .filter(|n| n.counts_dummy_hits() || n.owns_damage())
                    .filter(|n| {
                        super::stats::attributes::node_weapon_ok(&s.id, &n.id, &weapon_kind)
                    })
                    .map(|n| {
                        let rank = deps
                            .subskill_ranks
                            .get(&subskill_key(&s.id, &n.id))
                            .copied()
                            .unwrap_or(0);
                        n.planner_stat(key, rank)
                    })
                    .sum()
            })
    };
    let dummy_replaced_of_total = dummy_replaced("of_total_damage");
    let active_of_total_damage =
        r_max(rg(main_scoped, "of_total_damage")) - dummy_replaced_of_total;
    let mut calculation = Vec::new();
    if dummy_replaced_of_total != 0.0 {
        calculation.push(CalculationStep::new(
            "Subskill of-total replaced",
            format!("{}% of_total_damage from subskills whose contacts the dps_cards dummy model counts, or whose damage stays on their own objects, is left out", number(dummy_replaced_of_total)),
            (dummy_replaced_of_total, dummy_replaced_of_total),
        ));
    }
    let owned_skill_damage = active_skill.map_or(0.0, |s| {
        let key = format!(
            "{}_skill_damage",
            s.damage_type.as_deref().unwrap_or_default()
        );
        let owned = s.subskills.iter().flatten().filter(|n| n.owns_damage());
        owned
            .map(|n| {
                let rank = deps.subskill_ranks.get(&subskill_key(&s.id, &n.id));
                n.planner_stat(&key, rank.copied().unwrap_or(0))
            })
            .sum()
    });
    if owned_skill_damage != 0.0 {
        calculation.push(CalculationStep::new(
            "Subskill damage on its own objects",
            format!("{}% skill damage from subskills whose damage the game keeps to their own objects stays out of the hit; their dummy hits carry it", number(owned_skill_damage)),
            (owned_skill_damage, owned_skill_damage),
        ));
    }
    if let Some(reason) = unavailable_reason {
        calculation.push(CalculationStep::new(
            "Skill unavailable",
            reason,
            (0.0, 0.0),
        ));
    }
    if let Some(skill) = active_skill.filter(|_| active_rank > 0) {
        append_subskill_notes(skill, deps.subskill_ranks, &mut calculation);
    }
    scoped_inputs(&mut calculation, main_scoped);
    // A verified secondary coefficient is not an extra primary hit. Until the
    // collision/lifetime audit supplies its contact model, expose its exclusion
    // instead of silently treating its percentage as primary increased damage.
    if let Some(skill) = active_skill.filter(|_| active_rank > 0) {
        let pending: &[&str] = match skill.id.as_str() {
            "fireball" => &[
                "mark_of_doom",
                "splitfire",
                "path_of_destruction",
                "fireflies",
            ],
            "storm_bolt" => &[
                "unleash_discharge",
                "storm_breeds_storm",
                "bouncing_charge",
                "storm_claw",
                "magnetize",
            ],
            _ => &[],
        };
        for node in skill.subskills.as_deref().unwrap_or(&[]) {
            if pending.contains(&node.id.as_str())
                && !node.counts_dummy_hits()
                && deps
                    .subskill_ranks
                    .get(&subskill_key(&skill.id, &node.id))
                    .copied()
                    .unwrap_or(0)
                    > 0
            {
                calculation.push(CalculationStep::new(
                    format!("Secondary DPS not yet modeled · {}", node.name),
                    "Secondary/rebound contacts and modifier inheritance still require verification; excluded from displayed DPS. Confirmed primary-hit bonuses are calculated separately.",
                    (0.0, 0.0),
                ));
            }
        }
    }
    // Nanoblenders carry the case's blades in each of their 2 + rank groups; the dummy rows
    // count their hits (crates/planner/src/skill_mods/blender.rs).
    let nano_rank = deps
        .subskill_ranks
        .get(&subskill_key("blender", "a_i_empowered_nanoblenders"))
        .copied()
        .unwrap_or(0)
        .min(3);
    let is_blender = active_skill.is_some_and(|s| s.id == "blender");
    let circle_of_slugs =
        active_skill.is_some_and(|s| s.id == "buckshot") && subtree_stat("wave_count") > 0.0;
    let nanoblenders = is_blender && nano_rank > 0;
    let blender_cast_rate = is_blender.then(|| {
        let haste = rg(&computed.stats, "skill_haste");
        let scoped = rg(main_scoped, "skill_haste");
        // GetTalentCooldown: Blenderang lowers the 8 s base through cooldown_reduction_pct.
        let cooldown = active_skill
            .and_then(|s| super::skill_cost::effective_cooldown(s, main_scoped))
            .or_else(|| active_skill.and_then(|s| s.base_cooldown))
            .unwrap_or(8.0)
            .max(0.001);
        super::skill_cost::cooldown_rate(
            active_skill.unwrap(),
            cooldown,
            (haste.0 + scoped.0, haste.1 + scoped.1),
        )
    });
    let effective_projectiles: Option<u32> = active_skill.map(|s| {
        let base = deps
            .skill_projectiles
            .get(&s.id)
            .copied()
            .unwrap_or_else(|| s.base_projectiles.unwrap_or(if is_blender { 2 } else { 1 }));
        if nanoblenders {
            let groups = 2 + nano_rank;
            // The subtree currently stores group count alongside extra blades.
            // Remove that contribution before multiplying these separate axes.
            let blades = base + (subtree_stat("projectile_count") - groups as f64).max(0.0) as u32;
            let count = groups * blades.max(1);
            calculation.push(CalculationStep::new("Nanoblender blades", format!("{} small blenders × {} blades; their hits on the dummy come from the dummy rows", groups, blades.max(1)), scalar(count as f64)));
            return count;
        }
        if let Some(shots) = volley {
            calculation.push(CalculationStep::new(
                "Volley folded into one projectile",
                format!("its share of the hit counts all {} shots", number(shots)),
                scalar(1.0),
            ));
            return 1;
        }
        if circle_of_slugs {
            // The projectiles spread through 360 degrees. Each has its own
            // hit list, but that does not mean every projectile hits one target.
            // Separate the verified wave count from an explicit spatial model.
            calculation.push(CalculationStep::new(
                "Circle of Slugs contact estimate",
                format!(
                    "Estimated: one projectile hits the target per wave; 1 + {} additional waves. Angular projectiles are not guaranteed single-target contacts; target size and position change overlap",
                    number(subtree_stat("wave_count"))
                ),
                scalar(1.0 + subtree_stat("wave_count")),
            ));
            return 1;
        }
        let count = effective_projectile_count(
            base,
            &subtree_stat,
            s.uses_extra_spell_projectiles.then_some(&computed.stats),
        );
        calculation.push(CalculationStep::new("Effective projectiles", format!("round(({} base + {} subtree{}, capped at {} when nonzero) × (1 + {}% extra volleys / 100)); damage uses at least 1", base, number(subtree_stat("projectile_count")), if s.uses_extra_spell_projectiles { format!(", then floor(n × (1 + {}% extra spell projectiles)) + {} additional", number(r_max(rg(&computed.stats, "extra_spell_projectiles_pct"))), number(r_max(rg(&computed.stats, "additional_spell_projectile")))) } else { String::new() }, number(subtree_stat("single_target_hit_cap")), number(subtree_stat("extra_volleys_pct"))), scalar(count.max(1) as f64)));
        count
    });
    // dps_cards hit model: hits one use lands on the training dummy. The damage
    // breakdown keeps its whole volley; the hits factor rescales it.
    let dummy_hits = active_skill.and_then(|s| s.dummy_hits.as_ref());

    let active_calc_skill: Option<&CalcSkill> =
        active_skill.and_then(|s| skills_by_name.get(&normalize_skill_name(&s.name)));
    // Subskill transmutations rewrite the main skill's tags (e.g. Ancient
    // Device turns Death from Above into a Sentry).
    let effective_skill: Option<CalcSkill> = match (active_skill, active_calc_skill) {
        (Some(spec), Some(calc_skill)) => {
            let mut skill = calc_skill.clone();
            skill.tags =
                super::subskill::effective_skill_tags(&spec.id, &skill.tags, deps.subskill_ranks);
            Some(skill)
        }
        _ => None,
    };
    let active_calc_skill: Option<&CalcSkill> = effective_skill.as_ref();
    let is_attack_skill = active_calc_skill.and_then(|s| s.attack_kind) == Some(AttackKind::Attack);

    let weapon_for_attack = is_attack_skill.then(|| equipped_weapon(deps)).flatten();

    let (conversions, conversion_steps) =
        conversion::resolve_with_calculation(main_scoped, &computed.attributes, &computed.stats);
    let hit_scoped = conversions.settle(main_scoped);

    calculation.extend(conversion_steps);

    let mut echo_damage = None;
    let mut damage: Option<SkillDamageBreakdown> = match (active_calc_skill, active_rank > 0) {
        (Some(calc_skill), true) => {
            let input = SkillInput {
                skill: calc_skill,
                allocated_rank: active_rank as f64,
                attributes: &computed.attributes,
                stats: &computed.stats,
                skill_ranks_by_name: &skill_ranks_by_name,
                item_skill_bonuses,
                enemy_conditions: deps.enemy_conditions,
                enemy_resistances: deps.enemy_resistances,
                skills_by_name: &skills_by_name,
                projectile_count: effective_projectiles.unwrap_or(1),
                of_total_damage: active_of_total_damage,
                scoped: &hit_scoped,
                conversion_flat: conversions.flat,
                conversion_skill_damage_pct: conversions.skill_damage_pct,
            };
            let damage = compute_skill_damage(&input);
            let echo_stat = rg(&computed.stats, "temporal_echo_damage");
            let echo_max = echo_stat.0.abs().max(echo_stat.1.abs());
            let echo_min = if echo_stat.0 <= 0.0 && echo_stat.1 >= 0.0 {
                0.0
            } else {
                echo_stat.0.abs().min(echo_stat.1.abs())
            };
            // A pulsing aura never passes through TalentUseClass, so it never echoes.
            if echo_max > 0.0
                && active_skill.is_none_or(|s| s.pulse_frames.is_none())
                && super::affix_tags::has_tag(&calc_skill.tags, "Spell")
            {
                if is_attack_skill || super::affix_tags::is_entity(&calc_skill.tags) {
                    calculation.push(CalculationStep::new(
                        "Temporal Echo not yet modeled",
                        "Every sixth qualifying use creates a repeat; weapon-based Spell attacks and entity deployment still require verification",
                        scalar(0.0),
                    ));
                } else if let Some(primary) = damage.as_ref() {
                    let ranks = (
                        (primary.effective_rank_min * (1.0 + echo_min / 100.0))
                            .floor()
                            .max(1.0),
                        (primary.effective_rank_max * (1.0 + echo_max / 100.0))
                            .floor()
                            .max(1.0),
                    );
                    echo_damage = super::skills::damage::compute_repeated_skill_damage_at_rank(
                        &input, ranks.0,
                    )
                    .zip(
                        super::skills::damage::compute_repeated_skill_damage_at_rank(
                            &input, ranks.1,
                        ),
                    )
                    .map(|(min, max)| (min, max, echo_min > 0.0));
                    calculation.push(CalculationStep::new(
                        "Temporal Echo effective rank",
                        format!("max(1, floor({} effective skill rank × (1 + {}% absolute Echo stat / 100))); rank bonuses are not added again", range((primary.effective_rank_min, primary.effective_rank_max)), range((echo_min, echo_max))),
                        ranks,
                    ));
                }
            }
            damage
        }
        _ => None,
    };

    // Attack-kind skills reuse the elemental `damage` breakdown above and layer
    // weapon physical + attacks-per-second on top.
    let mut attack_damage: Option<AttackSkillDamageBreakdown> =
        match (active_calc_skill, active_rank > 0, is_attack_skill) {
            (Some(calc_skill), true, true) => {
                let input = AttackSkillInput {
                    of_total_damage: active_of_total_damage,
                    action_rate_override: active_skill.and_then(|spec| {
                        attack_action_rate_override(
                            spec,
                            &calc_skill.tags,
                            &computed.stats,
                            main_scoped,
                            deps.entity_rates,
                        )
                    }),
                    skill: calc_skill,
                    allocated_rank: active_rank as f64,
                    attributes: &computed.attributes,
                    stats: &computed.stats,
                    skill_ranks_by_name: &skill_ranks_by_name,
                    skills_by_name: &skills_by_name,
                    item_skill_bonuses,
                    enemy_conditions: deps.enemy_conditions,
                    weapon: weapon_for_attack.as_ref(),
                    enemy_resistances: deps.enemy_resistances,
                    poison_breakdown: damage.as_ref(),
                    scoped: &hit_scoped,
                    projectile_count: effective_projectiles.unwrap_or(1),
                    // The elemental breakdown already consumed the conversion;
                    // adding it to the physical swing too would count it twice.
                    conversion_flat: if damage.is_some() {
                        0.0
                    } else {
                        conversions.flat
                    },
                };
                compute_attack_skill_damage(&input)
            }
            _ => None,
        };

    let stat = |key: &str| computed.stats.get(key).copied().unwrap_or((0.0, 0.0));
    let entity_tags: &[String] = active_calc_skill.map(|s| s.tags.as_slice()).unwrap_or(&[]);
    let entity_kind = super::affix_tags::entity_tag_for(entity_tags);
    let is_entity = entity_kind.is_some();
    // Explosive Kunai is thrown at weapon attack speed; FCR never touches it.
    let (eff_cast_min, eff_cast_max) = if unavailable_reason.is_some() {
        (Some(0.0), Some(0.0))
    } else if let Some(kind) = entity_kind {
        // The entity swings on its own cadence; player FCR / attack speed stay out of it.
        let swing =
            super::skill_cost::entity_rate(kind, entity_tags, &computed.stats, deps.entity_rates);
        stat_inputs(
            &mut calculation,
            &computed.stats,
            super::affix_tags::keys_for(super::types::AffixEffect::AttackSpeed, entity_tags),
        );
        stat_inputs(
            &mut calculation,
            &computed.stats,
            [format!("{}_attack_rate_fixed", kind.to_lowercase())],
        );
        calculation.push(CalculationStep::new("Entity actions per second", format!("{} configured/default base × (1 + {}% entity attack speed / 100); a fixed-rate subtree overrides this", number(swing.base), range(super::affix_tags::sum_for(super::types::AffixEffect::AttackSpeed, entity_tags, &computed.stats))), (swing.min, swing.max)));
        (Some(swing.min), Some(swing.max))
    } else {
        let (base_rate, rate_bonus) = if active_skill.is_some_and(|s| s.uses_attack_speed) {
            (
                Some(r_max(stat("attacks_per_second"))),
                total_stat(&computed.stats, "increased_attack_speed"),
            )
        } else if active_skill.is_some_and(|s| s.uses_skill_haste) {
            // Cooldown-gated cast: one cast per cooldown, and skill haste is what shortens it.
            (
                active_skill.and_then(|s| {
                    super::skill_cost::effective_cooldown(s, main_scoped)
                        .map(|cd| 1.0 / cd)
                        .or(s.base_cast_rate)
                }),
                (stat("skill_haste").0 * 0.5, stat("skill_haste").1 * 0.5),
            )
        } else {
            (
                active_skill.and_then(|s| s.base_cast_rate),
                total_stat(&computed.stats, "faster_cast_rate"),
            )
        };
        let base_rate_min = if active_skill.is_some_and(|s| s.uses_attack_speed) {
            Some(stat("attacks_per_second").0)
        } else {
            base_rate
        };
        // Game rates: attacks add IAS on ≤0.75 APS, casts add FCR/100 to
        // abilityCastSpeed, haste scales the cooldown rate; the skill's own speed multiplies after.
        let scale = |r: f64, bonus: f64, more: f64| -> f64 {
            let rate = match active_skill {
                Some(s) if s.uses_attack_speed => super::skills::attack_rate(r, bonus),
                Some(s) if s.uses_skill_haste => r * (1.0 + bonus / 100.0),
                _ => r + bonus / 100.0,
            };
            (rate * (1.0 + more / 100.0)).max(0.0)
        };
        let more = match active_skill {
            Some(s) if s.uses_attack_speed => {
                let mut merged = computed.stats.clone();
                merged.insert(
                    "skill_attack_speed_more".into(),
                    rg(main_scoped, "skill_attack_speed_more"),
                );
                super::skills::attack_speed_more(&merged)
            }
            _ => (0.0, 0.0),
        };
        let animation_rate = (
            base_rate_min.map(|r| scale(r, rate_bonus.0, more.0)),
            base_rate.map(|r| scale(r, rate_bonus.1, more.1)),
        );
        let cooldown =
            active_skill.and_then(|s| super::skill_cost::effective_cooldown(s, main_scoped));
        let effective_rate = if let Some(cooldown) = cooldown {
            let haste = stat("skill_haste");
            let gate = super::skill_cost::cooldown_rate(active_skill.unwrap(), cooldown, haste);
            // usesSkillHaste already selected the cooldown as its base. Other
            // declared base rates remain an animation/action-speed ceiling.
            if active_skill.is_some_and(|s| s.uses_skill_haste) {
                (Some(gate.0), Some(gate.1))
            } else {
                (
                    Some(animation_rate.0.map_or(gate.0, |r| r.min(gate.0))),
                    Some(animation_rate.1.map_or(gate.1, |r| r.min(gate.1))),
                )
            }
        } else {
            animation_rate
        };
        let period = active_skill.and_then(|s| s.use_period.as_ref());
        let toggle = period.filter(|p| p.is_toggle()).map(|p| {
            format!(
                "60 / {} frames of the toggle; cast speed and cooldown do not apply",
                number(p.extra_frames)
            )
        });
        // Skills with a speed path from the game data: the game's own gating
        // (cooldown floor, skill haste, use animation, leap flight).
        let effective_rate = match active_skill
            .and_then(|s| super::skill_cost::game_use_rate(s, &computed.stats, main_scoped))
        {
            Some(rate) => {
                let spec = active_skill.unwrap();
                let speed = super::skill_cost::sequence_speed(spec, &computed.stats, main_scoped);
                let text = match &toggle {
                    Some(text) => text.clone(),
                    None => format!(
                        "S = {} ({} path); min(cooldown floor or hasted cooldown, use animation 60 / (ceil(72/S) + 1){}{})",
                        range(speed),
                        spec.speed_path.as_deref().unwrap_or("cast"),
                        if super::skill_cost::animation_locked(spec) { "" } else { " — exempt: Movement/Blink" },
                        spec.use_period.as_ref().map_or(String::new(), |p| if p.trigger == Some(false) {
                            format!(", {} {} frames", p.kind, number(p.extra_frames))
                        } else {
                            format!(", {} flight {} frames after floor(24/S) + 1 trigger frames", p.kind, number(p.extra_frames))
                        })
                    ),
                };
                calculation.push(CalculationStep::new("Game use rate", text, rate));
                (Some(rate.0), Some(rate.1))
            }
            None => effective_rate,
        };
        let effective_rate = match active_skill
            .and_then(|s| super::skill_cost::pulse_rate(s, main_scoped))
        {
            Some(rate) => {
                calculation.push(CalculationStep::new(
                    "Aura pulse rate",
                    format!(
                        "60 / (ceil({} frames × (1 − {}% pulse speed)) + 1); cast speed does not apply",
                        number(active_skill.and_then(|s| s.pulse_frames).unwrap_or(0.0)),
                        range(rg(main_scoped, "aura_pulse_speed"))
                    ),
                    rate,
                ));
                (Some(rate.0), Some(rate.1))
            }
            None => effective_rate,
        };
        if attack_damage.is_none() {
            let rate_keys = if active_skill.is_some_and(|s| s.uses_attack_speed) {
                vec![
                    "attacks_per_second",
                    "increased_attack_speed",
                    "increased_attack_speed_more",
                ]
            } else if active_skill.is_some_and(|s| s.uses_skill_haste) {
                vec!["skill_haste"]
            } else {
                vec!["faster_cast_rate", "faster_cast_rate_more"]
            };
            stat_inputs(&mut calculation, &computed.stats, rate_keys);
            if cooldown.is_some() {
                stat_inputs(&mut calculation, &computed.stats, ["skill_haste"]);
            }
            if let Some(rate) = effective_rate.0.zip(effective_rate.1) {
                let expression = if let Some(text) = toggle {
                    text
                } else if let Some(cd) = cooldown {
                    format!("Cooldown ceiling (1 + {} skill haste × 0.005) / {}s; limited by the configured action rate when present", range(stat("skill_haste")), number(cd))
                } else {
                    format!(
                        "{} base rate × (1 + {}% effective speed / 100)",
                        range((base_rate_min.unwrap_or(0.0), base_rate.unwrap_or(0.0))),
                        range(rate_bonus)
                    )
                };
                calculation.push(CalculationStep::new("Actions per second", expression, rate));
            }
        }
        effective_rate
    };

    // Sentries, summons and guardians are counted apart: each entity the skill
    // fields is a full extra DPS source.
    // A "one massive X scaling with the maximum amount" note fields a single
    // entity; the count feeds its damage instead.
    let (count_min, count_max) = if is_entity && !transformed.lone {
        let extra = super::affix_tags::sum_for(
            super::types::AffixEffect::MaxAmount,
            entity_tags,
            &computed.stats,
        );
        (1.0 + extra.0.max(0.0), 1.0 + extra.1.max(0.0))
    } else {
        (1.0, 1.0)
    };

    // Skill Duration stretches the damage object's life, which buys extra ticks.
    // A node whose card hits already count its longer lifetime does not also
    // stretch the tick model.
    let duration_scoped = {
        let d = rg(main_scoped, "skill_duration");
        let replaced = dummy_replaced("skill_duration");
        (d.0 - replaced, d.1 - replaced)
    };
    let duration_global = stat("skill_duration");
    let (mut hits_min, mut hits_max) = hits_per_cast(
        active_skill,
        (
            duration_scoped.0 + duration_global.0,
            duration_scoped.1 + duration_global.1,
        ),
    );

    // Subtree waves repeat the whole use; the dummy model keeps that factor.
    let mut wave_factor = 1.0;
    if circle_of_slugs {
        let waves = 1.0 + subtree_stat("wave_count");
        (hits_min, hits_max) = (waves, waves);
        wave_factor = waves;
    }
    if active_skill.is_some_and(|s| {
        s.class_id == "amazon"
            && matches!(
                s.id.as_str(),
                "death_from_above" | "leaping_ambush" | "envenom"
            )
    }) {
        let waves = 1.0 + subtree_stat("wave_count");
        (hits_min, hits_max) = (waves, waves);
        wave_factor = waves;
        calculation.push(CalculationStep::new("Amazon wave contact estimate", "Assumes one contact with the target per wave. Repeated overlaps and travel coverage are not additional guaranteed hits; Death from Above's 0.25s re-hit interval is not a 4 casts/s rate.", (waves, waves)));
    }

    let mut exported_hits: Option<Ranged> = None;
    if let (Some(dh), Some(spec)) = (dummy_hits, active_skill) {
        // dps_cards: hits one use lands on the dummy at 160 px, plus the marginal
        // hits of extra projectiles; a skill-duration bonus scales tick objects.
        let n = effective_projectiles.unwrap_or(1) as f64;
        // Extra projectiles count above the planner's own base count.
        let base_n = spec.base_projectiles.unwrap_or(1) as f64;
        let sub = subskill_dummy_adjustment(spec, deps.subskill_ranks, &weapon_kind, n - base_n);
        let converted = (n - base_n - sub.covered_projectiles).max(0.0);
        let per_hit_base = match sub.set_hits {
            Some(set) => set,
            None => dh.hits_with(converted.min(n - base_n)).max(0.0),
        };
        // A card transformation already counts every wave of the use.
        let waves = if sub.set_hits.is_some() {
            1.0
        } else {
            wave_factor
        };
        let per_use = ((per_hit_base * (1.0 + sub.extra_per_hit) + sub.extra_per_use)
            * sub.hits_mult)
            .max(0.0)
            * waves;
        if !sub.steps.is_empty() {
            calculation.push(CalculationStep::new(
                "Subskill dummy effects",
                sub.steps.join("; "),
                (per_use, per_use),
            ));
        }
        let plain = hits_per_cast(active_skill, (0.0, 0.0));
        let longer = hits_per_cast(
            active_skill,
            (
                duration_scoped.0 + duration_global.0,
                duration_scoped.1 + duration_global.1,
            ),
        );
        let dummy = (per_use * longer.0 / plain.0, per_use * longer.1 / plain.1);
        exported_hits = Some(dummy);
        // The damage breakdown already holds the n-projectile volley.
        (hits_min, hits_max) = (dummy.0 / n.max(1.0), dummy.1 / n.max(1.0));
        let counts = match dh.by_projectiles.as_deref() {
            Some(table) => format!(
                "{table:?} hits from {} projectiles up, then",
                number(base_n)
            ),
            None => format!(
                "{} base hits at {} projectiles",
                number(dh.base),
                number(base_n)
            ),
        };
        calculation.push(CalculationStep::new(
            "Dummy hits per use",
            format!(
                "{counts} + {} per extra projectile ({} projectiles), × skill-duration tick ratio; {} [{}]",
                number(dh.per_extra_projectile),
                number(n),
                dh.note.as_deref().unwrap_or(""),
                dh.confidence.as_deref().unwrap_or("?")
            ),
            dummy,
        ));
    }

    let multicast = damage
        .as_ref()
        .map(|d| d.multicast_multiplier)
        .unwrap_or(1.0);
    let projectiles = effective_projectiles.unwrap_or(1).max(1) as f64;
    let (hit_dps_min, hit_dps_max, avg_hit_dps_min, avg_hit_dps_max) =
        if let Some(ad) = attack_damage.as_ref() {
            (
                Some(
                    (ad.combined_hit_min as f64 + ad.poison_hit_min as f64 * (multicast - 1.0))
                        * ad.attacks_per_second_min,
                ),
                Some(
                    (ad.combined_hit_max as f64 + ad.poison_hit_max as f64 * (multicast - 1.0))
                        * ad.attacks_per_second_max,
                ),
                Some(ad.combined_avg_min as f64 * ad.attacks_per_second_min),
                Some(ad.combined_avg_max as f64 * ad.attacks_per_second_max),
            )
        } else {
            (
                damage
                    .as_ref()
                    .and_then(|d| eff_cast_min.map(|c| d.final_min as f64 * multicast * c)),
                damage
                    .as_ref()
                    .and_then(|d| eff_cast_max.map(|c| d.final_max as f64 * multicast * c)),
                damage
                    .as_ref()
                    .and_then(|d| eff_cast_min.map(|c| d.avg_min as f64 * c)),
                damage
                    .as_ref()
                    .and_then(|d| eff_cast_max.map(|c| d.avg_max as f64 * c)),
            )
        };
    let hit_dps_min = hit_dps_min.map(|v| v * count_min * hits_min * projectiles);
    let hit_dps_max = hit_dps_max.map(|v| v * count_max * hits_max * projectiles);
    let avg_hit_dps_min = avg_hit_dps_min.map(|v| v * count_min * hits_min);
    let avg_hit_dps_max = avg_hit_dps_max.map(|v| v * count_max * hits_max);

    let modeled_actions = match attack_damage.as_ref() {
        Some(ad) => (ad.attacks_per_second_min, ad.attacks_per_second_max),
        None if active_rank > 0 => (eff_cast_min.unwrap_or(0.0), eff_cast_max.unwrap_or(0.0)),
        None => (0.0, 0.0),
    };
    let extra_projectiles = rg(main_scoped, "expected_additional_projectiles");
    let expected_projectiles = (
        projectiles + extra_projectiles.0.max(0.0),
        projectiles + extra_projectiles.1.max(0.0),
    );
    let modeled_contacts = (
        modeled_actions.0 * count_min * hits_min * expected_projectiles.0 * multicast,
        modeled_actions.1 * count_max * hits_max * expected_projectiles.1 * multicast,
    );
    // An entity's attacks do not cast the player's summoning skill again.
    // Global on-cast events use the player's deployment/recast cadence.
    let player_actions = if is_entity {
        active_skill
            .filter(|_| active_rank > 0)
            .and_then(|skill| computed.skill_costs.get(&skill.id))
            .map(|cost| {
                (
                    cost.cast_rate_min.unwrap_or(0.0),
                    cost.cast_rate_max.unwrap_or(0.0),
                )
            })
            .unwrap_or((0.0, 0.0))
    } else {
        modeled_actions
    };
    if is_entity {
        calculation.push(CalculationStep::new(
            "Player skill uses per second",
            "Player deployment/recast rate for on-cast effects; entity attacks have their own rate",
            player_actions,
        ));
    }
    // With no selected skill, on-hit item/passive procs can still accompany
    // basic weapon attacks. An unlearned selected skill supplies no contacts.
    let proc_contacts = if active_skill.is_none() && deps.main_skill_id.is_none() {
        let aps = super::skills::attacks_per_second(&computed.stats);
        (aps.0.max(0.0), aps.1.max(0.0))
    } else {
        modeled_contacts
    };
    calculation.push(CalculationStep::new(
        "Proc trigger contacts per second",
        if active_skill.is_none() && deps.main_skill_id.is_none() {
            "No main skill selected: basic weapon attacks supply outgoing on-hit events".into()
        } else {
            format!(
                "{} actions/s × {} entities × {} contacts/cast × {} projectiles × {} multicast",
                range(modeled_actions),
                range((count_min, count_max)),
                range((hits_min, hits_max)),
                range(expected_projectiles),
                number(multicast)
            )
        },
        proc_contacts,
    ));

    let ctx = ProcContext {
        computed: &computed,
        deps: *deps,
        skill_ranks_by_name: &skill_ranks_by_name,
        skills_by_name: &skills_by_name,
        all_class_skills,
        empty_scoped: &empty_scoped,
    };
    let mut proc_dps_min: f64 = 0.0;
    let mut proc_dps_max: f64 = 0.0;
    if let Some((min, max, min_enabled)) = echo_damage.as_ref() {
        let rate = (
            if *min_enabled {
                player_actions.0 / 6.0
            } else {
                0.0
            },
            player_actions.1 / 6.0,
        );
        let dps = (
            min.avg_min as f64 * rate.0 * hits_min,
            max.avg_max as f64 * rate.1 * hits_max,
        );
        for (bound, echo) in [("minimum", min), ("maximum", max)] {
            for step in echo.calculation() {
                calculation.push(CalculationStep::new(
                    format!("Temporal Echo {bound} · {}", step.label()),
                    step.expression(),
                    step.value(),
                ));
            }
        }
        calculation.push(CalculationStep::new(
            "Temporal Echo direct DPS",
            format!("{} average repeated-cast damage × {} player uses/s / 6 × {} contacts/cast; projectiles already included, no additional mana or multicast; long-run cadence", range((min.avg_min as f64, max.avg_max as f64)), range(player_actions), range((hits_min, hits_max))),
            dps,
        ));
        calculation.push(CalculationStep::new(
            "Temporal Echo secondary effects not yet modeled",
            "Echo-triggered on-hit procs and secondary objects still require verification; ailments share the replacement model below",
            scalar(0.0),
        ));
        proc_dps_min += dps.0;
        proc_dps_max += dps.1;
    }
    if let Some(spec) = active_skill.filter(|_| is_blender && active_rank > 0) {
        let cadence = blender_cast_rate.unwrap_or((0.0, 0.0));
        let blades = effective_projectiles.unwrap_or(1).max(1) as f64;
        super::blender::notes(
            spec,
            deps.subskill_ranks,
            (
                cadence.0 * count_min * hits_min * blades,
                cadence.1 * count_max * hits_max * blades,
            ),
            deps.kills_per_sec,
            &mut calculation,
        );
    }
    let proc_activation = match active_skill {
        Some(skill) => skill.activation_kind,
        None if deps.main_skill_id.is_none() => Some(SkillActivationKind::Attack),
        None => None,
    };
    // Switched-on augment buffs that proc less often than they last are rerun
    // at their uptime, once: the second pass keeps this pass's trigger rates.
    if !AugmentUptimeScope::active() {
        let uptimes = augment_buff_uptimes(deps, proc_activation, player_actions, proc_contacts);
        if !uptimes.is_empty() {
            let _scope = AugmentUptimeScope::enter(uptimes);
            return performance_from_stats(deps, compute_stats_for_skill(deps, deps.main_skill_id));
        }
    }
    // Crushing Blow stacks follow these contacts: rerun once, unless Config sets the count.
    if !CrushingBlowScope::active()
        && !deps.stack_counts.contains_key(CRUSHING_BLOW_KEY)
        && stat("crushing_blow_chance").1 > 0.0
        && proc_contacts.1 > 0.0
    {
        let _scope = CrushingBlowScope::enter(proc_contacts);
        return performance_from_stats(deps, compute_stats_for_skill(deps, deps.main_skill_id));
    }
    // States the subtree rolls once a use hold at their uptime over these uses: rerun once.
    if !UseRateScope::active()
        && player_actions.1 > 0.0
        && active_skill.is_some_and(|skill| rolls_timed_states(skill, deps.subskill_ranks))
    {
        let _scope = UseRateScope::enter(player_actions);
        return performance_from_stats(deps, compute_stats_for_skill(deps, deps.main_skill_id));
    }
    stat_inputs(
        &mut calculation,
        &computed.stats,
        [
            "crushing_blow_chance",
            "crushing_blow_effectiveness",
            "max_crushing_blow_stacks",
            "crushing_blow_stacks",
            "crushing_blow_armor_break",
        ],
    );
    for proc_skill in all_class_skills.iter() {
        let Some(proc) = proc_skill.proc.as_ref() else {
            continue;
        };
        if !deps
            .proc_toggles
            .get(&proc_skill.id)
            .copied()
            .unwrap_or(false)
        {
            continue;
        }
        let proc_rank = deps.skill_ranks.get(&proc_skill.id).copied().unwrap_or(0);
        if proc_rank == 0 {
            continue;
        }
        let target_name = normalize_skill_name(&proc.target);
        let Some(target_dmg) = proc_target_damage(&ctx, &target_name, None) else {
            continue;
        };
        let rate = global_proc_trigger_rate(
            &proc.trigger,
            proc_activation,
            player_actions,
            proc_contacts,
            deps.kills_per_sec,
        );
        let chance = (proc.chance / 100.0).clamp(0.0, 1.0);
        let factor = (rate.0 * chance, rate.1 * chance);
        for step in target_dmg.calculation() {
            calculation.push(CalculationStep::new(
                format!("Proc {} · {}", proc_skill.name, step.label()),
                step.expression(),
                step.value(),
            ));
        }
        calculation.push(CalculationStep::new(
            format!("Proc · {}", proc_skill.name),
            format!(
                "{} triggers/s{} × {}% chance / 100 × {} target average damage",
                range(rate),
                proc_trigger_assumption(&proc.trigger),
                number(proc.chance),
                range((target_dmg.avg_min() as f64, target_dmg.avg_max() as f64))
            ),
            (
                factor.0 * target_dmg.avg_min() as f64,
                factor.1 * target_dmg.avg_max() as f64,
            ),
        ));
        proc_dps_min += factor.0 * target_dmg.avg_min() as f64;
        proc_dps_max += factor.1 * target_dmg.avg_max() as f64;
    }

    for owner_skill in all_class_skills.iter() {
        let Some(subskills) = owner_skill.subskills.as_ref() else {
            continue;
        };
        for sub in subskills.iter() {
            let Some(sub_proc) = sub.proc.as_ref() else {
                continue;
            };
            let Some(sub_target) = sub_proc.target.as_ref() else {
                continue;
            };
            let toggle_key = subskill_key(&owner_skill.id, &sub.id);
            if !deps.proc_toggles.get(&toggle_key).copied().unwrap_or(false) {
                continue;
            }
            let sub_rank = deps.subskill_ranks.get(&toggle_key).copied().unwrap_or(0);
            if sub_rank == 0 {
                continue;
            }
            let target_name = normalize_skill_name(sub_target);
            let Some(target_dmg) = proc_target_damage(&ctx, &target_name, None) else {
                continue;
            };
            let chance = sub_proc.chance.base.unwrap_or(0.0)
                + sub_proc.chance.per_rank.unwrap_or(0.0) * sub_rank as f64;
            // An active skill's on-hit/on-cast subtree belongs to that skill;
            // allocating it must not make a different main skill trigger it.
            let owner_active =
                deps.main_skill_id == Some(owner_skill.id.as_str()) && active_rank > 0;
            let actions = if owner_active {
                player_actions
            } else {
                (0.0, 0.0)
            };
            let contacts = if owner_active {
                modeled_contacts
            } else {
                (0.0, 0.0)
            };
            let rate = proc_trigger_rate(&sub_proc.trigger, actions, contacts, deps.kills_per_sec);
            let chance_fraction = (chance / 100.0).clamp(0.0, 1.0);
            let factor = (rate.0 * chance_fraction, rate.1 * chance_fraction);
            for step in target_dmg.calculation() {
                calculation.push(CalculationStep::new(
                    format!("Proc {} / {} · {}", owner_skill.name, sub.id, step.label()),
                    step.expression(),
                    step.value(),
                ));
            }
            calculation.push(CalculationStep::new(
                format!("Proc · {} / {}", owner_skill.name, sub.id),
                format!(
                    "{} triggers/s{} × {}% chance / 100 × {} target average damage",
                    range(rate),
                    proc_trigger_assumption(&sub_proc.trigger),
                    number(chance),
                    range((target_dmg.avg_min() as f64, target_dmg.avg_max() as f64))
                ),
                (
                    factor.0 * target_dmg.avg_min() as f64,
                    factor.1 * target_dmg.avg_max() as f64,
                ),
            ));
            proc_dps_min += factor.0 * target_dmg.avg_min() as f64;
            proc_dps_max += factor.1 * target_dmg.avg_max() as f64;
        }
    }

    // "18% Chance on Hit to cast Breath of Ice Level 60": the item casts a class
    // skill at its own level, independent of the rank the build put into it.
    for eq in deps.inventory.values() {
        let Some(base) = data::get_item(&eq.base_id) else {
            continue;
        };
        for proc in data::worn_procs(base, eq) {
            let (Some(target), Some(level)) = (proc.target.as_ref(), proc.cast_level) else {
                continue;
            };
            let target_name = normalize_skill_name(target);
            let toggle_key = item_cast_toggle_key(&eq.base_id, &target_name);
            if !deps.proc_toggles.get(&toggle_key).copied().unwrap_or(false) {
                continue;
            }
            if proc.trigger == "on_attack"
                && active_skill
                    .is_some_and(|skill| normalize_skill_name(&skill.name) == target_name)
            {
                continue;
            }
            let Some(target_dmg) = proc_target_damage(&ctx, &target_name, Some(level as f64))
            else {
                continue;
            };
            let rate = global_proc_trigger_rate(
                &proc.trigger,
                proc_activation,
                player_actions,
                proc_contacts,
                deps.kills_per_sec,
            );
            let chance = (proc.chance / 100.0).clamp(0.0, 1.0);
            let factor = (
                (rate.0 * chance).min(1.0 / ITEM_PROC_ICD_SECS),
                (rate.1 * chance).min(1.0 / ITEM_PROC_ICD_SECS),
            );
            let name = format!("Item proc {} / {}", base.name, target);
            calculation.extend(nested_steps(&name, target_dmg.calculation()));
            calculation.push(CalculationStep::new(format!("Item proc · {} / {}", base.name, target), format!("min({} triggers/s{} × {}% / 100, 1 / {}s cooldown) × {} target average damage at rank {}", range(rate), proc_trigger_assumption(&proc.trigger), number(proc.chance), number(ITEM_PROC_ICD_SECS), range((target_dmg.avg_min() as f64, target_dmg.avg_max() as f64)), level), (factor.0 * target_dmg.avg_min() as f64, factor.1 * target_dmg.avg_max() as f64)));
            proc_dps_min += factor.0 * target_dmg.avg_min() as f64;
            proc_dps_max += factor.1 * target_dmg.avg_max() as f64;
        }
    }

    {
        // Granted effects share gear and global buffs, but never inherit the
        // selected class skill's subtree. Build this context only when needed.
        let mut granted_computed = None;
        for granted in data::item_granted_skills().iter() {
            if super::skills::self_damage_disabled(&computed.stats, &[]) {
                continue;
            }
            let Some(proc_damage) = granted.proc_damage.as_ref() else {
                continue;
            };
            let toggle_key = format!("granted:{}", granted.id);
            if !deps.proc_toggles.get(&toggle_key).copied().unwrap_or(false) {
                continue;
            }
            let granted_computed =
                granted_computed.get_or_insert_with(|| compute_stats_for_skill(deps, None));
            let key = normalize_skill_name(&granted.name);
            let Some(&(rank_min, rank_max)) = granted_computed.item_granted_ranks.get(&key) else {
                continue;
            };
            if rank_max <= 0.0 {
                continue;
            }
            let interval = granted
                .proc_cooldown
                .unwrap_or(ITEM_PROC_ICD_SECS)
                .max(ITEM_PROC_ICD_SECS);
            // An item can grant a class skill, which keeps its own formula.
            let class_skill = |rank| proc_target_damage(&ctx, &key, Some(rank));
            let hits: Vec<GrantedHit> = match class_skill(rank_max) {
                Some(high) => vec![GrantedHit {
                    average: (
                        class_skill(rank_min).map_or(0.0, |low| low.avg_min() as f64),
                        high.avg_max() as f64,
                    ),
                    steps: high.calculation().to_vec(),
                }],
                None => (proc_damage.iter())
                    .map(|p| {
                        let formula = DamageFormula {
                            base: p.base,
                            per_level: p.per_rank,
                        };
                        let skill = granted_damage::elemental_skill(
                            &p.damage_type,
                            &granted.tags,
                            formula,
                            granted.synergy_per_level,
                        );
                        granted_damage::cast(&skill, (rank_min, rank_max), granted_computed, deps)
                    })
                    .collect(),
            };
            let name = format!("Granted proc {}", granted.name);
            for hit in hits {
                calculation.extend(nested_steps(&name, &hit.steps));
                let dps = (hit.average.0 / interval, hit.average.1 / interval);
                calculation.push(CalculationStep::new(
                    format!("Granted proc · {}", granted.name),
                    format!(
                        "{} average damage / {}s interval",
                        range(hit.average),
                        number(interval)
                    ),
                    dps,
                ));
                proc_dps_min += dps.0;
                proc_dps_max += dps.1;
            }
        }
    }

    let (hit_avg_min, hit_avg_max) = match (attack_damage.as_ref(), damage.as_ref()) {
        (Some(ad), _) => (ad.combined_avg_min as f64, ad.combined_avg_max as f64),
        (None, Some(d)) => (d.avg_min as f64, d.avg_max as f64),
        _ => (0.0, 0.0),
    };

    // Angelic augment procs: their own hit on the item-proc cooldown, gated by an
    // `augment:{id}` toggle. Zapper passes on a share of one contact's mean hit.
    if !super::skills::self_damage_disabled(&computed.stats, &[]) {
        let contact = (
            hit_avg_min / (projectiles * multicast),
            hit_avg_max / (projectiles * multicast),
        );
        let mut granted_stats = None;
        for eq in deps.inventory.values() {
            let Some(aug_ref) = eq.augment.as_ref() else {
                continue;
            };
            let Some(aug) = data::get_augment(&aug_ref.id).filter(|a| a.calc == AugmentCalc::Proc)
            else {
                continue;
            };
            if !deps
                .proc_toggles
                .get(&augment_toggle_key(&aug.id))
                .copied()
                .unwrap_or(false)
            {
                continue;
            }
            let Some(tier) = aug.tier(aug_ref.level) else {
                continue;
            };
            // Echoes of the Void: one free recast of the skill at bonus damage per
            // period; each kill shortens the wait.
            if let Some(&bonus) = tier.stats.get("recast_damage_increase") {
                let period = aug.period.unwrap_or(30.0);
                let per_kill = aug.cooldown_per_kill.unwrap_or(0.0);
                let wait = period / (1.0 + per_kill * deps.kills_per_sec.max(0.0));
                let dps = (
                    hit_avg_min * (1.0 + bonus / 100.0) / wait,
                    hit_avg_max * (1.0 + bonus / 100.0) / wait,
                );
                calculation.push(CalculationStep::new(
                    format!("Augment · {}", aug.name),
                    format!(
                        "{} damage per cast × (1 + {}% / 100) every {}s ({}s, −{}s per kill × {} kills/s)",
                        range((hit_avg_min, hit_avg_max)),
                        number(bonus),
                        number(wait),
                        number(period),
                        number(per_kill),
                        number(deps.kills_per_sec)
                    ),
                    dps,
                ));
                proc_dps_min += dps.0;
                proc_dps_max += dps.1;
                continue;
            }
            // Zapper: electrocuted monsters pass a share of every hit they take to
            // nearby monsters as lightning. Only lightning damage electrocutes.
            if let Some(&share) = tier.stats.get("incoming_damage_as_lightning_pct") {
                let lightning = active_skill
                    .and_then(|s| s.damage_type.as_deref())
                    .is_some_and(|t| t.eq_ignore_ascii_case("lightning"));
                let res = deps
                    .enemy_resistances
                    .get("lightning")
                    .copied()
                    .unwrap_or(0.0);
                let scale = if lightning {
                    share / 100.0 * (1.0 - res / 100.0)
                } else {
                    0.0
                };
                let dps = (
                    contact.0 * proc_contacts.0 * scale,
                    contact.1 * proc_contacts.1 * scale,
                );
                calculation.push(CalculationStep::new(
                    format!("Augment · {}", aug.name),
                    format!(
                        "{} hit damage/s × {}% to nearby monsters × {} lightning resistance",
                        range((contact.0 * proc_contacts.0, contact.1 * proc_contacts.1)),
                        number(share),
                        number(1.0 - res / 100.0)
                    ),
                    dps,
                ));
                proc_dps_min += dps.0;
                proc_dps_max += dps.1;
                continue;
            }
            let rate = augment_trigger_rate(
                &aug.trigger,
                proc_activation,
                player_actions,
                proc_contacts,
                deps.kills_per_sec,
            );
            let chance = tier.proc_chance.unwrap_or(0.0);
            let interval = aug.proc_cooldown.unwrap_or(0.0).max(ITEM_PROC_ICD_SECS);
            let per_sec = (
                (rate.0 * chance / 100.0).min(1.0 / interval),
                (rate.1 * chance / 100.0).min(1.0 / interval),
            );
            let stats = granted_stats.get_or_insert_with(|| compute_stats_for_skill(deps, None));
            let weapon = equipped_weapon(deps);
            let GrantedHit {
                average: hit,
                steps,
            } = granted_damage::augment_hit(aug, aug_ref.level, weapon.as_ref(), stats, deps);
            let name = format!("Augment {}", aug.name);
            calculation.extend(nested_steps(&name, &steps));
            calculation.push(CalculationStep::new(
                format!("Augment proc · {}", aug.name),
                format!(
                    "min({} triggers/s{} × {}% / 100, 1 / {}s cooldown) × {} damage per proc",
                    range(rate),
                    proc_trigger_assumption(&aug.trigger),
                    number(chance),
                    number(interval),
                    range(hit)
                ),
                (per_sec.0 * hit.0, per_sec.1 * hit.1),
            ));
            proc_dps_min += per_sec.0 * hit.0;
            proc_dps_max += per_sec.1 * hit.1;
        }
    }
    let contacts_per_use = if modeled_actions.1 > 0.0 {
        modeled_contacts.1 / modeled_actions.1
    } else {
        1.0
    };
    let hit_ranks = (attack_damage.as_ref())
        .map(|hit| (hit.effective_rank_min, hit.effective_rank_max))
        .or((damage.as_ref()).map(|hit| (hit.effective_rank_min, hit.effective_rank_max)));
    let mut built_in = None;
    if let (Some(inflicts), Some(skill), Some(own_ranks)) = (
        active_skill.and_then(|spec| spec.inflicts.as_ref()),
        active_calc_skill,
        hit_ranks,
    ) {
        let ranks = inflicts.rank_of.as_deref().map_or(own_ranks, |name| {
            let name = super::rank::normalize_skill_name(name);
            let learned = skill_ranks_by_name.get(&name).copied().unwrap_or(0.0);
            skills_by_name.get(&name).map_or((0.0, 0.0), |lender| {
                let stats = &computed.stats;
                super::rank::effective_rank_range_for(lender, learned, stats, item_skill_bonuses)
            })
        });
        let (synergy, steps) = super::skills::damage::bonus_source_synergy_pct(
            skill,
            &computed.attributes,
            &computed.stats,
            &skill_ranks_by_name,
            &skills_by_name,
            item_skill_bonuses,
            super::skills::damage::SynergyTarget::Ailment,
            None,
        );
        calculation.extend(steps);
        let percent = &inflicts.percent;
        let share = |rank: f64, synergy: f64| ailment::Application {
            state: inflicts.state.clone(),
            chance: 1.0,
            share: (percent.base + percent.per_level * rank + synergy) / 100.0,
        };
        built_in = (ranks.1 > 0.0).then(|| (share(ranks.0, synergy.0), share(ranks.1, synergy.1)));
    }
    let (lowest, highest) = built_in.unzip();
    let applications = |built_in| {
        active_skill.map_or_else(Vec::new, |spec| {
            subtree_applications(
                spec,
                deps.subskill_ranks,
                deps.enemy_conditions,
                &computed.stats,
                contacts_per_use,
                built_in,
            )
        })
    };
    let target_dot_immune = deps.enemy_conditions.get("dot_immune") == Some(&true);
    let raw_hit = match (attack_damage.as_ref(), damage.as_ref()) {
        (Some(attack), _) => attack.raw_hit,
        (None, Some(damage)) => damage.raw_hit,
        _ => (0.0, 0.0),
    };
    let mut ailment_sources_min = vec![(raw_hit.0, modeled_contacts.0)];
    let mut ailment_sources_max = vec![(raw_hit.1, modeled_contacts.1)];
    if let Some((min, max, min_enabled)) = echo_damage.as_ref() {
        // Repeats do not multicast.
        let uses = if *min_enabled { player_actions.0 } else { 0.0 };
        ailment_sources_min.push((
            min.raw_hit.0,
            uses / 6.0 * hits_min * expected_projectiles.0,
        ));
        ailment_sources_max.push((
            max.raw_hit.1,
            player_actions.1 / 6.0 * hits_max * expected_projectiles.1,
        ));
    }
    let calculate_ailments = |sources: &[(f64, f64)], built_in| {
        ailment::ailment_calculation(
            sources,
            &computed.stats,
            main_scoped,
            &applications(built_in),
            deps.enemy_resistances,
            target_dot_immune,
        )
    };
    let (ailment_min, ailment_min_steps) = calculate_ailments(&ailment_sources_min, lowest);
    let (ailment_max, ailment_max_steps) = calculate_ailments(&ailment_sources_max, highest);
    let contacts_per_volley = projectiles * multicast;
    let curse = active_skill
        .filter(|_| !target_dot_immune)
        .and_then(|spec| {
            curse_dps(
                spec,
                main_scoped,
                (
                    duration_scoped.0 + duration_global.0,
                    duration_scoped.1 + duration_global.1,
                ),
                (
                    hit_avg_min / contacts_per_volley,
                    hit_avg_max / contacts_per_volley,
                ),
                player_actions,
            )
        });
    let (ailment_min, ailment_max) = match &curse {
        Some(((low, high), _)) => (ailment_min + low, ailment_max + high),
        None => (ailment_min, ailment_max),
    };

    let ailment_dps_min = (ailment_min > 0.0).then_some(ailment_min);
    let ailment_dps_max = (ailment_max > 0.0).then_some(ailment_max);

    // Retain the raw hit as the source for inflicted ailments, then suppress
    // every non-ailment damage channel exposed by this performance result.
    let (hit_dps_min, hit_dps_max, avg_hit_dps_min, avg_hit_dps_max, proc_dps_min, proc_dps_max) =
        if computed.ailments_only {
            calculation.push(CalculationStep::new(
                "Asphyxiating Touch",
                "Only ailments deal damage; hit and proc DPS are zero",
                scalar(0.0),
            ));
            (
                hit_dps_min.map(|_| 0.0),
                hit_dps_max.map(|_| 0.0),
                avg_hit_dps_min.map(|_| 0.0),
                avg_hit_dps_max.map(|_| 0.0),
                0.0,
                0.0,
            )
        } else {
            (
                hit_dps_min,
                hit_dps_max,
                avg_hit_dps_min,
                avg_hit_dps_max,
                proc_dps_min,
                proc_dps_max,
            )
        };

    // Execution shortens the kill by the bottom `t%` of the life bar, so the
    // effective DPS rises by 1/(1 - t). Bosses cannot be executed.
    let bleeding_execute = if deps
        .enemy_conditions
        .get("bleeding")
        .copied()
        .unwrap_or(false)
    {
        stat("execution_threshold").1
    } else {
        0.0
    };
    let execute_below = subtree_stat("execute_below")
        .max(bleeding_execute)
        .clamp(0.0, EXECUTE_MAX_PCT);
    let is_boss = deps
        .enemy_conditions
        .get("is_boss")
        .copied()
        .unwrap_or(false);
    let execute_mult = if is_boss || execute_below == 0.0 {
        1.0
    } else {
        1.0 / (1.0 - execute_below / 100.0)
    };

    // Proc-only builds (no active skill) should still report combined DPS.
    let combined_dps_min = if avg_hit_dps_min.is_some() || proc_dps_min > 0.0 || ailment_min > 0.0 {
        Some((avg_hit_dps_min.unwrap_or(0.0) + proc_dps_min + ailment_min) * execute_mult)
    } else {
        None
    };
    let combined_dps_max = if avg_hit_dps_max.is_some() || proc_dps_max > 0.0 || ailment_max > 0.0 {
        Some((avg_hit_dps_max.unwrap_or(0.0) + proc_dps_max + ailment_max) * execute_mult)
    } else {
        None
    };

    stat_inputs(&mut calculation, &computed.stats, ["skill_duration"]);
    stat_inputs(
        &mut calculation,
        &computed.stats,
        super::affix_tags::keys_for(super::types::AffixEffect::MaxAmount, entity_tags),
    );
    calculation.push(CalculationStep::new(
        "Entity count",
        if transformed.lone {
            "One massive entity: the maximum count scales its damage instead"
        } else {
            "1 + matching maximum entity amount; ordinary skills use 1"
        },
        (count_min, count_max),
    ));
    if !is_blender && !circle_of_slugs {
        calculation.push(CalculationStep::new("Hits per cast", active_skill.and_then(|skill| skill.hit_model.as_ref()).and_then(|model| model.lifetime.zip(model.tick_frequency)).filter(|(lifetime, tick)| *lifetime > 0.0 && *tick > 0.0).map(|(lifetime, tick)| format!("max(1, floor({} lifetime × (1 + ({} global + {} subtree)% duration / 100) / {} tick interval) + 1)", number(lifetime), range(duration_global), range(duration_scoped), number(tick))).unwrap_or_else(|| "No positive lifetime/tick interval in skill hit model: one hit per cast".into()), (hits_min, hits_max)));
    }
    if let Some(dps) = avg_hit_dps_min.zip(avg_hit_dps_max) {
        calculation.push(CalculationStep::new(
            "Average hit DPS",
            format!(
                "{} average damage × {} actions/s × {} entities × {} hits per cast",
                range((hit_avg_min, hit_avg_max)),
                range(modeled_actions),
                range((count_min, count_max)),
                range((hits_min, hits_max))
            ),
            dps,
        ));
    } else {
        calculation.push(CalculationStep::new(
            "Average hit DPS unavailable",
            "No active damage or no configured base action rate; no hit DPS is added",
            scalar(0.0),
        ));
    }
    for (bound, steps) in [
        ("Minimum", ailment_min_steps),
        ("Maximum", ailment_max_steps),
    ] {
        for step in steps {
            calculation.push(CalculationStep::new(
                format!("{bound} · {}", step.label()),
                step.expression(),
                step.value(),
            ));
        }
    }
    calculation.extend(curse.map(|(_, step)| step));
    calculation.push(CalculationStep::new(
        "Proc DPS",
        "Sum of the enabled proc contributions above",
        (proc_dps_min, proc_dps_max),
    ));
    calculation.push(CalculationStep::new(
        "Ailment DPS",
        "Sum of the applicable damage-over-time contributions above",
        (ailment_min, ailment_max),
    ));
    calculation.push(CalculationStep::new(
        "Execute multiplier",
        if is_boss {
            "Boss target: execution disabled (×1)".into()
        } else {
            format!(
                "1 / (1 − {}% execute threshold / 100); threshold clamped to 0–90%",
                number(execute_below)
            )
        },
        scalar(execute_mult),
    ));
    if let Some(dps) = combined_dps_min.zip(combined_dps_max) {
        calculation.push(CalculationStep::new(
            "Combined DPS",
            format!(
                "({} average hit DPS + {} proc DPS + {} ailment DPS) × {} execute",
                range((
                    avg_hit_dps_min.unwrap_or(0.0),
                    avg_hit_dps_max.unwrap_or(0.0)
                )),
                range((proc_dps_min, proc_dps_max)),
                range((ailment_min, ailment_max)),
                number(execute_mult)
            ),
            dps,
        ));
    }

    // Skill breakdowns also feed the visible hit-damage rows. Mask only the
    // final damage figures after their raw values have seeded ailment DPS.
    if computed.ailments_only {
        if let Some(d) = damage.as_mut() {
            d.hit_min = 0;
            d.hit_max = 0;
            d.crit_min = 0;
            d.crit_max = 0;
            d.final_min = 0;
            d.final_max = 0;
            d.avg_min = 0;
            d.avg_max = 0;
        }
        if let Some(d) = attack_damage.as_mut() {
            d.physical_hit_min = 0;
            d.physical_hit_max = 0;
            d.physical_avg_min = 0;
            d.physical_avg_max = 0;
            d.poison_hit_min = 0;
            d.poison_hit_max = 0;
            d.poison_avg_min = 0;
            d.poison_avg_max = 0;
            for element in &mut d.converted_elements {
                element.hit_min = 0;
                element.hit_max = 0;
                element.avg_min = 0;
                element.avg_max = 0;
            }
            d.combined_hit_min = 0;
            d.combined_hit_max = 0;
            d.combined_avg_min = 0;
            d.combined_avg_max = 0;
            d.dps_min = 0.0;
            d.dps_max = 0.0;
        }
    }

    BuildPerformance {
        calculation,
        calculation_sources: computed.stat_sources,
        attributes: computed.attributes,
        stats: computed.stats,
        damage,
        attack_damage,
        hit_dps_min,
        hit_dps_max,
        avg_hit_dps_min,
        avg_hit_dps_max,
        proc_dps_min,
        proc_dps_max,
        ailment_dps_min,
        ailment_dps_max,
        combined_dps_min,
        combined_dps_max,
        execute_mult,
        active_skill_name: active_skill.map(|s| s.name.clone()),
        stats_combined: computed.stats_combined,
        diminished_raw: computed.diminished_raw,
        item_skill_bonuses: computed.item_skill_bonuses,
        rank_bonuses: computed.rank_bonuses,
        entity_count: is_entity.then_some((count_min, count_max)),
        hits_per_cast: exported_hits.or((hits_max > 1.0).then_some((hits_min, hits_max))),
        ehp: computed.ehp,
        defense_insights: computed.defense_insights,
        skill_costs: computed.skill_costs,
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;

impl BuildPerformance {
    /// One hit as the stat panel shows it: an attack's combined hit, else the skill's final damage.
    pub fn hit_damage(&self) -> Option<Ranged> {
        self.attack_damage
            .as_ref()
            .map(|d| (d.combined_hit_min as f64, d.combined_hit_max as f64))
            .or_else(|| {
                self.damage
                    .as_ref()
                    .map(|d| (d.final_min as f64, d.final_max as f64))
            })
    }
    pub fn calculation(&self) -> &[CalculationStep] {
        &self.calculation
    }
    pub fn calculation_sources(&self) -> &super::stats::SourceMap {
        &self.calculation_sources
    }
}

#[cfg(test)]
#[path = "build_cadence_tests.rs"]
mod cadence_tests;

#[cfg(test)]
#[path = "build_proc_tests.rs"]
mod proc_tests;

#[cfg(test)]
#[path = "build_requirement_tests.rs"]
mod requirement_tests;

#[cfg(test)]
#[path = "build_echo_tests.rs"]
mod echo_tests;

#[cfg(test)]
#[path = "proc_target_tests.rs"]
mod proc_target_tests;

#[cfg(test)]
#[path = "build_dps_snapshot_tests.rs"]
mod dps_snapshot_tests;

#[cfg(test)]
#[path = "item_stats_tests.rs"]
mod item_stats_tests;

#[cfg(test)]
#[path = "scorching_aura_tests.rs"]
mod scorching_aura_tests;

#[cfg(test)]
#[path = "own_damage_tests.rs"]
mod own_damage_tests;

#[cfg(test)]
#[path = "cooldown_tests.rs"]
mod cooldown_tests;

#[cfg(test)]
#[path = "skill_data_tests.rs"]
mod skill_data_tests;

#[cfg(test)]
#[path = "skill_node_tests.rs"]
mod skill_node_tests;

#[cfg(test)]
#[path = "skill_pool_tests.rs"]
mod skill_pool_tests;

#[cfg(test)]
#[path = "passive_scope_tests.rs"]
mod passive_scope_tests;

#[cfg(test)]
#[path = "damage_pool_tests.rs"]
mod damage_pool_tests;

#[cfg(test)]
#[path = "gear_flat_tests.rs"]
mod gear_flat_tests;

#[cfg(test)]
#[path = "form_tests.rs"]
mod form_tests;

#[cfg(test)]
#[path = "relic_damage_tests.rs"]
mod relic_damage_tests;

#[cfg(test)]
#[path = "proc_chain_tests.rs"]
mod proc_chain_tests;
