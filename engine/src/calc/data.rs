// JSON blobs from src/data/ are inlined at compile time via build.rs into
// `$OUT_DIR/data_includes.rs`, then lazily parsed into GameData on first access.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use std::sync::LazyLock;

use super::affix::apply_stars_to_ranged_value;
use super::affix_skills;
use super::drops::DropSource;
use super::skills::Ranged;
use super::star_scaling::{level_unit, max_stars};
use super::types::{
    Affix, AffixProc, AffixTag, AngelicAugment, CharacterClass, DifficultyDef, EquippedItem,
    GameConfig, Gem, Inventory, ItemBase, ItemGrantedSkill, ItemProcSpec, ItemSet, Rune, Runeword,
    SkillSpec, SocketEffect, StatMap, SubskillTagChange, TreeNodeInfo,
};

#[allow(dead_code)]
mod includes {
    include!(concat!(env!("OUT_DIR"), "/data_includes.rs"));
}

const GEAR_SLOTS: &[&str] = &[
    "weapon", "offhand", "helmet", "armor", "gloves", "boots", "belt", "amulet", "ring_1", "ring_2",
];

/// Rakhul's Ritual Band carries no stats of its own — it mirrors the other ring.
const MIRROR_RING_ID: &str = "ring_heroic_rakhul_s_ritual_band";

const SATANIC_CRYSTAL_RARITIES: &[&str] = &[
    "common",
    "satanic",
    "satanic_set",
    "heroic",
    "angelic",
    "unholy",
];

/// LoadRandomSatanicStat: a crystal on a common charm of height 1 (Small) or 2 (Large) rolls this share.
const CHARM_CRYSTAL_SCALES: [(u32, f64); 2] = [(1, 0.33), (2, 0.66)];

/// Ids of items the data once listed twice, and the id that stays: saved builds may hold either.
const REMOVED_DUPLICATES: [(&str, &str); 2] = [
    (
        "body_armor_satanic_noxious_hunter_s_reward",
        "body_armor_heroic_noxious_hunter_s_reward",
    ),
    (
        "polearm_satanic_thorn_of_noxus",
        "polearm_heroic_thorn_of_noxus",
    ),
];

/// Ids of affixes and crystals dropped for the game stat a kept row already rolls: saved builds may hold either.
const REMOVED_AFFIXES: [(&str, &str); 7] = [
    (
        "random_unholy_arcane_absorption",
        "random_unholy_magic_absorption",
    ),
    (
        "crystal_satanic_arcane_absorption",
        "crystal_satanic_magic_absorption",
    ),
    // Only Uncut Jewels still hold these: gear gets the rows of its base as a save is read.
    (
        "25_50_enhanced_defense_t1_armorer_s",
        "jewel_enhanced_defense_t1_armorer_s",
    ),
    (
        "25_50_enhanced_defense_t2_defender_s",
        "jewel_enhanced_defense_t2_defender_s",
    ),
    (
        "25_50_enhanced_defense_t3_bastion_s",
        "jewel_enhanced_defense_t3_bastion_s",
    ),
    (
        "25_50_enhanced_defense_t4_sentinel_s",
        "jewel_enhanced_defense_t4_sentinel_s",
    ),
    (
        "25_50_enhanced_defense_t5_guardian_s",
        "jewel_enhanced_defense_t5_guardian_s",
    ),
];

static GAME_DATA: LazyLock<GameData> = LazyLock::new(load);

pub fn is_gear_slot(slot: &str) -> bool {
    GEAR_SLOTS.contains(&slot)
}

pub fn is_charm_slot(slot: &str) -> bool {
    slot.starts_with("charm_")
}

/// Only common charms (Small/Large/Grand) take stars; unique charms never do.
pub fn can_star_forge(slot: &str, rarity: &str) -> bool {
    if is_charm_slot(slot) {
        return rarity == "common";
    }
    is_gear_slot(slot)
}

/// The item's stars, counted in those of an S base: lower grades gain more from each
/// (GetStatUpgrades multiplies its step by the base's tier, 0x143972a50).
pub fn effective_stars(slot: &str, base: &ItemBase, item: &EquippedItem) -> Option<f64> {
    let stars = item.stars.filter(|_| can_star_forge(slot, &base.rarity))?;
    let each = match base.grade.as_deref() {
        Some("D") => 2.0,
        Some("C") => 1.75,
        Some("B") => 1.5,
        Some("A") => 1.25,
        _ => 1.0,
    };
    Some(f64::from(stars.min(max_stars())) * each)
}

/// The base's Defense with the item's stars; Enhanced Defense multiplies the result.
pub fn starred_defense(slot: &str, base: &ItemBase, item: Option<&EquippedItem>) -> Option<Ranged> {
    let defense = base.defense_min.zip(base.defense_max)?;
    let stars = item.and_then(|item| effective_stars(slot, base, item));
    Some(apply_stars_to_ranged_value(defense, "defense", stars))
}

