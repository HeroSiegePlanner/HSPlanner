use hsplanner_build::{BuildSnapshot, gear, item_text, session::Draft};
use hsplanner_engine::calc::{
    data,
    types::{EquippedItem, ItemBase, Runeword, SocketType},
};

const ADD_SOCKET: &str = "crystal_add_socket";
const CRYSTAL_STAT: &str = "crystal_satanic_all_resistances";

fn forged_ids(item: &EquippedItem) -> Vec<&str> {
    item.forged_mods
        .iter()
        .map(|m| m.affix_id.as_str())
        .collect()
}

#[test]
fn forge_removal_trims_the_extra_socket_and_preserves_other_rolls() {
    let base = data::data()
        .items
        .values()
        .find(|b| {
            b.rarity == "satanic"
                && data::is_gear_slot(&b.slot)
                && b.max_sockets.is_some_and(|n| (1..6).contains(&n))
        })
        .unwrap();
    let mut item = gear::make_item(&base.id).unwrap();
    let base_max = gear::max_sockets(&item);
    gear::set_forge(&mut item, Some(ADD_SOCKET)).unwrap();
    gear::set_socket_count(&mut item, 99);
    assert_eq!(item.socket_count, base_max + 1);
    let gem = data::data().gems.values().next().unwrap();
    gear::set_socket(&mut item, 0, Some(&gem.id)).unwrap();
    item.socket_types[0] = SocketType::Rainbow;
    item.implicit_overrides.insert("strength".into(), 42.);
    gear::set_forge(&mut item, None).unwrap();
    assert_eq!(item.socket_count, base_max);
    assert_eq!(item.socketed.len(), base_max as usize);
    assert_eq!(item.socketed[0].as_deref(), Some(gem.id.as_str()));
    assert_eq!(item.socket_types[0], SocketType::Rainbow);
    assert_eq!(item.implicit_overrides["strength"], 42.);
    assert!(gear::set_socket(&mut item, base_max as usize, None).is_err());
}

#[test]
fn a_common_base_takes_no_more_sockets_than_the_game_rolls_on_it() {
    for (id, limit) in [
        ("base_sword_war_sword", 6),
        ("base_spell_magic_tome", 4),
        ("base_dagger_kris", 3),
        ("helmet_normal_cap", 3),
        ("boots_normal_boots", 2),
        ("rings_normal_socketed_ring", 1),
        ("gloves_normal_leather_gloves", 0),
        ("belts_normal_sash", 0),
    ] {
        let mut item = gear::make_item(id).unwrap();
        gear::set_socket_count(&mut item, 6);
        assert_eq!(item.socket_count, limit, "{id}");
    }
}

#[test]
fn a_base_with_several_variants_in_the_game_carries_the_strongest_one() {
    for (id, min, max) in [
        ("base_spell_magic_tome", 31., 35.),
        ("base_spell_cane", 40., 46.),
        ("base_flask_poison_flask", 9., 13.),
        ("armors_normal_steel_armor", 22., 48.),
        ("armors_wire_fleece", 130., 160.),
        ("shields_normal_wooden_shield", 14., 18.),
        ("shields_normal_buckler", 14., 18.),
        ("shields_normal_steel_ward", 14., 18.),
    ] {
        let base = data::get_item(id).unwrap();
        let low = base.damage_min.or(base.defense_min);
        let high = base.damage_max.or(base.defense_max);
        assert_eq!((low, high), (Some(min), Some(max)), "{id}");
    }
}

#[test]
fn a_common_shield_carries_the_block_of_its_strongest_variant() {
    for (id, block) in [
        ("shields_normal_wooden_shield", 18.),
        ("shields_normal_buckler", 25.),
        ("shields_normal_steel_ward", 30.),
        ("shields_normal_aegis", 50.),
        ("shields_normal_kite_shield", 55.),
    ] {
        let base = data::get_item(id).unwrap();
        assert_eq!(base.block_chance, Some(block), "{id}");
    }
}

