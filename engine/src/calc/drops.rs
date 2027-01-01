//! Where the game drops a thing and at what odds, from its item table and its boss lists.
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DropSource {
    /// "1 in N", before any bonus. What only a boss, a recipe or a quest gives has none.
    pub base: Option<u32>,
    /// Places such as "act3.zone1" or "rifts", with the share of `base` that N shrinks to there.
    #[serde(default)]
    places: BTreeMap<String, f64>,
    /// The only ways to get it, such as "goldenChest" or "crafted".
    #[serde(default)]
    pub only: Vec<String>,
    pub boss: Option<BossDrop>,
}

/// One roll a kill, then an even pick from the boss's list.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossDrop {
    pub id: String,
    /// By difficulty, "belowInferno", "hell" or "inferno": the percent rolled and the items in the list.
    kill: BTreeMap<String, (f64, u32)>,
}

impl DropSource {
    /// Every place the item's row lists, with the better odds the in-game Journal gives for it.
    pub fn places(&self) -> impl Iterator<Item = (&str, u32)> {
        let base = f64::from(self.base.unwrap_or_default());
        self.places
            .iter()
            .map(move |(place, share)| (place.as_str(), (base * share).floor() as u32))
    }
}

impl BossDrop {
    /// "1 in N kills" for each difficulty that gives the item.
    pub fn odds(&self) -> impl Iterator<Item = (&str, f64)> {
        self.kill.iter().map(|(difficulty, (percent, items))| {
            let odds = f64::from(*items) * 100. / percent;
            (difficulty.as_str(), odds)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::DropSource;
    use crate::calc::data::{data, get_drop_source, get_gem, get_item, get_rune};

    fn source(id: &str) -> &'static DropSource {
        get_drop_source(id).unwrap_or_else(|| panic!("{id} has no source"))
    }

    fn kills(id: &str) -> Vec<(&'static str, f64)> {
        source(id).boss.as_ref().unwrap().odds().collect()
    }

    #[test]
    fn every_item_from_satanic_up_but_the_legacy_ring_has_a_source() {
        let items = data().items.values();
        let mut silent: Vec<_> = items
            .filter(|item| !matches!(item.rarity.as_str(), "common" | "relic"))
            .filter(|item| get_drop_source(&item.id).is_none())
            .map(|item| item.id.as_str())
            .collect();
        silent.sort_unstable();
        // A legacy item the game no longer gives.
        assert_eq!(silent, ["ring_satanic_signet_of_bifr_st"]);
    }

    #[test]
    fn every_listed_place_has_the_odds_of_the_journal() {
        let source = source("amulet_heroic_philosopher_s_stone");

        let places: Vec<_> = source.places().collect();

        assert_eq!(source.base, Some(4_967_580));
        assert_eq!(places.len(), 7);
        assert_eq!(places[0], ("act3.bossdungeons", 1_130_124));
        assert_eq!(places[2], ("act3.zone1", 1_130_124));
    }

    #[test]
    fn an_item_whose_code_the_game_shares_with_another_keeps_its_own_odds() {
        let talisman = source("amulet_satanic_arcane_slayer_s_talisman");
        assert_eq!(talisman.base, Some(4_500));
    }

    #[test]
    fn a_boss_rolls_once_a_kill_and_picks_one_of_its_items() {
        let colosseum = kills("amulet_heroic_amulet_of_colosseum");
        assert_eq!(colosseum, [("belowInferno", 24.), ("inferno", 17.5)]);
        assert_eq!(kills("charm_heroic_torch_of_shadow"), [("inferno", 20.)]);
        assert_eq!(
            kills("s10_captains_anchor"),
            [("hell", 8.), ("inferno", 8.)]
        );
    }

    #[test]
    fn an_item_of_a_chest_names_the_chest() {
        let compass = source("amulet_heroic_compass_of_wealth");
        assert_eq!(compass.base, Some(382_250));
        assert_eq!(compass.only, ["commonChest", "goldenChest", "crystalChest"]);
    }

    #[test]
    fn every_source_belongs_to_something_in_the_planner() {
        let sources = &data().drops;
        assert_eq!(sources.len(), 1_024);
        for (id, source) in sources {
            let is_known =
                get_item(id).is_some() || get_rune(id).is_some() || get_gem(id).is_some();
            assert!(is_known, "{id}");
            assert!(source.base.is_none_or(|base| base > 0), "{id}");
            assert!(source.base.is_some() || source.places.is_empty(), "{id}");
            let shares = source.places.values();
            assert!(
                shares.into_iter().all(|share| (0. ..1.).contains(share)),
                "{id}"
            );
            let says_something =
                source.base.is_some() || source.boss.is_some() || !source.only.is_empty();
            assert!(says_something, "{id}");
        }
    }

    #[test]
    fn a_namesake_of_another_kind_lends_no_odds() {
        // The game's rows with these names are a polearm and a charm.
        for id in ["relic_relic_death_s_scythe", "relic_relic_shrunken_head"] {
            assert!(get_drop_source(id).is_none(), "{id}");
        }
        let polearm = source("polearm_satanic_death_s_scythe");
        assert_eq!(polearm.base, Some(28_450));
    }

    #[test]
    fn a_removed_duplicate_drops_where_the_kept_item_does() {
        let kept = source("polearm_heroic_thorn_of_noxus");
        let removed = source("polearm_satanic_thorn_of_noxus");
        assert_eq!(removed.base, kept.base);
    }
}