/// Inventory as the stat pipeline should see it: every equipped slot, plus a
/// second pass over the ring that Rakhul's Ritual Band mirrors. Entries are
/// `(slot, item, is_mirror)`; two bands mirror nothing.
pub fn inventory_entries(inventory: &Inventory) -> Vec<(&str, &EquippedItem, bool)> {
    let mut entries: Vec<(&str, &EquippedItem, bool)> = inventory
        .iter()
        .map(|(slot, item)| (slot.as_str(), item, false))
        .collect();
    for (band_slot, other_slot) in [("ring_1", "ring_2"), ("ring_2", "ring_1")] {
        let has_band = inventory
            .get(band_slot)
            .is_some_and(|item| item.base_id == MIRROR_RING_ID);
        let source = inventory
            .get(other_slot)
            .filter(|item| item.base_id != MIRROR_RING_ID);
        if let (true, Some(source)) = (has_band, source) {
            entries.push((band_slot, source, true));
        }
    }
    entries
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ForgeKind {
    SatanicCrystal,
}

pub fn forge_kind_for(rarity: &str) -> Option<ForgeKind> {
    if SATANIC_CRYSTAL_RARITIES.contains(&rarity) {
        Some(ForgeKind::SatanicCrystal)
    } else {
        None
    }
}

/// Gear and charms of any rarity take a crystal, runewords included (#244); potions never do (#214).
pub fn accepts_crystal(slot: &str, rarity: &str) -> bool {
    forge_kind_for(rarity).is_some() && (is_gear_slot(slot) || is_charm_slot(slot))
}

pub struct GameData {
    pub affixes: HashMap<String, Affix>,
    pub affix_procs: HashMap<String, AffixProc>,
    pub affix_tags: BTreeMap<String, AffixTag>,
    pub crystals: HashMap<String, Affix>,
    pub drops: HashMap<String, DropSource>,
    pub items: HashMap<String, ItemBase>,
    pub gems: HashMap<String, Gem>,
    pub runes: HashMap<String, Rune>,
    pub runewords: Vec<Runeword>,
    pub sets: HashMap<String, ItemSet>,
    pub augments: HashMap<String, AngelicAugment>,
    pub item_granted_skills: Vec<ItemGrantedSkill>,
    pub classes: HashMap<String, CharacterClass>,
    pub skills_by_class: HashMap<String, Vec<SkillSpec>>,
    pub game_config: GameConfig,
    pub subskill_tags: HashMap<String, HashMap<String, SubskillTagChange>>,
    pub tree_nodes: HashMap<String, TreeNodeInfo>,
    pub tree_warp_ids: HashSet<u32>,
    pub tree_jewelry_ids: HashSet<u32>,
}

fn index_by_id<T, F: Fn(&T) -> String>(list: Vec<T>, key: F) -> HashMap<String, T> {
    let mut out: HashMap<String, T> = HashMap::with_capacity(list.len());
    for t in list {
        out.insert(key(&t), t);
    }
    out
}

fn parse_value(json: &str, ctx: &str) -> serde_json::Value {
    serde_json::from_str(json).unwrap_or_else(|e| panic!("failed to parse {ctx}: {e}"))
}

fn from_value<T: serde::de::DeserializeOwned>(value: serde_json::Value, ctx: &str) -> T {
    serde_json::from_value(value).unwrap_or_else(|e| panic!("invalid {ctx} shape: {e}"))
}

fn load_json<T: serde::de::DeserializeOwned>(json: &str, ctx: &str) -> T {
    from_value(parse_value(json, ctx), ctx)
}

// Array files contribute their elements; scalar files contribute themselves.
fn concat_values(blobs: &[&str], ctx: &str) -> serde_json::Value {
    let mut all = Vec::new();
    for blob in blobs {
        match parse_value(blob, ctx) {
            serde_json::Value::Array(items) => all.extend(items),
            other => all.push(other),
        }
    }
    serde_json::Value::Array(all)
}

fn load_json_many<T: serde::de::DeserializeOwned>(blobs: &[&str], ctx: &str) -> Vec<T> {
    from_value(concat_values(blobs, ctx), ctx)
}

fn load() -> GameData {
    use includes::*;

    let affixes_vec: Vec<Affix> = load_json(AFFIXES_JSON, "affixes.json");
    let crystals_vec: Vec<Affix> = load_json(CRYSTALS_JSON, "crystals.json");
    let runewords_vec: Vec<Runeword> = load_json(RUNEWORDS_JSON, "runewords.json");
    let sets_vec: Vec<ItemSet> = load_json(SETS_JSON, "sets.json");
    let augments_vec: Vec<AngelicAugment> = load_json(AUGMENTS_JSON, "augments.json");
    let item_granted_vec: Vec<ItemGrantedSkill> =
        load_json(ITEM_GRANTED_SKILLS_JSON, "item-granted-skills.json");
    let game_config: GameConfig = load_json(GAME_CONFIG_JSON, "game-config.json");
    let affix_tags: BTreeMap<String, AffixTag> = load_json(AFFIX_TAGS_JSON, "affix-tags.json");
    let subskill_tags: HashMap<String, HashMap<String, SubskillTagChange>> =
        load_json(SUBSKILL_TAGS_JSON, "subskill-tags.json");
    let tree_nodes: HashMap<String, TreeNodeInfo> =
        load_json(INCARNATION_NODES_JSON, "incarnation-nodes.json");

    let mut tree_warp_ids: HashSet<u32> = HashSet::new();
    let mut tree_jewelry_ids: HashSet<u32> = HashSet::new();
    for (id_str, info) in tree_nodes.iter() {
        if let Ok(id) = id_str.parse::<u32>() {
            match info.kind.as_str() {
                "warp" => {
                    tree_warp_ids.insert(id);
                }
                "jewelry" => {
                    tree_jewelry_ids.insert(id);
                }
                _ => {}
            }
        }
    }

    let items_all: Vec<ItemBase> = load_json_many(ITEMS_JSON, "items/*.json");
    let gems_all: Vec<Gem> = load_json_many(GEMS_JSON, "gems/*.json");
    let runes_all: Vec<Rune> = load_json_many(RUNES_JSON, "runes/*.json");
    let classes_all: Vec<CharacterClass> = load_json_many(CLASSES_JSON, "classes/*.json");
    let skills_all: Vec<SkillSpec> = load_json_many(SKILLS_JSON, "skills/*.json");

    let mut skills_by_class: HashMap<String, Vec<SkillSpec>> = HashMap::new();
    for skill in skills_all {
        skills_by_class
            .entry(skill.class_id.clone())
            .or_default()
            .push(skill);
    }

    GameData {
        affixes: index_by_id(affixes_vec, |a| a.id.clone()),
        affix_procs: load_json(AFFIX_PROCS_JSON, "affix-procs.json"),
        affix_tags,
        crystals: index_by_id(crystals_vec, |a| a.id.clone()),
        drops: load_json(DROPS_JSON, "drops.json"),
        items: index_by_id(items_all, |i| i.id.clone()),
        gems: index_by_id(gems_all, |g| g.id.clone()),
        runes: index_by_id(runes_all, |r| r.id.clone()),
        runewords: runewords_vec,
        sets: index_by_id(sets_vec, |s| s.id.clone()),
        augments: index_by_id(augments_vec, |a| a.id.clone()),
        item_granted_skills: item_granted_vec,
        classes: index_by_id(classes_all, |c| c.id.clone()),
        skills_by_class,
        game_config,
        subskill_tags,
        tree_nodes,
        tree_warp_ids,
        tree_jewelry_ids,
    }
}

pub fn data() -> &'static GameData {
    &GAME_DATA
}