#[test]
fn a_war_trident_leaves_the_other_hand_for_a_shield() {
    let mut snapshot = BuildSnapshot::default();
    let trident = gear::make_item("base_polearm_war_trident").unwrap();
    snapshot.inventory.insert("weapon".into(), trident);
    let shield = data::get_item("shields_normal_wooden_shield").unwrap();
    assert!(gear::accepts(&snapshot, "offhand", shield, false));
}

// The game slams a crystal on any rarity, but below Satanic and on charms it never rolls the socket (#244).
#[test]
fn common_items_take_a_crystal_stat_but_only_satanic_or_better_gear_rolls_its_socket() {
    let items = &data::data().items;
    let common = items
        .values()
        .find(|b| b.rarity == "common" && data::is_gear_slot(&b.slot))
        .unwrap();
    let mut item = gear::make_item(&common.id).unwrap();
    gear::set_forge(&mut item, Some(CRYSTAL_STAT)).unwrap();
    let parsed = item_text::parse(&item_text::serialize(&item).unwrap(), &item);
    let parsed_ids = parsed.item.as_ref().map(forged_ids);
    assert_eq!(
        parsed_ids,
        Some(vec![CRYSTAL_STAT]),
        "{:?}",
        parsed.diagnostics
    );
    assert!(gear::set_forge(&mut item, Some(ADD_SOCKET)).is_err());
    assert_eq!(forged_ids(&item), vec![CRYSTAL_STAT]);
    let mut socketed = item.clone();
    socketed.forged_mods[0].affix_id = ADD_SOCKET.into();
    let text = item_text::serialize(&socketed).unwrap();
    assert!(item_text::parse(&text, &socketed).item.is_none(), "{text}");
    let charm = items
        .values()
        .find(|b| data::is_charm_slot(&b.slot) && data::accepts_crystal(&b.slot, &b.rarity))
        .unwrap();
    let satanic = items
        .values()
        .find(|b| b.rarity == "satanic" && data::is_gear_slot(&b.slot))
        .unwrap();
    for (base, rolls_socket) in [(common, false), (charm, false), (satanic, true)] {
        let mut item = gear::make_item(&base.id).unwrap();
        let added = gear::set_forge(&mut item, Some(ADD_SOCKET)).is_ok();
        assert_eq!(added, rolls_socket, "{}", base.id);
    }
}

fn common_runeword() -> (&'static ItemBase, &'static Runeword) {
    data::data()
        .items
        .values()
        .filter(|b| b.rarity == "common")
        .find_map(|base| {
            let item = gear::make_item(&base.id).unwrap();
            data::data()
                .runewords
                .iter()
                .find(|rw| {
                    data::runeword_fits_base(rw, base)
                        && rw.runes.len() <= gear::max_sockets(&item) as usize
                })
                .map(|rw| (base, rw))
        })
        .unwrap()
}

fn detected_runeword(item: &EquippedItem) -> Option<&'static str> {
    let base = data::get_item(&item.base_id)?;
    let sockets: Vec<_> = item.socketed.iter().map(|id| id.as_deref()).collect();
    data::detect_runeword(base, &sockets).map(|rw| rw.id.as_str())
}

// A runeword keeps its crystal stat whichever goes on first, and both survive the text editor (#244).
#[test]
fn a_runeword_keeps_its_crystal_stat_in_either_order() {
    let (base, word) = common_runeword();
    for crystal_first in [true, false] {
        let mut item = gear::make_item(&base.id).unwrap();
        if crystal_first {
            gear::set_forge(&mut item, Some(CRYSTAL_STAT)).unwrap();
        }
        gear::apply_runeword(&mut item, &word.id).unwrap();
        if !crystal_first {
            gear::set_forge(&mut item, Some(CRYSTAL_STAT)).unwrap();
        }
        assert_eq!(detected_runeword(&item), Some(word.id.as_str()));
        assert_eq!(forged_ids(&item), vec![CRYSTAL_STAT]);
        let parsed = item_text::parse(&item_text::serialize(&item).unwrap(), &item);
        let parsed = parsed.item.expect("runeword with a crystal stat parses");
        assert_eq!(detected_runeword(&parsed), Some(word.id.as_str()));
        assert_eq!(forged_ids(&parsed), vec![CRYSTAL_STAT]);
    }
}

