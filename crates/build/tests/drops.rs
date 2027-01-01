//! The list of everything a build wears or sockets, and of everything that drops, with its odds.
use hsplanner_build::drops::{Pool, UsedIn, catalog, wanted};
use hsplanner_build::{BuildSnapshot, gear};
use hsplanner_engine::calc::data::data;
use hsplanner_engine::calc::types::{EquippedItem, TreeSocketContent};
use std::collections::BTreeSet;

fn item(id: &str) -> EquippedItem {
    gear::make_item(id).unwrap()
}

#[test]
fn what_drops_together_is_listed_together_with_the_longest_odds_first() {
    let mut weapon = item("base_polearm_spear");
    weapon.socketed = vec![Some("rune_jah".into()), None, Some("rune_jah".into())];
    let mut scythe = item("polearm_satanic_death_s_scythe");
    let sockets = ["gem_ruby", "rune_zed", "gem_anubis_soulgem", "rune_fawn"];
    scythe.socketed = sockets.map(|id| Some(id.to_owned())).into();
    let small_charm = "charm_heroic_loaded_dice";
    let build = BuildSnapshot {
        inventory: [
            ("weapon".to_owned(), weapon),
            ("charm_1".to_owned(), item(small_charm)),
            ("charm_2".to_owned(), item(small_charm)),
        ]
        .into(),
        merc_inventory: [
            (
                "amulet".to_owned(),
                item("amulet_heroic_philosopher_s_stone"),
            ),
            ("weapon".to_owned(), scythe),
        ]
        .into(),
        allocated_tree_nodes: vec![7],
        // Node 8 is not allocated, so its rune does nothing.
        tree_socketed: [7, 8]
            .map(|node| {
                let id = "rune_jah".into();
                (node, TreeSocketContent::Item { id })
            })
            .into(),
        ..Default::default()
    };

    let list = wanted(&build);

    let ids: Vec<_> = list.iter().map(|wanted| wanted.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "amulet_heroic_philosopher_s_stone",
            small_charm,
            "polearm_satanic_death_s_scythe",
            "rune_zed",
            "rune_jah",
            "rune_fawn",
            "gem_ruby",
            "gem_anubis_soulgem",
            "base_polearm_spear",
        ]
    );
    let counts: Vec<_> = list.iter().map(|wanted| wanted.count).collect();
    assert_eq!(counts, [1, 2, 1, 1, 3, 1, 1, 1, 1]);
    let weapon = UsedIn::Slot("weapon".into());
    assert_eq!(
        list[0].used_in,
        BTreeSet::from([UsedIn::MercenarySlot("amulet".into())])
    );
    assert_eq!(
        list[1].used_in,
        BTreeSet::from([UsedIn::Slot("charm".into())])
    );
    assert_eq!(
        list[4].used_in,
        BTreeSet::from([weapon.clone(), UsedIn::Tree])
    );
    assert!(list[8].source.is_none(), "a common base has no odds");
}

#[test]
fn what_bosses_and_quests_give_is_listed_apart_from_what_drops_anywhere() {
    let worn = [
        ("ring_1", "ring_satanic_signet_of_bifr_st"),
        ("ring_2", "ring_heroic_hellfire_halo"),
        ("weapon", "polearm_satanic_death_s_scythe"),
        ("charm_1", "charm_satanic_crow_s_feather"),
        ("boots", "boots_heroic_grimbone_s_marchers"),
    ];
    let build = BuildSnapshot {
        inventory: worn.map(|(slot, id)| (slot.to_owned(), item(id))).into(),
        ..Default::default()
    };

    let list = wanted(&build);

    let list: Vec<_> = list
        .iter()
        .map(|wanted| (wanted.pool, wanted.id.as_str()))
        .collect();
    assert_eq!(
        list,
        [
            (Pool::Equipment, "polearm_satanic_death_s_scythe"),
            (Pool::Bosses, "boots_heroic_grimbone_s_marchers"),
            (Pool::Bosses, "ring_heroic_hellfire_halo"),
            (Pool::Special, "charm_satanic_crow_s_feather"),
            (Pool::NoOdds, "ring_satanic_signet_of_bifr_st"),
        ]
    );
}

#[test]
fn the_catalog_holds_every_item_from_satanic_up_but_the_legacy_ring() {
    let catalog = catalog();

    let ids: BTreeSet<_> = catalog.iter().map(|wanted| wanted.id.as_str()).collect();
    assert_eq!(ids.len(), catalog.len(), "nothing twice");
    let items = data().items.values();
    let missing: Vec<_> = items
        .filter(|item| !["common", "relic"].contains(&item.rarity.as_str()))
        .filter(|item| !ids.contains(item.id.as_str()))
        .map(|item| item.id.as_str())
        .collect();
    assert_eq!(missing, ["ring_satanic_signet_of_bifr_st"]);
    assert!(data().drops.keys().all(|id| ids.contains(id.as_str())));
    assert!(catalog.is_sorted_by_key(|wanted| wanted.pool));
    let of = |pool| catalog.iter().filter(move |wanted| wanted.pool == pool);
    assert_eq!(of(Pool::Bosses).count(), 116);
    assert_eq!(of(Pool::Special).count(), 15);
    assert_eq!(of(Pool::NoOdds).count(), 0);
    let odds: Vec<_> = of(Pool::Equipment)
        .map(|wanted| wanted.source.and_then(|source| source.base))
        .collect();
    assert!(odds.is_sorted_by(|above, below| above >= below));
}

#[test]
fn angelic_runes_and_soulgems_have_lists_of_their_own() {
    let ids = data().runes.keys().chain(data().gems.keys());
    let build = BuildSnapshot {
        allocated_tree_nodes: (0..200).collect(),
        tree_socketed: (0..)
            .zip(ids)
            .map(|(node, id)| (node, TreeSocketContent::Item { id: id.clone() }))
            .collect(),
        ..Default::default()
    };

    let list = wanted(&build);

    let of = |pool| {
        let wanted = list.iter().filter(move |wanted| wanted.pool == pool);
        wanted.map(|wanted| wanted.id.as_str())
    };
    let angelic: Vec<_> = of(Pool::AngelicRunes).collect();
    assert_eq!(angelic, ["rune_jol", "rune_nju", "rune_flo", "rune_fawn"]);
    assert_eq!(of(Pool::Runes).count(), 33);
    assert_eq!(of(Pool::Gems).count(), 28);
    assert_eq!(of(Pool::Soulgems).count(), 9);
}

#[test]
fn an_empty_build_wants_nothing() {
    assert!(wanted(&BuildSnapshot::default()).is_empty());
}
