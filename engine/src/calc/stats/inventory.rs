use super::*;
use crate::calc::types::{augment_toggle_key, AugmentCalc, AugmentRef};
use std::borrow::Cow;

const RANDOM_ELEMENT_KEY: &str = "random_skill_element";
const ALL_SKILLS_CLASS_KEY: &str = "all_skills_class";

thread_local! {
    static AUGMENT_UPTIMES: std::cell::RefCell<Option<HashMap<String, Ranged>>> =
        const { std::cell::RefCell::new(None) };
}

// Rolled keys stay inert until the user says what the item landed on.
// The resolved all_skills_{class} only pays out for a build of that class.
fn resolved_stat_key<'a>(
    stat_key: &'a str,
    element: Option<&str>,
    all_skills_class: Option<&str>,
) -> Option<Cow<'a, str>> {
    match stat_key {
        RANDOM_ELEMENT_KEY => element.map(|e| Cow::Owned(format!("{e}_skills"))),
        ALL_SKILLS_CLASS_KEY => all_skills_class.map(|c| Cow::Owned(format!("all_skills_{c}"))),
        _ => Some(Cow::Borrowed(stat_key)),
    }
}

// ---------- one item ----------

/// The Defense of one item with its own percents, as the game shows it on the item.
pub fn item_defense(slot: &str, base: &ItemBase, item: Option<&EquippedItem>) -> Option<Ranged> {
    base.defense_min?;
    item_own_total("defense", slot, base, item)
}

/// The same for its chance to block.
pub fn item_block(slot: &str, base: &ItemBase, item: Option<&EquippedItem>) -> Option<Ranged> {
    item_own_total("block_chance", slot, base, item)
}

// ponytail: amounts per level count as on level 100, like on the other lines of a tooltip.
fn item_own_total(
    stat_key: &str,
    slot: &str,
    base: &ItemBase,
    item: Option<&EquippedItem>,
) -> Option<Ranged> {
    let worn = item.cloned().unwrap_or_else(|| EquippedItem {
        base_id: base.id.clone(),
        ..Default::default()
    });
    let mut stats = SourceMap::new();
    let alone = Inventory::from([(slot.to_owned(), worn)]);
    apply_inventory(&alone, 100, &mut SourceMap::new(), &mut stats);
    let mut sources = stats.get(stat_key)?.iter();
    let own = sources.find(|source| source.label == base.name)?;
    Some(own.value)
}

// ---------- inventory loop ----------

