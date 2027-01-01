//! Human-readable item editing. Parsing never mutates the caller's draft.
use crate::gear;
use hsplanner_engine::calc::{
    affix::apply_stars_to_ranged_value,
    affix_skills::{accepts_skill, as_rolled, chance_range, kept_chance, rolls_a_skill},
    data,
    rank::{RANDOM_SKILL_NAME, item_skill_rank_range},
    stats::is_rainbow_socket,
    types::*,
};
use regex::Regex;
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashMap, HashSet},
    sync::LazyLock,
};

static VALUE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^([+-]?)(?:\[([0-9.]+)-([0-9.]+)\]|([0-9.]+))%?\s+(.+)$").unwrap()
});
static SUFFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(.+?)\s+\[T(\d+)(?:,\s*(roll\s+([0-9.]+)|custom))?\]$").unwrap()
});
static SOCKET: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\[(\d+)\]\s*\((Normal|Rainbow)\):\s*(.+)$").unwrap());

static NUMBERS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[+-]?(?:\[[0-9.]+-[0-9.]+\]|[0-9.]+)%?").unwrap());

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub line: usize,
    pub message: String,
    pub warning: bool,
}
pub struct ParseResult {
    pub item: Option<EquippedItem>,
    pub diagnostics: Vec<Diagnostic>,
}

pub fn custom_stats() -> Vec<(String, String, bool)> {
    let mut by_name = BTreeMap::new();
    for s in &data::game_config().stats {
        by_name.insert(
            s.name.to_lowercase(),
            (
                s.key.clone(),
                s.name.clone(),
                s.format.as_deref() == Some("percent"),
            ),
        );
    }
    let mut by_key = HashMap::new();
    for row in by_name.into_values() {
        by_key.insert(row.0.clone(), row);
    }
    let mut rows: Vec<_> = by_key.into_values().collect();
    rows.sort_by(|a, b| a.1.cmp(&b.1));
    rows
}
fn stat_label(key: &str) -> String {
    data::game_config()
        .stats
        .iter()
        .rev()
        .find(|s| s.key == key)
        .map_or_else(|| key.to_owned(), |s| s.name.clone())
}
fn percent(key: &str) -> bool {
    data::game_config()
        .stats
        .iter()
        .rev()
        .find(|s| s.key == key)
        .is_some_and(|s| s.format.as_deref() == Some("percent"))
}
fn number(v: f64) -> String {
    let v = (v * 10000.).round() / 10000.;
    format!("{v}")
}
fn value_text((a, b): (f64, f64), percent: bool) -> String {
    let sign = if a < 0. && b <= 0. { "-" } else { "+" };
    let value = if a == b {
        number(a.abs())
    } else {
        format!(
            "[{}-{}]",
            number(a.abs().min(b.abs())),
            number(a.abs().max(b.abs()))
        )
    };
    format!("{sign}{value}{}", if percent { "%" } else { "" })
}
fn prefix(line: &str) -> Option<(f64, bool, String)> {
    let c = VALUE.captures(line)?;
    let range = c.get(3).is_some();
    if let Some(lo) = c.get(2)
        && !lo.as_str().parse::<f64>().ok()?.is_finite()
    {
        return None;
    }
    let n: f64 = c.get(3).or_else(|| c.get(4))?.as_str().parse().ok()?;
    n.is_finite()
        .then(|| (if &c[1] == "-" { -n } else { n }, range, c[5].to_owned()))
}
fn description_key(text: &str) -> String {
    let text = hsplanner_engine::calc::resistance::canonical_text(text);
    NUMBERS
        .replace_all(&text, "")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}
pub fn resolved_implicit_key(item: &EquippedItem, key: &str) -> String {
    match key {
        "random_skill_element" => item
            .random_skill_element
            .as_ref()
            .map(|element| format!("{element}_skills")),
        "all_skills_class" => item
            .all_skills_class_id
            .as_ref()
            .map(|class| format!("all_skills_{class}")),
        _ => None,
    }
    .unwrap_or_else(|| key.to_string())
}

fn displayed(
    base: &ItemBase,
    item: &EquippedItem,
    key: &str,
    value: RangedValue,
    skill: bool,
) -> (f64, f64) {
    let stars = data::effective_stars(&base.slot, base, item);
    if skill {
        item_skill_rank_range(key, value.as_ranged(), stars, None)
    } else {
        apply_stars_to_ranged_value(value.as_ranged(), &resolved_implicit_key(item, key), stars)
    }
}
/// The affix's text with a set number in place of its roll, as `set_number` reads it.
fn with_number(affix: &Affix, value: f64) -> String {
    let text = &affix.description;
    let mut numbers = NUMBERS.find_iter(text);
    let rolled = match chance_range(affix) {
        Some(_) => numbers.last(),
        None => numbers.next(),
    };
    let (start, end) = rolled.map_or((0, 0), |rolled| (rolled.start(), rolled.end()));
    let set = value_text((value, value), matches!(affix.format, AffixFormat::Percent));
    match &text[..start] {
        "" => format!("{set} {}", text[end..].trim_start()),
        before => format!("{before}{}{}", set.trim_start_matches('+'), &text[end..]),
    }
}

fn modifier_text(eq: &EquippedAffix, forged: bool, base: &ItemBase) -> String {
    let def = if forged {
        data::get_crystal_mod_on(base, &eq.affix_id)
    } else {
        data::get_affix(&eq.affix_id).map(Cow::Borrowed)
    };
    let Some(def) = def else {
        return format!("{} [T{}, roll {}]", eq.affix_id, eq.tier, eq.roll);
    };
    let def = as_rolled(&def, eq, RANDOM_SKILL_NAME);
    let body = eq
        .custom_value
        .map_or_else(|| def.description.clone(), |value| with_number(&def, value));
    let unholy = if gear::is_unholy_group(&def.group_id) {
        "[Unholy] "
    } else {
        ""
    };
    format!(
        "{unholy}{body} [T{}, {}]",
        eq.tier,
        eq.custom_value
            .map_or_else(|| format!("roll {}", eq.roll), |_| "custom".into())
    )
}

