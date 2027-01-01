use super::*;
use crate::gear_suggest::tests::{only, starter};

const HELMET: &str = "helmet";
/// Comes with one socket fewer than it can have.
const FREE_SOCKET: &str = "body_armor_satanic_aegisweave_robes";

fn find_all(start: &BuildSnapshot, options: SuggestOptions) -> Finds {
    finds(start, options, &Cancellation::default(), |_, _| {}).unwrap()
}

fn changes(slot: &SlotFinds) -> Vec<Vec<GearChange>> {
    let all = slot.finds.iter();
    all.map(|find| changes_between(Some(&slot.worn), &find.item))
        .collect()
}

#[test]
fn every_find_is_measured_alone_on_the_worn_item() {
    let start = starter();
    let found = find_all(&start, SuggestOptions::default());
    assert_eq!(found.base_dps, combined_dps(&start.planner_input()));
    assert!(!found.slots.is_empty());
    for slot in &found.slots {
        assert_eq!(start.inventory[slot.slot].base_id, slot.worn.base_id);
        assert!(slot.finds.is_sorted_by(|a, b| a.dps >= b.dps));
        for (find, changes) in slot.finds.iter().zip(changes(slot)) {
            let mut next = start.clone();
            equip(&mut next, slot.slot, &find.item, false).unwrap();
            let dps = combined_dps(&next.planner_input());
            assert!((dps - find.dps).abs() <= dps * 1e-9);
            assert!(find.dps > found.base_dps);
            assert!(!changes.is_empty(), "{:?}", find.item);
        }
    }
    let best: Vec<f64> = found.slots.iter().map(|slot| slot.finds[0].dps).collect();
    assert!(best.is_sorted_by(|a, b| a >= b));
}

#[test]
fn a_gem_family_is_listed_once_in_its_best_socket() {
    let mut start = starter();
    let weapon = start.inventory.get_mut("weapon").unwrap();
    gear::set_socket_count(weapon, 2);
    assert_eq!(weapon.socket_count, 2);
    gear::set_socket(weapon, 0, Some("gem_chipped_skull")).unwrap();
    gear::set_socket(weapon, 1, Some("gem_angelic_gem")).unwrap();
    let found = find_all(&start, only(|o| o.sockets = true));
    let slot = &found.slots[0];
    let gems: Vec<String> = changes(slot)
        .into_iter()
        .filter_map(|changes| match changes.as_slice() {
            [GearChange::Socket { index, to, .. }] => {
                assert_eq!(*index, 0, "the skull gives nothing, so it goes first");
                to.clone()
            }
            _ => None,
        })
        .collect();
    assert!((1..=PER_KIND).contains(&gems.len()));
    let family = |id: &String| {
        let mut keys: Vec<String> = data::get_gem(id)
            .map(|gem| gem.stats.keys().cloned().collect())
            .unwrap_or_else(|| data::get_rune(id).unwrap().stats.keys().cloned().collect());
        keys.sort();
        keys
    };
    let families: HashSet<Vec<String>> = gems.iter().map(family).collect();
    assert_eq!(families.len(), gems.len(), "{gems:?}");
}

#[test]
fn a_full_unholy_item_swaps_the_affix_that_costs_least() {
    let mut start = starter();
    let mut boots = gear::make_item("boots_heroic_soulflaming_marchers").unwrap();
    let max = data::get_item(&boots.base_id).unwrap().max_affixes.unwrap();
    for id in [
        "random_unholy_experience_gain",
        "random_unholy_movement_speed",
        "random_unholy_all_resistances",
    ] {
        let _ = gear::add_affix(&mut boots, id);
    }
    assert_eq!(boots.affixes.len(), max as usize);
    equip(&mut start, "boots", &boots, false).unwrap();
    let found = find_all(&start, only(|o| o.affixes = true));
    let slot = found.slots.iter().find(|slot| slot.slot == "boots");
    let slot = slot.expect("Unholy affixes raise DPS");
    assert!(slot.finds.len() <= PER_KIND);
    for changes in changes(slot) {
        assert!(
            matches!(
                changes.as_slice(),
                [GearChange::Affix {
                    from: Some(_),
                    to: Some(_)
                }]
            ),
            "{changes:?}"
        );
    }
}