fn saved_runeword(base_id: &str, word_id: &str) -> EquippedItem {
    let word = data::runewords().iter().find(|w| w.id == word_id).unwrap();
    let mut item = gear::make_item(base_id).unwrap();
    item.socket_count = word.runes.len() as u32;
    item.socketed = word.runes.iter().cloned().map(Some).collect();
    item.socket_types = vec![SocketType::Normal; word.runes.len()];
    item
}

fn edited_as_text(item: &EquippedItem) -> EquippedItem {
    item_text::parse(&item_text::serialize(item).unwrap(), item)
        .item
        .expect("a saved runeword stays editable as text")
}

#[test]
fn a_saved_runeword_over_its_base_limit_survives_a_crystal_and_the_text_editor() {
    let mut item = saved_runeword("boots_normal_boots", "rw_flowing_agony");
    assert!(item.socket_count > gear::max_sockets(&item));
    gear::set_forge(&mut item, Some(CRYSTAL_STAT)).unwrap();
    assert_eq!(detected_runeword(&item), Some("rw_flowing_agony"));
    let edited = edited_as_text(&item);
    assert_eq!(detected_runeword(&edited), Some("rw_flowing_agony"));
}

#[test]
fn a_two_handed_runeword_saved_on_a_war_trident_becomes_its_one_handed_version() {
    let mut item = saved_runeword("base_polearm_war_trident", "rw_preacher_2h");
    item.runeword_overrides
        .insert("enhanced_damage".into(), 880.);
    assert_eq!(detected_runeword(&item), Some("rw_preacher"));
    let edited = edited_as_text(&item);
    assert_eq!(detected_runeword(&edited), Some("rw_preacher"));
    assert_eq!(edited.runeword_overrides, item.runeword_overrides);
}

#[test]
fn runewords_use_real_ordered_runes_and_do_not_create_invalid_unique_sockets() {
    let (base, word) = common_runeword();
    let mut item = gear::make_item(&base.id).unwrap();
    gear::apply_runeword(&mut item, &word.id).unwrap();
    assert_eq!(
        item.socketed,
        word.runes.iter().cloned().map(Some).collect::<Vec<_>>()
    );
    assert_eq!(item.socket_count as usize, word.runes.len());
    let unique = data::data()
        .items
        .values()
        .find(|b| b.rarity != "common" && data::is_gear_slot(&b.slot) && b.max_sockets == Some(0))
        .unwrap();
    let mut item = gear::make_item(&unique.id).unwrap();
    gear::set_forge(&mut item, Some(ADD_SOCKET)).unwrap();
    gear::set_socket_count(&mut item, 6);
    assert_eq!(item.socket_count, 0);
    assert!(gear::apply_runeword(&mut item, &word.id).is_err());
}

#[test]
fn losing_grip_removes_the_offhand_and_gear_preview_uses_the_same_rule() {
    let grip = data::data()
        .tree_nodes
        .iter()
        .find(|(_, node)| {
            node.lines
                .iter()
                .chain(node.note.iter())
                .any(|line| line.contains("Dual Wield") && line.contains("Melee Weapons"))
        })
        .map(|(id, _)| id.parse::<u32>().unwrap());
    // Locate by the same wording used by the reference's dual-wield rule.
    let grip = grip
        .or_else(|| {
            data::data()
                .tree_nodes
                .iter()
                .find(|(_, node)| {
                    node.lines.iter().chain(node.note.iter()).any(|line| {
                        let line = line.to_lowercase();
                        line.contains("dual wield")
                            && (line.contains("melee weapons")
                                || line.contains("swords, maces and axes"))
                    })
                })
                .map(|(id, _)| id.parse().unwrap())
        })
        .unwrap();
    let base = data::data()
        .items
        .values()
        .find(|b| b.two_handed == Some(true) && b.base_type == "Sword")
        .unwrap();
    let mut snapshot = BuildSnapshot {
        allocated_tree_nodes: vec![grip],
        ..Default::default()
    };
    let item = gear::make_item(&base.id).unwrap();
    gear::commit(&mut snapshot, "weapon", Some(item.clone()), false, true).unwrap();
    gear::commit(&mut snapshot, "offhand", Some(item.clone()), false, true).unwrap();
    assert!(snapshot.inventory.contains_key("offhand"));
    snapshot.set_tree_nodes(&[]);
    assert!(!snapshot.inventory.contains_key("offhand"));
    let before = serde_json::to_value(&snapshot).unwrap();
    assert!(gear::commit(&mut snapshot, "offhand", Some(item), false, true).is_err());
    assert_eq!(serde_json::to_value(&snapshot).unwrap(), before);
}