// Pushes implicit/affix/forge/runeword/socket/augment contributions; set bonuses
// come later. Returns `weapon_has_attack_speed` so baseline can skip default APS.
pub fn apply_inventory(
    inventory: &Inventory,
    level: u32,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
) -> bool {
    let mut weapon_has_attack_speed = false;
    let per_level = f64::from(level) / 100.0;

    for (slot_key, item, is_mirror) in data::inventory_entries(inventory) {
        let Some(base) = data::get_item(&item.base_id) else {
            continue;
        };
        let item_name = if is_mirror {
            format!("{} (mirrored)", base.name)
        } else {
            base.name.clone()
        };

        // Runeword suppresses per-socket gem contributions.
        let socketed_refs: Vec<Option<&str>> = item.socketed.iter().map(|s| s.as_deref()).collect();
        let runeword = data::detect_runeword(base, &socketed_refs);
        let effective_stars = data::effective_stars(slot_key, base, item);

        let aps_in_implicit = base
            .implicit
            .as_ref()
            .map(|m| m.contains_key("attacks_per_second"))
            .unwrap_or(false);
        if slot_key == "weapon" && (aps_in_implicit || base.attack_speed.is_some()) {
            weapon_has_attack_speed = true;
        }

        let mut defense = data::starred_defense(slot_key, base, Some(item)).unwrap_or_default();
        let mut enhanced: Vec<SourceContribution> = Vec::new();
        let base_block = base.block_chance.unwrap_or_default();
        let (mut block, mut increased_block) = ((base_block, base_block), (0.0, 0.0));
        // The percents of Defense and block multiply all the item gives, not only its base.
        let mut add = |attr_sources: &mut SourceMap,
                       stat_sources: &mut SourceMap,
                       stat_key: &str,
                       value: Ranged,
                       label: String,
                       source_type: SourceType,
                       forge: Option<Forge>| match stat_key {
            "defense" => defense = (defense.0 + value.0, defense.1 + value.1),
            "block_chance" => block = (block.0 + value.0, block.1 + value.1),
            "increased_block_chance" => {
                increased_block = (increased_block.0 + value.0, increased_block.1 + value.1);
            }
            "enhanced_defense" | "enhanced_defense_based_on_level" => {
                let share = match stat_key {
                    "enhanced_defense" => 1.0,
                    _ => per_level,
                };
                enhanced.push(SourceContribution {
                    label,
                    source_type,
                    value: (value.0 * share, value.1 * share),
                    forge,
                });
            }
            _ if stat_def(stat_key).is_some_and(StatDef::stays_on_item) => {}
            _ => apply_contribution(
                attr_sources,
                stat_sources,
                stat_key,
                value,
                label,
                source_type,
                forge,
            ),
        };

        if let Some(implicit) = base.implicit.as_ref() {
            for (stat_key, value) in implicit.iter() {
                // Overrides are keyed by the raw base key, so check it first —
                // random_skill_element resolves to {element}_skills below.
                let raw_key = stat_key.as_str();
                let Some(stat_key) = resolved_stat_key(
                    stat_key,
                    item.random_skill_element.as_deref(),
                    item.all_skills_class_id.as_deref(),
                ) else {
                    continue;
                };
                let stat_key = stat_key.as_ref();
                let override_val = item
                    .implicit_overrides
                    .get(raw_key)
                    .or_else(|| item.implicit_overrides.get(stat_key))
                    .copied();
                let scaled: Ranged = match override_val {
                    Some(ov) => (ov, ov),
                    None => {
                        apply_stars_to_ranged_value(value.as_ranged(), stat_key, effective_stars)
                    }
                };
                add(
                    attr_sources,
                    stat_sources,
                    stat_key,
                    scaled,
                    item_name.clone(),
                    SourceType::Item,
                    None,
                );
            }
        }

        // User-added overrides for keys not in base.implicit.
        for (stat_key, &value) in item.implicit_overrides.iter() {
            if let Some(implicit) = base.implicit.as_ref() {
                if implicit.contains_key(stat_key)
                    || implicit.keys().any(|raw_key| {
                        resolved_stat_key(
                            raw_key,
                            item.random_skill_element.as_deref(),
                            item.all_skills_class_id.as_deref(),
                        )
                        .as_deref()
                            == Some(stat_key.as_str())
                    })
                {
                    continue;
                }
            }
            add(
                attr_sources,
                stat_sources,
                stat_key,
                (value, value),
                item_name.clone(),
                SourceType::Item,
                None,
            );
        }

        if slot_key == "weapon" && !aps_in_implicit {
            if let Some(aps) = base.attack_speed {
                apply_contribution(
                    attr_sources,
                    stat_sources,
                    "attacks_per_second",
                    aps.as_ranged(),
                    item_name.clone(),
                    SourceType::Item,
                    None,
                );
            }
        }

        for eq in item.affixes.iter() {
            let Some(affix) = data::get_affix(&eq.affix_id) else {
                continue;
            };
            let Some(stat_key) = affix.stat_key.as_deref() else {
                continue;
            };
            let Some(stat_key) = resolved_stat_key(
                stat_key,
                item.random_skill_element.as_deref(),
                item.all_skills_class_id.as_deref(),
            ) else {
                continue;
            };
            let signed: f64 = if let Some(cv) = eq.custom_value {
                cv
            } else {
                rolled_affix_value_with_stars(affix, eq.roll, effective_stars)
            };
            if signed == 0.0 {
                continue;
            }
            let label = format!("{} ({})", affix.name, item_name);
            add(
                attr_sources,
                stat_sources,
                stat_key.as_ref(),
                (signed, signed),
                label,
                SourceType::Item,
                None,
            );
        }

        if data::accepts_crystal(slot_key, &base.rarity) {
            if let Some(forge_kind) = data::forge_kind_for(&base.rarity) {
                for eq in item.forged_mods.iter() {
                    let Some(mod_def) = data::get_crystal_mod_on(base, &eq.affix_id) else {
                        continue;
                    };
                    let Some(stat_key) = mod_def.stat_key.as_deref() else {
                        continue;
                    };
                    let ranged: Ranged = if let Some(cv) = eq.custom_value {
                        (cv, cv)
                    } else {
                        rolled_affix_range(&mod_def)
                    };
                    if is_zero(ranged) {
                        continue;
                    }
                    add(
                        attr_sources,
                        stat_sources,
                        stat_key,
                        ranged,
                        mod_def.name.clone(),
                        SourceType::Item,
                        Some(Forge {
                            item_name: item_name.clone(),
                            mod_name: mod_def.name.clone(),
                            kind: forge_kind,
                        }),
                    );
                }
            }
        }

        // Runeword XOR per-socket contributions.
        if let Some(rw) = runeword {
            let label = format!("{} ({})", rw.name, item_name);
            for (stat_key, value) in rw.stats.iter() {
                let rolled = item
                    .runeword_overrides
                    .get(stat_key)
                    .map_or_else(|| value.as_ranged(), |&pinned| (pinned, pinned));
                add(
                    attr_sources,
                    stat_sources,
                    stat_key,
                    rolled,
                    label.clone(),
                    SourceType::Item,
                    None,
                );
            }
        } else if base.rarity == "common" || base.max_sockets != Some(0) {
            for (i, slot_id_opt) in item.socketed.iter().enumerate() {
                let Some(id) = slot_id_opt.as_deref() else {
                    continue;
                };
                let source_name = match data::get_socketable_by_id(id) {
                    Some(data::Socketable::Gem(g)) => &g.name,
                    Some(data::Socketable::Rune(r)) => &r.name,
                    None => continue,
                };
                let is_rainbow = is_rainbow_socket(item, base, i);
                for (stat_key, value, is_added) in socket_stats(item, base, i, id) {
                    let kind = match (is_added, is_rainbow) {
                        (true, _) => " (Transform)",
                        (false, true) => " (Rainbow)",
                        (false, false) => "",
                    };
                    add(
                        attr_sources,
                        stat_sources,
                        stat_key,
                        value,
                        format!("{source_name} in {item_name} #{}{kind}", i + 1),
                        SourceType::Socket,
                        None,
                    );
                }
            }
        }

        let defense = item_total(defense, sum_contributions(&enhanced));
        let block = item_total(block, increased_block);
        for (key, value) in [("defense", defense), ("block_chance", block)] {
            push_source(
                stat_sources,
                key,
                SourceContribution {
                    label: item_name.clone(),
                    source_type: SourceType::Item,
                    value,
                    forge: None,
                },
            );
        }
        if matches!(slot_key, "amulet" | "ring_1" | "ring_2") || data::is_charm_slot(slot_key) {
            for source in enhanced {
                push_source(stat_sources, "enhanced_defense", source);
            }
        }

        if let Some(aug_ref) = item.augment.as_ref() {
            push_augment_stats(
                aug_ref,
                &item_name,
                AugmentCalc::Stats,
                (1.0, 1.0),
                attr_sources,
                stat_sources,
            );
            push_augment_burst(aug_ref, &item_name, attr_sources, stat_sources);
        }
    }

    weapon_has_attack_speed
}