pub fn serialize(item: &EquippedItem) -> Result<String, String> {
    let base = data::get_item(&item.base_id).ok_or("Unknown base item")?;
    let mut lines = vec![
        format!("Rarity: {}", base.rarity.to_uppercase()),
        base.name.clone(),
        base.base_type.clone(),
        "--------".into(),
        format!("Stars: {}", item.stars.unwrap_or(0)),
    ];
    for (section, base_stats, overrides, skill) in [
        (
            "Implicit:",
            base.implicit.as_ref(),
            &item.implicit_overrides,
            false,
        ),
        (
            "Skill Bonuses:",
            base.skill_bonuses.as_ref(),
            &item.skill_bonus_overrides,
            true,
        ),
    ] {
        lines.extend(["--------".into(), section.into()]);
        let mut keys: Vec<_> = base_stats
            .into_iter()
            .flat_map(|s| s.keys())
            .chain(overrides.keys())
            .cloned()
            .collect();
        keys.sort();
        keys.dedup();
        for key in keys {
            if !skill
                && !base_stats.is_some_and(|stats| stats.contains_key(&key))
                && base_stats.is_some_and(|stats| {
                    stats
                        .keys()
                        .any(|raw| resolved_implicit_key(item, raw) == key)
                })
            {
                continue;
            }
            let pin = overrides.get(&key).or_else(|| {
                (!skill)
                    .then(|| overrides.get(&resolved_implicit_key(item, &key)))
                    .flatten()
            });
            // Zero overrides suppress an authored mod; don't resurrect its line.
            if pin == Some(&0.) {
                continue;
            }
            let shown = pin
                .map(|v| (*v, *v))
                .unwrap_or_else(|| displayed(base, item, &key, base_stats.unwrap()[&key], skill));
            let label = if skill {
                format!("to {key}")
            } else {
                stat_label(&key)
            };
            lines.push(format!(
                "{} {label}{}",
                value_text(shown, !skill && percent(&key)),
                if pin.is_some() { " [custom]" } else { "" }
            ));
        }
    }
    for (section, entries, forged) in [
        ("Affixes:", &item.affixes, false),
        ("Forged Mods:", &item.forged_mods, true),
    ] {
        lines.extend(["--------".into(), section.into()]);
        lines.extend(entries.iter().map(|a| modifier_text(a, forged, base)));
    }
    lines.extend([
        "--------".into(),
        format!(
            "Sockets: {}",
            (0..item.socket_count as usize)
                .map(|i| if is_rainbow_socket(item, base, i) {
                    "R"
                } else {
                    "N"
                })
                .collect::<Vec<_>>()
                .join("-")
        ),
    ]);
    for (i, id) in item
        .socketed
        .iter()
        .enumerate()
        .take(item.socket_count as usize)
    {
        if let Some(id) = id {
            let name = data::data()
                .gems
                .get(id)
                .map(|g| g.name.clone())
                .or_else(|| {
                    data::data()
                        .runes
                        .get(id)
                        .map(|r| format!("Rune of {}", r.name))
                })
                .unwrap_or_else(|| id.clone());
            lines.push(format!(
                "[{}] ({}): {name}",
                i + 1,
                if is_rainbow_socket(item, base, i) {
                    "Rainbow"
                } else {
                    "Normal"
                }
            ));
        }
    }
    let sockets: Vec<_> = item.socketed.iter().map(|id| id.as_deref()).collect();
    if let Some(runeword) = data::detect_runeword(base, &sockets) {
        lines.extend(["--------".into(), format!("Runeword: {}", runeword.name)]);
        let mut keys: Vec<_> = runeword.stats.keys().collect();
        keys.sort();
        for key in keys {
            let pin = item.runeword_overrides.get(key);
            let shown = pin.map_or_else(|| runeword.stats[key].as_ranged(), |v| (*v, *v));
            lines.push(format!(
                "{} {}{}",
                value_text(shown, percent(key)),
                stat_label(key),
                if pin.is_some() { " [custom]" } else { "" }
            ));
        }
    }
    if let Some(augment) = &item.augment {
        lines.extend([
            "--------".into(),
            format!(
                "Augment: {} · Level {}",
                data::get_augment(&augment.id).map_or(augment.id.as_str(), |a| a.name.as_str()),
                augment.level
            ),
        ]);
    }
    Ok(lines.join("\n"))
}

/// The skill a line names where the affix's own text has a random one.
fn named_skill(affix: &Affix, line_key: &str) -> Option<&'static str> {
    if !rolls_a_skill(affix) {
        return None;
    }
    let text = description_key(&affix.description);
    let (before, after) = text.split_once(&description_key(RANDOM_SKILL_NAME))?;
    let name = line_key.strip_prefix(before)?.strip_suffix(after)?;
    let mut skills = data::data().skills_by_class.values().flatten();
    let skill = skills.find(|skill| description_key(&skill.name) == name)?;
    accepts_skill(affix, &skill.id).then_some(&skill.id)
}

/// The number a line sets: the level a cast ends with, else the first one. A range sets none.
fn set_number(affix: &Affix, content: &str) -> Option<f64> {
    let has_digit = |word: &&str| word.contains(|c: char| c.is_ascii_digit());
    let mut words = content.split(' ');
    let word = match chance_range(affix) {
        Some(_) => words.rfind(has_digit),
        None => words.find(has_digit),
    };
    word?.trim_end_matches('%').parse().ok()
}