#[test]
fn hercules_grip_only_allows_its_three_weapon_families() {
    let weapon = |family: &str, two_handed: bool| {
        data::data()
            .items
            .values()
            .filter(|base| {
                base.slot == "weapon"
                    && base.base_type == family
                    && base.two_handed.unwrap_or(false) == two_handed
            })
            .min_by_key(|base| &base.id)
            .unwrap()
    };
    for main_family in ["Sword", "Mace", "Axe"] {
        for off_family in ["Sword", "Mace", "Axe"] {
            for (main_two, off_two) in [(true, true), (true, false), (false, true)] {
                let mut snapshot = BuildSnapshot {
                    allocated_tree_nodes: vec![731],
                    ..Default::default()
                };
                let main = weapon(main_family, main_two);
                let off = weapon(off_family, off_two);
                gear::commit(
                    &mut snapshot,
                    "weapon",
                    Some(gear::make_item(&main.id).unwrap()),
                    false,
                    true,
                )
                .unwrap();
                assert!(gear::accepts(&snapshot, "offhand", off, false));
            }
        }
    }
    let sword = weapon("Sword", true);
    for other in [weapon("Claw", false), weapon("Polearm", true)] {
        for (main, off) in [(sword, other), (other, sword)] {
            let mut snapshot = BuildSnapshot {
                allocated_tree_nodes: vec![731],
                ..Default::default()
            };
            gear::commit(
                &mut snapshot,
                "weapon",
                Some(gear::make_item(&main.id).unwrap()),
                false,
                true,
            )
            .unwrap();
            assert!(
                !gear::accepts(&snapshot, "offhand", off, false),
                "{} + {}",
                main.base_type,
                off.base_type
            );
            assert!(
                gear::commit(
                    &mut snapshot,
                    "offhand",
                    Some(gear::make_item(&off.id).unwrap()),
                    false,
                    true,
                )
                .is_err()
            );
        }
    }
}

#[test]
fn master_of_wands_enables_the_offhand_and_losing_it_removes_the_wand() {
    let wand = data::data()
        .items
        .values()
        .filter(|base| base.base_type == "Wand" && !base.two_handed.unwrap_or(false))
        .min_by_key(|base| &base.id)
        .unwrap();
    // Wands are caster weapons; a physical default class could not hold one.
    let mut snapshot = BuildSnapshot {
        class_id: Some("pyromancer".into()),
        ..Default::default()
    };
    let item = gear::make_item(&wand.id).unwrap();
    gear::commit(&mut snapshot, "weapon", Some(item.clone()), false, true).unwrap();
    assert!(!gear::accepts(&snapshot, "offhand", wand, false));
    snapshot.set_tree_nodes(&[1275]);
    assert!(gear::accepts(&snapshot, "offhand", wand, false));
    gear::commit(&mut snapshot, "offhand", Some(item), false, true).unwrap();
    snapshot.set_tree_nodes(&[]);
    assert!(snapshot.inventory.contains_key("weapon"));
    assert!(!snapshot.inventory.contains_key("offhand"));
}