/// RAII guard scaling switched-on proc buffs by their uptime; !Send.
pub struct AugmentUptimeScope {
    _not_send: std::marker::PhantomData<*const ()>,
}

impl AugmentUptimeScope {
    #[must_use]
    pub fn enter(uptimes: HashMap<String, Ranged>) -> Self {
        AUGMENT_UPTIMES.with(|u| *u.borrow_mut() = Some(uptimes));
        Self {
            _not_send: std::marker::PhantomData,
        }
    }

    pub fn active() -> bool {
        AUGMENT_UPTIMES.with(|u| u.borrow().is_some())
    }
}

impl Drop for AugmentUptimeScope {
    fn drop(&mut self) {
        AUGMENT_UPTIMES.with(|u| *u.borrow_mut() = None);
    }
}

/// Timed or conditional augments add their stats only while switched on in Config.
pub fn apply_toggled_augments(
    inventory: &Inventory,
    player_conditions: &HashMap<String, bool>,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
) {
    for (_, item, _) in data::inventory_entries(inventory) {
        let Some(aug_ref) = item.augment.as_ref() else {
            continue;
        };
        let on = player_conditions
            .get(&augment_toggle_key(&aug_ref.id))
            .copied()
            .unwrap_or(false);
        let Some(base) = data::get_item(&item.base_id).filter(|_| on) else {
            continue;
        };
        let uptime = augment_uptime(&aug_ref.id);
        push_augment_stats(
            aug_ref,
            &base.name,
            AugmentCalc::Toggle,
            uptime,
            attr_sources,
            stat_sources,
        );
    }
}