// ---------- lookup helpers ----------

fn kept_id<'a>(removed: &[(&str, &'a str)], id: &'a str) -> &'a str {
    removed
        .iter()
        .find(|(old, _)| *old == id)
        .map_or(id, |(_, kept)| kept)
}

pub fn get_affix(id: &str) -> Option<&'static Affix> {
    data().affixes.get(kept_id(&REMOVED_AFFIXES, id))
}

pub fn get_crystal_mod(id: &str) -> Option<&'static Affix> {
    data().crystals.get(kept_id(&REMOVED_AFFIXES, id))
}

/// The crystal as it rolls on `base`: the game rounds up its share on Small and Large common charms.
pub fn get_crystal_mod_on(base: &ItemBase, id: &str) -> Option<Cow<'static, Affix>> {
    let def = get_crystal_mod(id)?;
    let scale = CHARM_CRYSTAL_SCALES
        .iter()
        .find(|(height, _)| base.height == Some(*height))
        .filter(|_| is_charm_slot(&base.slot) && base.rarity == "common");
    let (Some(&(_, scale)), Some(min), Some(max)) = (scale, def.value_min, def.value_max) else {
        return Some(Cow::Borrowed(def));
    };
    let unit = level_unit(def.stat_key.as_deref());
    let scaled = |value: f64| (value / unit * scale).ceil() * unit;
    let (lo, hi) = (scaled(min), scaled(max));
    let range = if lo == hi {
        lo.to_string()
    } else {
        format!("[{lo}-{hi}]")
    };
    Some(Cow::Owned(Affix {
        value_min: Some(lo),
        value_max: Some(hi),
        description: def
            .description
            .replacen(&format!("[{min}-{max}]"), &range, 1),
        ..def.clone()
    }))
}

pub fn get_item(id: &str) -> Option<&'static ItemBase> {
    data().items.get(kept_id(&REMOVED_DUPLICATES, id))
}

/// The odds of an item, rune or gem.
pub fn get_drop_source(id: &str) -> Option<&'static DropSource> {
    data().drops.get(kept_id(&REMOVED_DUPLICATES, id))
}

pub fn get_gem(id: &str) -> Option<&'static Gem> {
    data().gems.get(id)
}

pub fn get_rune(id: &str) -> Option<&'static Rune> {
    data().runes.get(id)
}

pub fn get_set(id: &str) -> Option<&'static ItemSet> {
    data().sets.get(id)
}

pub fn get_augment(id: &str) -> Option<&'static AngelicAugment> {
    data().augments.get(id)
}

pub fn get_class(id: &str) -> Option<&'static CharacterClass> {
    data().classes.get(id)
}

pub fn skill_name_by_id(skill_id: &str) -> Option<&'static str> {
    data()
        .skills_by_class
        .values()
        .flatten()
        .find(|s| s.id == skill_id)
        .map(|s| s.name.as_str())
}

pub fn get_skills_by_class(class_id: &str) -> &'static [SkillSpec] {
    data()
        .skills_by_class
        .get(class_id)
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}

pub fn item_granted_skills() -> &'static [ItemGrantedSkill] {
    &data().item_granted_skills
}

pub fn game_config() -> &'static GameConfig {
    &data().game_config
}

pub fn affix_tags() -> &'static BTreeMap<String, AffixTag> {
    &data().affix_tags
}

pub fn subskill_tag_changes(skill_id: &str) -> Option<&'static HashMap<String, SubskillTagChange>> {
    data().subskill_tags.get(skill_id)
}

pub fn runewords() -> &'static [Runeword] {
    &data().runewords
}

pub fn get_difficulty(id: Option<&str>) -> Option<&'static DifficultyDef> {
    let id = id?;
    game_config().difficulties.iter().find(|d| d.id == id)
}

pub fn tree_nodes() -> &'static HashMap<String, TreeNodeInfo> {
    &data().tree_nodes
}

pub fn tree_warp_ids() -> &'static HashSet<u32> {
    &data().tree_warp_ids
}

pub fn tree_jewelry_ids() -> &'static HashSet<u32> {
    &data().tree_jewelry_ids
}

pub fn get_tree_node(id: u32) -> Option<&'static TreeNodeInfo> {
    data().tree_nodes.get(&id.to_string())
}

pub enum Socketable<'a> {
    Gem(&'a Gem),
    Rune(&'a Rune),
}

impl<'a> Socketable<'a> {
    pub fn stats(&self) -> &'a StatMap {
        match self {
            Self::Gem(gem) => &gem.stats,
            Self::Rune(rune) => &rune.stats,
        }
    }
}

pub fn get_socketable_by_id(id: &str) -> Option<Socketable<'static>> {
    if let Some(g) = get_gem(id) {
        return Some(Socketable::Gem(g));
    }
    if let Some(r) = get_rune(id) {
        return Some(Socketable::Rune(r));
    }
    None
}

