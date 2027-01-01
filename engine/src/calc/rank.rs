use std::collections::HashMap;

use super::affix::apply_stars_to_ranged_value;
use super::affix_skills;
use super::skills::{r_max, r_min, rg, ItemSkillBonuses, Ranged, Skill, StatMap};
use super::types::{EquippedItem, Inventory, ItemBase};

/// Item data names the roll, not a skill: "+X to Random Skill" only lands once
/// the user picks which skill from the item's pool it rolled.
pub const RANDOM_SKILL_NAME: &str = "Random Skill";

pub fn normalize_skill_name(name: &str) -> String {
    name.trim().to_lowercase()
}

/// Skill pins use the same normalized names as aggregated item bonuses.
pub fn item_skill_bonus_override(item: &EquippedItem, name: &str) -> Option<f64> {
    item.skill_bonus_overrides.get(name).copied().or_else(|| {
        let want = normalize_skill_name(name);
        item.skill_bonus_overrides
            .iter()
            .find_map(|(key, value)| (normalize_skill_name(key) == want).then_some(*value))
    })
}

/// Resolve an item's skill rank with its effective stars. A pin is the final
/// total; unpinned ranks respect the granted skill's star lock.
pub fn item_skill_rank_range(
    name: &str,
    value: Ranged,
    stars: Option<f64>,
    override_value: Option<f64>,
) -> Ranged {
    if let Some(pinned) = override_value {
        return (pinned.round(), pinned.round());
    }
    let locked = super::data::get_item_granted_skill_by_name(name)
        .is_some_and(|skill| skill.star_rank_locked);
    let scaled = apply_stars_to_ranged_value(
        value,
        "item_granted_skill_rank",
        if locked { None } else { stars },
    );
    // Star scaling already floors; round fractional unstarred fallback data.
    (r_min(scaled).round(), r_max(scaled).round())
}

// "+X to <Tag> Skills" raises the rank of any skill carrying the tag,
// independent of its damage type. Which key pairs with which tag lives in
// data/affix-tags.json.
pub(crate) fn tag_skills_sum(stats: &StatMap, tags: &[String]) -> Ranged {
    super::affix_tags::sum_for(super::types::AffixEffect::Rank, tags, stats)
}

/// "+X to <Type> Skills" of every damage type on the skill's list.
pub(crate) fn type_skills_sum<'a>(
    types: impl IntoIterator<Item = &'a str>,
    stats: &StatMap,
) -> Ranged {
    types.into_iter().fold((0.0, 0.0), |sum, dt| {
        let ranks = rg(stats, &format!("{dt}_skills"));
        (sum.0 + ranks.0, sum.1 + ranks.1)
    })
}

/// Rank bonus shared by every skill-rank consumer: all_skills + element skills +
/// tag skills + item-granted. Exposed as `rankBonuses` so views stop re-deriving it.
pub fn rank_bonus_for<'a>(
    name: &str,
    damage_types: impl IntoIterator<Item = &'a str>,
    tags: &[String],
    stats: &StatMap,
    item_skill_bonuses: &ItemSkillBonuses,
) -> Ranged {
    let all = rg(stats, "all_skills");
    let elem = type_skills_sum(damage_types, stats);
    let tag = tag_skills_sum(stats, tags);
    let item = item_skill_bonuses
        .get(&normalize_skill_name(name))
        .copied()
        .unwrap_or((0.0, 0.0));
    (
        r_min(all) + r_min(elem) + tag.0 + item.0,
        r_max(all) + r_max(elem) + tag.1 + item.1,
    )
}

pub fn effective_rank_range_for(
    skill: &Skill,
    base_rank: f64,
    stats: &StatMap,
    item_skill_bonuses: &ItemSkillBonuses,
) -> Ranged {
    if base_rank <= 0.0 {
        return (0.0, 0.0);
    }
    let bonus = rank_bonus_for(
        &skill.name,
        skill.damage_types(),
        &skill.tags,
        stats,
        item_skill_bonuses,
    );
    (base_rank + bonus.0, base_rank + bonus.1)
}