/// "Each active buff decreases your damage taken" (Drunkard Mayhem): class buffs,
/// item and potion buffs, and augment buffs that are switched on.
pub fn apply_per_active_buff_stats(
    active_buffs: &HashMap<String, bool>,
    player_conditions: &HashMap<String, bool>,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
) {
    let rate = stat_sources
        .get("damage_taken_reduced_per_active_buff")
        .map(|list| sum_contributions(list))
        .unwrap_or((0.0, 0.0));
    if rate == (0.0, 0.0) {
        return;
    }
    let count = active_buffs.values().filter(|on| **on).count()
        + player_conditions
            .iter()
            .filter(|(key, on)| **on && (key.ends_with("_buff") || key.starts_with("augment:")))
            .count();
    let count = count as f64;
    apply_contribution(
        attr_sources,
        stat_sources,
        "all_damage_taken_reduced_pct",
        (rate.0 * count, rate.1 * count),
        format!("Damage taken reduced ({count} active buffs)"),
        SourceType::Item,
        None,
    );
}

/// Uptime-map key for an augment's full-stack burst.
pub fn augment_burst_key(id: &str) -> String {
    format!("{id}:burst")
}

fn augment_uptime(key: &str) -> Ranged {
    AUGMENT_UPTIMES
        .with(|u| u.borrow().as_ref().and_then(|map| map.get(key).copied()))
        .unwrap_or((1.0, 1.0))
}

fn push_augment_burst(
    aug_ref: &AugmentRef,
    item_name: &str,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
) {
    let Some(aug) = data::get_augment(&aug_ref.id) else {
        return;
    };
    let Some(burst) = aug.tier(aug_ref.level).and_then(|tier| tier.burst.as_ref()) else {
        return;
    };
    let uptime = augment_uptime(&augment_burst_key(&aug.id));
    let label = format!(
        "Augment: {} burst ({}), uptime {:.0}%",
        aug.name,
        item_name,
        uptime.1 * 100.0
    );
    for (stat_key, &value) in burst.iter() {
        apply_contribution(
            attr_sources,
            stat_sources,
            stat_key,
            (value * uptime.0, value * uptime.1),
            label.clone(),
            SourceType::Item,
            None,
        );
    }
}

fn push_augment_stats(
    aug_ref: &AugmentRef,
    item_name: &str,
    kind: AugmentCalc,
    uptime: Ranged,
    attr_sources: &mut SourceMap,
    stat_sources: &mut SourceMap,
) {
    let Some(aug) = data::get_augment(&aug_ref.id).filter(|aug| aug.calc == kind) else {
        return;
    };
    let Some(tier) = aug.tier(aug_ref.level) else {
        return;
    };
    // Periodic augments (Titan's Power) hold their stats for duration / period.
    let uptime = match (aug.period, tier.proc_duration_sec) {
        (Some(period), Some(duration)) if period > 0.0 => {
            let share = (duration / period).min(1.0);
            (uptime.0 * share, uptime.1 * share)
        }
        _ => uptime,
    };
    let level = aug_ref.level.clamp(1, aug.levels.len() as u32);
    let mut label = format!("Augment: {} Lv {} ({})", aug.name, level, item_name);
    if uptime.1 < 1.0 {
        label = format!("{label}, uptime {:.0}%", uptime.1 * 100.0);
    }
    for (stat_key, &value) in tier.stats.iter() {
        apply_contribution(
            attr_sources,
            stat_sources,
            stat_key,
            (value * uptime.0, value * uptime.1),
            label.clone(),
            SourceType::Item,
            None,
        );
    }
}