/// Whether the runeword can form on this base, including its one- or two-handed variant.
pub fn runeword_fits_base(rw: &Runeword, base: &ItemBase) -> bool {
    rw.allowed_base_types.iter().any(|t| t == &base.base_type)
        && rw
            .two_handed
            .is_none_or(|two_handed| two_handed == (base.two_handed == Some(true)))
}

/// Returns the runeword that exactly matches every socket in order, or None.
pub fn detect_runeword(base: &ItemBase, socketed: &[Option<&str>]) -> Option<&'static Runeword> {
    if base.rarity != "common" {
        return None;
    }
    if socketed.iter().any(|s| s.is_none()) {
        return None;
    }
    for rw in data().runewords.iter() {
        if rw.runes.len() != socketed.len() {
            continue;
        }
        if !runeword_fits_base(rw, base) {
            continue;
        }
        let mut all_match = true;
        for (i, rune) in rw.runes.iter().enumerate() {
            if Some(rune.as_str()) != socketed[i] {
                all_match = false;
                break;
            }
        }
        if all_match {
            return Some(rw);
        }
    }
    None
}

/// What the item adds for the gem `id` in socket `index`. The game counts it in every socket of the
/// two Gem King's items; items with one socket of their own give it to the first such gem only.
pub fn socket_effect<'a>(
    base: &'a ItemBase,
    item: &EquippedItem,
    index: usize,
    id: &str,
) -> Option<&'a SocketEffect> {
    let effects = base.socket_transforms.as_ref()?;
    let mut earlier = item.socketed.iter().take(index).flatten();
    let is_taken = base.max_sockets == Some(1) && earlier.any(|id| effects.contains_key(id));
    effects.get(id).filter(|_| !is_taken)
}

fn socket_effects<'a>(
    base: &'a ItemBase,
    item: &'a EquippedItem,
) -> impl Iterator<Item = &'a SocketEffect> {
    let sockets = item.socketed.iter().enumerate();
    sockets.filter_map(|(index, id)| socket_effect(base, item, index, id.as_deref()?))
}

/// Skill bonuses granted by the item base plus the runeword completed in its sockets.
pub fn skill_bonus_entries<'a>(
    base: &'a ItemBase,
    item: &'a EquippedItem,
) -> impl Iterator<Item = (&'a String, &'a super::types::RangedValue)> {
    starred_skill_bonuses(base, item, None).map(|(name, value, _)| (name, value))
}

/// The same bonuses with the stars that raise each: the game adds the runeword after its stars.
pub fn starred_skill_bonuses<'a>(
    base: &'a ItemBase,
    item: &'a EquippedItem,
    stars: Option<f64>,
) -> impl Iterator<Item = (&'a String, &'a super::types::RangedValue, Option<f64>)> {
    let socketed: Vec<Option<&str>> = item.socketed.iter().map(|s| s.as_deref()).collect();
    let runeword = detect_runeword(base, &socketed).and_then(|rw| rw.skill_bonuses.as_ref());
    let own = base.skill_bonuses.iter().flatten();
    own.map(move |(name, value)| (name, value, stars)).chain(
        runeword
            .into_iter()
            .flatten()
            .map(|(name, value)| (name, value, None)),
    )
}

/// Skill bonuses the item adds for its gems; the game adds them after its stars, which skip them.
pub fn socket_skill_bonuses<'a>(
    base: &'a ItemBase,
    item: &'a EquippedItem,
) -> impl Iterator<Item = (&'a String, &'a super::types::RangedValue)> {
    socket_effects(base, item).flat_map(|effect| &effect.skill_bonuses)
}

/// Procs of the item base plus those it adds for its gems.
pub fn proc_entries<'a>(
    base: &'a ItemBase,
    item: &'a EquippedItem,
) -> impl Iterator<Item = &'a ItemProcSpec> {
    let own = base.procs.iter().flatten();
    own.chain(socket_effects(base, item).flat_map(|effect| &effect.procs))
}

/// Everything a worn item casts: `proc_entries` and the skills its affixes rolled.
pub fn worn_procs<'a>(
    base: &'a ItemBase,
    item: &'a EquippedItem,
) -> impl Iterator<Item = Cow<'a, ItemProcSpec>> {
    let stars = effective_stars(&base.slot, base, item);
    let affixes = item.affixes.iter();
    let rolled = affixes.filter_map(move |worn| affix_skills::cast(worn, stars));
    proc_entries(base, item)
        .map(Cow::Borrowed)
        .chain(rolled.map(Cow::Owned))
}

/// Skills an item's procs cast. Display metadata, except for conditional buffs.
pub fn proc_skill_grants(base: &ItemBase) -> impl Iterator<Item = &super::types::ItemSkillGrant> {
    base.procs
        .iter()
        .flatten()
        .filter_map(|proc| proc.granted_skill.as_ref())
}