#[test]
fn common_items_look_for_the_strongest_tier_of_their_own_pool() {
    let mut start = starter();
    let weapon = &start.inventory["weapon"].clone();
    let base = data::get_item(&weapon.base_id).unwrap();
    let best = common_affixes(weapon, base);
    let damage = best
        .iter()
        .find(|affix| affix.group_id == "25_50_enhanced_damage")
        .expect("weapons roll enhanced damage");
    assert_eq!(gear::affix_tiers(&damage.id).len(), 5);
    let weaker = gear::affix_tiers(&damage.id)
        .into_iter()
        .find(|tier| tier.id != damage.id)
        .unwrap();
    let worn = start.inventory.get_mut("weapon").unwrap();
    gear::add_affix(worn, &weaker.id).unwrap();
    let upgraded = with_common_affix(&start.inventory["weapon"], damage, None);
    assert_eq!(upgraded.len(), 1);
    assert_eq!(upgraded[0].affixes.len(), 1);
    assert_eq!(upgraded[0].affixes[0].affix_id, damage.id);
    assert!(with_common_affix(&upgraded[0], damage, None).is_empty());
}

#[test]
fn ranks_to_look_for_are_those_of_the_main_skill() {
    let mut start = starter();
    let skill = start.active_skill_ids[0].clone();
    let ranks = data::get_affix("to_x_t5_anunnaki").unwrap();
    let raised = with_common_affix(&start.inventory["weapon"], ranks, Some(&skill));
    let [weapon] = &raised[..] else {
        panic!("{raised:?}");
    };
    assert_eq!(weapon.affixes[0].skill_id.as_ref(), Some(&skill));
    assert!(with_common_affix(weapon, ranks, Some(&skill)).is_empty());
    let base_dps = combined_dps(&start.planner_input());
    let plain = start.inventory["weapon"].clone();
    equip(&mut start, "weapon", weapon, false).unwrap();
    assert!(combined_dps(&start.planner_input()) > base_dps);

    // The same affix on another skill is a change too, and the change says so.
    let mut other = weapon.clone();
    other.affixes[0].skill_id = Some("meteor".into());
    let moved = with_common_affix(&other, ranks, Some(&skill));
    for (before, had) in [(&plain, None), (&other, Some("meteor"))] {
        let changes = changes_between(Some(before), &moved[0]);
        let [GearChange::Affix { from, to: Some(to) }] = &changes[..] else {
            panic!("{changes:?}");
        };
        let from = from.as_ref().and_then(|worn| worn.skill_id.as_deref());
        assert_eq!((from, to.skill_id.as_ref()), (had, Some(&skill)));
    }
}

#[test]
fn the_quality_to_look_for_has_the_most_affixes_and_the_tier_of_the_base() {
    for (id, quality) in [
        ("base_dagger_dagger", "quality_enhanced_damage_t2_quantum"),
        (
            "armors_normal_steel_armor",
            "quality_enhanced_defense_t2_quantum",
        ),
        ("armors_boneweave", "quality_enhanced_defense_t5_quantum"),
    ] {
        let base = data::get_item(id).unwrap();
        let offered = common_affixes(&gear::make_item(id).unwrap(), base);
        let mut ids: Vec<_> = offered.iter().map(|affix| affix.id.as_str()).collect();
        ids.retain(|id| id.starts_with("quality_"));
        assert_eq!(ids, [quality], "{id}");
    }
}