#[test]
fn stash_copies_are_independent_deduplicated_and_bounded() {
    let base = data::data()
        .items
        .values()
        .find(|base| !gear::is_relic(base))
        .unwrap();
    let mut item = gear::make_item(&base.id).unwrap();
    let mut draft = Draft::default();
    gear::stash(&mut draft, &item);
    let id = draft.stash[0].id.clone();
    gear::stash(&mut draft, &item);
    assert_eq!(draft.stash.len(), 1);
    item.stars = Some(5);
    assert_eq!(draft.stash[0].item.stars, Some(0));
    for roll in 0..205 {
        item.implicit_overrides.insert("roll".into(), roll as f64);
        gear::stash(&mut draft, &item);
    }
    assert_eq!(draft.stash.len(), 200);
    assert!(!draft.stash.iter().any(|entry| entry.id == id));
}

#[test]
fn relics_are_never_stashed() {
    let relic = data::data()
        .items
        .values()
        .find(|base| gear::is_relic(base))
        .unwrap();
    let item = gear::make_item(&relic.id).unwrap();
    let mut draft = Draft::default();
    gear::stash(&mut draft, &item);
    assert!(draft.stash.is_empty());
}

#[test]
fn charm_capacity_respects_the_unlock_and_rectangular_items() {
    let units: Vec<_> = (1..=30).map(|n| (format!("charm_{n}"), 1, 1)).collect();
    assert!(gear::pack_charms(&units, true).is_empty());
    assert_eq!(gear::pack_charms(&units, false).len(), 1);
    let big: Vec<_> = (1..=11).map(|n| (format!("charm_{n}"), 1, 3)).collect();
    assert!(!gear::pack_charms(&big, true).is_empty());
    assert_eq!(
        gear::pack_charms(&[("invalid".into(), 4, 1)], true),
        ["invalid"]
    );
}

#[test]
fn crystal_roll_pins_a_value_and_survives_serialization() {
    let base = data::data()
        .items
        .values()
        .find(|b| b.rarity == "common" && b.slot == "armor")
        .unwrap();
    let mut item = gear::make_item(&base.id).unwrap();
    gear::set_forge(&mut item, Some("crystal_satanic_all_attributes")).unwrap();
    item.implicit_overrides.insert("strength".into(), 42.);
    assert_eq!(item.forged_mods[0].custom_value, None);
    for (requested, expected) in [(10., 10.), (18., 18.), (100., 25.)] {
        assert!(gear::set_forge_value(&mut item, 0, requested));
        let eq = &item.forged_mods[0];
        assert_eq!(eq.custom_value, Some(expected));
        assert_eq!(eq.affix_id, "crystal_satanic_all_attributes");
        assert!((0.0..=1.0).contains(&eq.roll));
        assert_eq!(item.implicit_overrides["strength"], 42.);
    }
    let saved = serde_json::to_string(&item).unwrap();
    let restored: hsplanner_engine::calc::types::EquippedItem =
        serde_json::from_str(&saved).unwrap();
    assert_eq!(restored.forged_mods[0].custom_value, Some(25.));
    assert!(!gear::set_forge_value(&mut item, 1, 15.));
    assert!(!gear::set_forge_value(&mut item, 0, f64::NAN));
}

// A Small charm's crystal rolls ceil(0.33 × value): 10–20% becomes 4–7%, pinned or not, through the text too.
#[test]
fn a_small_charm_crystal_rolls_its_share_and_reads_back_from_text() {
    let plain = gear::make_item("charms_normal_small_charm").unwrap();
    let mut item = plain.clone();
    gear::set_forge(&mut item, Some(CRYSTAL_STAT)).unwrap();
    let read_back = |item: &EquippedItem| {
        let text = item_text::serialize(item).unwrap();
        let parsed = item_text::parse(&text, &plain);
        let forged = parsed.item.map(|i| i.forged_mods).unwrap_or_default();
        let read: Vec<_> = forged.iter().map(|m| m.custom_value).collect();
        (text, read)
    };
    let (text, read) = read_back(&item);
    assert!(
        text.contains("+[4-7]% to All Resistances [T1, roll 1]"),
        "{text}"
    );
    assert_eq!(read, [None]);
    for (requested, expected) in [(100., 7.), (5., 5.), (1., 4.)] {
        assert!(gear::set_forge_value(&mut item, 0, requested));
        assert_eq!(item.forged_mods[0].custom_value, Some(expected));
        let (text, read) = read_back(&item);
        assert_eq!(read, [Some(expected)], "{text}");
    }
}

