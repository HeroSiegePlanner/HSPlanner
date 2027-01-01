//! Everything a build wears or sockets, and everything there is to find, with the game's odds.
use crate::BuildSnapshot;
use hsplanner_engine::calc::{
    data::{data, get_drop_source, get_gem, get_rune, is_charm_slot},
    drops::DropSource,
    types::TreeSocketContent,
};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

/// Fawn, Flo, Nju and Jol.
const ANGELIC_RUNE_TIER: u32 = 4;
/// Soulgems sit outside it.
const GEM_TIERS: RangeInclusive<u32> = 1..=5;

/// The game rolls each of these on its own, so odds compare only within one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pool {
    Equipment,
    /// Rolled once a kill, unlike anything else here.
    Bosses,
    /// Crafted, or given by a quest or a machine.
    Special,
    Runes,
    AngelicRunes,
    Gems,
    Soulgems,
    /// Missing from the game's table.
    NoOdds,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum UsedIn {
    Slot(String),
    MercenarySlot(String),
    Tree,
}

#[derive(Debug, Clone)]
pub struct Wanted {
    /// The id of an item, rune or gem.
    pub id: String,
    /// How many the build has.
    pub count: usize,
    pub used_in: BTreeSet<UsedIn>,
    pub source: Option<&'static DropSource>,
    pub pool: Pool,
}

/// Pool by pool, the longest odds first in each.
pub fn wanted(build: &BuildSnapshot) -> Vec<Wanted> {
    let hero = build.inventory.iter().map(|worn| (worn, false));
    let mercenary = build.merc_inventory.iter().map(|worn| (worn, true));
    let worn = hero.chain(mercenary).flat_map(|((slot, item), is_merc)| {
        let slot = if is_charm_slot(slot) { "charm" } else { slot };
        let used_in = if is_merc {
            UsedIn::MercenarySlot(slot.to_owned())
        } else {
            UsedIn::Slot(slot.to_owned())
        };
        let ids = std::iter::once(&item.base_id).chain(item.socketed.iter().flatten());
        ids.map(move |id| (id, used_in.clone()))
    });
    let nodes = build.allocated_tree_nodes.iter();
    let tree = nodes.filter_map(|node| match build.tree_socketed.get(node)? {
        TreeSocketContent::Item { id } => Some((id, UsedIn::Tree)),
        TreeSocketContent::Uncut { .. } => None,
    });

    let mut found: BTreeMap<&String, (usize, BTreeSet<UsedIn>)> = BTreeMap::new();
    for (id, used_in) in worn.chain(tree) {
        let (count, places) = found.entry(id).or_default();
        *count += 1;
        places.insert(used_in);
    }
    let list = found.into_iter();
    sorted(list.map(|(id, (count, used_in))| Wanted::new(id, count, used_in)))
}

/// Everything the game still gives, in the order of `wanted`.
pub fn catalog() -> Vec<Wanted> {
    let ids = data().drops.keys();
    sorted(ids.map(|id| Wanted::new(id, 0, BTreeSet::new())))
}

impl Wanted {
    fn new(id: &str, count: usize, used_in: BTreeSet<UsedIn>) -> Self {
        let source = get_drop_source(id);
        Self {
            id: id.to_owned(),
            count,
            used_in,
            source,
            pool: source.map_or(Pool::NoOdds, |source| pool(id, source)),
        }
    }
}

fn sorted(list: impl Iterator<Item = Wanted>) -> Vec<Wanted> {
    let mut list: Vec<_> = list.collect();
    list.sort_by_key(|wanted| {
        let base = wanted.source.and_then(|source| source.base);
        let boss = wanted.source.and_then(|source| source.boss.as_ref());
        (wanted.pool, Reverse(base), boss.map(|boss| &boss.id))
    });
    list
}

fn pool(id: &str, source: &DropSource) -> Pool {
    if source.base.is_none() {
        return if source.boss.is_some() {
            Pool::Bosses
        } else {
            Pool::Special
        };
    }
    match (get_rune(id), get_gem(id)) {
        (Some(rune), _) if rune.tier == ANGELIC_RUNE_TIER => Pool::AngelicRunes,
        (Some(_), _) => Pool::Runes,
        (_, Some(gem)) if GEM_TIERS.contains(&gem.tier) => Pool::Gems,
        (_, Some(_)) => Pool::Soulgems,
        _ => Pool::Equipment,
    }
}
