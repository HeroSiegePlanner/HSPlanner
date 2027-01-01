use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use super::skills::Ranged;

/// `UsePeriodSpec::kind` of a toggle.
const TOGGLE: &str = "toggle";

pub type SlotKey = String;
pub type StatMap = HashMap<String, f64>;
pub type RangedStatMap = HashMap<String, RangedValue>;

/// JSON shape `number | [number, number]`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum RangedValue {
    Scalar(f64),
    Range([f64; 2]),
}

impl Default for RangedValue {
    fn default() -> Self {
        Self::Scalar(0.0)
    }
}

impl RangedValue {
    pub fn as_ranged(self) -> Ranged {
        match self {
            Self::Scalar(n) => (n, n),
            Self::Range([a, b]) => (a, b),
        }
    }
}

// ---------- affix ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
pub enum AffixSign {
    #[serde(rename = "+")]
    #[default]
    Plus,
    #[serde(rename = "-")]
    Minus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum AffixFormat {
    #[default]
    Flat,
    Percent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AffixKind {
    Prefix,
    Suffix,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Affix {
    pub id: String,
    #[serde(default)]
    pub group_id: String,
    #[serde(default)]
    pub tier: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub stat_key: Option<String>,
    #[serde(default)]
    pub sign: AffixSign,
    #[serde(default)]
    pub format: AffixFormat,
    #[serde(default)]
    pub value_min: Option<f64>,
    #[serde(default)]
    pub value_max: Option<f64>,
    #[serde(default)]
    pub kind: Option<AffixKind>,
    #[serde(default)]
    pub slots: Option<Vec<SlotKey>>,
    /// Set where charms roll the affix, as each of them keeps to one element.
    #[serde(default)]
    pub element: Option<String>,
    /// Random pool rows: the game's stat categories that roll them.
    #[serde(default)]
    pub categories: Vec<String>,
}

/// An affix family that casts a skill when its trigger fires; the affix itself rolls the level.
#[derive(Debug, Clone, Deserialize)]
pub struct AffixProc {
    pub trigger: String,
    /// Lowest and highest chance, the same in every tier.
    pub chance: (f64, f64),
    /// The skills it rolls, by id.
    pub skills: Vec<String>,
}

// ---------- rune / gem / runeword ----------

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Rune {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tier: u32,
    #[serde(default)]
    pub stats: StatMap,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Gem {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub tier: u32,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub stats: StatMap,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Runeword {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub runes: Vec<String>,
    #[serde(default)]
    pub allowed_base_types: Vec<String>,
    /// Weapon runewords roll different stats on one- and two-handed bases.
    #[serde(default)]
    pub two_handed: Option<bool>,
    #[serde(default)]
    pub stats: RangedStatMap,
    #[serde(default)]
    pub requires_level: Option<u32>,
    #[serde(default)]
    pub requires_item_level: Option<u32>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub skill_bonuses: Option<HashMap<String, RangedValue>>,
    #[serde(default)]
    pub procs: Option<Vec<ItemProcSpec>>,
    /// Unholy slots the runeword rolls, as on `ItemBase`.
    #[serde(default)]
    pub random_affix_group_id: Option<String>,
    #[serde(default)]
    pub max_affixes: Option<u32>,
}

// ---------- item base ----------

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemBase {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub base_type: String,
    #[serde(default)]
    pub slot: SlotKey,
    #[serde(default)]
    pub rarity: String,
    #[serde(default)]
    pub grade: Option<String>,
    #[serde(default)]
    pub defense_min: Option<f64>,
    #[serde(default)]
    pub defense_max: Option<f64>,
    #[serde(default)]
    pub block_chance: Option<f64>,
    #[serde(default)]
    pub damage_min: Option<f64>,
    #[serde(default)]
    pub damage_max: Option<f64>,
    #[serde(default)]
    pub attack_speed: Option<RangedValue>,
    #[serde(default)]
    pub two_handed: Option<bool>,
    #[serde(default)]
    pub item_level: Option<u32>,
    #[serde(default)]
    pub requires_level: Option<u32>,
    #[serde(default)]
    pub implicit: Option<RangedStatMap>,
    #[serde(default)]
    pub sockets: Option<u32>,
    #[serde(default)]
    pub max_sockets: Option<u32>,
    /// 1-indexed socket positions that are always rainbow (built into the base).
    #[serde(default)]
    pub rainbow_sockets: Option<Vec<u32>>,
    #[serde(default)]
    pub set_id: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub herobound: Option<bool>,
    #[serde(default)]
    pub quest_item: Option<bool>,
    #[serde(default)]
    pub flavor: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub skill_bonuses: Option<HashMap<String, RangedValue>>,
    /// Presentation metadata for choosing the item's rolled class skill.
    #[serde(default)]
    pub random_skill_pool: Option<RandomSkillPool>,
    #[serde(default)]
    pub procs: Option<Vec<ItemProcSpec>>,
    #[serde(default)]
    pub unique_effects: Option<Vec<String>>,
    #[serde(default)]
    pub width: Option<u32>,
    #[serde(default)]
    pub height: Option<u32>,
    #[serde(default)]
    pub max_affixes: Option<u32>,
    #[serde(default)]
    pub socket_transforms: Option<HashMap<String, SocketEffect>>,
    #[serde(default)]
    pub random_affix_group_id: Option<String>,
    /// The one stat category the game rolls its random affixes from; none means any.
    #[serde(default)]
    pub random_affix_category: Option<String>,
}

impl ItemBase {
    pub fn rolls_random_affix(&self, affix: &Affix) -> bool {
        self.random_affix_group_id.as_ref() == Some(&affix.group_id)
            && self
                .random_affix_category
                .as_ref()
                .is_none_or(|category| affix.categories.contains(category))
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RandomSkillPool {
    #[serde(default)]
    pub class_id: Option<String>,
    #[serde(default)]
    pub tree: Option<String>,
    #[serde(default)]
    pub tag: Option<String>,
}

impl RandomSkillPool {
    /// A pool without a class draws from the build's class.
    pub fn accepts(&self, skill: &SkillSpec, build_class: Option<&str>) -> bool {
        self.class_id
            .as_deref()
            .or(build_class)
            .is_none_or(|id| id == skill.class_id)
            && self
                .tree
                .as_deref()
                .is_none_or(|tree| skill.tree.as_deref() == Some(tree))
            && self
                .tag
                .as_ref()
                .is_none_or(|tag| skill.tags.as_ref().is_some_and(|tags| tags.contains(tag)))
    }
}

// ---------- item set ----------

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemSetPiece {
    #[serde(default)]
    pub slot: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub item_id: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemSetBonus {
    pub pieces: u32,
    #[serde(default)]
    pub stats: StatMap,
    #[serde(default)]
    pub descriptions: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemSet {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub items: Vec<ItemSetPiece>,
    #[serde(default)]
    pub bonuses: Vec<ItemSetBonus>,
}

// ---------- augment ----------

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AugmentLevel {
    #[serde(default)]
    pub stats: StatMap,
    #[serde(default)]
    pub proc_chance: Option<f64>,
    #[serde(default)]
    pub proc_duration_sec: Option<f64>,
    /// Stats for `proc_duration_sec` once `burst_stacks` stacks are full (Monstrosity).
    #[serde(default)]
    pub burst: Option<StatMap>,
    /// Full hits one target takes from a proc; one when absent.
    #[serde(default)]
    pub hits: Option<f64>,
    /// Shown-only facts (range, projectiles, summon life, immunity).
    #[serde(default)]
    pub meta: HashMap<String, f64>,
}

/// How an augment's level stats reach the calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AugmentCalc {
    /// Always-on character stats.
    #[default]
    Stats,
    /// A timed buff or conditional bonus: stats apply while its Config toggle is on.
    Toggle,
    /// Its own hit: proc damage, never character stats.
    Proc,
    /// Not modelled; shown only.
    None,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AngelicAugment {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub trigger: String,
    #[serde(default)]
    pub calc: AugmentCalc,
    #[serde(default)]
    pub proc_cooldown: Option<f64>,
    /// "+X% damage per level of this augment" on its flat proc damage.
    #[serde(default)]
    pub synergy_per_level: Option<f64>,
    /// Element a weapon augment deals its hit as; physical when absent.
    #[serde(default)]
    pub element: Option<String>,
    /// Hits (one stack each) that fill the burst.
    #[serde(default)]
    pub burst_stacks: Option<f64>,
    /// Seconds between periodic effects (Titan's Power, Echoes of the Void).
    #[serde(default)]
    pub period: Option<f64>,
    /// Seconds each kill takes off `period`.
    #[serde(default)]
    pub cooldown_per_kill: Option<f64>,
    #[serde(default)]
    pub levels: Vec<AugmentLevel>,
}

impl AngelicAugment {
    /// The constant and the step per level behind the even level values of `stat`.
    pub(crate) fn formula(&self, stat: &str) -> Option<(f64, f64)> {
        let at = |level: usize| self.levels.get(level)?.stats.get(stat).copied();
        let (first, second) = (at(0)?, at(1)?);
        Some((2.0 * first - second, second - first))
    }

    /// The level's stats, clamped to the augment's level range.
    pub fn tier(&self, level: u32) -> Option<&AugmentLevel> {
        let last = self.levels.len() as u32;
        (last > 0).then(|| &self.levels[(level.clamp(1, last) - 1) as usize])
    }
}

/// Player-condition / proc-toggle key for an augment's Config switch.
pub fn augment_toggle_key(id: &str) -> String {
    format!("augment:{id}")
}

// ---------- item-granted skill ----------

/// Timed buff: `duration` s (+ `duration_per_rank` per rank above 1) every `cooldown` s.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BuffUptimeSpec {
    pub duration: f64,
    #[serde(default)]
    pub duration_per_rank: f64,
    pub cooldown: f64,
}

impl BuffUptimeSpec {
    // Rule 12/35: instant cast, the cooldown ticks with (1 + 0.005·haste).
    pub fn uptime(&self, rank: f64, haste: f64) -> f64 {
        let duration = self.duration + self.duration_per_rank * (rank - 1.0);
        (duration * (1.0 + 0.005 * haste).max(0.0) / self.cooldown).min(1.0)
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PassiveStatsSpec {
    #[serde(default)]
    pub base: Option<StatMap>,
    #[serde(default)]
    pub per_rank: Option<StatMap>,
    /// The stats work in these skills instead of on the character: skill id, then the stat here
    /// and the one that skill reads. Empty when only the passive's own proc uses them.
    #[serde(default)]
    pub only: Option<HashMap<String, HashMap<String, String>>>,
    /// Like `only`, on top of what the character gets.
    #[serde(default)]
    pub also: Option<HashMap<String, HashMap<String, String>>>,
    /// Factor on every value: the part of the uses that get them, or the stacks they build up to.
    #[serde(default)]
    pub share: Option<f64>,
    /// Stats that need another buff up: the stat and that buff's skill id.
    #[serde(default)]
    pub during: Option<HashMap<String, String>>,
    /// Set on a shapeshift form without a hit of its own: the stat and the node stat that raises
    /// it by percent.
    #[serde(default)]
    pub raised_by: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PassiveConvert {
    #[serde(default)]
    pub from: String,
    #[serde(default)]
    pub to: String,
    #[serde(default)]
    pub pct: f64,
    // total pct = base_pct + pct * rank; tooltips quote the rank-1 value,
    // so base_pct = shown - pct.
    #[serde(default)]
    pub base_pct: f64,
    /// "X is converted to Y" — the converted share leaves `from`. Without it the
    /// skill only grants Y on top, which is what "a portion of X" mods do.
    #[serde(default)]
    pub replaces: bool,
    /// "per N points of X": N = per + per_step * rank replaces the 100 the pct divides by.
    #[serde(default)]
    pub per: Option<f64>,
    #[serde(default)]
    pub per_step: f64,
    /// Only full steps of `per` count.
    #[serde(default)]
    pub whole_steps: bool,
}

impl PassiveConvert {
    fn step(&self, rank: f64) -> f64 {
        self.per.map_or(100.0, |per| per + self.per_step * rank)
    }

    /// Fraction of `from` added to `to` at `rank`.
    pub fn share(&self, rank: f64) -> f64 {
        (self.base_pct + self.pct * rank) / self.step(rank)
    }

    /// What `from` adds to `to` at `rank`.
    pub fn gain(&self, from: f64, rank: f64) -> f64 {
        let step = self.step(rank);
        let from = if self.whole_steps {
            (from / step).floor() * step
        } else {
            from
        };
        self.share(rank) * from
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct PassiveConverts {
    #[serde(default)]
    pub per_rank: Vec<PassiveConvert>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ProcDamageSpec {
    #[serde(rename = "type", default)]
    pub damage_type: String,
    #[serde(default)]
    pub base: f64,
    #[serde(default)]
    pub per_rank: f64,
}

/// What an item adds for one gem in its socket, next to the gem's own stats.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SocketEffect {
    #[serde(default)]
    pub skill_bonuses: RangedStatMap,
    #[serde(default)]
    pub procs: Vec<ItemProcSpec>,
    #[serde(flatten)]
    pub stats: RangedStatMap,
}

/// An item proc. Only the "cast a class skill" kind reaches the calc: `target`
/// names the skill and `cast_level` is the rank the item casts it at.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemProcSpec {
    #[serde(default)]
    pub trigger: String,
    #[serde(default)]
    pub chance: f64,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub cast_level: Option<u32>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub details: Option<String>,
    /// Display metadata; this does not grant an unconditional skill bonus.
    #[serde(default)]
    pub granted_skill: Option<ItemSkillGrant>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ItemSkillGrant {
    pub name: String,
    pub rank: RangedValue,
}

/// What the calc does with a tag-scoped stat; `None` = known scope, not modelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AffixEffect {
    Rank,
    Damage,
    /// Adds to the bonuses against the target's state instead of the skill's own percents.
    ExtraDamage,
    TotalDamage,
    FlatDamage,
    CriticalDamage,
    AttackSpeed,
    MaxAmount,
    None,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AffixTag {
    pub tags: Vec<String>,
    /// Tags that keep the affix off a skill.
    #[serde(default)]
    pub not: Vec<String>,
    pub effect: AffixEffect,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct SubskillTagChange {
    #[serde(default)]
    pub add: Vec<String>,
    #[serde(default)]
    pub remove: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ItemGrantedSkill {
    #[serde(default)]
    pub aura: bool,
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub passive_stats: Option<PassiveStatsSpec>,
    #[serde(default)]
    pub passive_converts: Option<PassiveConverts>,
    #[serde(default)]
    pub weapon_requirement: SkillWeaponRequirement,
    #[serde(default)]
    pub condition: Option<String>,
    /// Applies only while the granting item's rolled implicit values sum above this.
    #[serde(default)]
    pub stat_sum_threshold: Option<f64>,
    #[serde(default)]
    pub proc_damage: Option<Vec<ProcDamageSpec>>,
    #[serde(default)]
    pub proc_cooldown: Option<f64>,
    /// "+X% damage per level of this skill" on its own `proc_damage`.
    #[serde(default)]
    pub synergy_per_level: f64,
    /// Tags whose damage bonuses reach `proc_damage`.
    #[serde(default)]
    pub tags: Vec<String>,
    // GetDisabledUpgradeStats: a few granted skills never gain rank from stars.
    #[serde(default)]
    pub star_rank_locked: bool,
    /// Per-rank values shown in tooltips but not modelled by the calculator.
    #[serde(default)]
    pub effects: Vec<SkillEffectSpec>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillEffectSpec {
    pub label: String,
    #[serde(default)]
    pub base: f64,
    #[serde(default)]
    pub per_rank: f64,
    #[serde(default)]
    pub unit: String,
}

// ---------- character class ----------

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct CharacterClass {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub base_attributes: HashMap<String, f64>,
    #[serde(default)]
    pub base_stats: HashMap<String, f64>,
    #[serde(default)]
    pub stats_per_level: HashMap<String, f64>,
    #[serde(default)]
    pub stats_per_attribute: HashMap<String, HashMap<String, f64>>,
    #[serde(default)]
    pub starting_skills: Vec<String>,
}

// ---------- skill (full JSON shape) ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SkillKind {
    #[default]
    Active,
    Passive,
    Aura,
    Buff,
}

#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DamageRangeSpec {
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DamageFormulaSpec {
    pub base: f64,
    pub per_level: f64,
}

#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ManaCostFormulaSpec {
    pub base: f64,
    pub per_level: f64,
    #[serde(default)]
    pub rank_indexing: ManaCostRankIndexing,
}

#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ManaCostRankIndexing {
    #[default]
    FirstRankBase,
    FullRank,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct BonusSourceSpec {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub stat: String,
    #[serde(default)]
    pub value: f64,
    #[serde(default)]
    pub per: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttackKindSpec {
    Attack,
    Spell,
}

/// How the talent code turns the weapon percent V into the hit of a weapon dealing W.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum WeaponPercent {
    /// W × (1 + V %), the 100 % included in the stored percent.
    #[default]
    Bonus,
    /// W × V %.
    Whole,
    /// W + V / 100: a flat number, not a percent.
    Added,
}

/// The critical strikes and the Elemental Break an attack's parts use.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CritPool {
    /// The weapon part crits like an attack, the elemental part never does.
    #[default]
    Attack,
    /// A talent of the element alone: that part crits and breaks like a spell, the weapon part
    /// never crits.
    Spell,
    /// Each part crits on its own pool.
    Both,
}

/// How a summon's own attack reads its owner's stats.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SummonHit {
    /// Share of the attacks that take Summon Projectile Damage; the others take the melee one.
    #[serde(default)]
    pub ranged: f64,
    /// Elements of the gear's flat damage each attack adds: every one when absent.
    #[serde(default)]
    pub flat: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AttackSkillScalingSpec {
    /// The weapon formula includes a neutral 100%; synergies and matching tag
    /// bonuses scale only the remainder before it is added back to that 100%.
    #[serde(default)]
    pub weapon_bonus_scaling: bool,
    #[serde(default)]
    pub weapon_subtree_scales_full_hit: bool,
    #[serde(default)]
    pub weapon_percent: WeaponPercent,
    #[serde(default)]
    pub crit_pool: CritPool,
    /// The game strikes with the weapon itself, so the hit carries the gear's flat elements.
    #[serde(default)]
    pub weapon_elements: bool,
    /// The skill whose percents, at that skill's level, this one's talent code reads.
    #[serde(default)]
    pub percents_of: Option<String>,
    /// Stacks at full build-up; `weapon_damage_pct` and synergies are one stack's bonus.
    #[serde(default)]
    pub bonus_stacks: Option<f64>,
    #[serde(default)]
    pub weapon_damage_pct: Option<DamageFormulaSpec>,
    #[serde(default)]
    pub attack_rating_pct: Option<DamageFormulaSpec>,
    #[serde(default)]
    pub critical_chance: Option<DamageFormulaSpec>,
    #[serde(default)]
    pub critical_damage: Option<DamageFormulaSpec>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillRankSpec {
    pub rank: u32,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub stats: Option<StatMap>,
    #[serde(default)]
    pub mana_cost: Option<f64>,
    #[serde(default)]
    pub cooldown: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillProcSpec {
    #[serde(default)]
    pub chance: f64,
    #[serde(default)]
    pub trigger: String,
    #[serde(default)]
    pub target: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TriggeredBuffSpec {
    pub trigger: String,
    pub chance: f64,
    pub duration: f64,
}

/// Hits one use lands on the training dummy (dps_cards analysis, 160 px), in
/// units of the skill's main hit. Entities: per entity action.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct DummyHitsSpec {
    pub base: f64,
    #[serde(default)]
    pub base_projectiles: Option<u32>,
    #[serde(default)]
    pub per_extra_projectile: f64,
    /// Hits at the base projectile count and at each one more, where a fan lands them unevenly;
    /// `per_extra_projectile` carries on past the last.
    #[serde(default)]
    pub by_projectiles: Option<Vec<f64>>,
    /// Share of `base` that is a chain its hit makes after rolling the chain procs, so what those
    /// make from the hit makes one too: InheritModifiers hands on the skill's own entry.
    #[serde(default)]
    pub chain: Option<f64>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

impl DummyHitsSpec {
    /// Hits per use with `extra` projectiles past the base count; a fractional count takes the
    /// expectation between its neighbours.
    pub fn hits_with(&self, extra: f64) -> f64 {
        let Some(table) = self.by_projectiles.as_deref().filter(|t| !t.is_empty()) else {
            return self.base + self.per_extra_projectile * extra;
        };
        let at = extra.clamp(0.0, (table.len() - 1) as f64);
        let i = at.floor() as usize;
        let next = table.get(i + 1).copied().unwrap_or(table[i]);
        table[i] + (next - table[i]) * (at - i as f64) + self.per_extra_projectile * (extra - at)
    }
}

/// A use whose repeat period is set by a leap, charge or dash: the next use
/// waits `extra_frames` after the effect trigger (METODA rules 28/30).
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UsePeriodSpec {
    #[serde(default)]
    pub kind: String,
    pub extra_frames: f64,
    /// `Some(false)`: a charge without playerEffect[142], the period is the
    /// charge alone, without the floor(24/S) + 1 trigger frames.
    #[serde(default)]
    pub trigger: Option<bool>,
    #[serde(default)]
    pub note: Option<String>,
}

impl UsePeriodSpec {
    /// A skill a node turns into a toggle: it keeps summoning, whatever the cast speed and cooldown.
    pub fn toggle() -> Self {
        Self {
            kind: TOGGLE.into(),
            trigger: Some(false),
            ..Self::default()
        }
    }

    pub fn is_toggle(&self) -> bool {
        self.kind == TOGGLE
    }
}

/// Damage object the skill spawns, from the Hero Siege hit model. `lifetime` is
/// absent when the game kills the object by animation/alarm instead of a timer.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct HitModelSpec {
    #[serde(default)]
    pub object: String,
    #[serde(default)]
    pub tick_frequency: Option<f64>,
    #[serde(default)]
    pub lifetime: Option<f64>,
    /// Frames it keeps hitting after `lifetime` while it fades; Skill Duration does not stretch them.
    #[serde(default)]
    pub fade_frames: u32,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubskillEffectSpec {
    #[serde(default)]
    pub base: Option<StatMap>,
    #[serde(default)]
    pub per_rank: Option<StatMap>,
}

/// An ailment every hit of the skill applies, ticking for `percent` of the raw hit.
/// Synergies on the ailment's damage stat add to the percent.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InflictsSpec {
    pub state: String,
    pub percent: DamageFormulaSpec,
    /// The skill whose rank sets the percent, when it is not this one's own.
    #[serde(default)]
    pub rank_of: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged, rename_all_fields = "camelCase")]
pub enum AppliedStateValue {
    Name(String),
    Full {
        state: String,
        /// For an ailment: the share of the raw hit, in percent, each tick deals.
        #[serde(default)]
        amount: Option<AmountSpec>,
        /// The amount raises every share the skill already inflicts instead of adding one.
        #[serde(default)]
        multiplies: bool,
        /// The game never puts it on the target the skill hits.
        #[serde(default)]
        off_target: bool,
    },
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AmountSpec {
    #[serde(default)]
    pub base: Option<f64>,
    #[serde(default)]
    pub per_rank: Option<f64>,
    /// Amounts at ranks 1, 2, …, for a node whose amount is not linear in its rank; past the
    /// table the last one holds.
    #[serde(default)]
    pub by_rank: Option<Vec<f64>>,
    /// The stat each point of which gives the amount.
    #[serde(default)]
    pub of: Option<String>,
}

impl AmountSpec {
    pub fn at(&self, rank: u32) -> f64 {
        match self.by_rank.as_deref() {
            Some(table) if !table.is_empty() && rank > 0 => {
                table[(rank as usize).min(table.len()) - 1]
            }
            _ => self.base.unwrap_or(0.0) + self.per_rank.unwrap_or(0.0) * f64::from(rank),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct ChanceSpec {
    #[serde(default)]
    pub base: Option<f64>,
    #[serde(default)]
    pub per_rank: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubskillProcSpec {
    #[serde(default)]
    pub trigger: String,
    #[serde(default)]
    pub chance: ChanceSpec,
    #[serde(default)]
    pub effects: Option<SubskillEffectSpec>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub applies_states: Option<Vec<AppliedStateValue>>,
    /// The node whose proc this one's chance adds to; it rolls nothing itself.
    #[serde(default)]
    pub raises: Option<String>,
    /// Seconds the state lasts when the roll is made once a use (`on_cast` / `on_attack`): the
    /// node's effects then hold for that state's uptime (`subskill::use_roll_uptime`).
    #[serde(default)]
    pub duration: Option<f64>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubskillNodeSpec {
    pub id: String,
    #[serde(default)]
    pub position_index: u32,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Calculation assumptions/unsupported secondary behavior shown in details.
    #[serde(default)]
    pub calculation_note: Option<String>,
    /// The game's tooltip label of a stat or applied state, as a `planner.skills.game_stat.*` id.
    #[serde(default)]
    pub stat_labels: Option<HashMap<String, String>>,
    /// How the game uses the node where its tooltip misleads, shown in the node's tooltip.
    #[serde(default)]
    pub tooltip_note: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub max_rank: u32,
    #[serde(default)]
    pub effects: Option<SubskillEffectSpec>,
    #[serde(default)]
    pub triggered_buff: Option<TriggeredBuffSpec>,
    #[serde(default)]
    pub proc: Option<SubskillProcSpec>,
    #[serde(default)]
    pub requires_subskill: Option<String>,
    /// The game applies the node's stats only to its skill's own objects: they stay in the
    /// skill's scoped stats, never the shared ones.
    #[serde(default)]
    pub local: bool,
    /// dps_cards: what this subskill does to the training-dummy hit model.
    #[serde(default)]
    pub dummy: Option<SubskillDummySpec>,
}

impl SubskillNodeSpec {
    /// This node's own contribution to a planner stat at `rank`, as the
    /// subtree aggregation adds it (effects + chance-weighted proc effects).
    pub fn planner_stat(&self, key: &str, rank: u32) -> f64 {
        if rank == 0 {
            return 0.0;
        }
        let r = rank as f64;
        let of = |e: &SubskillEffectSpec| {
            e.base
                .as_ref()
                .and_then(|m| m.get(key))
                .copied()
                .unwrap_or(0.0)
                + e.per_rank
                    .as_ref()
                    .and_then(|m| m.get(key))
                    .copied()
                    .unwrap_or(0.0)
                    * r
        };
        let own = self.effects.as_ref().map(of).unwrap_or(0.0);
        let proc = self.proc.as_ref().map_or(0.0, |p| {
            let chance = p.chance.base.unwrap_or(0.0) + p.chance.per_rank.unwrap_or(0.0) * r;
            p.effects.as_ref().map(of).unwrap_or(0.0) * chance / 100.0
        });
        own + proc
    }

    /// The node's dps_cards dummy data changes the hits per use.
    pub fn counts_dummy_hits(&self) -> bool {
        (self.dummy.as_ref())
            .is_some_and(|d| d.effects.iter().any(SubskillDummyEffect::counts_hits))
    }

    /// The game keeps this node's damage to what its dummy effects count, or never reads it.
    pub fn owns_damage(&self) -> bool {
        self.dummy.as_ref().is_some_and(|d| d.own_damage)
    }
}

/// Per-subskill dummy effects from the dps_cards analysis
/// (planner_numbers/subskill_model). Values are per rank 1..maxRank.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubskillDummySpec {
    #[serde(default)]
    pub effects: Vec<SubskillDummyEffect>,
    /// The node's `<element>_skill_damage` and `of_total_damage` stay out of the skill's pools:
    /// the game gives them only to the node's own objects (its effects count them) or nowhere.
    #[serde(default)]
    pub own_damage: bool,
    /// What the game multiplies the node's damage percent by.
    #[serde(default)]
    pub count: Option<CountSpec>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
}

/// A count of shots, entities or stacks: its own `base`, what `nodes` add and, with `items`, what
/// the build adds. A node that keeps a share of the hit folds that many shots into one projectile.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CountSpec {
    pub base: f64,
    #[serde(default)]
    pub nodes: Vec<String>,
    #[serde(default)]
    pub items: bool,
    /// It counts the skill's entities, and the node leaves one that stands for them all.
    #[serde(default)]
    pub entities: bool,
    /// Percent each rank adds on top of the count.
    #[serde(default)]
    pub growth: f64,
    /// One hit in the count takes the percent, so each takes its share of it.
    #[serde(default)]
    pub share: bool,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SubskillDummyEffect {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub by_rank: Option<Vec<f64>>,
    #[serde(default)]
    pub base: Option<f64>,
    #[serde(default)]
    pub per_rank: Option<f64>,
    /// `extra_hits` only: "use" (once per use) or "hit" (per base hit).
    #[serde(default)]
    pub per: Option<String>,
    /// `extra_hits` that already count this subskill's extra projectiles.
    #[serde(default)]
    pub replaces_projectile_hits: bool,
    /// A proc (`extra_hits` per hit, or `hits_mult` on every hit) whose objects roll the skill's
    /// other chain procs: InheritModifiers leaves out only the roll that made them.
    #[serde(default)]
    pub chain: bool,
    /// A chain proc only the skill's own objects roll, never what another proc makes.
    #[serde(default)]
    pub base_only: bool,
    /// The per-hit chain procs this effect's objects roll (a per-use source, or a chain proc whose
    /// objects pass on fewer than the rest); empty: none.
    #[serde(default)]
    pub rolls: Option<Vec<String>>,
    /// A chain proc whose damage the cast fixes, whatever hit rolled it.
    #[serde(default)]
    pub absolute: bool,
    /// Hits a chain proc's objects roll on per rolling hit, when not its damage-weighted hits.
    #[serde(default)]
    pub count_by_rank: Option<Vec<f64>>,
    /// Applies only while this sibling subskill (planner id) is learned, `a=n` at rank n; `a|b`
    /// takes either, `!a|b` only while neither holds, and `&` joins clauses that must all hold.
    #[serde(default)]
    pub requires: Option<String>,
    /// `use_frames` only: whether the floor(24/S) + 1 trigger frames come first; the skill's
    /// own `usePeriod.trigger` when absent.
    #[serde(default)]
    pub trigger: Option<bool>,
    /// Values at the skill's base projectile count and at each one more, items and every node's
    /// projectiles counted, in place of the rank's.
    #[serde(default)]
    pub by_projectiles: Option<Vec<f64>>,
    #[serde(default)]
    pub note: Option<String>,
}

impl SubskillDummyEffect {
    /// Whether the effect changes the hits per use.
    pub fn counts_hits(&self) -> bool {
        matches!(
            self.kind.as_str(),
            "set_hits" | "hits_mult" | "extra_hits" | "cascade" | "chain_apart"
        )
    }

    /// Value at `rank` (1-based); ranks past the table keep its last value.
    pub fn value_at(&self, rank: u32) -> f64 {
        if let Some(table) = self.by_rank.as_ref().filter(|t| !t.is_empty()) {
            let i = (rank.max(1) as usize - 1).min(table.len() - 1);
            return table[i];
        }
        self.base.unwrap_or(0.0) + self.per_rank.unwrap_or(0.0) * rank as f64
    }

    /// Value with `extra` projectiles past the skill's base count, where `byProjectiles` holds a
    /// table, else at `rank`.
    pub fn value_with(&self, rank: u32, extra: f64) -> f64 {
        let Some(table) = self.by_projectiles.as_ref().filter(|t| !t.is_empty()) else {
            return self.value_at(rank);
        };
        // The last value holds past the table; lengthen the table if counts outgrow it.
        table[(extra.max(0.0) as usize).min(table.len() - 1)]
    }

    /// `countByRank` at `rank`, when the effect sets it.
    pub fn count_at(&self, rank: u32) -> Option<f64> {
        let table = self.count_by_rank.as_ref().filter(|t| !t.is_empty())?;
        Some(table[(rank.max(1) as usize - 1).min(table.len() - 1)])
    }
}

#[derive(Debug, Clone, Copy, Deserialize, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum SkillWeaponRequirement {
    #[default]
    None,
    Melee,
    Ranged,
    Shield,
    NoShield,
    /// One of the kind in either hand.
    Chainsaw,
    Mace,
    Sword,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SkillSpec {
    pub id: String,
    #[serde(default)]
    pub activation_kind: Option<SkillActivationKind>,
    #[serde(default)]
    pub class_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub kind: SkillKind,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub max_rank: u32,
    #[serde(default)]
    pub requires_level: Option<u32>,
    #[serde(default)]
    pub requires_skill: Option<String>,
    #[serde(default)]
    pub weapon_requirement: SkillWeaponRequirement,
    #[serde(default)]
    pub ranks: Vec<SkillRankSpec>,
    #[serde(default)]
    pub damage_type: Option<String>,
    /// The rest of the game's `abilityDamageType` list.
    #[serde(default)]
    pub other_damage_types: Vec<String>,
    #[serde(default)]
    pub summon_hit: Option<SummonHit>,
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(default)]
    pub movement_during_use: Option<f64>,
    #[serde(default)]
    pub range: Option<f64>,
    #[serde(default)]
    pub base_cast_rate: Option<f64>,
    #[serde(default)]
    pub base_projectiles: Option<u32>,
    #[serde(default)]
    pub uses_attack_speed: bool,
    #[serde(default)]
    pub uses_skill_haste: bool,
    /// The skill's projectile count goes through ReturnExtraSpellProjectiles.
    #[serde(default)]
    pub uses_extra_spell_projectiles: bool,
    /// Which speed drives the use animation in TalentUseSetSpeed: "attack"
    /// (abilityAttackSpeed set, weapon rate) or "cast" (castRate).
    #[serde(default)]
    pub speed_path: Option<String>,
    /// Damaging aura (LoadAuraScorching): one pulse every
    /// ceil(frames · (1 − aura_pulse_speed%)) + 1 frames, whatever the cast speed.
    #[serde(default)]
    pub pulse_frames: Option<f64>,
    /// A refreshing curse: the skill's hit every this many seconds for `effect_duration`.
    #[serde(default)]
    pub dot_tick_seconds: Option<f64>,
    #[serde(default)]
    pub base_cooldown: Option<f64>,
    /// Wait to change into a shapeshift form again; the attacks made in it do not wait for it.
    #[serde(default)]
    pub form_cooldown: Option<f64>,
    #[serde(default)]
    pub effect_duration: Option<f64>,
    #[serde(default)]
    pub damage_per_rank: Option<Vec<DamageRangeSpec>>,
    #[serde(default)]
    pub damage_formula: Option<DamageFormulaSpec>,
    #[serde(default)]
    pub inflicts: Option<InflictsSpec>,
    #[serde(default)]
    pub mana_cost_formula: Option<ManaCostFormulaSpec>,
    #[serde(default)]
    pub bonus_sources: Option<Vec<BonusSourceSpec>>,
    #[serde(default)]
    pub passive_stats: Option<PassiveStatsSpec>,
    #[serde(default)]
    pub passive_converts: Option<PassiveConverts>,
    #[serde(default)]
    pub buff_uptime: Option<BuffUptimeSpec>,
    #[serde(default)]
    pub triggered_buff: Option<TriggeredBuffSpec>,
    #[serde(default)]
    pub proc: Option<SkillProcSpec>,
    #[serde(default)]
    pub hit_model: Option<HitModelSpec>,
    #[serde(default)]
    pub dummy_hits: Option<DummyHitsSpec>,
    #[serde(default)]
    pub use_period: Option<UsePeriodSpec>,
    #[serde(default)]
    pub subskills: Option<Vec<SubskillNodeSpec>>,
    #[serde(default)]
    pub tree: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub attack_kind: Option<AttackKindSpec>,
    #[serde(default)]
    pub attack_scaling: Option<AttackSkillScalingSpec>,
}

impl SkillSpec {
    pub fn damage_types(&self) -> impl Iterator<Item = &str> {
        let others = self.other_damage_types.iter().map(String::as_str);
        self.damage_type.as_deref().into_iter().chain(others)
    }

    /// What raises each value of a form that only feeds the character's stats.
    pub fn form_raises(&self) -> Option<&HashMap<String, String>> {
        self.passive_stats.as_ref()?.raised_by.as_ref()
    }

    pub fn has_buff_toggle(&self) -> bool {
        self.kind == SkillKind::Buff
            || self.triggered_buff.is_some()
            || self.form_raises().is_some()
            || self
                .tags
                .as_ref()
                .is_some_and(|tags| tags.iter().any(|tag| tag == "Buff"))
    }
}
#[derive(Debug, Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SkillActivationKind {
    Cast,
    Attack,
    Other,
}

// ---------- game config ----------

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AttributeDef {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StatDef {
    pub key: String,
    pub name: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub format: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub modifies_attribute: Option<String>,
    #[serde(default)]
    pub cap: Option<f64>,
    #[serde(default)]
    pub skill_scoped: Option<bool>,
}

impl StatDef {
    /// Read from the item that rolls it, never from the sheet of the character.
    pub fn stays_on_item(&self) -> bool {
        self.category == "item"
    }

    pub fn is_on_sheet(&self) -> bool {
        !self.skill_scoped.unwrap_or(false) && !self.stays_on_item()
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SlotDef {
    pub key: String,
    pub name: String,
    pub group: String,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DiminishDef {
    pub threshold: f64,
    pub power: f64,
    #[serde(default)]
    pub cap: Option<f64>,
}

/// A resource that stacks in combat; the count is a Config knob and each stack
/// re-applies `per_stack` plus every `per_stack_stats` rate.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StackTypeDef {
    pub key: String,
    pub name: String,
    pub max_stat: String,
    #[serde(default)]
    pub per_stack: HashMap<String, f64>,
    /// Source stat already expressed "per stack" -> the stat it feeds.
    #[serde(default)]
    pub per_stack_stats: HashMap<String, String>,
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct GameConfig {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub attributes: Vec<AttributeDef>,
    #[serde(default)]
    pub stats: Vec<StatDef>,
    #[serde(default)]
    pub slots: Option<Vec<SlotDef>>,
    #[serde(default)]
    pub max_character_level: u32,
    #[serde(default)]
    pub ether_max_level: u32,
    #[serde(default)]
    pub attribute_points_per_level: u32,
    #[serde(default)]
    pub talent_points_per_level: u32,
    #[serde(default)]
    pub skill_points_per_level: u32,
    #[serde(default)]
    pub levels_per_subskill_point: u32,
    #[serde(default)]
    pub default_base_stats: Option<StatMap>,
    #[serde(default)]
    pub default_base_attributes: Option<HashMap<String, f64>>,
    #[serde(default)]
    pub default_stats_per_attribute: Option<HashMap<String, HashMap<String, f64>>>,
    #[serde(default)]
    pub attribute_divided_stats: Option<HashMap<String, HashMap<String, f64>>>,
    #[serde(default)]
    pub diminishing_returns: Option<HashMap<String, DiminishDef>>,
    #[serde(default)]
    pub stack_types: Vec<StackTypeDef>,
    #[serde(default)]
    pub difficulties: Vec<DifficultyDef>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DifficultyDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub resist_penalty: f64,
}

// ---------- build state ----------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SocketType {
    #[default]
    Normal,
    Rainbow,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquippedAffix {
    #[serde(default)]
    pub affix_id: String,
    #[serde(default)]
    pub tier: u32,
    #[serde(default)]
    pub roll: f64,
    #[serde(default)]
    pub custom_value: Option<f64>,
    /// The skill a "Random Skill" in the affix's text landed on, picked by the user.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skill_id: Option<String>,
    /// The chance an affix that casts a skill rolled; the highest until the user picks one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chance: Option<f64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct AugmentRef {
    pub id: String,
    pub level: u32,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EquippedItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subskill_boost_skill_id: Option<String>,
    pub base_id: String,
    #[serde(default)]
    pub stars: Option<u32>,
    #[serde(default)]
    pub affixes: Vec<EquippedAffix>,
    #[serde(default)]
    pub socket_count: u32,
    #[serde(default)]
    pub socketed: Vec<Option<String>>,
    #[serde(default)]
    pub socket_types: Vec<SocketType>,
    #[serde(default)]
    pub runeword_id: Option<String>,
    #[serde(default)]
    pub forged_mods: Vec<EquippedAffix>,
    #[serde(default)]
    pub augment: Option<AugmentRef>,
    #[serde(default, deserialize_with = "super::resistance::deserialize_overrides")]
    pub implicit_overrides: HashMap<String, f64>,
    /// Pinned totals for item-granted skill ranks, keyed by base skillBonuses name.
    #[serde(default)]
    pub skill_bonus_overrides: HashMap<String, f64>,
    /// Pinned rolls of the socketed runeword's ranged stats, keyed by stat.
    #[serde(
        default,
        deserialize_with = "super::resistance::deserialize_overrides",
        skip_serializing_if = "HashMap::is_empty"
    )]
    pub runeword_overrides: HashMap<String, f64>,
    /// Which skill the item's "Random Skill" roll landed on, picked by the user.
    #[serde(default)]
    pub random_skill_id: Option<String>,
    /// Which element the item's "Random Skill Element" roll landed on.
    #[serde(default)]
    pub random_skill_element: Option<String>,
    /// Which class the item's "All Skills (Class) (Any)" roll landed on.
    #[serde(default)]
    pub all_skills_class_id: Option<String>,
}

pub type Inventory = HashMap<SlotKey, EquippedItem>;

// ---------- custom stats ----------

/// User-defined override; `value` is free text parsed by `parse_custom_stat_value`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomStat {
    #[serde(default, deserialize_with = "super::resistance::deserialize_key")]
    pub stat_key: String,
    #[serde(default)]
    pub value: String,
}

// ---------- talent tree ----------

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TreeNodeInfo {
    #[serde(default)]
    pub note: Option<String>,
    #[serde(rename = "t", default)]
    pub title: String,
    #[serde(rename = "n", default)]
    pub kind: String,
    #[serde(rename = "l", default)]
    pub lines: Vec<String>,
    #[serde(rename = "g", default)]
    pub groups: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TreeSocketContent {
    Item {
        id: String,
    },
    Uncut {
        #[serde(default)]
        affixes: Vec<EquippedAffix>,
    },
}

#[cfg(test)]
mod item_presentation_metadata_tests {
    use super::*;

    #[test]
    fn real_item_json_preserves_random_skill_pool_and_proc_prose() {
        let charms: Vec<ItemBase> =
            serde_json::from_str(include_str!("../../../data/items/charms.json")).unwrap();
        let pool = charms
            .iter()
            .find_map(|base| base.random_skill_pool.as_ref())
            .unwrap();
        assert_eq!(pool.class_id.as_deref(), Some("marksman"));
        assert_eq!(pool.tree.as_deref(), Some("Engineer"));
        let weapons: Vec<ItemBase> =
            serde_json::from_str(include_str!("../../../data/items/weapons.json")).unwrap();
        let proc = &weapons
            .iter()
            .find(|base| base.id == "sword_angelic_st_mika_s_zweih_nder")
            .unwrap()
            .procs
            .as_ref()
            .unwrap()[0];
        assert_eq!(
            proc.description.as_deref(),
            Some("cast Divine Storm Level [75-90]")
        );
        assert!(proc
            .details
            .as_deref()
            .unwrap()
            .contains("area of effect lightning damage"));
    }
}
