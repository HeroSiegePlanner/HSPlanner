//! Item tooltip model and rendering.
use crate::{
    drop_text::{general_odds, source_lines},
    gear::{
        editor::{rarity_label, socketable_name},
        presentation::{augment_icon, item_icon, socketable_icon},
    },
    skill_details::{is_percent, stat_name, units},
};
use gpui_kit::base::TestSupportExt;
use gpui_kit::{prelude::*, *};
use hsplanner_engine::calc::{
    affix::{apply_stars_to_ranged_value, rolled_affix_value_with_stars},
    affix_skills::as_rolled,
    data,
    flask::flask_effect,
    rank::{RANDOM_SKILL_NAME, item_skill_bonus_override, item_skill_rank_range},
    stats,
    types::{
        Affix, AffixFormat, AffixSign, AngelicAugment, AugmentCalc, AugmentLevel, EquippedAffix,
        EquippedItem, ItemBase, ItemProcSpec, PassiveConvert, StatMap,
    },
};
use hsplanner_ui::i18n::{tr, trf};
use hsplanner_ui::numbers::range;
use hsplanner_ui::tooltip::CursorTooltipExt;
use hsplanner_ui::{
    theme::{self, TooltipTheme},
    tooltip_text::TooltipText,
};
use std::{
    collections::{BTreeMap, HashMap, HashSet},
    sync::{Arc, LazyLock},
    time::Duration,
};

static ITEM_STAT_ORDER: LazyLock<HashMap<String, ItemStatOrder>> = LazyLock::new(|| {
    [
        include_str!("../../../data/items/amulets.json"),
        include_str!("../../../data/items/armors.json"),
        include_str!("../../../data/items/belts.json"),
        include_str!("../../../data/items/boots.json"),
        include_str!("../../../data/items/charms.json"),
        include_str!("../../../data/items/gloves.json"),
        include_str!("../../../data/items/helmets.json"),
        include_str!("../../../data/items/potions.json"),
        include_str!("../../../data/items/relics.json"),
        include_str!("../../../data/items/rings.json"),
        include_str!("../../../data/items/shields.json"),
        include_str!("../../../data/items/weapons.json"),
    ]
    .into_iter()
    .flat_map(|json| {
        serde_json::from_str::<Vec<ItemStatOrder>>(json)
            .expect("embedded item display metadata must be valid")
    })
    .map(|order| (order.id.clone(), order))
    .collect()
});

const RANDOM_ELEMENT_KEY: &str = "random_skill_element";
const ALL_SKILLS_CLASS_KEY: &str = "all_skills_class";
const SUBSKILL_BOOST_KEY: &str = "subskill_boost";
const UNHOLY_EFFECT: &str = "Unholy";
const BONUS_SOCKET_MOD_ID: &str = "crystal_add_socket";
const EQUIPPED_MARK: &str = "✓";
const NOT_SUPPORTED_FOOTNOTE: &str = "item.unsupported_footnote";
/// Only the focused element hears of a pressed Alt, so a shown tooltip looks for it itself.
pub(crate) const ALT_CHECK: Duration = Duration::from_millis(50);
const RECOGNIZED_EFFECTS: [&str; 10] = [
    "attacks can hit multiple enemies",
    "cannot be frozen",
    "unholy",
    "movement phasing",
    "piercing attack",
    "half freeze duration",
    "double jump",
    "herobound",
    "all skills class",
    "mirrors your other ring",
];

type Ranged = (f64, f64);

// The calculation model intentionally uses maps. Keep the authored display order
// separately: these JSON fields render in source order.
#[derive(Default)]
struct OrderedKeys(Vec<String>);

impl<'de> serde::Deserialize<'de> for OrderedKeys {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct KeysVisitor;
        impl<'de> serde::de::Visitor<'de> for KeysVisitor {
            type Value = OrderedKeys;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an item stat map")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                mut map: M,
            ) -> Result<Self::Value, M::Error> {
                let mut keys = Vec::new();
                while let Some(key) = map.next_key()? {
                    keys.push(key);
                    map.next_value::<serde::de::IgnoredAny>()?;
                }
                Ok(OrderedKeys(keys))
            }
        }
        deserializer.deserialize_map(KeysVisitor)
    }
}

#[derive(serde::Deserialize)]
struct ItemStatOrder {
    id: String,
    #[serde(default)]
    implicit: OrderedKeys,
    #[serde(default, rename = "skillBonuses")]
    skill_bonuses: OrderedKeys,
}

fn ordered_keys<'a, V>(
    values: &'a HashMap<String, V>,
    authored: Option<&OrderedKeys>,
) -> Vec<&'a String> {
    let mut keys: Vec<_> = values.keys().collect();
    keys.sort_by_key(|key| {
        (
            authored
                .and_then(|order| order.0.iter().position(|authored| authored == *key))
                .unwrap_or(usize::MAX),
            *key,
        )
    });
    keys
}

pub(crate) fn implicit_keys(base: &ItemBase) -> Vec<&String> {
    base.implicit.as_ref().map_or_else(Vec::new, |values| {
        ordered_keys(values, ITEM_STAT_ORDER.get(&base.id).map(|o| &o.implicit))
    })
}

/// Base skill bonuses in authored order with the stars that raise them, then the completed
/// runeword's, if any, which stars skip.
fn skill_bonus_entries<'a>(
    base: &'a ItemBase,
    equipped: Option<&'a EquippedItem>,
    stars: Option<f64>,
) -> Vec<(
    &'a String,
    &'a hsplanner_engine::calc::types::RangedValue,
    Option<f64>,
)> {
    let mut entries: Vec<_> = skill_bonus_keys(base)
        .into_iter()
        .map(|name| {
            (
                name,
                &base.skill_bonuses.as_ref().expect("keys come from bonuses")[name],
                stars,
            )
        })
        .collect();
    if let Some(runeword) = equipped
        .and_then(|item| runeword_for(base, Some(item)))
        .and_then(|rw| rw.skill_bonuses.as_ref())
    {
        let mut extra: Vec<_> = runeword.iter().collect();
        extra.sort_by(|a, b| a.0.cmp(b.0));
        entries.extend(extra.into_iter().map(|(name, value)| (name, value, None)));
    }
    entries
}