fn parse_modifier(line: &str, forged: bool, base: &ItemBase) -> Result<EquippedAffix, String> {
    let normalized = hsplanner_engine::calc::resistance::canonical_text(line);
    let line = normalized.as_ref();
    let unholy = line.starts_with("[Unholy]");
    let text = line.strip_prefix("[Unholy]").unwrap_or(line).trim();
    let c = SUFFIX
        .captures(text)
        .ok_or("Expected [T<tier>, roll <0..1>] or [T<tier>, custom]")?;
    let tier: u32 = c[2].parse().map_err(|_| "Invalid tier")?;
    let roll: f64 = c
        .get(4)
        .map_or(Ok(1.), |m| m.as_str().parse())
        .map_err(|_| "Invalid roll")?;
    if !roll.is_finite() || !(0.0..=1.0).contains(&roll) {
        return Err("Roll must be between 0 and 1".into());
    }
    let content = c[1].trim();
    let line_key = description_key(content);
    let defs = if forged {
        &data::data().crystals
    } else {
        &data::data().affixes
    };
    let mut matches: Vec<_> = defs
        .values()
        .filter(|a| a.tier == tier && gear::is_unholy_group(&a.group_id) == unholy)
        .filter(|a| {
            a.description.eq_ignore_ascii_case(content)
                || a.name.eq_ignore_ascii_case(content)
                || a.id == content
                || description_key(&a.description) == line_key
                || named_skill(a, &line_key).is_some()
        })
        .collect();
    matches.sort_by(|a, b| {
        let exact = |a: &Affix| {
            a.description.eq_ignore_ascii_case(content)
                || a.name.eq_ignore_ascii_case(content)
                || a.id == content
        };
        let fits = |a: &Affix| gear::affix_allowed(base, a, false);
        // A skill can be named like a stat: "+4 to Summon Resistances" is no "+4%".
        let same_unit = |a: &Affix| a.description.contains('%') == content.contains('%');
        exact(b)
            .cmp(&exact(a))
            .then(same_unit(b).cmp(&same_unit(a)))
            .then(fits(b).cmp(&fits(a)))
            .then(a.id.cmp(&b.id))
    });
    let a = matches.first().ok_or("Unknown affix or tier")?;
    let custom = c
        .get(3)
        .is_some_and(|m| m.as_str().eq_ignore_ascii_case("custom"));
    let leading = prefix(content).filter(|p| !p.1).map(|p| p.0);
    let value = set_number(a, content);
    let custom_value = if custom {
        Some(value.ok_or("Custom roll needs a single numeric value")?)
    } else if content != a.description {
        value.filter(|value| a.value_min != a.value_max || a.value_max != Some(*value))
    } else {
        None
    };
    Ok(EquippedAffix {
        affix_id: a.id.clone(),
        tier,
        roll,
        custom_value,
        skill_id: named_skill(a, &line_key).map(Into::into),
        chance: leading.and_then(|chance| kept_chance(a, chance)),
    })
}