#[test]
fn relic_tier_pins_every_ranged_stat_and_reads_back() {
    let mut item = gear::make_item("relic_relic_1000_kg").unwrap();
    assert_eq!(gear::relic_tier(&item), gear::RELIC_MAX_TIER);
    assert!(gear::set_relic_tier(&mut item, 1));
    assert_eq!(item.skill_bonus_overrides["Heavy Weight"], 2.);
    assert_eq!(gear::relic_tier(&item), 1);
    assert!(gear::set_relic_tier(&mut item, 10));
    assert_eq!(item.skill_bonus_overrides["Heavy Weight"], 50.);
    assert!(gear::set_relic_tier(&mut item, 5));
    assert_eq!(item.skill_bonus_overrides["Heavy Weight"], 23.);
    assert_eq!(gear::relic_tier(&item), 5);
    assert!(!gear::set_relic_tier(&mut item, 5));
    assert_eq!(gear::max_sockets(&item), 0);
}

#[test]
fn the_spoon_tier_scales_increased_mana_from_3_to_30() {
    let mut item = gear::make_item("relic_relic_the_spoon").unwrap();
    gear::set_relic_tier(&mut item, 1);
    assert_eq!(item.implicit_overrides["increased_mana"], 3.);
    gear::set_relic_tier(&mut item, 10);
    assert_eq!(item.implicit_overrides["increased_mana"], 30.);
}

#[test]
fn relic_tiers_preserve_fractional_stats_and_negative_scaling() {
    let mut sausage = gear::make_item("relic_relic_sausage").unwrap();
    gear::set_relic_tier(&mut sausage, 1);
    assert_eq!(sausage.implicit_overrides["increased_life"], 1.5);
    for tier in 1..=10 {
        gear::set_relic_tier(&mut sausage, tier);
        assert_eq!(gear::relic_tier(&sausage), tier);
    }
    let mut sword = gear::make_item("relic_relic_commander_s_sword").unwrap();
    gear::set_relic_tier(&mut sword, 1);
    assert_eq!(sword.implicit_overrides["movement_speed"], -2.);
    gear::set_relic_tier(&mut sword, 10);
    assert_eq!(sword.implicit_overrides["movement_speed"], -20.);
    assert_eq!(gear::relic_tier(&sword), 10);
}

#[test]
fn refreshed_relics_have_source_stats_without_neighbour_contamination() {
    let butterfly = data::get_item("relic_relic_butterfly_knife").unwrap();
    let stats = butterfly.implicit.as_ref().unwrap();
    assert_eq!(stats["increased_attack_speed"].as_ranged(), (1.5, 15.));
    assert_eq!(stats["crit_damage"].as_ranged(), (4., 40.));
    let globe = data::get_item("relic_relic_arcane_globe").unwrap();
    let stats = globe.implicit.as_ref().unwrap();
    assert_eq!(stats.len(), 2);
    assert_eq!(stats["arcane_skills"].as_ranged(), (1., 5.));
    assert!(!stats.contains_key("poison_skills"));
    let apple = data::get_item("relic_relic_apple").unwrap();
    assert!(apple.implicit.is_none());
    assert!(apple.unique_effects.as_ref().unwrap()[0].contains("Apple Blast"));
    let sock = data::get_item("relic_relic_mayo_s_old_sock").unwrap();
    assert_eq!(
        sock.implicit.as_ref().unwrap()["life"].as_ranged(),
        (10., 600.)
    );
    for id in ["snowball", "thief_s_glove", "soul_box"] {
        assert!(gear::make_item(&format!("relic_relic_{id}")).is_ok());
    }
    assert_eq!(
        data::get_item("relic_relic_devil_horn").unwrap().name,
        "Devil Horn"
    );
}