pub(crate) fn skill_bonus_keys(base: &ItemBase) -> Vec<&String> {
    base.skill_bonuses.as_ref().map_or_else(Vec::new, |values| {
        ordered_keys(
            values,
            ITEM_STAT_ORDER.get(&base.id).map(|o| &o.skill_bonuses),
        )
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LineStyle {
    Implicit,
    Affix,
    Unholy,
    UnholyMissing,
    Runeword,
    Forged,
    Socket,
    SetActive,
    SetInactive,
    SetItems,
    Proc,
    Special,
    Unsupported,
    Muted,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HeaderTone {
    Gold,
    Orange,
    Red,
    Pink,
    Green,
    Muted,
}

pub(crate) enum Line {
    Row {
        label: String,
        value: String,
    },
    /// Short (value, label) facts read as one line: "20 s duration · 45 s cooldown".
    Facts(Vec<(String, String)>),
    Text {
        text: String,
        style: LineStyle,
        custom: bool,
    },
    Entry {
        title: String,
        style: LineStyle,
        suffix: Option<String>,
        desc: Option<String>,
        icon: Option<Arc<RenderImage>>,
        lines: Vec<String>,
    },
}

pub(crate) struct Section {
    header: Option<(String, HeaderTone, Option<String>)>,
    lines: Vec<Line>,
    footnote: Option<&'static str>,
}

impl Section {
    fn plain(lines: Vec<Line>) -> Self {
        Self {
            header: None,
            lines,
            footnote: None,
        }
    }
    fn titled(text: impl Into<String>, tone: HeaderTone, lines: Vec<Line>) -> Self {
        Self {
            header: Some((text.into(), tone, None)),
            lines,
            footnote: None,
        }
    }
}

pub(crate) struct ItemTooltipModel {
    pub name: String,
    pub tone: String,
    pub type_line: String,
    pub image_id: String,
    /// Replaces the item icon looked up by `image_id` (augments have their own art).
    pub icon: Option<Arc<RenderImage>>,
    pub sections: Vec<Section>,
    pub footer: Option<String>,
}

/// "12–18 s", or "12 s" where both ends meet.
pub(crate) fn conversion_line(convert: &PassiveConvert, rank: Ranged) -> String {
    let percent = |rank: f64| (convert.share(rank) * 10_000.).round() / 100.;
    let text = if convert.replaces {
        "item.convert_damage"
    } else {
        "item.add_damage"
    };
    trf(
        text,
        &[
            ("percent", span((percent(rank.0), percent(rank.1)), "%")),
            ("from", stat_name(&convert.from)),
            ("to", stat_name(&convert.to)),
        ],
    )
}

pub(crate) fn span((min, max): Ranged, unit: &str) -> String {
    format!("{}{unit}", range(&num(min), &num(max)))
}

fn num(value: f64) -> String {
    let rounded = (value.abs() * 100.).round() / 100.;
    if rounded.fract() == 0. {
        format!("{rounded:.0}")
    } else {
        format!("{rounded}")
    }
}

fn plain(value: f64) -> String {
    let rounded = (value * 100.).round() / 100.;
    if rounded.fract() == 0. {
        format!("{rounded:.0}")
    } else {
        format!("{rounded}")
    }
}

// `formatValue`: "+12%", "+[3-5]" for ranges; an empty key means no suffix.
pub(crate) fn format_ranged(value: Ranged, key: &str) -> String {
    let suffix = if !key.is_empty() && is_percent(key) {
        "%"
    } else {
        ""
    };
    let (min, max) = value;
    let sign = if min >= 0. { "+" } else { "" };
    if min == max {
        return format!("{sign}{}{suffix}", plain(min));
    }
    if min < 0. && max < 0. {
        let (least, most) = (-min.max(max), -min.min(max));
        return format!("-[{}-{}]{suffix}", plain(least), plain(most));
    }
    format!("{sign}[{}-{}]{suffix}", plain(min), plain(max))
}

fn is_zero(value: Ranged) -> bool {
    value.0 == 0. && value.1 == 0.
}

fn range_token(min: f64, max: f64) -> String {
    if num(min) == num(max) {
        num(min)
    } else {
        format!("[{}-{}]", num(min), num(max))
    }
}

/// An affix's value is the last number of its text; the chance to cast comes before it.
pub(crate) fn replace_last(text: &str, from: &str, to: &str) -> Option<String> {
    let (before, after) = text.rsplit_once(from)?;
    Some(format!("{before}{to}{after}"))
}

pub(crate) fn describe_affix_value(affix: &Affix, value: f64) -> Option<String> {
    let (min, max) = affix.value_min.zip(affix.value_max)?;
    replace_last(&affix.description, &range_token(min, max), &num(value))
}

// `descriptionWithoutValue`: strip a leading "+[1-3]% " or "-12 " style value.
pub(crate) fn description_without_value(description: &str) -> String {
    let rest = description.trim_start_matches(['+', '-']);
    let rest = if let Some(after) = rest.strip_prefix('[') {
        after.split_once(']').map(|(_, tail)| tail).unwrap_or(rest)
    } else if rest.starts_with(|c: char| c.is_ascii_digit()) {
        rest.trim_start_matches(|c: char| c.is_ascii_digit() || c == '.')
    } else {
        return description.split_whitespace().collect::<Vec<_>>().join(" ");
    };
    rest.trim_start_matches('%')
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Empty for a text that names no amount, like "Cannot be Frozen".
pub(crate) fn format_affix_value(affix: &Affix, value: f64) -> String {
    if !affix.description.contains(|c: char| c.is_ascii_digit()) {
        return String::new();
    }
    if let Some(key) = &affix.stat_key {
        return format_ranged((value, value), key);
    }
    let display_minus =
        affix.description.trim_start().starts_with('-') || matches!(affix.sign, AffixSign::Minus);
    let sign = if value < 0. || display_minus {
        "-"
    } else {
        "+"
    };
    let suffix = if matches!(affix.format, AffixFormat::Percent) {
        "%"
    } else {
        ""
    };
    format!("{sign}{}{suffix}", num(value))
}

fn skill_name(id: &str) -> Option<String> {
    data::skill_name_by_id(id).map(str::to_owned)
}

fn random_skill_label(skill_id: Option<&str>) -> String {
    skill_id
        .and_then(skill_name)
        .unwrap_or_else(|| tr("item.random_skill_unrolled").to_owned())
}

fn random_element_label(element: Option<&str>) -> String {
    match element {
        Some(element) => trf(
            "item.random_element_skills",
            &[("arg0", crate::gear::element_label(element))],
        ),
        None => tr("item.random_element_unrolled").into(),
    }
}

fn all_skills_class_label(class_id: Option<&str>) -> String {
    match class_id.and_then(data::get_class) {
        Some(class) => trf("item.class_skills", &[("arg0", (class.name).to_string())]),
        None if class_id.is_some() => tr("item.all_class_skills").into(),
        None => tr("item.all_class_skills_unrolled").into(),
    }
}

fn subskill_boost_label(skill_id: Option<&str>) -> String {
    match skill_id.and_then(skill_name) {
        Some(name) => trf("item.subskills", &[("name", (name).to_string())]),
        None if skill_id.is_some() => tr("item.random_subskills").into(),
        None => tr("item.random_subskills_unrolled").into(),
    }
}

pub(crate) fn trigger_label(trigger: &str) -> Option<&'static str> {
    Some(match trigger {
        "on_hit" => tr("item.on_hit"),
        "on_attack" => tr("item.on_attack"),
        "when_struck" => tr("item.when_struck"),
        "on_kill" => tr("item.on_kill"),
        "on_cast" => tr("item.on_cast"),
        "on_block" => tr("item.on_block"),
        "on_spell_hit" => tr("item.on_spell_hit"),
        "on_death" => tr("item.on_death"),
        "aura" => tr("item.aura"),
        _ => return None,
    })
}

fn proc_line(proc: &ItemProcSpec) -> Line {
    let mut title = match trigger_label(&proc.trigger) {
        Some(label) => trf(
            "item.proc_chance",
            &[
                ("arg0", (num(proc.chance)).to_string()),
                ("label", (label).to_string()),
            ],
        ),
        None => format!("{}% {}", num(proc.chance), proc.trigger.replace('_', " ")),
    };
    if let Some(description) = &proc.description {
        title = match trigger_label(&proc.trigger) {
            Some(label) => trf(
                "item.proc_description",
                &[
                    ("arg0", (num(proc.chance)).to_string()),
                    ("label", (label).to_string()),
                    ("description", (description).to_string()),
                ],
            ),
            None => format!("{}% {description}", num(proc.chance)),
        };
    } else {
        match (&proc.target, proc.cast_level) {
            (Some(target), Some(level)) => {
                title = trf(
                    "item.proc_cast_level",
                    &[
                        ("trigger", title),
                        ("level", level.to_string()),
                        ("target", target.to_owned()),
                    ],
                )
            }
            (Some(target), None) => {
                title = trf(
                    "item.proc_cast",
                    &[("trigger", title), ("target", target.to_owned())],
                )
            }
            _ => {}
        }
    }
    Line::Entry {
        title,
        style: LineStyle::Proc,
        suffix: None,
        desc: proc.details.clone(),
        icon: None,
        lines: Vec::new(),
    }
}

fn stars_for(base: &ItemBase, equipped: Option<&EquippedItem>) -> Option<u32> {
    if !data::can_star_forge(&base.slot, &base.rarity) {
        return None;
    }
    equipped.and_then(|item| item.stars)
}

pub(crate) fn runeword_for(
    base: &ItemBase,
    equipped: Option<&EquippedItem>,
) -> Option<&'static hsplanner_engine::calc::types::Runeword> {
    let socketed: Vec<Option<&str>> = equipped?.socketed.iter().map(|id| id.as_deref()).collect();
    data::detect_runeword(base, &socketed)
}

pub(crate) fn stat_line(key: &str, value: Ranged) -> String {
    format!("{} {}", format_ranged(value, key), stat_name(key))
}

/// Potion lines that describe the flask itself: (display order, value, label key).
fn flask_fact(effect: &str) -> Option<(u8, String, &'static str)> {
    let lower = effect.trim().to_lowercase();
    let value = lower
        .split_whitespace()
        .find_map(|w| w.parse::<f64>().ok())?;
    let seconds = || format!("{} s", num(value));
    if lower.starts_with("potion effect duration") {
        Some((0, seconds(), "item.potion_duration"))
    } else if lower.starts_with("flask cooldown") {
        Some((1, seconds(), "item.flask_cooldown"))
    } else if lower.ends_with("maximum potion charges") {
        let label = if value == 1. {
            "item.potion_charge"
        } else {
            "item.potion_charges"
        };
        Some((2, num(value), label))
    } else {
        None
    }
}

pub(crate) fn build_model(
    base: &ItemBase,
    equipped: Option<&EquippedItem>,
    equipped_ids: &[String],
) -> ItemTooltipModel {
    let runeword = runeword_for(base, equipped);
    let tone = if runeword.is_some() {
        "rare".to_owned()
    } else {
        base.rarity.clone()
    };
    let stars = equipped.and_then(|item| data::effective_stars(&base.slot, base, item));
    let mut sections = Vec::new();

    let mut rows = Vec::new();
    if let Some(defense) = stats::item_defense(&base.slot, base, equipped) {
        rows.push(Line::Row {
            label: tr("gear.defense").into(),
            value: span(defense, ""),
        });
    }
    if let Some((min, max)) = base.damage_min.zip(base.damage_max) {
        rows.push(Line::Row {
            label: tr("item.damage").into(),
            value: span((min, max), ""),
        });
    }
    let block = stats::item_block(&base.slot, base, equipped);
    if let Some(block) = block.filter(|_| base.block_chance.is_some()) {
        rows.push(Line::Row {
            label: tr("item.block").into(),
            value: span(block, "%"),
        });
    }
    if let Some(speed) = base.attack_speed {
        rows.push(Line::Row {
            label: tr("item.attacks_per_second").into(),
            value: span(speed.as_ranged(), ""),
        });
    }
    let drunk = flask_effect(base, equipped);
    let given = drunk.map(|effect| {
        [
            (
                effect.life,
                "item.potion_life_per_second",
                "item.potion_life_at_once",
            ),
            (
                effect.mana,
                "item.potion_mana_per_second",
                "item.potion_mana_at_once",
            ),
        ]
    });
    for (amount, per_second, at_once) in given.into_iter().flatten() {
        let Some(amount) = amount else { continue };
        rows.push(Line::Row {
            label: tr(per_second).into(),
            value: span(amount.per_second, ""),
        });
        if amount.at_once.1 > 0. {
            rows.push(Line::Row {
                label: tr(at_once).into(),
                value: span(amount.at_once, ""),
            });
        }
    }
    if !rows.is_empty() {
        sections.push(Section::plain(rows));
    }
    let mut flask: Vec<_> = base
        .unique_effects
        .iter()
        .flatten()
        .filter_map(|e| flask_fact(e))
        .collect();
    let duration = drunk.map(|effect| format!("{} s", num(effect.seconds)));
    flask.extend(duration.map(|seconds| (0, seconds, "item.potion_duration")));
    flask.sort_by_key(|(order, _, _)| *order);
    if !flask.is_empty() {
        sections.push(Section::plain(vec![Line::Facts(
            flask
                .into_iter()
                .map(|(_, value, label)| (value, tr(label).into()))
                .collect(),
        )]));
    }

    let overrides = equipped.map(|item| &item.implicit_overrides);
    let mut implicit_values: Vec<(String, Ranged, bool)> = Vec::new();
    let mut implicit_override_keys = HashSet::new();
    if let Some(implicit) = &base.implicit {
        for key in implicit_keys(base) {
            let stat_key = if key == RANDOM_ELEMENT_KEY {
                equipped
                    .and_then(|item| item.random_skill_element.as_deref())
                    .map(|element| format!("{element}_skills"))
                    .unwrap_or_else(|| key.clone())
            } else if key == ALL_SKILLS_CLASS_KEY {
                equipped
                    .and_then(|item| item.all_skills_class_id.as_deref())
                    .map(|class| format!("all_skills_{class}"))
                    .unwrap_or_else(|| key.clone())
            } else {
                key.clone()
            };
            implicit_override_keys.insert(key.clone());
            implicit_override_keys.insert(stat_key.clone());
            if let Some(custom) = overrides.and_then(|o| o.get(key).or_else(|| o.get(&stat_key))) {
                if *custom != 0. {
                    implicit_values.push((key.clone(), (*custom, *custom), true));
                }
                continue;
            }
            let shown = apply_stars_to_ranged_value(implicit[key].as_ranged(), &stat_key, stars);
            if !is_zero(shown) {
                implicit_values.push((key.clone(), shown, false));
            }
        }
    }
    if let Some(overrides) = overrides {
        let mut extra: Vec<(&String, &f64)> = overrides
            .iter()
            .filter(|(key, _)| !implicit_override_keys.contains(*key))
            .collect();
        extra.sort_by(|a, b| a.0.cmp(b.0));
        for (key, value) in extra {
            if *value != 0. {
                implicit_values.push((key.clone(), (*value, *value), true));
            }
        }
    }
    let mut implicit_lines: Vec<Line> = implicit_values
        .into_iter()
        .map(|(key, value, custom)| {
            let text = match key.as_str() {
                RANDOM_ELEMENT_KEY => format!(
                    "{} {}",
                    format_ranged(value, ""),
                    random_element_label(equipped.and_then(|i| i.random_skill_element.as_deref()))
                ),
                ALL_SKILLS_CLASS_KEY => format!(
                    "{} {}",
                    format_ranged(value, ""),
                    all_skills_class_label(equipped.and_then(|i| i.all_skills_class_id.as_deref()))
                ),
                SUBSKILL_BOOST_KEY => format!(
                    "{} {}",
                    format_ranged(value, ""),
                    subskill_boost_label(
                        equipped.and_then(|i| i.subskill_boost_skill_id.as_deref())
                    )
                ),
                _ => stat_line(&key, value),
            };
            Line::Text {
                text,
                style: LineStyle::Implicit,
                custom,
            }
        })
        .collect();

    let granted = granted_skill_entries(base, equipped, stars);
    let granted_names: HashSet<String> = granted
        .iter()
        .map(|(skill, _, _)| skill.name.trim().to_lowercase())
        .collect();
    {
        let gems = equipped.map(|item| data::socket_skill_bonuses(base, item));
        let mut from_gems: Vec<_> = gems.into_iter().flatten().collect();
        from_gems.sort_by_key(|(name, _)| *name);
        let own = skill_bonus_entries(base, equipped, stars).into_iter();
        let bonuses = own.chain(
            from_gems
                .into_iter()
                .map(|(name, value)| (name, value, None)),
        );
        for (name, value, stars) in bonuses {
            if granted_names.contains(&name.trim().to_lowercase()) {
                continue;
            }
            let custom = equipped.and_then(|i| item_skill_bonus_override(i, name));
            let label = if name == RANDOM_SKILL_NAME {
                random_skill_label(equipped.and_then(|i| i.random_skill_id.as_deref()))
            } else {
                name.clone()
            };
            let shown = item_skill_rank_range(name, value.as_ranged(), stars, custom);
            if is_zero(shown) {
                continue;
            }
            implicit_lines.push(Line::Text {
                text: trf(
                    "item.skill_value",
                    &[
                        ("arg0", (format_ranged(shown, "")).to_string()),
                        ("label", (label).to_string()),
                    ],
                ),
                style: LineStyle::Implicit,
                custom: custom.is_some(),
            });
        }
    }

    if !implicit_lines.is_empty() {
        sections.push(Section::titled(
            tr("item.implicit"),
            HeaderTone::Gold,
            implicit_lines,
        ));
    }
    if let Some(runeword) = runeword {
        let pinned = |key: &String| equipped.and_then(|item| item.runeword_overrides.get(key));
        let mut stats: Vec<(&String, Ranged)> = runeword
            .stats
            .iter()
            .map(|(key, value)| {
                let rolled = pinned(key).map_or_else(|| value.as_ranged(), |&v| (v, v));
                (key, rolled)
            })
            .filter(|(_, value)| !is_zero(*value))
            .collect();
        stats.sort_by(|a, b| a.0.cmp(b.0));
        let lines: Vec<Line> = stats
            .into_iter()
            .map(|(key, value)| Line::Text {
                text: stat_line(key, value),
                style: LineStyle::Runeword,
                custom: pinned(key).is_some(),
            })
            .chain(runeword.description.iter().map(|text| Line::Text {
                text: text.clone(),
                style: LineStyle::Runeword,
                custom: false,
            }))
            .chain(runeword.procs.iter().flatten().map(proc_line))
            .collect();
        if !lines.is_empty() {
            sections.push(Section::titled(
                tr("item.runeword"),
                HeaderTone::Gold,
                lines,
            ));
        }
    }

    if !granted.is_empty() {
        sections.push(Section::titled(
            tr("item.granted_effects"),
            HeaderTone::Orange,
            granted
                .into_iter()
                .map(|(skill, rank, lines)| Line::Entry {
                    title: skill.name.clone(),
                    style: LineStyle::Implicit,
                    suffix: Some(trf("item.rank", &[("rank", (rank).to_string())])),
                    desc: skill
                        .description
                        .clone()
                        .filter(|text| !text.trim().is_empty()),
                    icon: None,
                    lines,
                })
                .collect(),
        ));
    }

    let (supported, unsupported, unholy) = affix_lines(
        equipped.map(|i| i.affixes.as_slice()).unwrap_or_default(),
        stars,
        equipped.and_then(|i| i.random_skill_element.as_deref()),
    );
    if !supported.is_empty() {
        sections.push(Section::titled(
            tr("gear.affixes"),
            HeaderTone::Gold,
            supported,
        ));
    }
    let unholy_slots = base
        .unique_effects
        .iter()
        .flatten()
        .filter(|e| e.trim() == UNHOLY_EFFECT)
        .count();
    let unrolled = unholy_slots.saturating_sub(unholy.len());
    if !unholy.is_empty() || unrolled > 0 {
        let mut lines = unholy;
        lines.extend((0..unrolled).map(|_| Line::Text {
            text: tr("item.unholy_not_rolled").into(),
            style: LineStyle::UnholyMissing,
            custom: false,
        }));
        sections.push(Section::titled(
            tr("gear.unholy_affixes"),
            HeaderTone::Pink,
            lines,
        ));
    }

    if let Some(item) = equipped
        && data::accepts_crystal(&base.slot, &base.rarity)
    {
        let forged: Vec<Line> = item
            .forged_mods
            .iter()
            .filter_map(|eq| data::get_crystal_mod_on(base, &eq.affix_id).map(|m| (eq, m)))
            .map(|(eq, m)| Line::Text {
                text: eq
                    .custom_value
                    .and_then(|value| describe_affix_value(&m, value))
                    .unwrap_or_else(|| m.description.clone()),
                style: LineStyle::Forged,
                custom: eq.custom_value.is_some(),
            })
            .collect();
        if !forged.is_empty() {
            sections.push(Section::titled(
                tr("gear.forged_crystal"),
                HeaderTone::Red,
                forged,
            ));
        }
    }

    if let Some(item) = equipped {
        let groups = socket_groups(item, base);
        if !groups.is_empty() {
            sections.push(Section::titled(
                tr("item.from_sockets"),
                HeaderTone::Gold,
                groups
                    .into_iter()
                    .map(|(name, count, stats)| Line::Entry {
                        title: if count > 1 {
                            format!("{name} ×{count}")
                        } else {
                            name.clone()
                        },
                        style: LineStyle::Socket,
                        suffix: None,
                        desc: None,
                        icon: socketable_icon(&name),
                        // A runeword's stats already include its runes.
                        lines: stats
                            .into_iter()
                            .filter(|_| runeword.is_none())
                            .map(|(key, value)| stat_line(&key, value))
                            .collect(),
                    })
                    .collect(),
            ));
        }
        if let Some(augment_ref) = &item.augment
            && let Some(augment) = data::get_augment(&augment_ref.id)
        {
            let index =
                (augment_ref.level.max(1) as usize - 1).min(augment.levels.len().saturating_sub(1));
            if let Some(tier) = augment.levels.get(index) {
                let mut stats: Vec<(&String, &f64)> = tier
                    .stats
                    .iter()
                    .filter(|(k, v)| {
                        **v != 0. && !(k.starts_with("max_") && k.ends_with("_stacks"))
                    })
                    .collect();
                stats.sort_by(|a, b| a.0.cmp(b.0));
                sections.push(Section::titled(
                    tr("item.angelic_augment"),
                    HeaderTone::Gold,
                    vec![Line::Entry {
                        title: augment.name.clone(),
                        style: LineStyle::Implicit,
                        suffix: Some(trf(
                            "item.level",
                            &[("arg0", (augment_ref.level).to_string())],
                        )),
                        desc: match augment.calc {
                            AugmentCalc::Stats => None,
                            AugmentCalc::Proc => Some(trf(
                                "item.augment_proc",
                                &[
                                    ("chance", num(tier.proc_chance.unwrap_or(0.))),
                                    ("trigger", augment.trigger.replace('_', " ")),
                                ],
                            )),
                            AugmentCalc::Toggle => Some(tr("item.augment_toggle").to_owned()),
                            AugmentCalc::None => Some(tr("item.augment_none").to_owned()),
                        },
                        icon: augment_icon(&augment.id),
                        lines: stats
                            .into_iter()
                            .map(|(key, value)| augment_stat_line(key, (*value, *value)))
                            .collect(),
                    }],
                ));
            }
        }
    }

    if let Some(set) = base.set_id.as_deref().and_then(data::get_set)
        && !set.bonuses.is_empty()
    {
        let equipped_count = equipped_ids
            .iter()
            .filter(|id| data::get_item(id).is_some_and(|b| b.set_id.as_deref() == Some(&set.id)))
            .count() as u32;
        let mut lines: Vec<Line> = set
            .bonuses
            .iter()
            .map(|bonus| {
                let active = equipped_count >= bonus.pieces;
                Line::Entry {
                    title: if active {
                        trf("item.set_active", &[("arg0", (bonus.pieces).to_string())])
                    } else {
                        trf("item.set_count", &[("arg0", (bonus.pieces).to_string())])
                    },
                    style: if active {
                        LineStyle::SetActive
                    } else {
                        LineStyle::SetInactive
                    },
                    suffix: None,
                    desc: None,
                    icon: None,
                    lines: bonus.descriptions.clone().unwrap_or_default(),
                }
            })
            .collect();
        lines.push(Line::Entry {
            title: tr("gear.set_items").into(),
            style: LineStyle::SetItems,
            suffix: None,
            desc: None,
            icon: None,
            lines: set
                .items
                .iter()
                .map(|piece| {
                    let mark = if equipped_ids.contains(&piece.item_id) {
                        EQUIPPED_MARK
                    } else {
                        "·"
                    };
                    format!("{mark} {} ({})", piece.name, piece.slot)
                })
                .collect(),
        });
        sections.push(Section {
            header: Some((
                set.name.clone(),
                HeaderTone::Green,
                Some(trf(
                    "item.set_pieces",
                    &[
                        ("equipped_count", (equipped_count).to_string()),
                        ("arg0", (set.items.len()).to_string()),
                    ],
                )),
            )),
            lines,
            footnote: None,
        });
    }

    let procs: Vec<Line> = match equipped {
        Some(item) => data::proc_entries(base, item).map(proc_line).collect(),
        None => base.procs.iter().flatten().map(proc_line).collect(),
    };
    if base.rarity != "relic" && !procs.is_empty() {
        sections.push(Section::plain(procs));
    }

    let effects: Vec<&String> = base
        .unique_effects
        .iter()
        .flatten()
        .filter(|e| e.trim() != UNHOLY_EFFECT && flask_fact(e).is_none())
        .filter(|effect| {
            base.rarity != "relic"
                || !effect
                    .split_once(':')
                    .is_some_and(|(name, _)| granted_names.contains(&name.trim().to_lowercase()))
        })
        .collect();
    let recognized =
        |effect: &str| RECOGNIZED_EFFECTS.contains(&effect.trim().to_lowercase().as_str());
    let special: Vec<Line> = effects
        .iter()
        .filter(|e| recognized(e))
        .map(|e| Line::Text {
            text: (*e).clone(),
            style: LineStyle::Special,
            custom: false,
        })
        .collect();
    if !special.is_empty() {
        sections.push(Section::titled(
            tr("item.special_effects"),
            HeaderTone::Gold,
            special,
        ));
    }
    let mut not_supported = unsupported;
    not_supported.extend(
        effects
            .iter()
            .filter(|e| !recognized(e))
            .map(|e| Line::Text {
                text: (*e).clone(),
                style: LineStyle::Unsupported,
                custom: false,
            }),
    );
    if !not_supported.is_empty() {
        sections.push(Section {
            header: Some((tr("item.not_supported").into(), HeaderTone::Muted, None)),
            lines: not_supported,
            footnote: Some(tr(NOT_SUPPORTED_FOOTNOTE)),
        });
    }

    let description: Vec<Line> = [&base.description, &base.flavor]
        .into_iter()
        .flatten()
        .map(|text| Line::Text {
            text: text.clone(),
            style: LineStyle::Muted,
            custom: false,
        })
        .collect();
    if !description.is_empty() {
        sections.push(Section::plain(description));
    }

    let mut footer = Vec::new();
    if let Some(level) = runeword
        .and_then(|r| r.requires_level)
        .or(base.requires_level)
    {
        footer.push(trf(
            "item.required_level",
            &[("level", (level).to_string())],
        ));
    }
    if let Some(level) = base.item_level {
        footer.push(trf("item.item_level", &[("level", (level).to_string())]));
    }
    if let Some(grade) = &base.grade {
        footer.push(trf("item.grade", &[("grade", (grade).to_string())]));
    }

    ItemTooltipModel {
        name: display_name(base, equipped, runeword.map(|r| r.name.as_str())),
        tone,
        type_line: type_line(
            base,
            equipped,
            stars_for(base, equipped),
            runeword.is_some(),
        ),
        image_id: base.id.clone(),
        icon: None,
        sections,
        footer: (!footer.is_empty()).then(|| footer.join(" · ")),
    }
}

/// Picker tooltip for an angelic augment: proc facts, its stats from level 1 to the
/// last level, and how the planner counts it.
pub(crate) fn augment_model(augment: &AngelicAugment) -> ItemTooltipModel {
    let first = augment.levels.first();
    let last = augment.levels.last();
    let range = |pick: &dyn Fn(&AugmentLevel) -> Option<f64>| -> Option<Ranged> {
        Some((first.and_then(pick)?, last.and_then(pick)?))
    };

    let mut facts = Vec::new();
    if let Some(chance) = first.and_then(|tier| tier.proc_chance) {
        facts.push((
            format!("{}%", num(chance)),
            augment.trigger.replace('_', " "),
        ));
    }
    if let Some(cooldown) = augment.proc_cooldown.or(augment.period) {
        facts.push((
            format!("{} s", num(cooldown)),
            tr("item.flask_cooldown").to_owned(),
        ));
    }
    if let Some(duration) = range(&|tier| tier.proc_duration_sec) {
        facts.push((span(duration, " s"), tr("item.potion_duration").to_owned()));
    }
    for (key, label, unit) in [
        ("immune_duration", "item.augment_immunity", " s"),
        ("range", "item.augment_range", ""),
        ("projectiles", "item.augment_projectiles", ""),
        ("summon_life", "item.augment_summon_life", ""),
        ("max_stacks", "item.augment_stacks", ""),
    ] {
        if let Some(value) = range(&|tier| tier.meta.get(key).copied()) {
            facts.push((span(value, unit), tr(label).to_owned()));
        }
    }
    let stack_keys = |key: &&String| key.starts_with("max_") && key.ends_with("_stacks");
    if let Some(stacks) = first
        .filter(|tier| !tier.meta.contains_key("max_stacks"))
        .and_then(|tier| tier.stats.iter().find(|(key, _)| stack_keys(key)))
        .map(|(_, value)| *value)
    {
        facts.push((num(stacks), tr("item.augment_stacks").to_owned()));
    }

    let mut intro = Vec::new();
    if !facts.is_empty() {
        intro.push(Line::Facts(facts));
    }
    if let Some(description) = augment.description.clone().filter(|d| !d.is_empty()) {
        intro.push(Line::Text {
            text: description,
            style: LineStyle::Muted,
            custom: false,
        });
    }
    let counts = match augment.calc {
        AugmentCalc::Stats => None,
        AugmentCalc::Proc => Some(tr("item.augment_own_hit")),
        AugmentCalc::Toggle => Some(tr("item.augment_toggle")),
        AugmentCalc::None => Some(tr("item.augment_none")),
    };
    intro.extend(counts.map(|text| Line::Text {
        text: text.to_owned(),
        style: LineStyle::Special,
        custom: false,
    }));
    let mut sections = vec![Section::plain(intro)];

    let stat_lines = |stats: &dyn Fn(&AugmentLevel) -> Option<&StatMap>| -> Vec<Line> {
        let mut keys: Vec<&String> = first
            .and_then(stats)
            .map(|map| map.keys().filter(|key| !stack_keys(key)).collect())
            .unwrap_or_default();
        keys.sort();
        keys.into_iter()
            .filter_map(|key| {
                let value = range(&|tier| stats(tier).and_then(|map| map.get(key).copied()))?;
                Some(Line::Text {
                    text: augment_stat_line(key, value),
                    style: LineStyle::Implicit,
                    custom: false,
                })
            })
            .collect()
    };
    let mut levels = stat_lines(&|tier| Some(&tier.stats));
    if let Some(synergy) = augment.synergy_per_level {
        levels.push(Line::Text {
            text: trf("item.augment_synergy", &[("pct", num(synergy))]),
            style: LineStyle::Implicit,
            custom: false,
        });
    }
    if !levels.is_empty() {
        sections.push(Section::titled(
            trf(
                "item.augment_levels",
                &[("last", augment.levels.len().to_string())],
            ),
            HeaderTone::Gold,
            levels,
        ));
    }
    let burst = stat_lines(&|tier| tier.burst.as_ref());
    if !burst.is_empty() {
        sections.push(Section::titled(
            tr("item.augment_burst"),
            HeaderTone::Gold,
            burst,
        ));
    }

    ItemTooltipModel {
        name: augment.name.clone(),
        tone: "angelic".to_owned(),
        type_line: tr("item.angelic_augment").to_owned(),
        image_id: augment.id.clone(),
        icon: augment_icon(&augment.id),
        sections,
        footer: None,
    }
}

/// Augment-only stat keys read as the game describes them ("% Attack Speed per stack").
pub(crate) fn augment_stat_line(key: &str, value: Ranged) -> String {
    let per = |label: &str, stat: &str| trf(label, &[("stat", stat_name(stat))]);
    let label = match key {
        "tempest_attack_speed" => per("item.per_stack", "increased_attack_speed"),
        "tempest_movement_speed" => per("item.per_stack", "movement_speed"),
        "manastream_magic_skill_damage" => per("item.per_stack", "magic_skill_damage"),
        "avarice_magic_find" => per("item.per_stack", "magic_find"),
        "avarice_gold_find" => per("item.per_stack", "gold_find"),
        "corrosion_damage_increase" => per("item.per_stack", "enemy_damage_taken_increased"),
        "magic_skill_damage_per_attack_per_second" => {
            per("item.per_attack_per_second", "magic_skill_damage")
        }
        "magic_skill_damage_per_100_mana" => per("item.per_100_mana", "magic_skill_damage"),
        "damage_taken_reduced_per_active_buff" => {
            per("item.per_active_buff", "all_damage_taken_reduced_pct")
        }
        "incoming_damage_as_lightning_pct" => tr("item.zapper_share").to_owned(),
        _ => return stat_line(key, value),
    };
    let amount = if value.0 == value.1 {
        num(value.0)
    } else {
        format!("[{}-{}]", num(value.0), num(value.1))
    };
    format!("+{amount}% {label}")
}

/// Picker rows for augments: the rich augment card instead of a text tooltip.
pub(crate) fn augment_tooltip(
    augment: &'static AngelicAugment,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |window, cx| ItemTooltip::view(augment_model(augment), window, cx)
}

/// A gem, jewel, soulgem or rune with the stats it gives in one socket.
fn socketable_model(id: &str, stats: &SocketStats) -> Option<ItemTooltipModel> {
    let data = data::data();
    let (name, tier, kind) = match (data.gems.get(id), data.runes.get(id)) {
        (Some(gem), _) => {
            let kind = match crate::gear::gem_group(&gem.name) {
                "Soulgems" => "jewelry.kind_soulgem",
                "Jewels" => "jewelry.kind_jewel",
                _ => "jewelry.kind_gem",
            };
            (&gem.name, gem.tier, kind)
        }
        (None, Some(rune)) => (&rune.name, rune.tier, "jewelry.kind_rune"),
        (None, None) => return None,
    };
    let mut type_line = tr(kind).to_owned();
    // Gems run tier 1–5 and runes 1–3; soulgems sit outside the ladder.
    if (1..=5).contains(&tier) {
        type_line.push_str(" · ");
        type_line.push_str(&trf("item.tier_short", &[("tier", tier.to_string())]));
    }
    let mut keys: Vec<&String> = stats.keys().collect();
    keys.sort();
    let lines = if keys.is_empty() {
        vec![Line::Text {
            text: tr("item.socketable_no_stats").to_owned(),
            style: LineStyle::Muted,
            custom: false,
        }]
    } else {
        keys.into_iter()
            .map(|key| Line::Text {
                text: stat_line(key, stats[key]),
                style: LineStyle::Implicit,
                custom: false,
            })
            .collect()
    };
    Some(ItemTooltipModel {
        name: name.clone(),
        tone: "neutral".to_owned(),
        type_line,
        image_id: id.to_owned(),
        icon: socketable_icon(name),
        sections: vec![Section::plain(lines)],
        footer: None,
    })
}

/// Picker rows for gems and runes: the item card instead of a text tooltip.
pub(crate) fn socketable_tooltip(
    id: String,
    stats: SocketStats,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |window, cx| match socketable_model(&id, &stats) {
        Some(model) => ItemTooltip::view(model, window, cx),
        None => cx.new(|_| EmptyTooltip).into(),
    }
}

fn type_line(
    base: &ItemBase,
    equipped: Option<&EquippedItem>,
    stars: Option<u32>,
    runeword: bool,
) -> String {
    let mut line = format!(
        "{} · {}",
        if runeword {
            tr("item.runeword").to_owned()
        } else {
            rarity_label(&base.rarity)
        },
        base_type_label(&base.base_type)
    );
    if base.slot == "weapon" {
        line.push_str(if base.two_handed.unwrap_or(false) {
            tr("item.two_handed")
        } else {
            tr("item.one_handed")
        });
    }
    if let Some(stars) = stars.filter(|stars| *stars > 0) {
        line.push_str(&format!(" · {}", "★".repeat(stars as usize)));
    }
    if equipped.is_some_and(|item| {
        item.forged_mods
            .iter()
            .any(|m| m.affix_id == BONUS_SOCKET_MOD_ID)
    }) {
        line.push_str(tr("item.tinkered"));
    }
    line
}

pub(crate) fn base_type_label(base_type: &str) -> &str {
    match base_type {
        "Gun" => tr("item.type_gun"),
        "Cane" => tr("item.type_cane"),
        "1-Handed Throwing Weapon" => tr("item.type_1_handed_throwing_weapon"),
        "Claw" => tr("item.type_claw"),
        "Bow" => tr("item.type_bow"),
        "Charm" => tr("item.type_charm"),
        "Gloves" => tr("item.type_gloves"),
        "Amulet" => tr("item.type_amulet"),
        "Helmet" => tr("item.type_helmet"),
        "Rifle Gun" => tr("item.type_rifle_gun"),
        "Boots" => tr("item.type_boots"),
        "Shield" => tr("item.type_shield"),
        "Belt" => tr("item.type_belt"),
        "Mace" => tr("item.type_mace"),
        "Throwing" => tr("item.type_throwing"),
        "Book" => tr("item.type_book"),
        "Dagger" => tr("item.type_dagger"),
        "Staff" => tr("item.type_staff"),
        "Body Armor" => tr("item.type_body_armor"),
        "Relic" => tr("item.type_relic"),
        "Wand" => tr("item.type_wand"),
        "Potion" => tr("item.type_potion"),
        "Axe" => tr("item.type_axe"),
        "Spellblade" => tr("item.type_spellblade"),
        "Flask" => tr("item.type_flask"),
        "Sword" => tr("item.type_sword"),
        "Ring" => tr("item.type_ring"),
        "Chainsaw" => tr("item.type_chainsaw"),
        "Polearm" => tr("item.type_polearm"),
        "Armor" => tr("item.type_armor"),
        "Weapon" => tr("item.type_weapon"),
        "Offhand" => tr("item.type_offhand"),
        other => other,
    }
}

fn display_name(
    base: &ItemBase,
    equipped: Option<&EquippedItem>,
    runeword: Option<&str>,
) -> String {
    if let Some(name) = runeword {
        return name.to_owned();
    }
    let gems: Vec<String> = equipped
        .zip(base.socket_transforms.as_ref())
        .map(|(item, transforms)| {
            item.socketed
                .iter()
                .flatten()
                .filter(|id| transforms.contains_key(*id))
                .filter_map(|id| data::get_gem(id).map(|gem| gem.name.clone()))
                .collect()
        })
        .unwrap_or_default();
    if gems.is_empty() {
        base.name.clone()
    } else {
        format!("{} ({})", base.name, gems.join(" + "))
    }
}

type GrantedEntry = (
    &'static hsplanner_engine::calc::types::ItemGrantedSkill,
    String,
    Vec<String>,
);

fn granted_skill_entries(
    base: &ItemBase,
    equipped: Option<&EquippedItem>,
    stars: Option<f64>,
) -> Vec<GrantedEntry> {
    let mut out = Vec::new();
    for (name, value, stars) in skill_bonus_entries(base, equipped, stars) {
        if name == RANDOM_SKILL_NAME {
            continue;
        }
        let Some(skill) = data::get_item_granted_skill_by_name(name) else {
            continue;
        };
        let (min, max) = item_skill_rank_range(
            name,
            value.as_ranged(),
            stars,
            equipped.and_then(|i| item_skill_bonus_override(i, name)),
        );
        let (rank_min, rank_max) = (min.round(), max.round());
        if rank_max <= 0. {
            continue;
        }
        let display_rank = span((rank_min, rank_max), "");
        let mut lines = Vec::new();
        if let Some(converts) = &skill.passive_converts {
            let rank = (rank_min, rank_max);
            lines.extend((converts.per_rank.iter()).map(|convert| conversion_line(convert, rank)));
        }
        if let Some(stats) = &skill.passive_stats {
            let mut totals: BTreeMap<&String, Ranged> = BTreeMap::new();
            for (key, value) in stats.base.iter().flatten() {
                totals.insert(key, (*value, *value));
            }
            for (key, value) in stats.per_rank.iter().flatten() {
                let current = totals.get(key).copied().unwrap_or((0., 0.));
                totals.insert(
                    key,
                    (current.0 + value * rank_min, current.1 + value * rank_max),
                );
            }
            for (key, value) in totals {
                if !is_zero(value) {
                    lines.push(stat_line(key, value));
                }
            }
        }
        for effect in &skill.effects {
            let value = |rank: f64| effect.base + effect.per_rank * rank;
            let (a, b) = (value(rank_min), value(rank_max));
            lines.push(format!("{} {}", span((a, b), &effect.unit), effect.label));
        }
        out.push((skill, display_rank, lines));
    }
    for grant in base
        .procs
        .iter()
        .flatten()
        .filter_map(|proc| proc.granted_skill.as_ref())
    {
        let Some(skill) = data::get_item_granted_skill_by_name(&grant.name) else {
            continue;
        };
        let (min, max) = grant.rank.as_ranged();
        if max <= 0. {
            continue;
        }
        let rank = span((min, max), "");
        out.push((skill, rank, Vec::new()));
    }
    if base.rarity == "relic" {
        for (skill, _, lines) in &mut out {
            // Calculated passive stats already provide their rank-specific values.
            // Other relic formulas describe the skill, never character-wide stats.
            if lines.is_empty() {
                lines.extend(base.unique_effects.iter().flatten().filter_map(|effect| {
                    let (name, formula) = effect.split_once(':')?;
                    name.trim()
                        .eq_ignore_ascii_case(&skill.name)
                        .then(|| formula.trim().to_owned())
                }));
            }
        }
    }
    out
}

fn affix_lines(
    affixes: &[EquippedAffix],
    stars: Option<f64>,
    random_element: Option<&str>,
) -> (Vec<Line>, Vec<Line>, Vec<Line>) {
    let (mut supported, mut unsupported, mut unholy) = (Vec::new(), Vec::new(), Vec::new());
    for eq in affixes {
        let Some(affix) = data::get_affix(&eq.affix_id) else {
            continue;
        };
        let affix = as_rolled(affix, eq, tr("item.random_skill_unrolled"));
        let affix = affix.as_ref();
        let is_unholy = hsplanner_build::gear::is_unholy_group(&affix.group_id);
        let style = if is_unholy {
            LineStyle::Unholy
        } else if affix.stat_key.is_some() {
            LineStyle::Affix
        } else {
            LineStyle::Unsupported
        };
        let value = eq
            .custom_value
            .unwrap_or_else(|| rolled_affix_value_with_stars(affix, eq.roll, stars));
        let text = if affix.stat_key.as_deref() == Some(RANDOM_ELEMENT_KEY) {
            format!(
                "{} {}",
                format_ranged((value, value), ""),
                random_element_label(random_element)
            )
        } else if let Some(described) = describe_affix_value(affix, value) {
            described
        } else {
            let shown = format_affix_value(affix, value);
            format!("{shown} {}", description_without_value(&affix.description))
                .trim()
                .to_owned()
        };
        let line = Line::Text {
            text,
            style,
            custom: eq.custom_value.is_some(),
        };
        if is_unholy {
            unholy.push(line);
        } else if affix.stat_key.is_some() {
            supported.push(line);
        } else {
            unsupported.push(line);
        }
    }
    (supported, unsupported, unholy)
}

pub(crate) type SocketStats = HashMap<String, Ranged>;

/// A gem's or rune's own stats, outside any item.
pub(crate) fn socketable_stats(id: &str) -> Option<SocketStats> {
    let stats = data::get_socketable_by_id(id)?.stats().iter();
    Some(stats.map(|(key, &v)| (key.clone(), (v, v))).collect())
}

/// What a gem or rune gives in the item's socket, with the Rainbow bonus and the item's own for it.
pub(crate) fn socket_stats(
    item: &EquippedItem,
    base: &ItemBase,
    index: usize,
    id: &str,
) -> SocketStats {
    let mut totals = SocketStats::new();
    for (key, value, _) in stats::socket_stats(item, base, index, id) {
        add(totals.entry(key.clone()).or_default(), value);
    }
    totals
}

fn add(total: &mut Ranged, value: Ranged) {
    *total = (total.0 + value.0, total.1 + value.1);
}

type SocketGroup = (String, u32, Vec<(String, Ranged)>);

// Sockets holding the same gem or rune merge into one group, like the reference.
fn socket_groups(item: &EquippedItem, base: &ItemBase) -> Vec<SocketGroup> {
    let mut groups: BTreeMap<&String, (String, u32, BTreeMap<String, Ranged>)> = BTreeMap::new();
    for (index, id) in item.socketed.iter().enumerate() {
        let Some(id) = id else { continue };
        let group = groups
            .entry(id)
            .or_insert_with(|| (socketable_name(id), 0, BTreeMap::new()));
        group.1 += 1;
        for (key, value) in socket_stats(item, base, index, id) {
            add(group.2.entry(key).or_default(), value);
        }
    }
    groups
        .into_values()
        .map(|(name, count, stats)| {
            let stats: Vec<_> = stats.into_iter().filter(|(_, v)| !is_zero(*v)).collect();
            (name, count, stats)
        })
        .filter(|(_, _, stats)| !stats.is_empty())
        .collect()
}

pub(crate) fn tone_color(tone: &str, cx: &App) -> Hsla {
    if tone == "neutral" {
        cx.global::<TooltipTheme>().neutral
    } else {
        theme::rarity_color(tone, cx)
    }
}

fn header_tone_color(tone: HeaderTone, cx: &App) -> Hsla {
    let p = cx.global::<TooltipTheme>();
    match tone {
        HeaderTone::Gold => p.accent_hot.opacity(0.85),
        HeaderTone::Orange => p.stat_orange,
        HeaderTone::Red => p.negative,
        HeaderTone::Pink => theme::rarity_color("unholy", cx),
        HeaderTone::Green => p.positive,
        HeaderTone::Muted => p.muted,
    }
}

fn line_color(style: LineStyle, cx: &App) -> Hsla {
    let p = cx.global::<TooltipTheme>();
    match style {
        LineStyle::Implicit | LineStyle::Runeword | LineStyle::Special => p.accent_hot,
        LineStyle::Affix => p.angelic,
        LineStyle::Unholy | LineStyle::UnholyMissing => theme::rarity_color("unholy", cx),
        LineStyle::Forged => p.negative,
        LineStyle::Socket => p.accent,
        LineStyle::SetActive | LineStyle::Proc => p.positive,
        LineStyle::SetInactive | LineStyle::SetItems => p.muted.opacity(0.7),
        LineStyle::Unsupported => p.angelic.opacity(0.7),
        LineStyle::Muted => p.muted,
    }
}

struct ItemTooltip {
    model: ItemTooltipModel,
    is_alt_held: bool,
    _alt_check: Task<()>,
}

impl ItemTooltip {
    fn view(model: ItemTooltipModel, window: &mut Window, cx: &mut App) -> AnyView {
        cx.new(|cx| Self::new(model, window, cx)).into()
    }

    fn new(model: ItemTooltipModel, window: &Window, cx: &Context<Self>) -> Self {
        let _alt_check = cx.spawn_in(window, async move |this, cx| {
            let mut is_shown = true;
            while is_shown {
                cx.background_executor().timer(ALT_CHECK).await;
                is_shown = this.update_in(cx, Self::check_alt).is_ok();
            }
        });
        Self {
            model,
            is_alt_held: window.modifiers().alt,
            _alt_check,
        }
    }

    fn check_alt(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let is_alt_held = window.modifiers().alt;
        if self.is_alt_held != is_alt_held {
            self.is_alt_held = is_alt_held;
            cx.notify();
        }
    }
}

/// Where the game drops the item, rune or gem and how rarely; an augment is no drop.
fn drop_section(id: &str) -> Option<Section> {
    if data::get_augment(id).is_some() {
        return None;
    }
    let lines = match data::get_drop_source(id) {
        Some(source) => {
            let chance = |odds| (tr("gear.drops.chance").to_owned(), odds);
            let general = general_odds(source).map(chance);
            let lines = general.into_iter().chain(source_lines(source));
            lines
                .map(|(label, value)| Line::Row { label, value })
                .collect()
        }
        None => vec![Line::Text {
            text: tr("gear.drops.unknown").to_owned(),
            style: LineStyle::Muted,
            custom: false,
        }],
    };
    let title = tr("gear.drops.title");
    Some(Section::titled(title, HeaderTone::Green, lines))
}

fn section_header(text: &str, tone: HeaderTone, trailing: Option<&str>, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    let color = header_tone_color(tone, cx);
    div()
        .mx(units(-12.))
        .mt(units(-8.))
        .mb_2()
        .px_3()
        .py_1()
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .border_b_1()
        .border_color(p.border.opacity(0.4))
        .bg(color.opacity(0.1))
        .text_size(units(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(color)
        .child(
            div()
                .id(SharedString::from(format!("section-{text}")))
                .test_support()
                .min_w_0()
                .child(TooltipText::new(
                    SharedString::from(format!("tooltip-section-{text}")),
                    text.to_uppercase(),
                    0.12,
                )),
        )
        .children(trailing.map(|trailing| {
            div()
                .id("section-count")
                .aria_label(trailing.to_owned())
                .test_support()
                .flex_none()
                .font_family(theme::MONO_FONT_FAMILY)
                .font_weight(FontWeight::NORMAL)
                .text_color(p.text.opacity(0.7))
                .child(trailing.to_owned())
        }))
}

fn render_rows(lines: &[Line], cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .text_size(units(12.))
        .children(lines.iter().filter_map(|line| {
            match line {
                Line::Row { label, value } => Some(
                    div()
                        .min_w_0()
                        .flex()
                        .items_start()
                        .justify_between()
                        .gap_4()
                        .child(
                            div()
                                .min_w_0()
                                .flex_1()
                                .whitespace_normal()
                                .text_color(p.muted)
                                .child(label.clone()),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .max_w_full()
                                .whitespace_normal()
                                .text_right()
                                .font_weight(FontWeight::MEDIUM)
                                .font_family(theme::MONO_FONT_FAMILY)
                                .text_color(p.text)
                                .child(value.clone()),
                        ),
                ),
                _ => None,
            }
        }))
}

fn render_facts(facts: &[(String, String)], cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x_1p5()
        .text_size(units(12.))
        .text_color(p.muted)
        .children(facts.iter().enumerate().map(|(ix, (value, label))| {
            div()
                .flex()
                .items_baseline()
                .gap_1p5()
                .when(ix > 0, |fact| fact.child("·"))
                .child(
                    div()
                        .flex()
                        .items_baseline()
                        .gap_1()
                        .child(
                            div()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text)
                                .child(value.clone()),
                        )
                        .child(label.clone()),
                )
        }))
}

fn render_text(text: &str, style: LineStyle, custom: bool, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div()
        .min_w_0()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_1()
        .text_size(units(if style == LineStyle::Muted { 11. } else { 12. }))
        .text_color(line_color(style, cx))
        .when(
            matches!(style, LineStyle::Muted | LineStyle::UnholyMissing),
            |v| v.italic(),
        )
        .child(
            div()
                .min_w_0()
                .max_w_full()
                .whitespace_normal()
                .child(text.to_owned()),
        )
        .when(custom, |v| {
            v.child(
                div()
                    .min_w_0()
                    .max_w_full()
                    .whitespace_normal()
                    .font_family(theme::MONO_FONT_FAMILY)
                    .text_size(units(10.))
                    .text_color(p.accent_hot.opacity(0.7))
                    .child(tr("item.custom")),
            )
        })
}

fn render_entry(
    title: &str,
    style: LineStyle,
    suffix: Option<&str>,
    desc: Option<&str>,
    icon: Option<Arc<RenderImage>>,
    lines: &[String],
    cx: &App,
) -> Div {
    let p = cx.global::<TooltipTheme>();
    let set_items = style == LineStyle::SetItems;
    let set_like = matches!(
        style,
        LineStyle::SetActive | LineStyle::SetInactive | LineStyle::SetItems
    );
    let title_color = match style {
        LineStyle::Socket => p.muted,
        LineStyle::Proc | LineStyle::SetActive | LineStyle::SetInactive | LineStyle::SetItems => {
            line_color(style, cx)
        }
        _ => p.accent_hot,
    };
    let body_color = match style {
        LineStyle::Socket => p.accent_hot,
        LineStyle::SetActive | LineStyle::SetInactive | LineStyle::SetItems => {
            line_color(style, cx)
        }
        _ => p.text.opacity(0.8),
    };
    let sprite = |icon: Arc<RenderImage>| {
        img(icon)
            .flex_shrink_0()
            .size(units(18.))
            .object_fit(ObjectFit::Contain)
    };
    // Socketables sit beside the whole entry; other sprites lead the title, like the reference.
    let (leading, inline) = match (style, icon) {
        (LineStyle::Socket, Some(icon)) => (Some(sprite(icon)), None),
        (_, Some(icon)) => (None, Some(sprite(icon))),
        (_, None) => (None, None),
    };
    let body = div()
        .min_w_0()
        .flex_1()
        .flex()
        .flex_col()
        .child(
            div()
                .min_w_0()
                .flex()
                .items_center()
                .gap_1p5()
                .text_size(units(if set_like { 10. } else { 12. }))
                .text_color(title_color)
                .when(set_like, |v| v.font_family(theme::MONO_FONT_FAMILY))
                .children(inline)
                .child(
                    div()
                        .min_w_0()
                        .max_w_full()
                        .whitespace_normal()
                        .child(if set_like {
                            title.to_uppercase()
                        } else {
                            title.to_owned()
                        }),
                )
                .children(suffix.map(|suffix| {
                    div()
                        .min_w_0()
                        .max_w_full()
                        .whitespace_normal()
                        .text_size(units(10.))
                        .text_color(p.muted)
                        .child(suffix.to_owned())
                })),
        )
        .children(desc.map(|desc| {
            div()
                .min_w_0()
                .max_w_full()
                .whitespace_normal()
                .text_size(units(10.))
                .italic()
                .line_height(relative(1.35))
                .text_color(p.muted)
                .child(desc.to_owned())
        }))
        .when(!lines.is_empty(), |v| {
            v.child(
                div()
                    .mt_0p5()
                    .ml(units(if set_like || leading.is_some() {
                        4.
                    } else {
                        8.
                    }))
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .text_size(units(11.))
                    .children(lines.iter().map(|line| {
                        let equipped = set_items && line.starts_with(EQUIPPED_MARK);
                        div()
                            .min_w_0()
                            .max_w_full()
                            .whitespace_normal()
                            .text_color(if equipped { p.positive } else { body_color })
                            .child(line.clone())
                    })),
            )
        });
    div()
        .flex()
        .items_start()
        .gap_1p5()
        .mb_1()
        .when(set_items, |v| {
            v.mt_2()
                .pt_2()
                .border_t_1()
                .border_color(p.text.opacity(0.1))
        })
        .children(leading.map(|icon| icon.mt_px()))
        .child(body)
}

fn render_lines(lines: &[Line], cx: &App) -> Div {
    if matches!(lines.first(), Some(Line::Row { .. })) {
        return render_rows(lines, cx);
    }
    div()
        .flex()
        .flex_col()
        .gap_0p5()
        .children(lines.iter().map(|line| match line {
            Line::Row { .. } => div(),
            Line::Facts(facts) => render_facts(facts, cx),
            Line::Text {
                text,
                style,
                custom,
            } => render_text(text, *style, *custom, cx),
            Line::Entry {
                title,
                style,
                suffix,
                desc,
                icon,
                lines,
            } => render_entry(
                title,
                *style,
                suffix.as_deref(),
                desc.as_deref(),
                icon.clone(),
                lines,
                cx,
            ),
        }))
}

/// `drops` comes first, as a card taller than the window is cut at its bottom.
fn render_panel(
    model: &ItemTooltipModel,
    drops: Option<Section>,
    embedded: bool,
    window: &Window,
    cx: &App,
) -> Div {
    let p = cx.global::<TooltipTheme>();
    let rem = window.rem_size();
    let tone = tone_color(&model.tone, cx);
    let mut panel = div()
        .flex()
        .flex_col()
        .when(!embedded, |v| {
            v.min_w(units(220.))
                .max_w(units(360.))
                .max_h(window.viewport_size().height - rem * (16. / 13.))
                .shadow(vec![
                    BoxShadow {
                        color: p.shadow.opacity(0.8),
                        offset: point(px(0.), rem * (8. / 13.)),
                        blur_radius: rem * (32. / 13.),
                        spread_radius: px(0.),
                        inset: false,
                    },
                    BoxShadow {
                        color: tone.opacity(0.3),
                        offset: point(px(0.), px(0.)),
                        blur_radius: rem * (24. / 13.),
                        spread_radius: rem * (-6. / 13.),
                        inset: false,
                    },
                ])
        })
        .when(embedded, |v| v.w_full().min_w_0())
        .bg(p.panel)
        .text_color(p.text)
        .rounded(units(4.))
        .border_1()
        .border_color(tone.opacity(0.6))
        .overflow_hidden()
        .child(
            div()
                .relative()
                .px_3()
                .py_2()
                .border_b_1()
                .border_color(p.border.opacity(0.7))
                .bg(linear_gradient(
                    180.,
                    linear_color_stop(tone.opacity(0.14), 0.),
                    linear_color_stop(tone.opacity(0.04), 1.),
                ))
                .child(
                    div()
                        .min_w_0()
                        .w_full()
                        .pr(units(56.))
                        .child(
                            div()
                                .min_w_0()
                                .w_full()
                                .text_size(units(13.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(relative(1.25))
                                .text_color(tone)
                                .child({
                                    let text = TooltipText::new(
                                        "item-tooltip-title",
                                        model.name.clone(),
                                        0.02,
                                    )
                                    .glow(Some(tone));
                                    if embedded { text.wrap() } else { text }
                                }),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .w_full()
                                .mt_0p5()
                                .text_size(units(10.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.faint)
                                .child({
                                    let text = TooltipText::new(
                                        "item-tooltip-type",
                                        model.type_line.to_uppercase(),
                                        0.12,
                                    );
                                    if embedded { text.wrap() } else { text }
                                }),
                        ),
                )
                .children(
                    model
                        .icon
                        .clone()
                        .or_else(|| item_icon(&model.image_id))
                        .map(|icon| {
                            div()
                                .absolute()
                                .right_2()
                                .top_0()
                                .bottom_0()
                                .w(units(48.))
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(
                                    img(icon)
                                        .max_w_full()
                                        .max_h(units(48.))
                                        .object_fit(ObjectFit::Contain),
                                )
                        }),
                ),
        );
    for (index, section) in drops.iter().chain(&model.sections).enumerate() {
        let mut block = div().px_3().py_2().when(index > 0, |v| {
            v.border_t_1().border_color(p.border.opacity(0.7))
        });
        if let Some((text, tone, trailing)) = &section.header {
            block = block.child(section_header(text, *tone, trailing.as_deref(), cx));
        }
        block = block.child(render_lines(&section.lines, cx));
        if let Some(footnote) = section.footnote {
            block = block.child(
                div()
                    .mt_1()
                    .text_size(units(10.))
                    .italic()
                    .text_color(p.muted.opacity(0.7))
                    .child(footnote),
            );
        }
        panel = panel.child(block);
    }
    if let Some(footer) = &model.footer {
        panel = panel.child(
            div()
                .px_3()
                .py_1p5()
                .border_t_1()
                .border_color(p.border.opacity(0.7))
                .bg(p.panel_secondary)
                .text_size(units(10.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.faint)
                .child({
                    let text = TooltipText::new("item-tooltip-footer", footer.to_uppercase(), 0.12);
                    if embedded { text.wrap() } else { text }
                }),
        );
    }
    panel
}

impl Render for ItemTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let id = self.is_alt_held.then_some(&self.model.image_id);
        let drops = id.and_then(|id| drop_section(id));
        render_panel(&self.model, drops, false, window, cx)
    }
}

/// Inline card (no overlay chrome) for the comparison column; an empty slot shows a dashed box.
pub(crate) fn item_card(
    item: Option<&EquippedItem>,
    equipped_ids: &[String],
    window: &Window,
    cx: &App,
) -> Div {
    let p = cx.global::<TooltipTheme>();
    match item.and_then(|item| data::get_item(&item.base_id).map(|base| (item, base))) {
        Some((item, base)) => render_panel(
            &build_model(base, Some(item), equipped_ids),
            None,
            true,
            window,
            cx,
        ),
        None => div()
            .w_full()
            .rounded_sm()
            .border_1()
            .border_dashed()
            .border_color(p.border)
            .bg(p.panel)
            .px_3()
            .py_6()
            .flex()
            .justify_center()
            .text_size(units(11.))
            .italic()
            .text_color(p.faint)
            .child(tr("item.empty_slot")),
    }
}

/// Wraps an element so hovering it shows the item tooltip; `equipped_ids` feed set counts.
pub(crate) fn with_item_tooltip(
    id: impl Into<ElementId>,
    item: &EquippedItem,
    equipped_ids: Vec<String>,
    child: impl IntoElement,
) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .cursor_tooltip_view(item_tooltip(item.clone(), equipped_ids))
        .child(child)
}

pub(crate) fn item_tooltip(
    item: EquippedItem,
    equipped_ids: Vec<String>,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |window, cx| {
        let Some(base) = data::get_item(&item.base_id) else {
            return cx.new(|_| EmptyTooltip).into();
        };
        ItemTooltip::view(build_model(base, Some(&item), &equipped_ids), window, cx)
    }
}

/// The card of a base alone (picker rows): no rolls, sockets or stars.
pub(crate) fn base_tooltip(
    base: &'static ItemBase,
    equipped_ids: Vec<String>,
) -> impl Fn(&mut Window, &mut App) -> AnyView {
    move |window, cx| ItemTooltip::view(build_model(base, None, &equipped_ids), window, cx)
}

struct EmptyTooltip;
impl Render for EmptyTooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

pub(crate) fn equipped_ids(inventory: &hsplanner_engine::calc::types::Inventory) -> Vec<String> {
    inventory
        .values()
        .map(|item| item.base_id.clone())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use hsplanner_engine::calc::types::SocketType;

    #[::core::prelude::v1::test]
    fn alt_lists_an_items_drop_sources_or_says_it_has_none() {
        let texts = |id| -> Vec<String> {
            let lines = drop_section(id).unwrap().lines.into_iter();
            let text = |line| match line {
                Line::Row { label, value } => format!("{label} | {value}"),
                Line::Text { text, .. } => text,
                _ => panic!("{id} has another kind of line"),
            };
            lines.map(text).collect()
        };
        assert_eq!(
            texts("amulet_heroic_philosopher_s_stone"),
            ["Drop chance | 1 in 4,967,580", "Act 3 | 1 in 1,130,124"]
        );
        assert_eq!(texts("base_polearm_spear"), ["No odds in the game’s table"]);
    }

    #[::core::prelude::v1::test]
    fn alt_says_nothing_about_an_augment_as_it_is_no_drop() {
        assert!(drop_section("staticshot").is_none());
    }

    #[::core::prelude::v1::test]
    fn granted_skill_tooltip_uses_normalized_final_pin() {
        let base = data::get_item("gloves_satanic_thor_s_battle_gloves").unwrap();
        let mut item = EquippedItem {
            base_id: base.id.clone(),
            stars: Some(5),
            ..Default::default()
        };
        for pin in [4., 0.] {
            item.skill_bonus_overrides
                .insert("  HOLY AURA  ".into(), pin);
            let entries = granted_skill_entries(base, Some(&item), Some(5.));
            let aura = entries
                .iter()
                .find(|(skill, _, _)| skill.name == "Holy Aura");
            if pin == 0. {
                assert!(aura.is_none());
            } else {
                assert_eq!(aura.unwrap().1, "4");
            }
        }
    }

    #[::core::prelude::v1::test]
    fn resolved_implicit_pin_has_the_same_tooltip_as_its_raw_key() {
        let base = data::get_item("s10_phantoms_step").unwrap();
        let lines = |key: &str| {
            let item = EquippedItem {
                base_id: base.id.clone(),
                stars: Some(5),
                random_skill_element: Some("fire".into()),
                implicit_overrides: HashMap::from([(key.into(), 4.)]),
                ..Default::default()
            };
            build_model(base, Some(&item), &[])
                .sections
                .into_iter()
                .flat_map(|s| s.lines)
                .filter_map(|line| match line {
                    Line::Text { text, .. } => Some(text),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(lines("random_skill_element"), lines("fire_skills"));
    }

    #[::core::prelude::v1::test]
    fn an_item_shows_its_defense_and_block_with_its_own_percents() {
        let worn = |base_id: &str, affix_ids: &[&str]| {
            let mut item = hsplanner_build::gear::make_item(base_id).unwrap();
            item.affixes = affix_ids
                .iter()
                .map(|id| hsplanner_engine::calc::types::EquippedAffix {
                    affix_id: (*id).into(),
                    tier: data::get_affix(id).unwrap().tier,
                    roll: 1.,
                    ..Default::default()
                })
                .collect();
            item
        };
        let rows = |base_id: &str, item: Option<&EquippedItem>| -> Vec<_> {
            let base = data::get_item(base_id).unwrap();
            let sections = build_model(base, item, &[]).sections.into_iter();
            let lines = sections.flat_map(|section| section.lines);
            lines
                .filter_map(|line| match line {
                    Line::Row { label, value } => Some(format!("{label} {value}")),
                    _ => None,
                })
                .collect()
        };
        let (chest, half) = ("armors_boneweave", "gear_enhanced_defense_t1_armorer_s");
        let per_level = "50_enhanced_defense_based_on_level_t1_fallen_sentry";
        let (kite, wall) = (
            "shields_normal_kite_shield",
            "5_10_increased_chance_of_blocking_t5_shieldwall",
        );
        for (base_id, item, expected) in [
            (chest, None, "Defense 210–240"),
            (chest, Some(worn(chest, &[half])), "Defense 315–360"),
            // An amount per level is shown as on level 100, like on its own line.
            (chest, Some(worn(chest, &[per_level])), "Defense 315–360"),
            ("helmet_satanic_helm_of_dominator", None, "Defense 69–116"),
            (kite, None, "Block 55%"),
            (kite, Some(worn(kite, &[wall])), "Block 83%"),
        ] {
            let rows = rows(base_id, item.as_ref());
            assert!(
                rows.iter().any(|row| row == expected),
                "{expected}: {rows:?}"
            );
        }
    }

    #[::core::prelude::v1::test]
    fn rainbow_socket_groups_sum_individually_floored_bonuses() {
        for (base_id, socket_id, socket_types, count, expected) in [
            (
                "body_armor_angelic_st_jupe_s_plate_of_command",
                "rune_ist",
                vec![SocketType::Rainbow; 6],
                6,
                132.,
            ),
            (
                "charm_heroic_tablet_of_awakening",
                "rune_ist",
                vec![],
                4,
                81.,
            ),
            (
                "body_armor_heroic_gem_king_s_garb",
                "gem_pristine_topaz",
                vec![SocketType::Rainbow; 6],
                6,
                90.,
            ),
        ] {
            let base = data::get_item(base_id).unwrap();
            let item = EquippedItem {
                base_id: base_id.into(),
                socket_count: count,
                socketed: vec![Some(socket_id.into()); count as usize],
                socket_types,
                ..Default::default()
            };
            let groups = socket_groups(&item, base);
            assert_eq!(groups.len(), 1);
            assert_eq!(groups[0].1, count);
            assert_eq!(
                groups[0]
                    .2
                    .iter()
                    .find(|(key, _)| key == "magic_find")
                    .unwrap()
                    .1,
                (expected, expected),
                "{base_id}"
            );
        }
    }

    #[::core::prelude::v1::test]
    fn auroras_might_shows_lunar_aura_in_granted_skill_effects() {
        let base = data::get_item("base_mace_morning_star").unwrap();
        let mut item = hsplanner_build::gear::make_item(&base.id).unwrap();
        hsplanner_build::gear::apply_runeword(&mut item, "rw_aurora_s_might").unwrap();
        let model = build_model(base, Some(&item), &[]);
        assert_eq!(model.name, "Aurora's Might");
        let section = model
            .sections
            .iter()
            .find(|section| {
                section
                    .header
                    .as_ref()
                    .is_some_and(|(name, _, _)| name == "Granted Skill Effects")
            })
            .expect("Lunar Aura section");
        assert!(section.lines.iter().any(|line| {
            matches!(line, Line::Entry { title, suffix, desc, lines, .. }
                if title == "Lunar Aura"
                    && suffix.as_deref() == Some("rank 12–28")
                    && desc.as_ref().is_some_and(|desc| desc.contains("all resistances"))
                    && lines.len() == 3)
        }));
    }

    #[::core::prelude::v1::test]
    fn stars_raise_the_shown_stats_of_the_item_but_not_those_of_its_runeword() {
        for (id, runeword, expected) in [
            (
                "base_mace_flail",
                Some("rw_will_of_thanos"),
                &[
                    "Flailstrike rank 4",
                    "+[1-6] to Defensive Shout",
                    "Combat Orders rank 2\u{2013}6",
                ][..],
            ),
            (
                "boots_normal_boneweave_boots",
                Some("rw_quickstep"),
                &[
                    "Defense 109\u{2013}133",
                    "+[18-36]% Movement Speed",
                    "+[50-70]% Movement Speed",
                ],
            ),
            (
                "boots_satanic_rocket_boots",
                None,
                &["+[54-81]% Movement Speed", "Zoooooom rank 6\u{2013}8"],
            ),
        ] {
            let base = data::get_item(id).unwrap();
            let mut item = hsplanner_build::gear::make_item(id).unwrap();
            if let Some(runeword) = runeword {
                hsplanner_build::gear::apply_runeword(&mut item, runeword).unwrap();
            }
            item.stars = Some(5);
            let lines: Vec<String> = build_model(base, Some(&item), &[])
                .sections
                .into_iter()
                .flat_map(|section| section.lines)
                .filter_map(|line| match line {
                    Line::Text { text, .. } => Some(text),
                    Line::Entry { title, suffix, .. } => Some(format!("{title} {}", suffix?)),
                    Line::Row { label, value } => Some(format!("{label} {value}")),
                    _ => None,
                })
                .collect();
            for shown in expected {
                assert!(
                    lines.iter().any(|line| line == shown),
                    "{shown}: {lines:#?}"
                );
            }
        }
    }

    #[::core::prelude::v1::test]
    fn potion_skills_without_stats_show_their_rank_values() {
        let lines = |id: &str| {
            let base = data::get_item(id).unwrap();
            let entries = granted_skill_entries(base, None, None);
            assert_eq!(entries.len(), 1, "{id}");
            entries[0].2.clone()
        };
        assert_eq!(
            lines("potion_unholy_amun_ras_demise"),
            ["7–9% Damage Based on Life", "15–25% Proc Chance"]
        );
        assert_eq!(
            lines("s10_leviathans_blood"),
            ["1000–1500% Damage Based on Life"]
        );
        assert_eq!(lines("potion_satanic_power_of_void"), ["47–59 Comet Level"]);
    }

    #[::core::prelude::v1::test]
    fn augment_picker_tooltip_shows_level_ranges_and_proc_facts() {
        let lines = |model: &ItemTooltipModel| -> Vec<String> {
            model
                .sections
                .iter()
                .flat_map(|section| &section.lines)
                .filter_map(|line| match line {
                    Line::Text { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .collect()
        };
        let dodger = augment_model(data::get_augment("artful_dodger").unwrap());
        assert_eq!(dodger.name, "Artful Dodger");
        assert_eq!(dodger.type_line, "Angelic Augment");
        assert!(
            lines(&dodger)
                .iter()
                .any(|l| l == "+[8-56]% Enhanced Damage"),
            "{:?}",
            lines(&dodger)
        );
        assert!(
            lines(&dodger)
                .iter()
                .any(|l| l == "Counts while switched on in Config")
        );

        let staticshot = augment_model(data::get_augment("staticshot").unwrap());
        let facts: Vec<(String, String)> = staticshot
            .sections
            .iter()
            .flat_map(|section| &section.lines)
            .filter_map(|line| match line {
                Line::Facts(facts) => Some(facts.clone()),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(facts[0], ("22%".to_owned(), "on strike".to_owned()));
        assert!(
            lines(&staticshot)
                .iter()
                .any(|l| l.contains("+100% damage per level")),
            "{:?}",
            lines(&staticshot)
        );

        let tempest = augment_model(data::get_augment("tempest_strikes").unwrap());
        assert!(
            lines(&tempest)
                .iter()
                .any(|l| l == "+[0.02-0.14]% Attack Speed per stack"),
            "{:?}",
            lines(&tempest)
        );
        let stacks = tempest.sections.iter().flat_map(|section| &section.lines);
        let stacks = stacks.filter_map(|line| match line {
            Line::Facts(facts) => Some(facts.iter().filter(|(_, label)| label == "stacks")),
            _ => None,
        });
        assert_eq!(stacks.flatten().count(), 1);
        let elementalist = augment_model(data::get_augment("elementalist").unwrap());
        assert!(
            lines(&elementalist)
                .iter()
                .any(|l| l == "+[0.1-0.7]% Magic Skill Damage per 100 maximum mana"),
            "{:?}",
            lines(&elementalist)
        );
        let shield = augment_model(data::get_augment("survivors_shield").unwrap());
        assert_eq!(shield.name, "Survivor's Shield");
        assert!(shield.sections.iter().flat_map(|s| &s.lines).any(|line| matches!(line,
            Line::Facts(facts) if facts.contains(&("0.5–3.5 s".to_owned(), "immunity".to_owned())))));

        let monstrosity = augment_model(data::get_augment("monstrosity").unwrap());
        assert!(monstrosity.sections.iter().any(|section| {
            section
                .header
                .as_ref()
                .is_some_and(|(title, _, _)| title == "At full stacks")
        }));
    }

    #[::core::prelude::v1::test]
    fn socket_stats_use_the_items_gem_effects_and_the_rainbow_bonus() {
        let (sword, cleaver) = (
            "sword_unholy_stormflix_cooking_cleaver",
            "axe_heroic_gem_king_s_cleaver",
        );
        let (normal, rainbow) = (SocketType::Normal, SocketType::Rainbow);
        for (base_id, kind, gem, expected) in [
            (
                sword,
                normal,
                "gem_pristine_ruby",
                vec![
                    ("additive_fire_damage", 512.),
                    ("flat_fire_skill_damage", 20.),
                ],
            ),
            (
                sword,
                rainbow,
                "gem_pristine_ruby",
                vec![
                    ("additive_fire_damage", 768.),
                    ("flat_fire_skill_damage", 30.),
                ],
            ),
            // The cleaver's own sockets are rainbow, whatever the item stores; its bonus is not.
            (
                cleaver,
                normal,
                "gem_pristine_ruby",
                vec![
                    ("additive_fire_damage", 768.),
                    ("flat_fire_skill_damage", 30.),
                    ("attack_rating_pct", 5.),
                    ("life_per_kill", 10.),
                ],
            ),
            (
                cleaver,
                normal,
                "gem_pristine_skull",
                vec![
                    ("life_steal", 18.),
                    ("life_replenish_pct", 18.),
                    ("attack_damage", 20.),
                    ("crushing_blow_chance", 5.),
                ],
            ),
        ] {
            let item = EquippedItem {
                base_id: base_id.into(),
                socket_count: 1,
                socket_types: vec![kind],
                ..Default::default()
            };
            let stats = socket_stats(&item, data::get_item(base_id).unwrap(), 0, gem);
            let expected = expected
                .into_iter()
                .map(|(key, value)| (key.to_owned(), (value, value)))
                .collect::<SocketStats>();
            assert_eq!(stats, expected, "{gem} in a {kind:?} socket of {base_id}");
        }
    }

    #[::core::prelude::v1::test]
    fn socketable_tooltip_shows_the_stats_the_socket_gives() {
        let stats = SocketStats::from([
            ("attack_rating_pct".to_owned(), (7., 7.)),
            ("fire_skills".to_owned(), (6., 10.)),
        ]);
        let model = socketable_model("gem_pristine_ruby", &stats).unwrap();
        let lines: Vec<&str> = model.sections[0]
            .lines
            .iter()
            .filter_map(|line| match line {
                Line::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(model.name, "Pristine Ruby");
        assert_eq!(
            lines,
            ["+7% Increased Attack Rating", "+[6-10] to Fire Skills"]
        );
    }

    #[::core::prelude::v1::test]
    fn socketable_tooltip_names_kind_tier_and_socketed_stats() {
        // A socket of an item without gem effects of its own.
        let socketable_model = |id: &str| {
            let base = data::get_item("sword_unholy_stormflix_cooking_cleaver").unwrap();
            socketable_model(id, &socket_stats(&EquippedItem::default(), base, 0, id))
        };
        let lines = |id: &str| -> Vec<String> {
            socketable_model(id)
                .unwrap()
                .sections
                .iter()
                .flat_map(|section| &section.lines)
                .filter_map(|line| match line {
                    Line::Text { text, .. } => Some(text.clone()),
                    _ => None,
                })
                .collect()
        };
        let ruby = socketable_model("gem_chipped_ruby").unwrap();
        assert_eq!(ruby.type_line, "Gem · T1");
        assert_eq!(lines("gem_chipped_ruby").len(), 2);
        assert_eq!(
            socketable_model("gem_anubis_soulgem").unwrap().type_line,
            "Soulgem"
        );
        assert_eq!(
            socketable_model("rune_drax").unwrap().type_line,
            "Rune · T3"
        );
        assert_eq!(lines("gem_chipped_skull"), ["+2% Life Stolen per Hit"]);
        assert!(socketable_model("not_a_gem").is_none());
        let empty = super::socketable_model("gem_chipped_skull", &SocketStats::new()).unwrap();
        assert!(matches!(
            &empty.sections[0].lines[..],
            [Line::Text { text, .. }] if text == "No stats the planner counts"
        ));
    }

    #[::core::prelude::v1::test]
    fn augment_tooltip_says_how_the_augment_counts() {
        let desc = |id: &str| {
            let base = data::get_item("armors_normal_steel_armor").unwrap();
            let item = EquippedItem {
                base_id: base.id.clone(),
                augment: Some(hsplanner_engine::calc::types::AugmentRef {
                    id: id.into(),
                    level: 1,
                }),
                ..Default::default()
            };
            build_model(base, Some(&item), &[])
                .sections
                .iter()
                .flat_map(|section| &section.lines)
                .find_map(|line| match line {
                    Line::Entry { title, desc, .. }
                        if title == &data::get_augment(id).unwrap().name =>
                    {
                        Some(desc.clone())
                    }
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(
            desc("staticshot").as_deref(),
            Some("22% on strike · deals its own hit")
        );
        assert_eq!(
            desc("lethal_tempo").as_deref(),
            Some("Counts while switched on in Config")
        );
        assert_eq!(
            desc("zapper").as_deref(),
            Some("8% on strike · deals its own hit")
        );
        assert_eq!(desc("precision"), None);
    }

    #[::core::prelude::v1::test]
    fn potion_flask_values_are_item_info_not_unsupported_mods() {
        let base = data::get_item("potion_unholy_amun_ras_demise").unwrap();
        let model = build_model(base, None, &[]);
        let facts: Vec<&(String, String)> = model
            .sections
            .iter()
            .flat_map(|section| &section.lines)
            .filter_map(|line| match line {
                Line::Facts(facts) => Some(facts),
                _ => None,
            })
            .flatten()
            .collect();
        assert_eq!(
            facts,
            [
                &("15 s".to_owned(), "duration".to_owned()),
                &("30 s".to_owned(), "cooldown".to_owned()),
                &("1".to_owned(), "charge".to_owned()),
            ]
        );
        assert!(model.sections.iter().all(|section| {
            section
                .header
                .as_ref()
                .is_none_or(|(title, _, _)| title != tr("item.not_supported"))
        }));
    }

    #[::core::prelude::v1::test]
    fn an_affix_without_a_number_shows_only_its_text() {
        for id in [
            "half_freeze_duration_t1_tundra",
            "half_freeze_duration_t2_freljord",
            "movement_phasing_t1_phasing",
        ] {
            let worn = EquippedAffix {
                affix_id: id.into(),
                roll: 1.,
                ..Default::default()
            };
            let (lines, _, _) = affix_lines(&[worn], None, None);
            let [Line::Text { text, .. }] = &lines[..] else {
                panic!("{id} has no line of its own");
            };
            assert_eq!(text, &data::get_affix(id).unwrap().description);
        }
    }

    #[::core::prelude::v1::test]
    fn a_rolled_skill_shows_its_name_level_and_chance() {
        let ranks = "to_x_t4_atlantis";
        let struck = "chance_when_struck_to_cast_x_level_x_t1_juggernaut_s";
        let casting = "chance_when_casting_to_cast_x_level_x_t3_magewrath";
        for (id, skill, chance, level, shown) in [
            (ranks, Some("meteor"), None, None, "+6 to Meteor"),
            (ranks, None, None, None, "+6 to Random Skill (not rolled)"),
            (
                struck,
                Some("comet"),
                None,
                None,
                "6% Chance when Struck to cast Comet Level 6",
            ),
            // The chance is the 10 of the level's text too.
            (
                casting,
                Some("meteor"),
                Some(10.),
                Some(12.),
                "10% Chance when Casting to cast Meteor Level 12",
            ),
        ] {
            let worn = EquippedAffix {
                affix_id: id.into(),
                roll: 1.,
                skill_id: skill.map(Into::into),
                chance,
                custom_value: level,
                ..Default::default()
            };
            let (lines, _, _) = affix_lines(&[worn], None, None);
            let [Line::Text { text, .. }] = &lines[..] else {
                panic!("{id} has no line of its own");
            };
            assert_eq!(text, shown);
        }
    }

    #[::core::prelude::v1::test]
    fn a_common_potion_shows_what_it_gives() {
        let base = data::get_item("potion_normal_lesser_life_potion").unwrap();
        let mut item = hsplanner_build::gear::make_item(&base.id).unwrap();
        for id in [
            "17_faster_regeneration_t4_hyperloop",
            "19_of_life_regeneration_happens_instantly_t1_vital_recon",
        ] {
            hsplanner_build::gear::add_affix(&mut item, id).unwrap();
        }
        let model = build_model(base, Some(&item), &[]);
        let lines: Vec<_> = model.sections.iter().flat_map(|s| &s.lines).collect();
        let rows: Vec<_> = lines
            .iter()
            .filter_map(|line| match line {
                Line::Row { label, value } => Some((label.as_str(), value.as_str())),
                _ => None,
            })
            .collect();
        assert_eq!(rows, [("Life / sec", "40–93"), ("Life at once", "20–47")]);
        let facts = lines.iter().find_map(|line| match line {
            Line::Facts(facts) => Some(facts.as_slice()),
            _ => None,
        });
        let duration = ("2 s".to_owned(), "duration".to_owned());
        assert_eq!(facts, Some(&[duration][..]));
        let headers = model.sections.iter().filter_map(|s| s.header.as_ref());
        assert!(
            headers
                .into_iter()
                .all(|(title, _, _)| title != tr("item.not_supported"))
        );
    }

    #[::core::prelude::v1::test]
    fn every_relic_skill_has_a_granted_effect_entry() {
        for base in data::data()
            .items
            .values()
            .filter(|base| base.rarity == "relic")
        {
            let expected = base.skill_bonuses.as_ref().map_or(0, HashMap::len)
                + base.procs.as_ref().map_or(0, Vec::len);
            assert_eq!(
                granted_skill_entries(base, None, None).len(),
                expected,
                "missing skill effects for {}",
                base.name,
            );
        }
    }

    #[::core::prelude::v1::test]
    fn relic_proc_shows_skill_rank_description_and_damage_together() {
        let base = data::get_item("relic_relic_frozen_orb").unwrap();
        let model = build_model(base, None, &[]);
        let granted = model
            .sections
            .iter()
            .find(|section| {
                section
                    .header
                    .as_ref()
                    .is_some_and(|(title, _, _)| title == "Granted Skill Effects")
            })
            .expect("proc skill effects section");
        assert!(granted.lines.iter().any(|line| {
            matches!(line, Line::Entry { title, suffix, desc, lines, .. }
                if title == "Chilling Strike"
                    && suffix.as_deref() == Some("rank 2–50")
                    && desc.as_deref().is_some_and(|desc| desc.contains("freezing enemies"))
                    && lines.iter().any(|line| line == "0 [+30 per level] Cold Damage"))
        }));
        assert!(
            model
                .sections
                .iter()
                .flat_map(|section| &section.lines)
                .all(|line| !matches!(
                    line,
                    Line::Entry {
                        style: LineStyle::Proc,
                        ..
                    }
                ))
        );
        assert!(!model.sections.iter().any(|section| {
            section
                .header
                .as_ref()
                .is_some_and(|(title, _, _)| title == "Not Yet Supported")
        }));
    }

    #[::core::prelude::v1::test]
    fn relic_proc_metadata_does_not_grant_permanent_skill_ranks() {
        let base = data::get_item("relic_relic_skull_axe").unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            ..Default::default()
        };
        assert_eq!(
            granted_skill_entries(base, Some(&item), None)[0].0.name,
            "Demon Form"
        );
        let inventory = HashMap::from([("relic_1".to_owned(), item)]);
        assert!(
            hsplanner_engine::calc::rank::aggregate_item_skill_bonuses(
                &inventory,
                &data::data().items,
            )
            .is_empty()
        );
    }

    #[::core::prelude::v1::test]
    fn runeword_stats_precede_granted_skills_and_sockets() {
        let base = data::data()
            .items
            .values()
            .find(|base| base.rarity == "common" && base.base_type == "Armor")
            .unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            socketed: vec![Some("rune_io".into()), Some("rune_pul".into())],
            ..Default::default()
        };
        let model = build_model(base, Some(&item), &[]);
        let section_index = |name: &str| {
            model
                .sections
                .iter()
                .position(|section| {
                    section
                        .header
                        .as_ref()
                        .is_some_and(|(title, _, _)| title == name)
                })
                .unwrap()
        };
        let runeword = section_index("Runeword");
        let granted = section_index("Granted Skill Effects");
        let sockets = section_index("From Sockets");
        assert!(runeword < granted && granted < sockets);
        assert!(model.sections[runeword].lines.iter().any(|line| {
            matches!(line, Line::Text { text, .. } if text == "+[170-225]% Enhanced Defense")
        }));
        assert!(model.sections[granted].lines.iter().any(|line| {
            matches!(line, Line::Entry { title, suffix, lines, desc, .. }
                if title == "Angel’s Vibrance Aura"
                    && suffix.as_deref() == Some("rank 2–6") && !lines.is_empty() && desc.is_none())
        }));
    }

    #[::core::prelude::v1::test]
    fn runeword_stats_show_their_ranges_apart_from_the_implicit() {
        let base = data::get_item("boots_normal_boots").unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            socketed: ["rune_flo", "rune_jol", "rune_nju", "rune_sur"]
                .map(|rune| Some(rune.into()))
                .to_vec(),
            ..Default::default()
        };
        let model = build_model(base, Some(&item), &[]);
        let texts = |title: &str| -> Vec<&str> {
            model
                .sections
                .iter()
                .filter(|section| section.header.as_ref().is_some_and(|(t, _, _)| t == title))
                .flat_map(|section| &section.lines)
                .filter_map(|line| match line {
                    Line::Text { text, .. } => Some(text.as_str()),
                    _ => None,
                })
                .collect()
        };
        let runeword = texts("Runeword");
        assert!(
            runeword.contains(&"+[320-400]% Enhanced Defense"),
            "{runeword:?}"
        );
        assert!(runeword.contains(&"+1 Projectile Speed"), "{runeword:?}");
        assert_eq!(texts("Implicit"), ["+[5-15]% Movement Speed"]);
    }

    #[::core::prelude::v1::test]
    fn complete_runeword_lists_its_runes_without_their_stats() {
        let base = data::get_item("boots_normal_boots").unwrap();
        let mut item = EquippedItem {
            base_id: base.id.clone(),
            socketed: ["rune_flo", "rune_jol", "rune_nju", "rune_sur"]
                .map(|rune| Some(rune.into()))
                .to_vec(),
            ..Default::default()
        };
        let socket_stat_counts = |item: &EquippedItem| -> Vec<usize> {
            build_model(base, Some(item), &[])
                .sections
                .into_iter()
                .filter(|section| {
                    section
                        .header
                        .as_ref()
                        .is_some_and(|(title, _, _)| title == "From Sockets")
                })
                .flat_map(|section| section.lines)
                .filter_map(|line| match line {
                    Line::Entry { lines, .. } => Some(lines.len()),
                    _ => None,
                })
                .collect()
        };
        assert_eq!(socket_stat_counts(&item), [0, 0, 0, 0]);
        item.socketed[3] = None;
        assert_eq!(socket_stat_counts(&item), [1, 1, 1]);
    }

    #[::core::prelude::v1::test]
    fn runeword_procs_show_in_the_runeword_section() {
        let base = data::get_item("boots_normal_boots").unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            socketed: ["rune_pul", "rune_uth", "rune_sur"]
                .map(|rune| Some(rune.into()))
                .to_vec(),
            ..Default::default()
        };
        let model = build_model(base, Some(&item), &[]);
        let runeword = model
            .sections
            .iter()
            .find(|section| {
                section
                    .header
                    .as_ref()
                    .is_some_and(|(title, _, _)| title == "Runeword")
            })
            .unwrap();
        assert!(runeword.lines.iter().any(|line| matches!(
            line,
            Line::Entry { title, .. } if title == "3% Chance on Cast to cast Mana Devour Level [12-22]"
        )));
    }

    #[::core::prelude::v1::test]
    fn a_socketed_gem_shows_the_skills_and_procs_it_brings() {
        let base = data::get_item("gun_heroic_dreadnought").unwrap();
        let lines = |gem: Option<&str>| -> Vec<String> {
            let item = EquippedItem {
                base_id: base.id.clone(),
                stars: Some(5),
                socket_count: 1,
                socketed: vec![gem.map(Into::into)],
                ..Default::default()
            };
            build_model(base, Some(&item), &[])
                .sections
                .into_iter()
                .flat_map(|section| section.lines)
                .filter_map(|line| match line {
                    Line::Text { text, .. } | Line::Entry { title: text, .. } => Some(text),
                    _ => None,
                })
                .collect()
        };
        let skill = "+[15-20] to Freezing Chain Shot".to_owned();
        let casts = [
            "25% Chance when Attacking to cast Land Ahoy! Level [100-120]",
            "40% Chance on Hit to cast Torrent Level [55-65]",
        ]
        .map(str::to_owned);
        let sapphire = lines(Some("gem_pristine_sapphire"));
        assert!(sapphire.contains(&skill), "{sapphire:?}");
        assert!(
            casts.iter().all(|cast| sapphire.contains(cast)),
            "{sapphire:?}"
        );
        for other in [lines(None), lines(Some("gem_pristine_ruby"))] {
            assert!(!other.contains(&skill), "{other:?}");
            assert!(casts.iter().all(|cast| !other.contains(cast)), "{other:?}");
        }
    }

    #[::core::prelude::v1::test]
    fn deleted_authored_mod_is_hidden_without_restoring_base_value() {
        let base = data::get_item("axe_angelic_st_rexis_sundering_axe").unwrap();
        let mut item = EquippedItem {
            base_id: base.id.clone(),
            ..Default::default()
        };
        let has_damage = |model: ItemTooltipModel| {
            model.sections.iter().flat_map(|s| &s.lines).any(
                |line| matches!(line, Line::Text { text, .. } if text.contains("Enhanced Damage")),
            )
        };
        assert!(has_damage(build_model(base, Some(&item), &[])));
        item.implicit_overrides.insert("enhanced_damage".into(), 0.);
        assert!(!has_damage(build_model(base, Some(&item), &[])));
    }

    #[::core::prelude::v1::test]
    fn item_stat_order_matches_the_authored_axe_and_keeps_unknown_stats() {
        let base = data::get_item("axe_angelic_st_rexis_sundering_axe").unwrap();
        assert_eq!(
            implicit_keys(base)
                .into_iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            vec![
                "enhanced_damage",
                "all_skills",
                "increased_attack_speed",
                "crushing_blow_chance",
                "life_steal",
                "defense_ignored",
                "to_strength",
                "max_crushing_blow_stacks",
                "increased_strength_more",
            ]
        );
        let values = HashMap::from([("extra_z".into(), 1), ("extra_a".into(), 2)]);
        assert_eq!(
            ordered_keys(&values, Some(&ITEM_STAT_ORDER[&base.id].implicit)),
            vec!["extra_a", "extra_z"]
        );
    }

    #[::core::prelude::v1::test]
    fn skill_bonus_metadata_preserves_source_order_without_reading_values() {
        let order: ItemStatOrder = serde_json::from_str(
            r#"{"id":"ordered-skills","skillBonuses":{"Zeal":[1,4],"Arc":2}}"#,
        )
        .unwrap();
        let values = HashMap::from([("Arc".into(), 2), ("Zeal".into(), 3)]);
        assert_eq!(
            ordered_keys(&values, Some(&order.skill_bonuses)),
            vec!["Zeal", "Arc"]
        );
        assert_eq!(ITEM_STAT_ORDER.len(), data::data().items.len());
    }

    #[::core::prelude::v1::test]
    fn value_formatting_matches_the_reference() {
        assert_eq!(format_ranged((12., 12.), ""), "+12");
        assert_eq!(format_ranged((3., 5.), ""), "+[3-5]");
        assert_eq!(format_ranged((-4., -4.), ""), "-4");
        assert_eq!(format_ranged((-30., -6.), ""), "-[6-30]");
        assert_eq!(format_ranged((-6., -30.), ""), "-[6-30]");
        assert_eq!(
            description_without_value("+[1-3]% Chance to Block"),
            "Chance to Block"
        );
        assert_eq!(description_without_value("-12 Life"), "Life");
        assert_eq!(
            description_without_value("Cannot be frozen"),
            "Cannot be frozen"
        );
        assert_eq!(range_token(1., 3.), "[1-3]");
        assert_eq!(range_token(2., 2.), "2");
    }

    #[::core::prelude::v1::test]
    fn total_multipliers_read_as_percent() {
        assert_eq!(format_ranged((2., 4.), "faster_cast_rate_more"), "+[2-4]%");
    }

    #[::core::prelude::v1::test]
    fn affix_descriptions_swap_the_range_token_for_the_roll() {
        let affix = Affix {
            description: "+[10-20]% Enhanced Damage".into(),
            value_min: Some(10.),
            value_max: Some(20.),
            ..Default::default()
        };
        assert_eq!(
            describe_affix_value(&affix, 15.),
            Some("+15% Enhanced Damage".into())
        );
        assert_eq!(format_affix_value(&affix, 15.), "+15");
        let minus = Affix {
            description: "-[5-10]% to Enemy Cold Resistance".into(),
            format: AffixFormat::Percent,
            ..Default::default()
        };
        assert_eq!(format_affix_value(&minus, 7.), "-7%");
    }
}