#[test]
fn a_better_quality_takes_the_place_of_the_worn_one() {
    let mut weapon = starter().inventory["weapon"].clone();
    let base = data::get_item(&weapon.base_id).unwrap();
    let superior = data::data()
        .affixes
        .values()
        .find(|affix| affix.name == "Superior" && gear::affix_allowed(base, affix, false))
        .expect("a common weapon can be Superior");
    let names = ["Superior", "Exceptional", "Astral", "Quantum"];
    let mut best = common_affixes(&weapon, base);
    best.retain(|affix| names.contains(&affix.name.as_str()));
    let [quantum] = best[..] else {
        panic!("one quality to look for: {best:?}");
    };
    assert_eq!(quantum.name, "Quantum");

    gear::add_affix(&mut weapon, &superior.id).unwrap();
    let better = with_common_affix(&weapon, quantum, None);
    let ids: Vec<_> = better[0]
        .affixes
        .iter()
        .map(|worn| &worn.affix_id)
        .collect();
    assert_eq!(ids, [&quantum.id]);
}

#[test]
fn empty_slots_and_kinds_left_out_have_no_finds() {
    let mut start = starter();
    assert!(!start.inventory.contains_key(HELMET));
    let found = find_all(&start, SuggestOptions::default());
    assert!(found.slots.iter().all(|slot| slot.slot != HELMET));
    assert!(find_all(&start, only(|_| {})).slots.is_empty());
    start.inventory.clear();
    assert!(find_all(&start, SuggestOptions::default()).slots.is_empty());
}

#[test]
fn a_cancelled_search_reports_an_error() {
    let cancellation = Cancellation::default();
    cancellation.cancel();
    let found = finds(
        &starter(),
        SuggestOptions::default(),
        &cancellation,
        |_, _| {},
    );
    assert!(found.is_err());
}

#[test]
fn a_worn_crystal_is_not_offered_again() {
    let mut start = starter();
    let armor = gear::make_item(FREE_SOCKET).unwrap();
    equip(&mut start, "armor", &armor, false).unwrap();
    let options = || only(|o| o.crystals = true);
    let first = find_all(&start, options());
    let armor = first.slots.iter().find(|slot| slot.slot == "armor");
    let worn = armor.unwrap().finds[0].item.forged_mods[0].affix_id.clone();
    // Without a pinned roll the crystal counts at the middle of its range.
    let armor = start.inventory.get_mut("armor").unwrap();
    gear::set_forge(armor, Some(&worn)).unwrap();

    let found = find_all(&start, options());

    let armor = found.slots.iter().find(|slot| slot.slot == "armor");
    let offered = armor.into_iter().flat_map(|slot| &slot.finds);
    let offered: Vec<_> = offered
        .map(|find| find.item.forged_mods[0].affix_id.clone())
        .collect();
    assert!(
        !offered.is_empty() && !offered.contains(&worn),
        "{offered:?}"
    );
}

#[test]
fn a_socket_the_item_can_open_is_offered_and_never_credited_to_the_crystal() {
    let mut start = starter();
    let armor = gear::make_item(FREE_SOCKET).unwrap();
    let open = armor.socket_count as usize;
    assert_eq!(gear::max_sockets(&armor) as usize, open + 1);
    equip(&mut start, "armor", &armor, false).unwrap();
    for index in 0..open {
        let armor = start.inventory.get_mut("armor").unwrap();
        gear::set_socket(armor, index, Some("gem_angelic_gem")).unwrap();
    }
    let options = only(|o| {
        o.sockets = true;
        o.crystals = true;
    });
    let search = Search {
        start: &start,
        options,
        cancellation: &Cancellation::default(),
        evaluations: AtomicU32::new(0),
    };
    let scores = search.scores(&start, search.dps(&start));
    let worn = &start.inventory["armor"];
    let added: Vec<(bool, usize)> = search
        .single_changes(worn, &scores)
        .iter()
        .flatten()
        .flatten()
        .filter_map(|item| {
            let changes = changes_between(Some(worn), item);
            let crystal = changes
                .iter()
                .any(|c| matches!(c, GearChange::Crystal { .. }));
            changes.into_iter().find_map(|change| match change {
                GearChange::Socket {
                    index, from: None, ..
                } => Some((crystal, index)),
                _ => None,
            })
        })
        .collect();
    assert!(added.contains(&(false, open)), "{added:?}");
    assert!(added.contains(&(true, open + 1)), "{added:?}");
    assert!(!added.contains(&(true, open)), "{added:?}");
}
