//! What to look for next: single changes to the worn gear, each measured alone.
use super::*;
use hsplanner_engine::calc::affix_skills::{accepts_skill, chance_range};

/// Finds kept for each slot and kind of change.
const PER_KIND: usize = 3;

#[derive(Debug, Clone, Default)]
pub struct Finds {
    pub base_dps: f64,
    /// The slot with the best find first.
    pub slots: Vec<SlotFinds>,
}

#[derive(Debug, Clone)]
pub struct SlotFinds {
    pub slot: &'static str,
    pub worn: EquippedItem,
    /// Best first.
    pub finds: Vec<Find>,
}

/// The worn item with one change, and the ranked DPS of the build that wears it.
#[derive(Debug, Clone)]
pub struct Find {
    pub item: EquippedItem,
    pub dps: f64,
}

/// One find, once for every place on the item it could go.
type Places = Vec<EquippedItem>;

/// The gems, runes, runewords, crystals and affixes that raise the ranked DPS most when they are
/// the only change. `options` leaves kinds out; other items, augments and stars never count.
pub fn finds(
    snapshot: &BuildSnapshot,
    options: SuggestOptions,
    cancellation: &Cancellation,
    progress: impl Fn(u32, u32) + Sync,
) -> Result<Finds, String> {
    let search = Search {
        start: snapshot,
        options,
        cancellation,
        evaluations: AtomicU32::new(0),
    };
    suggest_pool().install(|| search.finds(&progress))
}

fn changed(
    item: &EquippedItem,
    change: impl FnOnce(&mut EquippedItem) -> Result<(), String>,
) -> Option<EquippedItem> {
    let mut item = item.clone();
    change(&mut item).ok()?;
    Some(item)
}

/// The shortlisted gems and runes, without weaker versions of the same stats.
fn socketables(scores: &Scores) -> impl Iterator<Item = &str> {
    let mut seen = HashSet::new();
    let stat_keys = |id: &str| {
        let gem = data::get_gem(id).map(|gem| &gem.stats);
        let stats = gem.or_else(|| data::get_rune(id).map(|rune| &rune.stats));
        let mut keys: Vec<&String> = stats.into_iter().flat_map(|stats| stats.keys()).collect();
        keys.sort();
        keys
    };
    scores
        .socketables
        .iter()
        .map(|(id, _)| id.as_str())
        .filter(move |id| seen.insert(stat_keys(id)))
        .take(SHORTLIST)
}

/// The gem in each socket of the item, or in the next one the item can open.
fn with_socketable(item: &EquippedItem, id: &str) -> Places {
    let open = item.socket_count;
    let next = (open + 1).min(gear::max_sockets(item));
    let sockets = 0..open.max(next) as usize;
    let filled = sockets.filter_map(|index| {
        changed(item, |item| {
            if index == open as usize {
                gear::set_socket_count(item, open + 1);
            }
            gear::set_socket(item, index, Some(id))
        })
    });
    filled.collect()
}

/// The crystal at its top roll. One that adds a socket counts with all the item's own sockets open.
fn with_crystal(item: &EquippedItem, id: &str, scores: &Scores) -> Option<EquippedItem> {
    let mut item = item.clone();
    if id == ADD_SOCKET {
        let max = gear::max_sockets(&item);
        gear::set_socket_count(&mut item, max);
    }
    forged(&item, id, scores)
}

/// The strongest tier of every affix a common base rolls. A runeword needs a plain base.
fn common_affixes(item: &EquippedItem, base: &ItemBase) -> Vec<&'static Affix> {
    if base.rarity != "common" || runeword_of(item).is_some() {
        return Vec::new();
    }
    let mut strongest: HashMap<&str, &'static Affix> = HashMap::new();
    let rolled = data::data()
        .affixes
        .values()
        .filter(|affix| affix.stat_key.is_some() && gear::affix_allowed(base, affix, false))
        // A cast counts only once it is switched on.
        .filter(|affix| chance_range(affix).is_none());
    // Qualities can roll the same: Quantum then brings the most affixes.
    let strength = |affix: &'static Affix| (affix.value_max, affix.name == "Quantum", &affix.id);
    for affix in rolled {
        let best = strongest.entry(&affix.group_id).or_insert(affix);
        if strength(affix) > strength(best) {
            *best = affix;
        }
    }
    strongest.into_values().collect()
}

/// `id` in the item's free affix slot or, on a full item, in place of each affix it has.
fn with_affix(item: &EquippedItem, id: &str) -> Places {
    let worn = |affix: &EquippedAffix| affix.affix_id == id;
    if item.affixes.iter().any(worn) {
        return Vec::new();
    }
    if let Some(added) = changed(item, |item| gear::add_affix(item, id)) {
        return vec![added];
    }
    let replaced = (0..item.affixes.len()).filter_map(|index| {
        changed(item, |item| {
            item.affixes.remove(index);
            gear::add_affix(item, id)
        })
    });
    replaced.collect()
}