pub fn get_item_granted_skill_by_name(name: &str) -> Option<&'static ItemGrantedSkill> {
    let needle = name.trim().to_lowercase();
    data()
        .item_granted_skills
        .iter()
        .find(|s| s.name.trim().to_lowercase() == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_item_is_listed_twice_under_one_name_and_rarity() {
        let mut seen = HashSet::new();
        for item in data().items.values() {
            assert!(
                seen.insert((&item.name, &item.rarity)),
                "{} ({}) is listed twice",
                item.name,
                item.rarity
            );
        }
    }

    #[test]
    fn builds_holding_a_removed_duplicate_keep_their_item() {
        for (removed, kept) in REMOVED_DUPLICATES {
            assert_eq!(get_item(removed).map(|base| base.id.as_str()), Some(kept));
        }
    }

    #[test]
    fn builds_holding_a_removed_affix_keep_its_stat() {
        for (removed, kept) in REMOVED_AFFIXES {
            let found = get_affix(removed).or_else(|| get_crystal_mod(removed));
            assert_eq!(found.map(|affix| affix.id.as_str()), Some(kept));
        }
    }

    #[test]
    fn uncut_jewels_of_old_saves_keep_their_enhanced_defense() {
        let row = get_affix("25_50_enhanced_defense_t5_guardian_s").unwrap();
        assert_eq!(row.id, "jewel_enhanced_defense_t5_guardian_s");
    }

    #[test]
    fn every_runeword_rune_exists() {
        for runeword in runewords() {
            for rune in &runeword.runes {
                assert!(
                    get_rune(rune).is_some(),
                    "{} uses unknown rune {rune}",
                    runeword.id
                );
            }
        }
    }

    #[test]
    fn completed_runeword_adds_its_granted_skill_to_the_item() {
        let base = get_item("armors_normal_steel_armor").unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            socketed: vec![Some("rune_io".into()), Some("rune_pul".into())],
            ..Default::default()
        };
        let entries: Vec<_> = skill_bonus_entries(base, &item).collect();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "Angel\u{2019}s Vibrance Aura");
        assert_eq!(entries[0].1.as_ranged(), (2., 6.));
        let granted = get_item_granted_skill_by_name(entries[0].0).unwrap();
        assert!(granted.aura && granted.passive_stats.is_some());

        let plain = EquippedItem {
            base_id: base.id.clone(),
            ..Default::default()
        };
        assert_eq!(skill_bonus_entries(base, &plain).count(), 0);
    }

    #[test]
    fn procs_casting_a_blessing_grant_it_to_config() {
        for item in data().items.values() {
            for proc in item.procs.iter().flatten() {
                let Some((name, _)) = proc
                    .description
                    .as_deref()
                    .and_then(|text| text.strip_prefix("cast "))
                    .and_then(|text| text.split_once(" Level"))
                else {
                    continue;
                };
                let is_blessing = get_item_granted_skill_by_name(name)
                    .is_some_and(|skill| skill.condition.is_some());
                let is_granted = proc
                    .granted_skill
                    .as_ref()
                    .is_some_and(|grant| grant.name.eq_ignore_ascii_case(name));
                assert!(
                    !is_blessing || is_granted,
                    "{}'s {name} proc has no grantedSkill",
                    item.name
                );
            }
        }
    }

    #[test]
    fn grimwalkers_matches_the_game() {
        let rw = data()
            .runewords
            .iter()
            .find(|rw| rw.id == "rw_grimwalkers")
            .unwrap();
        let stat = |key: &str| rw.stats.get(key).map(|v| v.as_ranged());
        assert_eq!(stat("enhanced_defense"), Some((320., 400.)));
        assert_eq!(stat("all_attributes"), Some((30., 40.)));
        assert_eq!(stat("magic_skill_damage"), Some((30., 40.)));
        assert_eq!(stat("movement_speed"), Some((40., 40.)));
        // Flo's +2% Maximum All Resists and Nju's 3% on top of the word's own [10-15]%.
        assert_eq!(stat("max_all_resistances"), Some((2., 2.)));
        assert_eq!(stat("ignore_all_res"), Some((13., 18.)));
        assert_eq!(stat("reduced_movement_diminish"), Some((40., 80.)));
        assert_eq!(stat("defense"), None);
        assert_eq!(stat("all_resistances"), None);
        // Its own name, so a Demon Slayer's Demon's Presence gains no ranks from the proc.
        let ranks = rw.skill_bonuses.as_ref().unwrap()["Demon's Presence (Grimwalkers)"];
        assert_eq!(ranks.as_ranged(), (15., 20.));
        let proc = get_item_granted_skill_by_name("Demon's Presence (Grimwalkers)").unwrap();
        assert!(proc.condition.is_some() && proc.passive_stats.is_some());
    }

    #[test]
    fn gems_give_the_stats_the_game_gives() {
        for (id, stats) in [
            ("gem_chipped_skull", &[("life_steal", 2.)][..]),
            ("gem_flawed_skull", &[("life_steal", 4.)]),
            ("gem_skull", &[("life_steal", 6.)]),
            (
                "gem_flawless_skull",
                &[("life_steal", 8.), ("life_replenish_pct", 4.)],
            ),
            (
                "gem_perfect_skull",
                &[("life_steal", 10.), ("life_replenish_pct", 8.)],
            ),
            (
                "gem_pristine_skull",
                &[("life_steal", 12.), ("life_replenish_pct", 12.)],
            ),
            (
                "gem_tramal_jewel",
                &[("all_resistances", 2.), ("damage_mitigation", 2.)],
            ),
            ("gem_clean_cut_jewel", &[("defense_ignored", 8.)]),
            ("gem_agathetheum_jewel", &[("damage_return_more", 10.)]),
            ("gem_pearlescento_jewel", &[("defense", 40.)]),
        ] {
            let expected: HashMap<_, _> = stats.iter().map(|&(k, v)| (k.to_owned(), v)).collect();
            assert_eq!(get_gem(id).unwrap().stats, expected, "{id}");
        }
    }

    #[test]
    fn items_follow_the_newest_season_11_notes() {
        for (id, key, range) in [
            (
                "belt_heroic_set_s_lightning_sash",
                "extra_lightning_dmg_stasis",
                (20., 20.),
            ),
            ("relic_relic_light_katana", "defense_ignored", (2., 30.)),
            (
                "relic_relic_light_katana",
                "increased_attack_speed",
                (2., 20.),
            ),
        ] {
            let implicit = get_item(id).unwrap().implicit.as_ref().unwrap();
            let roll = implicit.get(key).map(|v| v.as_ranged());
            assert_eq!(roll, Some(range), "{id} {key}");
        }
    }

    #[test]
    fn increased_damage_returned_is_a_stat_of_its_own_on_every_item_that_has_it() {
        for (id, range) in [
            ("amulet_satanic_earth_goliath_s_protection", (20., 20.)),
            ("belt_satanic_knight_s_girdle", (30., 45.)),
            ("body_armor_heroic_dragon_knight_s_vanguard", (40., 65.)),
            (
                "body_armor_heroic_isarius_ironthorn_breastplate",
                (40., 50.),
            ),
            ("boots_satanic_spiked_greaves", (25., 25.)),
            ("charm_satanic_hardened_steel_defender", (25., 25.)),
            ("helmet_heroic_eternal_death", (45., 60.)),
            ("helmet_satanic_sheep_king_s_crown", (15., 80.)),
            ("ring_satanic_dragonsteel_ring", (30., 45.)),
            ("shield_angelic_st_tomi_s_vibrant_aura", (40., 40.)),
            ("shield_heroic_the_event_horizon", (35., 50.)),
            ("shield_heroic_tombstone", (22., 30.)),
            ("shield_satanic_den_glider_in", (25., 25.)),
            ("shield_satanic_lancer_s_wall", (18., 25.)),
            ("shield_satanic_rusted_spiked_shield", (30., 30.)),
        ] {
            let implicit = get_item(id).unwrap().implicit.as_ref().unwrap();
            let increased = implicit.get("damage_return_more").map(|v| v.as_ranged());
            assert_eq!(increased, Some(range), "{id}");
        }
        for item in data().items.values() {
            let mut texts = item.unique_effects.iter().flatten();
            assert!(!texts.any(|t| t.contains("Damage Returned")), "{}", item.id);
        }
        let colossus = runewords().iter().find(|r| r.id == "rw_colossus").unwrap();
        let roll = |key: &str| colossus.stats.get(key).map(|v| v.as_ranged());
        assert_eq!(roll("damage_return"), Some((100., 150.)));
        assert_eq!(roll("damage_return_more"), Some((55., 80.)));
    }

    #[test]
    fn angels_vibrance_raises_replenish_by_percent() {
        let aura = get_item_granted_skill_by_name("Angel\u{2019}s Vibrance Aura").unwrap();
        let spec = aura.passive_stats.as_ref().unwrap();
        for stats in [spec.base.as_ref().unwrap(), spec.per_rank.as_ref().unwrap()] {
            assert!(stats.contains_key("life_replenish_increased"));
            assert!(stats.contains_key("mana_replenish_increased"));
            assert!(!stats.contains_key("life_replenish") && !stats.contains_key("mana_replenish"));
        }
    }

    #[test]
    fn known_gear_slots() {
        for slot in [
            "weapon", "offhand", "helmet", "armor", "gloves", "boots", "belt", "amulet", "ring_1",
            "ring_2",
        ] {
            assert!(is_gear_slot(slot), "{slot} should be a gear slot");
        }
    }

    #[test]
    fn non_gear_slots() {
        assert!(!is_gear_slot("relic"));
        assert!(!is_gear_slot("augment"));
        assert!(!is_gear_slot(""));
        assert!(!is_gear_slot("ring_3"));
        assert!(!is_gear_slot("WEAPON")); // case-sensitive
    }

    #[test]
    fn forge_kind_classification() {
        assert_eq!(forge_kind_for("satanic"), Some(ForgeKind::SatanicCrystal));
        assert_eq!(forge_kind_for("heroic"), Some(ForgeKind::SatanicCrystal));
        assert_eq!(forge_kind_for("angelic"), Some(ForgeKind::SatanicCrystal));
        assert_eq!(forge_kind_for("unholy"), Some(ForgeKind::SatanicCrystal));
        assert_eq!(forge_kind_for("relic"), None);
        assert_eq!(forge_kind_for("common"), Some(ForgeKind::SatanicCrystal));
        assert_eq!(forge_kind_for("rare"), None);
        assert_eq!(forge_kind_for(""), None);
    }

    // LoadRandomSatanicStat rounds up 0.33 / 0.66 of the roll on Small / Large common charms only.
    #[test]
    fn crystals_shrink_on_small_and_large_common_charms_only() {
        let rolled = |base: &ItemBase, id: &str| {
            let m = get_crystal_mod_on(base, id).unwrap();
            (
                m.value_min.unwrap(),
                m.value_max.unwrap(),
                m.description.clone(),
            )
        };
        let on = |base_id: &str, id: &str| rolled(get_item(base_id).unwrap(), id);
        let strength = "crystal_satanic_to_strength";
        let full = (20., 40., "+[20-40] to Strength".to_owned());
        assert_eq!(
            on("charms_normal_small_charm", strength),
            (7., 14., "+[7-14] to Strength".into())
        );
        assert_eq!(
            on("charms_normal_large_charm", strength),
            (14., 27., "+[14-27] to Strength".into())
        );
        assert_eq!(on("charms_normal_grand_charm", strength), full);
        assert_eq!(on("charm_heroic_gladiator_s_dice", strength), full);
        let ring = ItemBase {
            slot: "ring_1".into(),
            rarity: "common".into(),
            height: Some(1),
            ..Default::default()
        };
        assert_eq!(rolled(&ring, strength), full);

        let life = "crystal_satanic_life_based_on_level";
        assert_eq!(
            on("charms_normal_small_charm", life),
            (200., 300., "+[200-300] to Life (Based on Level)".into())
        );
        assert_eq!(
            on("charms_normal_large_charm", life),
            (300., 600., "+[300-600] to Life (Based on Level)".into())
        );
        let skills = on(
            "charms_normal_small_charm",
            "crystal_satanic_physical_skills",
        );
        assert_eq!(skills, (1., 1., "+1 to Physical Skills".into()));

        for charm in ["charms_normal_small_charm", "charms_normal_large_charm"] {
            let base = get_item(charm).unwrap();
            for def in data().crystals.values() {
                let m = get_crystal_mod_on(base, &def.id).unwrap();
                if (m.value_min, m.value_max) != (def.value_min, def.value_max) {
                    assert_ne!(m.description, def.description, "{charm}: {}", def.id);
                }
            }
        }
    }

    // Accessing data() forces every JSON file to deserialise, so a schema mismatch
    // panics here with a precise file/error instead of surfacing later.

    #[test]
    fn game_data_loads_without_panic() {
        let d = data();
        // Sanity: at least one affix/item/class/runeword must exist.
        assert!(!d.affixes.is_empty(), "affixes empty");
        assert!(!d.items.is_empty(), "items empty");
        assert!(!d.classes.is_empty(), "classes empty");
        assert!(!d.runewords.is_empty(), "runewords empty");
        assert!(!d.sets.is_empty(), "sets empty");
        assert!(!d.augments.is_empty(), "augments empty");
        assert!(!d.gems.is_empty(), "gems empty");
        assert!(!d.runes.is_empty(), "runes empty");
        assert!(!d.crystals.is_empty(), "crystals empty");
    }

    #[test]
    fn game_config_has_attributes_and_stats() {
        let cfg = game_config();
        assert!(!cfg.attributes.is_empty(), "game config has no attributes");
        assert!(!cfg.stats.is_empty(), "game config has no stats");
        // Six baseline attributes.
        let attr_keys: Vec<&str> = cfg.attributes.iter().map(|a| a.key.as_str()).collect();
        for must_have in [
            "strength",
            "dexterity",
            "intelligence",
            "energy",
            "vitality",
            "armor",
        ] {
            assert!(
                attr_keys.contains(&must_have),
                "missing attribute key: {must_have}"
            );
        }
    }

    #[test]
    fn class_lookup_resolves_known_id() {
        // Sampled directly from `src/data/classes/amazon.json`.
        let amazon = get_class("amazon").expect("amazon class missing");
        assert_eq!(amazon.id, "amazon");
        assert_eq!(amazon.name, "Amazon");
    }

    #[test]
    fn item_lookup_resolves_arbitrary_id() {
        // Take the first item from the loaded list and look it up by its own id.
        // Avoids hardcoding an id that could be renamed in data.
        let any_item_id = data().items.keys().next().expect("no items loaded").clone();
        let resolved = get_item(&any_item_id).expect("item not resolvable after listing");
        assert_eq!(resolved.id, any_item_id);
    }

    #[test]
    fn unknown_id_returns_none() {
        assert!(get_affix("definitely_not_an_affix").is_none());
        assert!(get_item("definitely_not_an_item").is_none());
        assert!(get_class("definitely_not_a_class").is_none());
    }

    #[test]
    fn etherwalk_matches_the_game() {
        let rw = data()
            .runewords
            .iter()
            .find(|rw| rw.id == "rw_etherwalk")
            .unwrap();
        let stat = |key: &str| rw.stats.get(key).map(|v| v.as_ranged());
        assert_eq!(stat("enhanced_defense"), Some((220., 300.)));
        assert_eq!(stat("all_skills"), Some((1., 2.)));
        assert_eq!(stat("movement_speed"), Some((20., 30.)));
        assert_eq!(stat("ignore_all_res"), Some((3., 10.)));
        // Uth adds 5% recouped as mana, and the boots' own defense is not a runeword stat.
        assert_eq!(stat("damage_recouped_as_mana"), Some((5., 5.)));
        assert_eq!(stat("defense"), None);
        let proc = &rw.procs.as_ref().unwrap()[0];
        assert_eq!(
            proc.description.as_deref(),
            Some("cast Mana Devour Level [12-22]")
        );
    }

    #[test]
    fn stats_of_items_and_runewords_match_the_game() {
        let runeword = |id: &str| data().runewords.iter().find(|rw| rw.id == id);
        let mut wrong = Vec::new();
        for (id, key, value) in [
            // Both hands raise the skills of the class that one hand does.
            ("rw_disaster_2h", "all_skills_redneck", (5., 8.)),
            ("rw_hydrangea_2h", "all_skills_amazon", (5., 6.)),
            // Extra damage of one type to enemies with the ailment of that type.
            (
                "boots_heroic_brutal_roamers",
                "extra_physical_dmg_to_bleeding",
                (15., 25.),
            ),
            (
                "gloves_heroic_death_knights_gauntlets",
                "extra_physical_dmg_to_bleeding",
                (10., 10.),
            ),
            (
                "belt_heroic_gladiator_king_s_belt",
                "extra_physical_dmg_to_bleeding",
                (40., 50.),
            ),
            (
                "gloves_heroic_rimskin_assassins",
                "extra_physical_dmg_to_bleeding",
                (30., 50.),
            ),
            (
                "boots_heroic_astral_roamers",
                "extra_arcane_dmg_to_shadowburn",
                (15., 25.),
            ),
            (
                "boots_heroic_chilling_roamers",
                "extra_cold_dmg_to_frostbitten",
                (15., 25.),
            ),
        ] {
            let stats = runeword(id).map(|rw| rw.stats.iter()).or_else(|| {
                let item = get_item(id)?;
                Some(item.implicit.as_ref()?.iter())
            });
            let found = stats
                .unwrap()
                .find(|(stat, _)| *stat == key)
                .map(|(_, value)| value.as_ranged());
            if found != Some(value) {
                wrong.push(format!("{id} {key} {found:?}"));
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn weapon_runewords_roll_their_two_handed_stats_on_two_handed_bases() {
        let runes = ["rune_um", "rune_gul", "rune_qi", "rune_vex", "rune_old"].map(Some);
        let all_skills = |two_handed: bool| {
            let sword = data()
                .items
                .values()
                .filter(|b| b.rarity == "common" && b.base_type == "Sword")
                .find(|b| (b.two_handed == Some(true)) == two_handed)
                .unwrap();
            detect_runeword(sword, &runes).unwrap().stats["all_skills"].as_ranged()
        };
        assert_eq!(all_skills(false), (2., 2.));
        assert_eq!(all_skills(true), (4., 4.));
    }

    #[test]
    fn detect_runeword_rejects_non_common_or_partial_sockets() {
        // First item we can find — base used purely to exercise the early bails.
        let any_item = data()
            .items
            .values()
            .next()
            .expect("no items loaded")
            .clone();
        // Empty/partial socket list shouldn't match any runeword.
        assert!(detect_runeword(&any_item, &[None]).is_none());
        assert!(detect_runeword(&any_item, &[None, None]).is_none());
    }

    #[test]
    fn item_granted_skill_by_name_is_case_insensitive() {
        // Iterate registered names — case folding must round-trip.
        if let Some(s) = data().item_granted_skills.first() {
            let up = s.name.to_uppercase();
            let down = s.name.to_lowercase();
            let padded = format!("  {}  ", s.name);
            assert!(
                get_item_granted_skill_by_name(&up).is_some(),
                "uppercase lookup failed for '{}'",
                s.name
            );
            assert!(
                get_item_granted_skill_by_name(&down).is_some(),
                "lowercase lookup failed for '{}'",
                s.name
            );
            assert!(
                get_item_granted_skill_by_name(&padded).is_some(),
                "padded lookup failed for '{}'",
                s.name
            );
        }
        assert!(get_item_granted_skill_by_name("nonexistent skill xyz").is_none());
    }

    #[test]
    fn augment_procs_carry_a_chance_and_their_damage() {
        use crate::calc::types::AugmentCalc;
        let procs: Vec<_> = data()
            .augments
            .values()
            .filter(|aug| aug.calc == AugmentCalc::Proc)
            .collect();
        assert_eq!(procs.len(), 32);
        for aug in procs {
            let tier = aug.tier(1).expect(&aug.id);
            assert!(
                tier.proc_chance.is_some_and(|c| c > 0.) || aug.period.is_some(),
                "{} chance",
                aug.id
            );
            assert!(
                tier.stats.keys().any(|k| k == "enhanced_damage"
                    || k == "incoming_damage_as_lightning_pct"
                    || k == "recast_damage_increase"
                    || (k.starts_with("flat_") && k.ends_with("_skill_damage"))),
                "{} damage",
                aug.id
            );
        }
        // Hero_Siege.exe: start + per level × L.
        let staticshot = get_augment("staticshot").unwrap();
        assert_eq!(
            staticshot.tier(7).unwrap().stats["flat_lightning_skill_damage"],
            6500.
        );
        assert_eq!(
            get_augment("gut_rippers_spikeball").unwrap().trigger,
            "on_attack"
        );
    }

    #[test]
    fn potion_buffs_match_game_values_and_need_their_toggle() {
        let at_rank = |name: &str, key: &str, rank: f64| {
            let skill = get_item_granted_skill_by_name(name).expect(name);
            assert!(skill.condition.is_some(), "{name} applies without a toggle");
            let passive = skill.passive_stats.as_ref().expect(name);
            let get = |map: &Option<crate::calc::types::StatMap>| {
                map.as_ref().and_then(|m| m.get(key).copied()).unwrap_or(0.)
            };
            get(&passive.base) + get(&passive.per_rank) * rank
        };
        for key in ["attack_damage", "magic_skill_damage"] {
            assert_eq!(at_rank("Berserker's Rage", key, 1.), 27.);
            assert_eq!(at_rank("Berserker's Rage", key, 5.), 39.);
        }
        assert_eq!(at_rank("Berserker's Rage", "damage", 5.), 0.);
        assert_eq!(at_rank("Berserker's Rage", "life_steal", 5.), 0.);
        assert_eq!(at_rank("Drunken Infused Wisdom", "all_skills", 1.), 1.);
        assert_eq!(at_rank("Drunken Infused Wisdom", "all_skills", 5.), 5.);
        assert_eq!(at_rank("Caffeinated", "movement_speed", 1.), 60.);
    }

    #[test]
    fn can_star_forge_covers_gear_and_charms_only() {
        assert!(super::can_star_forge("weapon", "heroic"));
        assert!(super::can_star_forge("charm_1", "common"));
        assert!(!super::can_star_forge("charm_1", "heroic"));
        assert!(!super::can_star_forge("charm_30", "satanic"));
        assert!(!super::can_star_forge("relic", "common"));
        assert!(super::is_charm_slot("charm_1"));
        assert!(!super::is_charm_slot("weapon"));
    }

    #[test]
    fn stars_beyond_the_game_cap_are_clamped() {
        let base = ItemBase {
            rarity: "common".into(),
            grade: Some("D".into()),
            ..Default::default()
        };
        let item = EquippedItem {
            stars: Some(99),
            ..Default::default()
        };
        assert_eq!(super::effective_stars("boots", &base, &item), Some(10.));
        assert_eq!(super::effective_stars("relic_1", &base, &item), None);
    }

    #[test]
    fn stars_raise_the_defense_only_where_the_item_takes_stars() {
        let armor = super::get_item("armors_normal_steel_armor").unwrap();
        let weapon = super::get_item("base_mace_flail").unwrap();
        let item = EquippedItem {
            stars: Some(5),
            ..Default::default()
        };
        for (slot, base, item, defense) in [
            ("armor", armor, Some(&item), Some((29., 64.))),
            ("armor", armor, None, Some((22., 48.))),
            ("relic_1", armor, Some(&item), Some((22., 48.))),
            ("weapon", weapon, Some(&item), None),
        ] {
            assert_eq!(super::starred_defense(slot, base, item), defense, "{slot}");
        }
    }

    #[test]
    fn every_item_that_takes_stars_has_a_grade() {
        let mut missing: Vec<_> = data()
            .items
            .values()
            .filter(|base| super::can_star_forge(&base.slot, &base.rarity) && base.grade.is_none())
            .map(|base| base.name.as_str())
            .collect();
        missing.sort_unstable();
        // Neither is in the game's item table.
        assert_eq!(missing, ["Short Spear", "Tribal Spear"]);
    }
}