#[test]
fn class_and_mercenary_changes_drop_weapons_they_cannot_hold() {
    let kind = |kind: &str, one_handed: bool| {
        data::data()
            .items
            .values()
            .filter(|base| {
                base.slot == "weapon"
                    && base.base_type == kind
                    && (!one_handed || !base.two_handed.unwrap_or(false))
            })
            .min_by_key(|base| &base.id)
            .unwrap()
    };
    let (book, sword, bow) = (kind("Book", false), kind("Sword", true), kind("Bow", false));
    let mut snapshot = BuildSnapshot {
        class_id: Some("pyromancer".into()),
        ..Default::default()
    };
    gear::commit(
        &mut snapshot,
        "weapon",
        Some(gear::make_item(&book.id).unwrap()),
        false,
        true,
    )
    .unwrap();
    assert!(!gear::accepts(&snapshot, "offhand", sword, false));
    snapshot.set_class("viking");
    assert!(!snapshot.inventory.contains_key("weapon"));
    assert!(!gear::accepts(&snapshot, "weapon", book, false));
    assert!(gear::accepts(&snapshot, "offhand", sword, false));

    snapshot.set_mercenary_class(Some("merc_archer"));
    gear::commit(
        &mut snapshot,
        "weapon",
        Some(gear::make_item(&bow.id).unwrap()),
        true,
        true,
    )
    .unwrap();
    assert!(!gear::accepts(&snapshot, "weapon", sword, true));
    snapshot.set_mercenary_class(Some("merc_knight"));
    assert!(!snapshot.merc_inventory.contains_key("weapon"));
}

#[test]
fn runeword_rolls_reset_only_when_the_runeword_changes() {
    let fits = |rw: &hsplanner_engine::calc::types::Runeword| {
        data::data().items.values().find(|b| {
            b.rarity == "common"
                && data::runeword_fits_base(rw, b)
                && b.max_sockets.unwrap_or(0) as usize >= rw.runes.len()
        })
    };
    let (first, base) = data::runewords()
        .iter()
        .find_map(|rw| fits(rw).map(|b| (rw, b)))
        .unwrap();
    let other = data::runewords()
        .iter()
        .find(|rw| {
            rw.id != first.id
                && data::runeword_fits_base(rw, base)
                && rw.runes.len() <= base.max_sockets.unwrap_or(0) as usize
        })
        .unwrap();
    let mut item = gear::make_item(&base.id).unwrap();
    gear::apply_runeword(&mut item, &first.id).unwrap();
    item.runeword_overrides.insert("life".into(), 1.);
    gear::apply_runeword(&mut item, &first.id).unwrap();
    assert_eq!(item.runeword_overrides.get("life"), Some(&1.));
    gear::apply_runeword(&mut item, &other.id).unwrap();
    assert!(item.runeword_overrides.is_empty());

    item.runeword_overrides.insert("life".into(), 1.);
    gear::set_socket(&mut item, 0, None).unwrap();
    assert!(item.runeword_overrides.is_empty());
}

// Flat Attack Rating shares its stat key with the "(Based on Level)" crystal but must read back as itself.
#[test]
fn mana_steal_and_flat_attack_rating_crystals_forge_and_read_back_from_text() {
    let base = data::data()
        .items
        .values()
        .filter(|b| b.rarity == "satanic" && data::is_gear_slot(&b.slot))
        .min_by_key(|b| &b.id)
        .unwrap();
    let plain = gear::make_item(&base.id).unwrap();
    for (id, custom) in [
        ("crystal_satanic_mana_steal", 9.),
        ("crystal_satanic_attack_rating", 325.),
    ] {
        let mut item = plain.clone();
        gear::set_forge(&mut item, Some(id)).unwrap();
        for value in [None, Some(custom)] {
            if let Some(value) = value {
                assert!(gear::set_forge_value(&mut item, 0, value));
            }
            let text = hsplanner_build::item_text::serialize(&item).unwrap();
            let parsed = hsplanner_build::item_text::parse(&text, &plain);
            let forged = parsed.item.map(|i| i.forged_mods).unwrap_or_default();
            let read: Vec<_> = forged
                .iter()
                .map(|m| (m.affix_id.as_str(), m.custom_value))
                .collect();
            assert_eq!(read, [(id, value)], "{text}\n{:?}", parsed.diagnostics);
        }
    }
}