/// A stronger tier replaces the weaker roll of the same affix. Ranks go to the main skill.
fn with_common_affix(item: &EquippedItem, affix: &Affix, main_skill: Option<&str>) -> Places {
    let skill_id = main_skill.filter(|id| accepts_skill(affix, id));
    let is_same =
        |worn: &EquippedAffix| worn.affix_id == affix.id && worn.skill_id.as_deref() == skill_id;
    let weaker = item.affixes.iter().position(|worn| {
        data::get_affix(&worn.affix_id).is_some_and(|worn| worn.group_id == affix.group_id)
    });
    match weaker {
        Some(index) if is_same(&item.affixes[index]) => Vec::new(),
        weaker => changed(item, |item| {
            weaker.map(|index| item.affixes.remove(index));
            gear::add_affix(item, &affix.id)?;
            let added = item.affixes.len() - 1;
            skill_id.map_or(Ok(()), |id| gear::set_affix_skill(item, added, Some(id)))
        })
        .into_iter()
        .collect(),
    }
}

impl Search<'_> {
    fn finds(&self, progress: &(impl Fn(u32, u32) + Sync)) -> Result<Finds, String> {
        let total = 1 + SLOTS.len() as u32;
        progress(0, total);
        let base_dps = self.dps(self.start);
        let scores = self.scores(self.start, base_dps);
        let mut slots = Vec::new();
        for (index, slot) in SLOTS.into_iter().enumerate() {
            self.cancellation.check()?;
            progress(1 + index as u32, total);
            let Some(worn) = self.start.inventory.get(slot) else {
                continue;
            };
            let kinds = self.single_changes(worn, &scores);
            let mut finds: Vec<Find> = kinds
                .iter()
                .flat_map(|kind| self.best_finds(slot, kind, base_dps))
                .collect();
            finds.sort_by(|a, b| b.dps.total_cmp(&a.dps));
            if !finds.is_empty() {
                slots.push(SlotFinds {
                    slot,
                    worn: worn.clone(),
                    finds,
                });
            }
        }
        self.cancellation.check()?;
        slots.sort_by(|a, b| b.finds[0].dps.total_cmp(&a.finds[0].dps));
        Ok(Finds { base_dps, slots })
    }

    /// Every single change worth measuring on the item, by kind.
    fn single_changes(&self, item: &EquippedItem, scores: &Scores) -> Vec<Vec<Places>> {
        let Some(base) = data::get_item(&item.base_id) else {
            return Vec::new();
        };
        let mut kinds = Vec::new();
        if self.options.sockets {
            let gems = socketables(scores).map(|id| with_socketable(item, id));
            kinds.push(gems.collect());
            let words = self.runewords().into_iter();
            let word = |id| changed(item, |item| gear::apply_runeword(item, id));
            kinds.push(words.filter_map(word).map(|item| vec![item]).collect());
        }
        if self.options.crystals && data::accepts_crystal(&base.slot, &base.rarity) {
            let worn = item.forged_mods.first().map(|worn| worn.affix_id.as_str());
            let ranked = scores.crystals.iter().map(|(id, _)| id.as_str());
            let ranked = ranked.filter(|id| Some(*id) != worn).take(SHORTLIST);
            let socket = self.options.sockets.then_some(ADD_SOCKET);
            let crystals = ranked.chain(socket);
            let crystals = crystals.filter_map(|id| with_crystal(item, id, scores));
            kinds.push(crystals.map(|item| vec![item]).collect());
        }
        if self.options.affixes {
            let group = base.random_affix_group_id.as_deref();
            let group = group.or_else(|| gear::runeword_affix_group(item));
            let ranked = group.and_then(|group| scores.affixes.get(group));
            let random = ranked.into_iter().flatten().map(|(id, _)| id.as_str());
            let common = common_affixes(item, base);
            let skill = self.start.active_skill_ids.first().map(String::as_str);
            let common = common.iter();
            let common = common.map(|affix| with_common_affix(item, affix, skill));
            kinds.push(
                random
                    .map(|id| with_affix(item, id))
                    .chain(common)
                    .collect(),
            );
        }
        kinds
    }

    /// The kind's best changes that raise the DPS, each in its best place.
    fn best_finds(&self, slot: &str, kind: &[Places], base_dps: f64) -> Vec<Find> {
        let mut finds: Vec<Find> = kind
            .par_iter()
            .filter_map(|places| {
                self.best(self.start, slot, places, |item| Some((item.clone(), false)))
            })
            .filter(|pick| gains(pick.dps, base_dps))
            .map(|pick| Find {
                item: pick.item,
                dps: pick.dps,
            })
            .collect();
        finds.sort_by(|a, b| b.dps.total_cmp(&a.dps));
        finds.truncate(PER_KIND);
        finds
    }
}

#[cfg(test)]
#[path = "gear_suggest_finds_tests.rs"]
mod tests;