pub fn aggregate_item_skill_bonuses(
    inventory: &Inventory,
    items: &HashMap<String, ItemBase>,
) -> HashMap<String, Ranged> {
    let mut out: HashMap<String, Ranged> = HashMap::new();
    for (slot_key, item, _) in super::data::inventory_entries(inventory) {
        let Some(base) = items.get(&item.base_id) else {
            continue;
        };
        // Charm stars scale skill ranks too, matching implicit scaling and the UI.
        let stars = super::data::effective_stars(slot_key, base, item);
        let own = super::data::starred_skill_bonuses(base, item, stars);
        let from_gems = super::data::socket_skill_bonuses(base, item).map(|(n, v)| (n, v, None));
        for (skill_name, val, stars) in own.chain(from_gems) {
            let target = if skill_name == RANDOM_SKILL_NAME {
                let Some(picked) = item.random_skill_id.as_deref() else {
                    continue;
                };
                match super::data::skill_name_by_id(picked) {
                    Some(name) => name,
                    None => continue,
                }
            } else {
                skill_name.as_str()
            };
            let (min, max) = item_skill_rank_range(
                skill_name,
                val.as_ranged(),
                stars,
                item_skill_bonus_override(item, skill_name),
            );
            let key = normalize_skill_name(target);
            let cur = out.entry(key).or_insert((0.0, 0.0));
            cur.0 += min;
            cur.1 += max;
        }
        for worn in &item.affixes {
            let Some((skill_name, ranks)) = affix_skills::raised(worn, stars) else {
                continue;
            };
            let key = normalize_skill_name(skill_name);
            let cur = out.entry(key).or_insert((0.0, 0.0));
            cur.0 += ranks;
            cur.1 += ranks;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::types::{EquippedItem, RangedValue};
    use super::*;

    fn skill(name: &str, damage_type: Option<&str>) -> Skill {
        Skill {
            name: name.to_string(),
            tags: vec![],
            damage_type: damage_type.map(String::from),
            ..Default::default()
        }
    }

    fn item_base(id: &str, slot: &str, bonuses: &[(&str, Ranged)]) -> ItemBase {
        let map: HashMap<String, RangedValue> = bonuses
            .iter()
            .map(|(k, (lo, hi))| {
                let val = if lo == hi {
                    RangedValue::Scalar(*lo)
                } else {
                    RangedValue::Range([*lo, *hi])
                };
                (k.to_string(), val)
            })
            .collect();
        ItemBase {
            id: id.to_string(),
            slot: slot.to_string(),
            skill_bonuses: if map.is_empty() { None } else { Some(map) },
            ..Default::default()
        }
    }

    fn equipped(base_id: &str, stars: Option<u32>) -> EquippedItem {
        EquippedItem {
            base_id: base_id.to_string(),
            stars,
            ..Default::default()
        }
    }

    // ---- normalize_skill_name ----

    #[test]
    fn normalize_trims_and_lowercases() {
        assert_eq!(normalize_skill_name("Fireball"), "fireball");
        assert_eq!(normalize_skill_name("  Frost Nova  "), "frost nova");
        assert_eq!(normalize_skill_name("ALREADY_lower"), "already_lower");
        assert_eq!(normalize_skill_name(""), "");
    }

    // ---- rank_bonus_for ----

    #[test]
    fn rank_bonus_sums_all_element_and_item_components() {
        let mut stats: StatMap = HashMap::new();
        stats.insert("all_skills".into(), (1.0, 2.0));
        stats.insert("fire_skills".into(), (1.0, 1.0));
        let mut bonuses: ItemSkillBonuses = HashMap::new();
        bonuses.insert("fireball".into(), (1.0, 3.0));
        assert_eq!(
            rank_bonus_for("Fireball", Some("fire"), &[], &stats, &bonuses),
            (3.0, 6.0)
        );
    }

    #[test]
    fn rank_bonus_counts_tag_skills() {
        let mut stats: StatMap = HashMap::new();
        stats.insert("sentry_skills".into(), (6.0, 8.0));
        let bonuses: ItemSkillBonuses = HashMap::new();
        let tags = vec!["Spell".to_string(), "Sentry".to_string()];
        assert_eq!(
            rank_bonus_for("Gunner Drone", Some("arcane"), &tags, &stats, &bonuses),
            (6.0, 8.0)
        );
        assert_eq!(
            rank_bonus_for("Fireball", Some("fire"), &[], &stats, &bonuses),
            (0.0, 0.0),
            "no Sentry tag, no sentry_skills bonus"
        );
    }

    #[test]
    fn rank_bonus_without_damage_type_skips_element() {
        let mut stats: StatMap = HashMap::new();
        stats.insert("all_skills".into(), (2.0, 2.0));
        stats.insert("fire_skills".into(), (99.0, 99.0));
        let bonuses: ItemSkillBonuses = HashMap::new();
        assert_eq!(
            rank_bonus_for("Berserk", None, &[], &stats, &bonuses),
            (2.0, 2.0)
        );
    }

    #[test]
    fn rank_bonus_plus_base_matches_effective_rank() {
        let s = skill("Fireball", Some("fire"));
        let mut stats: StatMap = HashMap::new();
        stats.insert("all_skills".into(), (1.0, 2.0));
        stats.insert("fire_skills".into(), (1.0, 1.0));
        let mut bonuses: ItemSkillBonuses = HashMap::new();
        bonuses.insert("fireball".into(), (1.0, 3.0));
        let bonus = rank_bonus_for(&s.name, s.damage_type.as_deref(), &s.tags, &stats, &bonuses);
        let eff = effective_rank_range_for(&s, 10.0, &stats, &bonuses);
        assert_eq!((10.0 + bonus.0, 10.0 + bonus.1), eff);
    }

    // ---- effective_rank_range_for ----

    #[test]
    fn effective_rank_zero_base_returns_zero() {
        let s = skill("Fireball", Some("fire"));
        let stats: StatMap = HashMap::new();
        let bonuses: ItemSkillBonuses = HashMap::new();
        assert_eq!(
            effective_rank_range_for(&s, 0.0, &stats, &bonuses),
            (0.0, 0.0)
        );
        assert_eq!(
            effective_rank_range_for(&s, -3.0, &stats, &bonuses),
            (0.0, 0.0)
        );
    }

    #[test]
    fn effective_rank_sums_all_skills_and_element() {
        let s = skill("Fireball", Some("fire"));
        let mut stats: StatMap = HashMap::new();
        stats.insert("all_skills".into(), (1.0, 2.0));
        stats.insert("fire_skills".into(), (1.0, 1.0));
        let bonuses: ItemSkillBonuses = HashMap::new();
        assert_eq!(
            effective_rank_range_for(&s, 10.0, &stats, &bonuses),
            (12.0, 13.0)
        );
    }

    #[test]
    fn effective_rank_includes_item_bonus_lookup_by_normalized_name() {
        let s = skill("Fireball", Some("fire"));
        let stats: StatMap = HashMap::new();
        let mut bonuses: ItemSkillBonuses = HashMap::new();
        bonuses.insert("fireball".into(), (1.0, 3.0));
        assert_eq!(
            effective_rank_range_for(&s, 10.0, &stats, &bonuses),
            (11.0, 13.0)
        );
        let s2 = skill("  FIREBALL  ", Some("fire"));
        assert_eq!(
            effective_rank_range_for(&s2, 10.0, &stats, &bonuses),
            (11.0, 13.0)
        );
    }

    #[test]
    fn effective_rank_no_damage_type_skips_element() {
        let s = skill("Berserk", None);
        let mut stats: StatMap = HashMap::new();
        stats.insert("all_skills".into(), (2.0, 2.0));
        stats.insert("fire_skills".into(), (99.0, 99.0)); // must be ignored
        let bonuses: ItemSkillBonuses = HashMap::new();
        assert_eq!(
            effective_rank_range_for(&s, 5.0, &stats, &bonuses),
            (7.0, 7.0)
        );
    }

    // ---- aggregate_item_skill_bonuses ----

    #[test]
    fn aggregate_empty_inventory_returns_empty() {
        let db: HashMap<String, ItemBase> = HashMap::new();
        let inv: Inventory = HashMap::new();
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert!(out.is_empty());
    }

    #[test]
    fn aggregate_item_without_bonuses_skipped() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "plain_sword".into(),
            item_base("plain_sword", "weapon", &[]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("weapon".into(), equipped("plain_sword", None));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert!(out.is_empty());
    }

    #[test]
    fn random_skill_bonus_lands_on_the_picked_skill() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "drone_charm".into(),
            item_base("drone_charm", "charm_1", &[(RANDOM_SKILL_NAME, (1.0, 3.0))]),
        );
        let mut picked = equipped("drone_charm", None);
        picked.random_skill_id = Some("gunner_drone".to_string());
        let mut inv: Inventory = HashMap::new();
        inv.insert("charm_1".into(), picked);
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("gunner drone"), Some(&(1.0, 3.0)));
        assert!(!out.contains_key("random skill"));
    }

    #[test]
    fn random_skill_bonus_is_inert_until_a_skill_is_picked() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "drone_charm".into(),
            item_base("drone_charm", "charm_1", &[(RANDOM_SKILL_NAME, (1.0, 3.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("charm_1".into(), equipped("drone_charm", None));
        assert!(aggregate_item_skill_bonuses(&inv, &db).is_empty());

        let mut bogus = equipped("drone_charm", None);
        bogus.random_skill_id = Some("no_such_skill".to_string());
        inv.insert("charm_1".into(), bogus);
        assert!(aggregate_item_skill_bonuses(&inv, &db).is_empty());
    }

    #[test]
    fn face_of_existence_ranks_the_picked_buff_skill() {
        let items = &super::super::data::data().items;
        let id = "helmet_heroic_face_of_existence";
        let pool = items[id].random_skill_pool.as_ref().unwrap();
        let butcher = super::super::data::get_skills_by_class("butcher");
        let skill = |id: &str| butcher.iter().find(|s| s.id == id).unwrap();
        assert!(pool.accepts(skill("fuel_to_fire"), Some("butcher")));
        assert!(!pool.accepts(skill("slicing_throw"), Some("butcher")));

        let mut picked = equipped(id, None);
        picked.random_skill_id = Some("fuel_to_fire".to_string());
        let inv: Inventory = HashMap::from([("helmet".to_string(), picked)]);
        let out = aggregate_item_skill_bonuses(&inv, items);
        assert_eq!(out.get("fuel to fire"), Some(&(20.0, 30.0)));
    }

    #[test]
    fn aggregate_missing_base_skipped() {
        let db: HashMap<String, ItemBase> = HashMap::new();
        let mut inv: Inventory = HashMap::new();
        inv.insert("weapon".into(), equipped("nonexistent", Some(3)));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert!(out.is_empty());
    }

    #[test]
    fn aggregate_gear_slot_zero_stars_passes_through() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "fire_amulet".into(),
            item_base("fire_amulet", "amulet", &[("Fireball", (2.0, 2.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("amulet".into(), equipped("fire_amulet", None));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(2.0, 2.0)));
    }

    #[test]
    fn aggregate_gear_slot_with_stars_applies_flat_step() {
        // item_granted_skill_rank is flat 0.6/star: 4 stars → floor(1 + 2.4) = 3.
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "amulet_4s".into(),
            item_base("amulet_4s", "amulet", &[("Fireball", (1.0, 1.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("amulet".into(), equipped("amulet_4s", Some(4)));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(3.0, 3.0)));
    }

    #[test]
    fn star_rank_locked_granted_skills_ignore_stars() {
        // GetDisabledUpgradeStats: Wings of Hatred never gains rank from stars.
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "amulet_wings".into(),
            item_base("amulet_wings", "amulet", &[("Wings of Hatred", (1.0, 1.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("amulet".into(), equipped("amulet_wings", Some(5)));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("wings of hatred"), Some(&(1.0, 1.0)));
    }

    #[test]
    fn aggregate_non_gear_slot_ignores_stars() {
        // 'relic' is not a gear slot — stars dropped before star scaling.
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "relic_x".into(),
            item_base("relic_x", "relic", &[("Fireball", (1.0, 1.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("relic".into(), equipped("relic_x", Some(5)));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(1.0, 1.0)));
    }

    #[test]
    fn aggregate_multiple_items_sum_per_skill() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "amulet_a".into(),
            item_base("amulet_a", "amulet", &[("Fireball", (1.0, 2.0))]),
        );
        db.insert(
            "ring_a".into(),
            item_base("ring_a", "ring_1", &[("Fireball", (1.0, 1.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("amulet".into(), equipped("amulet_a", None));
        inv.insert("ring_1".into(), equipped("ring_a", None));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(2.0, 3.0)));
    }

    #[test]
    fn aggregate_multiple_skills_per_item() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "all_amulet".into(),
            item_base(
                "all_amulet",
                "amulet",
                &[("Fireball", (1.0, 1.0)), ("Frost Nova", (2.0, 3.0))],
            ),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("amulet".into(), equipped("all_amulet", None));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(1.0, 1.0)));
        assert_eq!(out.get("frost nova"), Some(&(2.0, 3.0)));
    }

    #[test]
    fn aggregate_normalizes_skill_keys() {
        // Two items with differently-cased skill names collapse to one key.
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "a".into(),
            item_base("a", "amulet", &[("FIREBALL", (1.0, 1.0))]),
        );
        db.insert(
            "b".into(),
            item_base("b", "ring_1", &[("  fireball  ", (2.0, 2.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        inv.insert("amulet".into(), equipped("a", None));
        inv.insert("ring_1".into(), equipped("b", None));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.len(), 1);
        assert_eq!(out.get("fireball"), Some(&(3.0, 3.0)));
    }

    #[test]
    fn aggregate_override_collapses_range_and_skips_stars() {
        // 4 stars would add +2 flat; a pinned total ignores both range and stars.
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "amulet_ov".into(),
            item_base("amulet_ov", "amulet", &[("Fireball", (1.0, 3.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        let mut eq = equipped("amulet_ov", Some(4));
        eq.skill_bonus_overrides.insert("Fireball".into(), 2.0);
        inv.insert("amulet".into(), eq);
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(2.0, 2.0)));
    }

    #[test]
    fn aggregate_override_matches_normalized_key_and_rounds() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "amulet_ov".into(),
            item_base("amulet_ov", "amulet", &[("Fireball", (1.0, 3.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        let mut eq = equipped("amulet_ov", None);
        eq.skill_bonus_overrides.insert("  FIREBALL  ".into(), 2.4);
        inv.insert("amulet".into(), eq);
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(2.0, 2.0)));
    }

    #[test]
    fn aggregate_override_sums_with_other_items() {
        let mut db: HashMap<String, ItemBase> = HashMap::new();
        db.insert(
            "amulet_ov".into(),
            item_base("amulet_ov", "amulet", &[("Fireball", (1.0, 3.0))]),
        );
        db.insert(
            "ring_a".into(),
            item_base("ring_a", "ring_1", &[("Fireball", (1.0, 2.0))]),
        );
        let mut inv: Inventory = HashMap::new();
        let mut eq = equipped("amulet_ov", None);
        eq.skill_bonus_overrides.insert("Fireball".into(), 2.0);
        inv.insert("amulet".into(), eq);
        inv.insert("ring_1".into(), equipped("ring_a", None));
        let out = aggregate_item_skill_bonuses(&inv, &db);
        assert_eq!(out.get("fireball"), Some(&(3.0, 4.0)));
    }
}