pub fn parse(text: &str, original: &EquippedItem) -> ParseResult {
    let mut diagnostics = vec![];
    let mut report = |line, message: String, warning| {
        diagnostics.push(Diagnostic {
            line,
            message,
            warning,
        })
    };
    let Some(base) = data::get_item(&original.base_id) else {
        return ParseResult {
            item: None,
            diagnostics: vec![Diagnostic {
                line: 0,
                message: "Unknown base item".into(),
                warning: false,
            }],
        };
    };
    // Retain fields absent from the reference text format (random skill/class, flags).
    let mut item = original.clone();
    item.affixes.clear();
    item.forged_mods.clear();
    item.augment = None;
    item.socketed.clear();
    item.socket_types.clear();
    item.socket_count = 0;
    item.implicit_overrides.clear();
    item.skill_bonus_overrides.clear();
    item.runeword_overrides.clear();
    let mut runeword_stats = vec![];
    let mut kept = HashSet::new();
    let mut skills = HashSet::new();
    let mut skill_section = false;
    let mut section = "header";
    let mut pending_stats = vec![];
    let mut seen_header = 0;
    for (offset, raw) in text.lines().enumerate() {
        let line_no = offset + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.len() >= 4 && line.chars().all(|c| c == '-') {
            section = "";
            continue;
        }
        match line {
            "Implicit:" => {
                section = "implicit";
                continue;
            }
            "Skill Bonuses:" => {
                section = "skills";
                skill_section = true;
                continue;
            }
            "Affixes:" => {
                section = "affixes";
                continue;
            }
            "Forged Mods:" => {
                section = "forged";
                continue;
            }
            _ => {}
        }
        if let Some(v) = line.strip_prefix("Stars:") {
            match v.trim().parse::<u32>() {
                Ok(v) if v <= hsplanner_engine::calc::star_scaling::max_stars() => {
                    item.stars = Some(v)
                }
                _ => report(
                    line_no,
                    format!(
                        "Stars must be 0..{}",
                        hsplanner_engine::calc::star_scaling::max_stars()
                    ),
                    false,
                ),
            };
            section = "metadata";
            continue;
        }
        if let Some(map) = line.strip_prefix("Sockets:") {
            section = "sockets";
            let parts: Vec<_> = map.trim().split('-').filter(|s| !s.is_empty()).collect();
            if parts.len() > 6 || parts.iter().any(|s| !matches!(*s, "N" | "R" | "_")) {
                report(
                    line_no,
                    "Expected at most six sockets, separated by '-' (N/R/_)".into(),
                    false,
                );
                continue;
            }
            item.socket_count = parts.len() as u32;
            item.socketed = vec![None; parts.len()];
            item.socket_types = parts
                .iter()
                .map(|s| {
                    if *s == "R" {
                        SocketType::Rainbow
                    } else {
                        SocketType::Normal
                    }
                })
                .collect();
            continue;
        }
        if let Some(v) = line.strip_prefix("Augment:") {
            section = "augment";
            let result = v.trim().rsplit_once(" · Level ").and_then(|(name, level)| {
                data::data()
                    .augments
                    .values()
                    .find(|a| a.name.eq_ignore_ascii_case(name) || a.id == name)
                    .zip(level.parse::<u32>().ok())
            });
            match result {
                Some((a, level)) if level > 0 && level as usize <= a.levels.len() => {
                    item.augment = Some(AugmentRef {
                        id: a.id.clone(),
                        level,
                    })
                }
                _ => report(
                    line_no,
                    "Expected Augment: <name> · Level <valid level>".into(),
                    false,
                ),
            };
            continue;
        }
        if line.starts_with("Runeword:") {
            section = "runeword";
            continue;
        }
        if let Some(rarity) = line.strip_prefix("Rarity:") {
            if !rarity.trim().eq_ignore_ascii_case(&base.rarity) {
                report(
                    line_no,
                    format!("Rarity is read-only ({})", base.rarity.to_uppercase()),
                    true,
                );
            }
            section = "header";
            seen_header = 0;
            continue;
        }
        if section == "header" && seen_header < 2 {
            seen_header += 1;
            let expected = if seen_header == 1 {
                &base.name
            } else {
                &base.base_type
            };
            if line != expected {
                report(line_no, "Base item identity is read-only".into(), true)
            };
            continue;
        }
        if [
            "Item Level:",
            "Requires Level:",
            "Defense:",
            "Damage:",
            "Attack Speed:",
            "Block:",
        ]
        .iter()
        .any(|p| line.starts_with(p))
        {
            continue;
        }
        match section {
            "implicit" | "skills" => {
                let custom = line.ends_with("[custom]");
                let body = line.trim_end_matches("[custom]").trim();
                let normalized = hsplanner_engine::calc::resistance::canonical_text(body);
                let body = normalized.as_ref();
                let Some((value, range, name)) = prefix(body) else {
                    report(
                        line_no,
                        "Expected a numeric value followed by a stat name".into(),
                        false,
                    );
                    continue;
                };
                let skill = section == "skills";
                let key = if skill {
                    base.skill_bonuses
                        .as_ref()
                        .and_then(|s| {
                            s.keys()
                                .find(|k| k.eq_ignore_ascii_case(name.trim_start_matches("to ")))
                        })
                        .cloned()
                } else {
                    base.implicit
                        .as_ref()
                        .and_then(|stats| {
                            stats.keys().find(|key| {
                                stat_label(key).eq_ignore_ascii_case(&name)
                                    || key.as_str()
                                        == hsplanner_engine::calc::resistance::canonical_key(&name)
                            })
                        })
                        .cloned()
                        .or_else(|| {
                            custom_stats()
                                .into_iter()
                                .find(|(key, label, _)| {
                                    label.eq_ignore_ascii_case(&name)
                                        || key.as_str()
                                            == hsplanner_engine::calc::resistance::canonical_key(
                                                &name,
                                            )
                                })
                                .map(|s| s.0)
                        })
                };
                let Some(key) = key else {
                    report(line_no, format!("Unknown stat: {name}"), false);
                    continue;
                };
                if skill {
                    skills.insert(key.clone());
                } else {
                    kept.insert(key.clone());
                }
                if custom && range {
                    report(
                        line_no,
                        "A custom value must be a single number".into(),
                        false,
                    );
                    continue;
                }
                pending_stats.push((key, value, range, custom, skill));
            }
            "runeword" => {
                let custom = line.ends_with("[custom]");
                let body = line.trim_end_matches("[custom]").trim();
                let normalized = hsplanner_engine::calc::resistance::canonical_text(body);
                match prefix(normalized.as_ref()) {
                    Some((value, range, name)) => {
                        runeword_stats.push((line_no, name, value, range, custom))
                    }
                    None => report(
                        line_no,
                        "Expected a numeric value followed by a stat name".into(),
                        false,
                    ),
                }
            }
            "affixes" | "forged" => {
                let result = {
                    let forged = section == "forged";
                    let existing = if forged {
                        &original.forged_mods
                    } else {
                        &original.affixes
                    };
                    existing
                        .iter()
                        .find(|eq| modifier_text(eq, forged, base) == line)
                        .cloned()
                        .map(Ok)
                        .unwrap_or_else(|| parse_modifier(line, forged, base))
                };
                match result {
                    Ok(a) => {
                        if section == "forged" {
                            item.forged_mods.push(a)
                        } else {
                            item.affixes.push(a)
                        }
                    }
                    Err(e) => report(line_no, e, false),
                }
            }
            "sockets" => {
                let Some(c) = SOCKET.captures(line) else {
                    report(
                        line_no,
                        "Expected [index] (Normal|Rainbow): <gem or Rune of name>".into(),
                        false,
                    );
                    continue;
                };
                let index = c[1].parse::<usize>().unwrap_or(0).wrapping_sub(1);
                if index >= item.socketed.len() {
                    report(line_no, "Socket index outside socket map".into(), false);
                    continue;
                }
                let name = c[3].trim();
                let id = if let Some(name) = name.strip_prefix("Rune of ") {
                    data::data()
                        .runes
                        .values()
                        .find(|r| r.name.eq_ignore_ascii_case(name))
                        .map(|r| r.id.clone())
                } else {
                    data::data()
                        .gems
                        .values()
                        .find(|g| g.name.eq_ignore_ascii_case(name))
                        .map(|g| g.id.clone())
                };
                match id {
                    Some(id) => item.socketed[index] = Some(id),
                    None => report(line_no, format!("Unknown socketable: {name}"), false),
                };
                item.socket_types[index] = if c[2].eq_ignore_ascii_case("rainbow") {
                    SocketType::Rainbow
                } else {
                    SocketType::Normal
                };
            }
            _ => report(line_no, format!("Unknown section or line: {line}"), false),
        }
    }
    // The runeword comes from the sockets; its lines may only pin that runeword's rolls.
    let sockets: Vec<_> = item.socketed.iter().map(|id| id.as_deref()).collect();
    let runeword = data::detect_runeword(base, &sockets);
    for (line_no, name, value, range, custom) in runeword_stats {
        let Some(runeword) = runeword else {
            report(line_no, "The sockets do not make a runeword".into(), false);
            continue;
        };
        let key = runeword.stats.keys().find(|key| {
            stat_label(key).eq_ignore_ascii_case(&name)
                || key.as_str() == hsplanner_engine::calc::resistance::canonical_key(&name)
        });
        let Some(key) = key else {
            report(
                line_no,
                format!("{} has no stat: {name}", runeword.name),
                false,
            );
            continue;
        };
        if custom && range {
            report(
                line_no,
                "A custom value must be a single number".into(),
                false,
            );
            continue;
        }
        let (lo, hi) = runeword.stats[key].as_ranged();
        if range || (!custom && lo == hi && (lo - value).abs() < 0.005) {
            continue;
        }
        item.runeword_overrides.insert(key.clone(), value);
    }
    for (key, value, range, custom, skill) in pending_stats {
        let base_value = if skill {
            base.skill_bonuses.as_ref()
        } else {
            base.implicit.as_ref()
        }
        .and_then(|s| s.get(&key));
        if range && !custom {
            continue;
        }
        if !custom
            && base_value.is_some_and(|v| {
                let (a, b) = displayed(base, &item, &key, *v, skill);
                a == b && (a - value).abs() < 0.005
            })
        {
            continue;
        }
        if skill {
            item.skill_bonus_overrides.insert(key, value);
        } else {
            item.implicit_overrides.insert(key, value);
        }
    }
    for key in base.implicit.iter().flat_map(|s| s.keys()) {
        if !kept.contains(key) {
            item.implicit_overrides.insert(key.clone(), 0.);
        }
    }
    if skill_section {
        for key in base.skill_bonuses.iter().flat_map(|s| s.keys()) {
            if !skills.contains(key) {
                item.skill_bonus_overrides.insert(key.clone(), 0.);
            }
        }
    }
    let saved_sockets = if base.rarity == "common" {
        original.socket_count
    } else {
        0
    };
    if item.socket_count > gear::max_sockets(&item).max(saved_sockets) {
        report(0, "Too many sockets for this item".into(), false)
    }
    if item.forged_mods.len() > 1 {
        report(0, "An item can have only one forged modifier".into(), false)
    }
    if base
        .max_affixes
        .is_some_and(|max| item.affixes.len() > max as usize)
    {
        report(0, "Too many affixes for this item".into(), false)
    }
    if !item.affixes.is_empty() && !gear::accepts_affixes(base) {
        report(0, "This item cannot have affixes".into(), false)
    }
    if !item.forged_mods.is_empty() && !data::accepts_crystal(&base.slot, &base.rarity) {
        report(0, "This item cannot have forged modifiers".into(), false)
    }
    if item
        .forged_mods
        .iter()
        .any(|m| m.affix_id == gear::ADD_SOCKET_CRYSTAL)
        && !gear::crystal_rolls_socket(base)
    {
        report(
            0,
            "Only Satanic or better gear can get a socket from a crystal".into(),
            false,
        )
    }
    let valid = !diagnostics.iter().any(|d| !d.warning);
    ParseResult {
        item: valid.then_some(item),
        diagnostics,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolved_implicit_text_uses_star_scaling_and_pin_precedence() {
        for (id, raw, resolved, expected) in [
            (
                "bow_angelic_st_amitiel_s_truth",
                "random_skill_element",
                "fire_skills",
                (7., 7.),
            ),
            (
                "belt_satanic_cingulum_of_shifting_destiny",
                "all_skills_class",
                "all_skills_viking",
                (2., 3.),
            ),
        ] {
            let mut item = gear::make_item(id).unwrap();
            item.stars = Some(5);
            item.random_skill_element = Some("fire".into());
            item.all_skills_class_id = Some("viking".into());
            let base = data::get_item(id).unwrap();
            assert_eq!(
                displayed(
                    base,
                    &item,
                    raw,
                    base.implicit.as_ref().unwrap()[raw],
                    false
                ),
                expected
            );
            let text = serialize(&item).unwrap();
            assert!(text.lines().any(|line| line
                == format!("{} {}", value_text(expected, percent(raw)), stat_label(raw))));
            let result = parse(&text, &item);
            let parsed = result
                .item
                .unwrap_or_else(|| panic!("{:?}", result.diagnostics));
            assert!(parsed.implicit_overrides.is_empty(), "{text}");
            for (raw_pin, resolved_pin, shown) in [
                (Some(4.), None, Some(4.)),
                (None, Some(9.), Some(9.)),
                (Some(4.), Some(9.), Some(4.)),
                (Some(0.), Some(9.), None),
                (None, Some(0.), None),
            ] {
                item.implicit_overrides.clear();
                if let Some(value) = raw_pin {
                    item.implicit_overrides.insert(raw.into(), value);
                }
                if let Some(value) = resolved_pin {
                    item.implicit_overrides.insert(resolved.into(), value);
                }
                let text = serialize(&item).unwrap();
                let label = stat_label(raw);
                let lines: Vec<_> = text.lines().filter(|line| line.contains(&label)).collect();
                if let Some(value) = shown {
                    assert_eq!(
                        lines,
                        vec![
                            format!(
                                "{} {label} [custom]",
                                value_text((value, value), percent(raw))
                            )
                            .as_str()
                        ],
                        "{text}"
                    );
                } else {
                    assert!(lines.is_empty(), "{text}");
                }
                assert!(
                    !text.contains(&format!("{} [custom]", stat_label(resolved))),
                    "{text}"
                );
                let result = parse(&text, &item);
                let parsed = result
                    .item
                    .unwrap_or_else(|| panic!("{:?}", result.diagnostics));
                assert_eq!(serialize(&parsed).unwrap(), text);
            }
        }
    }

    #[test]
    fn starred_skill_text_preserves_locked_ranks_and_unpinned_ranges() {
        for (id, line) in [
            (
                "armors_heroic_gabriels_broken_wings",
                "+[1-10] to Fallen God's Bloodlust",
            ),
            ("gloves_satanic_thor_s_battle_gloves", "+[4-6] to Holy Aura"),
            ("boots_satanic_rocket_boots", "+[6-8] to Zoooooom"),
        ] {
            let mut item = gear::make_item(id).unwrap();
            item.stars = Some(5);
            let text = serialize(&item).unwrap();
            assert!(text.lines().any(|shown| shown == line), "{id}: {text}");
            let result = parse(&text, &item);
            let parsed = result
                .item
                .unwrap_or_else(|| panic!("{:?}", result.diagnostics));
            assert!(parsed.skill_bonus_overrides.is_empty(), "{id}");
        }
    }

    #[test]
    fn every_base_item_text_is_valid_and_preserves_unpinned_stats() {
        let mut bases: Vec<_> = data::data().items.values().collect();
        bases.sort_by(|a, b| a.id.cmp(&b.id));
        for base in bases {
            let item = gear::make_item(&base.id).unwrap();
            let text = serialize(&item).unwrap();
            let result = parse(&text, &item);
            assert!(
                result.item.is_some(),
                "{}: {:?}\n{}",
                base.id,
                result.diagnostics,
                text
            );
            let parsed = result.item.unwrap();
            assert_eq!(
                item.implicit_overrides, parsed.implicit_overrides,
                "{}",
                base.id
            );
            assert_eq!(
                item.skill_bonus_overrides, parsed.skill_bonus_overrides,
                "{}",
                base.id
            );
        }
    }
    #[test]
    fn text_raises_the_base_of_a_starred_runeword_and_reads_it_back() {
        let mut item = gear::make_item("boots_normal_boneweave_boots").unwrap();
        gear::apply_runeword(&mut item, "rw_quickstep").unwrap();
        item.stars = Some(5);
        let text = serialize(&item).unwrap();
        for shown in ["+[18-36]% Movement Speed", "+[50-70]% Movement Speed"] {
            assert!(text.lines().any(|line| line == shown), "{shown}: {text}");
        }
        let parsed = parse(&text, &item).item.unwrap();
        assert_eq!(serialize(&parsed).unwrap(), text);
        assert!(parsed.implicit_overrides.is_empty(), "{text}");
    }

    #[test]
    fn text_shows_the_runeword_and_pins_its_rolls() {
        let (rw, base) = data::runewords()
            .iter()
            .filter(|rw| {
                rw.stats
                    .values()
                    .any(|v| v.as_ranged().0 != v.as_ranged().1)
            })
            .find_map(|rw| {
                data::data()
                    .items
                    .values()
                    .filter(|b| b.rarity == "common")
                    .find(|b| {
                        data::runeword_fits_base(rw, b)
                            && b.max_sockets.unwrap_or(0) as usize >= rw.runes.len()
                    })
                    .map(|b| (rw, b))
            })
            .unwrap();
        let mut item = gear::make_item(&base.id).unwrap();
        item.socket_count = rw.runes.len() as u32;
        item.socket_types = vec![SocketType::Normal; rw.runes.len()];
        item.socketed = rw.runes.iter().cloned().map(Some).collect();
        let (key, value) = rw
            .stats
            .iter()
            .filter(|(_, v)| v.as_ranged().0 != v.as_ranged().1)
            .min_by(|a, b| a.0.cmp(b.0))
            .unwrap();
        let (lo, hi) = value.as_ranged();
        let ranged_line = format!("{} {}", value_text((lo, hi), percent(key)), stat_label(key));

        let text = serialize(&item).unwrap();
        assert!(text.contains(&format!("Runeword: {}", rw.name)), "{text}");
        assert!(text.contains(&ranged_line), "{text}");
        let parsed = parse(&text, &item).item.unwrap();
        assert!(parsed.runeword_overrides.is_empty());

        let pinned_line = format!(
            "{} {} [custom]",
            value_text((lo, lo), percent(key)),
            stat_label(key)
        );
        let edited = text.replace(&ranged_line, &pinned_line);
        let result = parse(&edited, &item);
        let parsed = result
            .item
            .unwrap_or_else(|| panic!("{:?}", result.diagnostics));
        assert_eq!(parsed.runeword_overrides.get(key), Some(&lo));
        assert!(serialize(&parsed).unwrap().contains(&pinned_line));
    }

    fn armor() -> EquippedItem {
        let base = data::data()
            .items
            .values()
            .find(|b| b.slot == "armor" && b.rarity == "common")
            .unwrap();
        gear::make_item(&base.id).unwrap()
    }
    #[test]
    fn text_edits_affixes_forge_custom_stats_and_preserves_unrepresented_fields() {
        let mut item = gear::make_item("body_armor_heroic_stoneplate_of_corruption").unwrap();
        item.all_skills_class_id = Some("viking".into());
        gear::add_affix(&mut item, "random_unholy_movement_speed").unwrap();
        gear::set_forge(&mut item, Some("crystal_satanic_all_attributes")).unwrap();
        gear::set_forge_value(&mut item, 0, 17.);
        let text = serialize(&item).unwrap();
        let parsed = parse(&text, &item).item.unwrap();
        assert_eq!(
            serde_json::to_value(&item).unwrap(),
            serde_json::to_value(&parsed).unwrap()
        );
        let text = text
            .replace("Implicit:\n", "Implicit:\n+123 to Strength [custom]\n")
            .replace("roll 1]", "roll 0.25]");
        let result = parse(&text, &item);
        assert!(result.item.is_some(), "{:?}", result.diagnostics);
        let parsed = result.item.unwrap();
        assert_eq!(parsed.implicit_overrides["to_strength"], 123.);
        assert_eq!(parsed.affixes[0].roll, 0.25);
        assert_eq!(parsed.forged_mods[0].custom_value, Some(17.));
        assert_eq!(parsed.all_skills_class_id, item.all_skills_class_id);
    }

    // Flat Attack Rating shares its stat key with the "(Based on Level)" roll but must read back as itself.
    #[test]
    fn unholy_attack_rating_and_mana_steal_rolls_read_back_from_text() {
        let rolls = [
            ("random_unholy_attack_rating", 325.),
            ("random_unholy_attack_rating_bol", 450.),
            ("random_unholy_mana_steal", 9.),
        ];
        let mut item = gear::make_item("amulet_heroic_tarethiel_s_fall").unwrap();
        for (id, _) in rolls {
            gear::add_affix(&mut item, id).unwrap();
        }
        for custom in [false, true] {
            for (eq, (_, value)) in item.affixes.iter_mut().zip(rolls) {
                eq.custom_value = custom.then_some(value);
            }
            let parsed = parse(&serialize(&item).unwrap(), &item);
            let read: Vec<_> = parsed
                .item
                .unwrap_or_else(|| panic!("{:?}", parsed.diagnostics))
                .affixes
                .into_iter()
                .map(|eq| (eq.affix_id, eq.custom_value))
                .collect();
            let expected: Vec<_> = rolls
                .iter()
                .map(|&(id, value)| (id.to_owned(), custom.then_some(value)))
                .collect();
            assert_eq!(read, expected);
        }
    }

    #[test]
    fn the_skill_an_affix_rolled_is_read_back_from_its_text() {
        let chest = "armors_normal_steel_armor";
        let struck = "chance_when_struck_to_cast_x_level_x";
        let casting = "chance_when_casting_to_cast_x_level_x";
        for (base, id, skill, chance, custom, line) in [
            (
                chest,
                "to_x_t4_diabolic".to_owned(),
                Some("meteor"),
                None,
                None,
                "+[2-6] to Meteor [T4, roll 1]",
            ),
            (
                "belts_normal_sash",
                "to_x_t1_wishing".into(),
                Some("beacon"),
                None,
                None,
                "+1 to B.E.A.C.O.N [T1, roll 1]",
            ),
            (
                "belts_normal_sash",
                "to_x_t4_atlantis".into(),
                Some("meteor"),
                None,
                Some(5.),
                "+5 to Meteor [T4, custom]",
            ),
            // A stat has this name too, in percent.
            (
                chest,
                "to_x_t4_diabolic".into(),
                Some("summon_resistances"),
                None,
                Some(4.),
                "+4 to Summon Resistances [T4, custom]",
            ),
            (
                chest,
                format!("{struck}_t1_juggernaut_s"),
                Some("comet"),
                Some(4.),
                None,
                "4% Chance when Struck to cast Comet Level [3-6] [T1, roll 1]",
            ),
            (
                chest,
                format!("{struck}_t3_juggernaut_s"),
                Some("comet"),
                None,
                None,
                "6% Chance when Struck to cast Comet Level 10 [T3, roll 1]",
            ),
            (
                "base_spell_yew_wand",
                format!("{casting}_t5_magewrath"),
                Some("meteor"),
                Some(12.),
                Some(33.),
                "12% Chance when Casting to cast Meteor Level 33 [T5, custom]",
            ),
            (
                chest,
                format!("{struck}_t1_juggernaut_s"),
                None,
                None,
                None,
                "6% Chance when Struck to cast Random Skill Level [3-6] [T1, roll 1]",
            ),
        ] {
            let mut item = gear::make_item(base).unwrap();
            gear::add_affix(&mut item, &id).unwrap();
            item.affixes[0].skill_id = skill.map(Into::into);
            item.affixes[0].chance = chance;
            item.affixes[0].custom_value = custom;
            let text = serialize(&item).unwrap();
            assert!(text.lines().any(|shown| shown == line), "{line} in {text}");

            let read = parse(&text, &gear::make_item(base).unwrap());
            let read = read
                .item
                .unwrap_or_else(|| panic!("{:?}", read.diagnostics));
            let worn = &read.affixes[0];
            assert_eq!(worn.affix_id, id, "{line}");
            assert_eq!(worn.skill_id.as_deref(), skill, "{line}");
            assert_eq!((worn.chance, worn.custom_value), (chance, custom), "{line}");
        }
    }

    #[test]
    fn every_affix_keeps_a_set_number_in_its_text() {
        let affixes = data::data().affixes.values();
        let mut lost = vec![];
        for affix in affixes.filter(|affix| affix.tier == 1 && affix.value_max.is_some()) {
            let bases = data::data().items.values();
            let fitting = bases.filter(|base| gear::affix_allowed(base, affix, false));
            let Some(base) = fitting.min_by_key(|base| &base.id) else {
                continue;
            };
            let mut item = gear::make_item(&base.id).unwrap();
            gear::add_affix(&mut item, &affix.id).unwrap();
            // No roll of the affix, so its text has to say it.
            let set = affix.value_max.unwrap() + 1.;
            item.affixes[0].custom_value = Some(set);
            let text = serialize(&item).unwrap();
            // The item itself would hand its own lines back unread.
            let read = parse(&text, &gear::make_item(&base.id).unwrap()).item;
            let read = read.map(|item| item.affixes[0].clone());
            if read.as_ref() != Some(&item.affixes[0]) {
                let line = text.lines().find(|line| line.ends_with("custom]"));
                lost.push((affix.id.clone(), line.map(str::to_owned), read));
            }
        }
        assert!(lost.is_empty(), "{} lost: {lost:#?}", lost.len());
    }

    // Both roll on weapons and share their text, so a set number names only the stat.
    #[test]
    fn two_affixes_with_one_text_keep_their_stat_and_number() {
        let weapon = gear::make_item("base_sword_scimitar").unwrap();
        for id in [
            "ailment_damage_increased_by_t1_callous",
            "ailment_damage_increased_by_5_10_t1_consumption",
        ] {
            let mut item = weapon.clone();
            gear::add_affix(&mut item, id).unwrap();
            item.affixes[0].custom_value = Some(6.);
            let read = parse(&serialize(&item).unwrap(), &weapon).item.unwrap();
            let worn = &read.affixes[0];
            let stat = |id: &str| data::get_affix(id).unwrap().stat_key.clone();
            assert_eq!(stat(&worn.affix_id), stat(id));
            assert_eq!((worn.tier, worn.custom_value), (1, Some(6.)));
        }
    }

    #[test]
    fn a_skill_the_affix_does_not_roll_is_reported() {
        let item = gear::make_item("armors_normal_steel_armor").unwrap();
        let text = serialize(&item).unwrap();
        for line in [
            "+[2-6] to No Such Skill [T4, roll 1]",
            "6% Chance when Struck to cast Fireball Level [3-6] [T1, roll 1]",
        ] {
            let text = text.replace("Affixes:", &format!("Affixes:\n{line}"));
            assert!(parse(&text, &item).item.is_none(), "{line}");
        }
    }

    #[test]
    fn a_quality_is_read_back_from_its_text() {
        for (base, key) in [
            ("armors_boneweave", "enhanced_defense"),
            ("base_gun_hand_cannon", "enhanced_damage"),
        ] {
            for name in ["superior", "exceptional", "astral", "quantum"] {
                let id = format!("quality_{key}_t5_{name}");
                let mut item = gear::make_item(base).unwrap();
                gear::add_affix(&mut item, &id).unwrap();
                let read = parse(&serialize(&item).unwrap(), &item).item.unwrap();
                assert_eq!(read.affixes[0].affix_id, id);
            }
        }
    }

    #[test]
    fn relics_reject_affixes_and_forged_modifiers() {
        let mut item = gear::make_item("relic_relic_1000_kg").unwrap();
        gear::set_forge(&mut item, Some("crystal_satanic_all_attributes")).unwrap();
        let affix = data::get_affix("gear_enhanced_defense_t1_armorer_s").unwrap();
        item.affixes.push(EquippedAffix {
            affix_id: affix.id.clone(),
            tier: affix.tier,
            roll: 1.,
            ..Default::default()
        });
        let result = parse(&serialize(&item).unwrap(), &item);
        assert!(result.item.is_none(), "{:?}", result.diagnostics);
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.message.contains("affixes"))
        );
        assert!(
            result
                .diagnostics
                .iter()
                .any(|d| d.message.contains("forged"))
        );
    }
    #[test]
    fn sockets_augment_and_deleted_implicit_lines_follow_text() {
        let base = data::data()
            .items
            .values()
            .find(|b| b.rarity == "common" && b.max_sockets.unwrap_or(0) >= 2)
            .unwrap();
        let mut item = gear::make_item(&base.id).unwrap();
        gear::set_socket_count(&mut item, 2);
        let rune = data::data().runes.values().next().unwrap();
        let gem = data::data().gems.values().next().unwrap();
        gear::set_socket(&mut item, 0, Some(&rune.id)).unwrap();
        gear::set_socket(&mut item, 1, Some(&gem.id)).unwrap();
        item.socket_types[1] = SocketType::Rainbow;
        let augment = data::data()
            .augments
            .values()
            .find(|a| !a.levels.is_empty())
            .unwrap();
        gear::set_augment(&mut item, Some(&augment.id)).unwrap();
        item.implicit_overrides.insert("to_strength".into(), 12.);
        let text = serialize(&item).unwrap();
        let result = parse(&text, &item);
        assert!(result.item.is_some(), "{:?}\n{text}", result.diagnostics);
        let next = result.item.unwrap();
        assert_eq!(next.socketed, item.socketed);
        assert_eq!(next.socket_types, item.socket_types);
        assert_eq!(next.augment.unwrap().id, augment.id);
        let modified = text.replace("+12 to Strength [custom]\n", "");
        assert!(
            !parse(&modified, &item)
                .item
                .unwrap()
                .implicit_overrides
                .contains_key("to_strength")
        );
        assert!(
            parse(&text.replace("Level 1", "Level 999"), &item)
                .item
                .is_none()
        );
    }

    #[test]
    fn text_marks_the_sockets_an_item_always_has_as_rainbow() {
        let mut item = gear::make_item("polearm_heroic_thorn_of_noxus").unwrap();
        for index in [0, 3] {
            gear::set_socket(&mut item, index, Some("rune_ist")).unwrap();
        }

        let text = serialize(&item).unwrap();

        assert!(text.contains("Sockets: R-R-R-N-N-N"), "{text}");
        assert!(text.contains("[1] (Rainbow): Rune of Ist"), "{text}");
        assert!(text.contains("[4] (Normal): Rune of Ist"), "{text}");
    }

    #[test]
    fn deleted_authored_mod_stays_suppressed_after_save_and_reopening_text() {
        let item = gear::make_item("axe_angelic_st_rexis_sundering_axe").unwrap();
        let text = serialize(&item).unwrap();
        let deleted: String = text
            .lines()
            .filter(|line| !line.contains("Enhanced Damage"))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(deleted, format!("{}\n", text.trim_end()));
        let parsed = parse(&deleted, &item).item.unwrap();
        assert_eq!(parsed.implicit_overrides["enhanced_damage"], 0.);
        let saved: EquippedItem =
            serde_json::from_str(&serde_json::to_string(&parsed).unwrap()).unwrap();
        let reopened = serialize(&saved).unwrap();
        assert!(!reopened.contains("Enhanced Damage"));
        let reparsed = parse(&reopened, &saved).item.unwrap();
        assert_eq!(reparsed.implicit_overrides["enhanced_damage"], 0.);
    }

    #[test]
    fn invalid_text_blocks_save_and_reports_source_line() {
        let item = armor();
        let text = serialize(&item).unwrap().replace("Stars: 0", "Stars: 999");
        let result = parse(&text, &item);
        assert!(result.item.is_none());
        assert!(result.diagnostics.iter().any(|d| d.line == 5 && !d.warning));
        assert!(
            parse(&text.replace("Stars: 999", "Stars: -1"), &item)
                .item
                .is_none()
        );
        let text = serialize(&item)
            .unwrap()
            .replace("Implicit:\n", "Implicit:\n+1 Unknown stat [custom]\n");
        assert!(parse(&text, &item).item.is_none());
    }

    #[test]
    fn legacy_resistance_names_import_as_current_positive_ignore_bonuses() {
        let mut item = gear::make_item("body_armor_angelic_st_jupe_s_plate_of_command").unwrap();
        item.implicit_overrides.insert("ignore_all_res".into(), 23.);
        let old_text = serialize(&item)
            .unwrap()
            .replace("Ignore All Resistance", "Enemy All Resist");
        let parsed = parse(&old_text, &item);
        let imported = parsed
            .item
            .unwrap_or_else(|| panic!("{:?}", parsed.diagnostics));
        assert_eq!(imported.implicit_overrides["ignore_all_res"], 23.);
        assert!(!imported.implicit_overrides.contains_key("enemy_all_resist"));
        let line = "-7% to Enemy Cold Resistance [T3, custom]";
        let helmet = data::get_item("helmet_normal_cap").unwrap();
        let affix = parse_modifier(line, false, helmet).unwrap();
        assert_eq!(affix.affix_id, "to_enemy_cold_resistance_t3_coldbreaking");
        assert_eq!(affix.custom_value, Some(7.));
        let grand = data::get_item("charms_normal_grand_charm").unwrap();
        let affix = parse_modifier(line, false, grand).unwrap();
        assert_eq!(
            affix.affix_id,
            "grand_charm_to_enemy_cold_resistance_t3_cold_breaking"
        );
    }
}
