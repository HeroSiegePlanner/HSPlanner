//! The gear dialog's pickers, used the way a player does: clicks, typing and keys.
use super::choices::widest_effect;
use super::{GearView, Picker};
use crate::choice_list::Choice;
use crate::item_tooltip::description_without_value;
use crate::test_window::{DESKTOP, TestWindow, build_session};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{AppContext, Entity, Pixels, Role, Size, TestAppContext, point, px, size};
use hsplanner_build::gear;
use hsplanner_engine::calc::data;
use hsplanner_engine::calc::types::{EquippedItem, SocketType};
use hsplanner_ui::i18n::{tr, trf};
use std::ops::{Deref, DerefMut};

pub(super) const COOKING_CLEAVER: &str = "sword_unholy_stormflix_cooking_cleaver";
pub(super) const GEM_KINGS_CLEAVER: &str = "axe_heroic_gem_king_s_cleaver";
const SHORT_LISTS: [Picker; 4] = [
    Picker::RandomSkill,
    Picker::RandomElement,
    Picker::Subskill,
    Picker::Class,
];

pub(super) struct GearDialog<'a> {
    pub(super) gear: Entity<GearView>,
    pub(super) window: TestWindow<'a>,
}

impl<'a> Deref for GearDialog<'a> {
    type Target = TestWindow<'a>;

    fn deref(&self) -> &Self::Target {
        &self.window
    }
}

impl DerefMut for GearDialog<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.window
    }
}

impl<'a> GearDialog<'a> {
    /// The weapon slot's dialog, opened from a gear page that has `weapon` equipped.
    pub(super) fn open(weapon: Option<EquippedItem>, cx: &'a mut TestAppContext) -> Self {
        Self::open_at(DESKTOP, 1., weapon, cx)
    }

    pub(super) fn open_at(
        size: Size<Pixels>,
        zoom: f32,
        weapon: Option<EquippedItem>,
        cx: &'a mut TestAppContext,
    ) -> Self {
        let session = build_session(cx, |build| {
            let weapon = weapon.map(|item| ("weapon".to_owned(), item));
            build.inventory.extend(weapon);
        });
        let mut gear = None;
        let window = TestWindow::open(size, zoom, cx, |window, cx| {
            let view = cx.new(|cx| GearView::new(session, false, window, cx));
            gear = Some(view.clone());
            view
        });
        let mut dialog = Self {
            gear: gear.expect("the window builds the gear page"),
            window,
        };
        dialog.click("slot-weapon");
        dialog
    }

    pub(super) fn item(&self) -> Option<EquippedItem> {
        self.gear
            .read_with(self.window.cx, |gear, _| gear.candidate.clone())
    }

    pub(super) fn is_picking(&self) -> bool {
        self.gear.read_with(self.window.cx, |gear, _| gear.choosing)
    }

    /// Opens any picker over the item, as its button in the item window does.
    pub(super) fn choose(&mut self, picker: Picker) {
        let gear = self.gear.clone();
        self.act(|window, cx| {
            gear.update(cx, |gear, cx| gear.choose_picker(picker, window, cx));
        });
    }

    fn size(&mut self) -> Size<Pixels> {
        self.bounds("surface").size.map(|side| side.round())
    }

    fn rows<R>(&self, read: impl Fn(&Choice) -> R) -> Vec<R> {
        self.gear.read_with(self.window.cx, |gear, _| {
            gear.choices.rows().iter().map(read).collect()
        })
    }

    fn highlighted(&self) -> Option<String> {
        self.gear.read_with(self.window.cx, |gear, _| {
            gear.choices.current().map(|row| row.id.clone())
        })
    }

    fn has_icons(&self) -> bool {
        self.gear
            .read_with(self.window.cx, |gear, _| gear.choices.has_icons)
    }

    pub(super) fn names(&self) -> Vec<String> {
        self.rows(|row| row.label.clone())
    }

    fn socket(&self, index: usize) -> Option<String> {
        self.gear.read_with(self.window.cx, |gear, _| {
            gear.candidate.as_ref()?.socketed[index].clone()
        })
    }
}

/// The editor opens its Sockets card only for an item that already holds a gem.
pub(super) fn weapon(base_id: &str, gem: &str) -> Option<EquippedItem> {
    let mut item = gear::make_item(base_id).expect("a known item");
    gear::set_socket(&mut item, 0, Some(gem)).expect("a known gem");
    Some(item)
}

fn malice_sword() -> EquippedItem {
    let mut item = gear::make_item("base_sword_scimitar").expect("a known base");
    gear::apply_runeword(&mut item, "rw_malice").expect("a runeword for swords");
    item
}

fn socket_picker(cx: &mut TestAppContext) -> GearDialog<'_> {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("socket-pick-0");
    dialog
}

#[gpui_kit::test]
fn typing_right_after_opening_a_socket_searches_it(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    dialog.type_text("pristine sk");

    assert_eq!(dialog.names(), ["Pristine Skull"]);
}

#[gpui_kit::test]
fn the_typed_name_comes_before_other_groups_and_higher_tiers(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    // Many gems, in the group above the runes, have it in the "Cold" of their stats.
    dialog.type_text("ol");
    let left = |dialog: &mut GearDialog<'_>, id| dialog.window.bounds(id).left();
    assert_eq!(dialog.names()[0], "Ol");
    assert!(
        left(&mut dialog, "picker-group-Gems") < left(&mut dialog, "picker-group-Runes"),
        "the filters keep their places"
    );
    dialog.press("enter");
    assert_eq!(dialog.socket(0).as_deref(), Some("rune_ol"));

    dialog.click("socket-pick-0");
    dialog.type_text("ruby");
    assert_eq!(dialog.names()[..2], ["Ruby", "Pristine Ruby"]);
}

#[gpui_kit::test]
fn relics_need_neither_tabs_nor_a_rarity_header(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(None, cx);
    let header = |dialog: &GearDialog<'_>| {
        dialog
            .gear
            .read_with(dialog.window.cx, |gear, _| gear.rarity_header(0))
    };
    assert!(dialog.shows("items"));
    assert!(header(&dialog).is_some());

    dialog.press("escape");
    dialog.click("slot-relic_1");

    assert!(dialog.is_picking());
    assert!(!dialog.shows("items"));
    assert_eq!(header(&dialog), None);
}

#[gpui_kit::test]
fn an_empty_choice_lines_up_with_the_skill_icons(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);

    dialog.choose(Picker::Subskill);
    assert!(dialog.rows(|row| row.icon.is_some()).contains(&false));
    assert!(dialog.has_icons());

    dialog.choose(Picker::RandomElement);
    assert!(!dialog.has_icons());
}

#[gpui_kit::test]
fn the_best_gems_come_first_with_their_tier(cx: &mut TestAppContext) {
    let dialog = socket_picker(cx);

    let rows = dialog.rows(|row| (row.group, row.label.clone(), row.tier));
    let first_of = |group: &str| rows.iter().find(|row| row.0 == group).cloned();

    let best: Vec<&str> = rows.iter().take(12).map(|row| row.1.as_str()).collect();
    assert_eq!(
        best,
        [
            "Angelic Gem",
            "Chaos Gem",
            "Elemental Gem",
            "Moonstone Gem",
            "Pristine Amethyst",
            "Pristine Diamond",
            "Pristine Emerald",
            "Pristine Ruby",
            "Pristine Sapphire",
            "Pristine Skull",
            "Pristine Topaz",
            "Perfect Amethyst",
        ]
    );
    assert_eq!(
        first_of("Gems"),
        Some(("Gems", "Angelic Gem".into(), Some(5)))
    );
    assert_eq!(
        first_of("Jewels"),
        Some(("Jewels", "Clean Cut Jewel".into(), Some(5)))
    );
    assert_eq!(first_of("Runes"), Some(("Runes", "Fawn".into(), Some(4))));
    // Soulgems sit outside the tier ladder.
    assert!(
        rows.iter()
            .filter(|row| row.0 == "Soulgems")
            .all(|row| row.2.is_none())
    );
}

#[gpui_kit::test]
fn a_row_shows_what_the_gem_does_in_that_socket(cx: &mut TestAppContext) {
    let mut item = weapon(GEM_KINGS_CLEAVER, "gem_chipped_ruby").expect("a weapon");
    item.socket_types[1] = SocketType::Rainbow;
    let mut dialog = GearDialog::open(Some(item), cx);

    dialog.click("socket-pick-1");
    dialog.type_text("pristine ruby");

    assert_eq!(
        dialog.rows(|row| row.detail.clone()),
        ["+768 Additive Fire Damage · +5% Increased Attack Rating · \
          +30 Flat Fire Skill Damage · +10 Life After each Kill"]
    );
}

#[gpui_kit::test]
fn arrows_and_enter_pick_a_gem_and_return_to_the_item(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    // Amethyst, Diamond, Emerald, Ruby: past the top the highlight stays put.
    dialog.type_text("pristine");
    for key in ["up", "down", "down", "down", "enter"] {
        dialog.press(key);
    }

    assert_eq!(dialog.socket(0).as_deref(), Some("gem_pristine_ruby"));
    assert!(!dialog.is_picking());
    assert!(dialog.is_open(), "Enter must not close the dialog");
}

#[gpui_kit::test]
fn enter_right_after_opening_keeps_the_gem_in_the_socket(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    dialog.press("enter");

    assert_eq!(dialog.socket(0).as_deref(), Some("gem_chipped_ruby"));
    assert!(!dialog.is_picking());
}

#[gpui_kit::test]
fn enter_before_searching_does_not_replace_the_item(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("change-item");

    dialog.press("enter");

    assert!(dialog.is_picking());
    assert_eq!(dialog.socket(0).as_deref(), Some("gem_chipped_ruby"));
}

#[gpui_kit::test]
fn the_runeword_list_opens_on_the_word_in_the_sockets(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(Some(malice_sword()), cx);

    dialog.click("pick-runeword");

    assert_eq!(dialog.highlighted().as_deref(), Some("rw_malice"));
}

#[gpui_kit::test]
fn enter_in_the_runeword_list_keeps_a_rune_changed_since_the_import(cx: &mut TestAppContext) {
    let mut item = malice_sword();
    item.runeword_id = Some("rw_malice".to_owned());
    gear::set_socket(&mut item, 2, Some("rune_ist")).expect("a known rune");
    let mut dialog = GearDialog::open(Some(item), cx);
    dialog.click("expand-all");
    dialog.click("pick-runeword");

    dialog.press("enter");

    assert_eq!(dialog.socket(2).as_deref(), Some("rune_ist"));
}

#[gpui_kit::test]
fn a_search_that_matches_every_row_highlights_the_first(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(GEM_KINGS_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("socket-pick-1");
    dialog.click("picker-group-Soulgems");
    let first = dialog.rows(|row| row.id.clone()).swap_remove(0);

    dialog.type_text("soul");
    dialog.press("enter");

    assert_eq!(dialog.socket(1), Some(first));
}

#[gpui_kit::test]
fn a_click_on_a_blank_area_gives_the_keys_back_to_the_search(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(GEM_KINGS_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("socket-pick-1");
    dialog.press("tab");

    dialog.act(|window, cx| {
        let filter = window.find("picker-group-Soulgems").bounds();
        let blank = point(filter.right() + px(100.), filter.center().y);
        window.drag(blank, blank, cx);
    });
    dialog.press("down");
    dialog.press("enter");

    assert_eq!(dialog.socket(1).as_deref(), Some("gem_angelic_gem"));
}

#[gpui_kit::test]
fn an_arrow_key_starts_at_the_first_gem_of_an_empty_socket(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(GEM_KINGS_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("socket-pick-1");

    dialog.press("down");
    dialog.press("enter");

    assert_eq!(dialog.socket(1).as_deref(), Some("gem_angelic_gem"));
}

#[gpui_kit::test]
fn escape_leaves_the_picker_with_the_draft_and_only_then_the_dialog(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);
    dialog.type_text("pristine ruby");
    dialog.press("enter");
    dialog.click("socket-pick-0");

    dialog.press("escape");
    assert!(dialog.is_open());
    assert!(!dialog.is_picking());
    assert_eq!(dialog.socket(0).as_deref(), Some("gem_pristine_ruby"));

    dialog.press("escape");
    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn escape_on_a_filter_leaves_the_picker_too(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    dialog.press("tab");
    dialog.press("tab");
    assert_eq!(
        dialog.act(|window, _| window.find("picker-group-all").focused()),
        Some(true)
    );
    dialog.press("escape");

    assert!(dialog.is_open());
    assert!(!dialog.is_picking());
}

#[gpui_kit::test]
fn leaving_a_socket_gives_focus_back_to_its_button(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    dialog.press("escape");

    assert_eq!(
        dialog.act(|window, _| window.find("socket-pick-0").focused()),
        Some(true)
    );
}

#[gpui_kit::test]
fn escape_still_reaches_the_dialog_after_the_item_picker(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("change-item");

    dialog.press("escape");
    assert!(dialog.is_open());
    assert!(!dialog.is_picking());

    dialog.press("escape");
    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn the_close_button_closes_the_dialog_from_a_picker(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);

    dialog.click("close");

    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn an_empty_slot_has_no_item_to_go_back_to(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(None, cx);
    assert!(dialog.is_picking());
    assert!(!dialog.shows("back-to-configure"));

    dialog.press("escape");

    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn a_removed_item_can_still_be_applied_after_browsing_others(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("unequip-item");
    dialog.click("choose-empty-item");

    dialog.click("back-to-configure");
    dialog.click("apply-item");

    let weapon = dialog.gear.read_with(dialog.window.cx, |gear, cx| {
        gear.session
            .read(cx)
            .snapshot()
            .inventory
            .get("weapon")
            .cloned()
    });
    assert!(weapon.is_none());
}

#[gpui_kit::test]
fn a_picker_hides_the_buttons_that_act_on_the_item(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    assert!(dialog.shows("apply-item") && dialog.shows("revert-item"));

    dialog.click("socket-pick-0");
    assert!(!dialog.shows("apply-item") && !dialog.shows("revert-item"));

    dialog.click("back-to-configure");
    assert!(dialog.shows("apply-item") && dialog.shows("revert-item"));
}

#[gpui_kit::test]
fn socket_filters_count_matches_and_narrow_the_list(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);
    assert_eq!(dialog.label("picker-group-all"), "All 107");
    assert_eq!(dialog.label("picker-group-Gems"), "Gems 46");
    assert_eq!(dialog.label("picker-group-Jewels"), "Jewels 15");
    assert_eq!(dialog.label("picker-group-Runes"), "Runes 37");
    assert_eq!(dialog.label("picker-group-Soulgems"), "Soulgems 9");

    dialog.click("picker-group-Runes");
    assert_eq!(dialog.names().len(), 37);
    assert!(dialog.rows(|row| row.group).iter().all(|g| *g == "Runes"));

    // The search keeps focus, and the counts say where its matches are.
    dialog.type_text("pristine");
    assert!(dialog.names().is_empty());
    assert_eq!(dialog.label("picker-group-Gems"), "Gems 7");
    assert_eq!(dialog.label("picker-group-Runes"), "Runes 0");

    dialog.click("picker-group-all");
    assert_eq!(dialog.names().len(), 7);
}

#[gpui_kit::test]
fn a_reopened_socket_picker_starts_without_a_filter(cx: &mut TestAppContext) {
    let mut dialog = socket_picker(cx);
    dialog.click("picker-group-Runes");

    dialog.click("back-to-configure");
    dialog.click("socket-pick-0");

    assert_eq!(dialog.names().len(), 107);
}

#[gpui_kit::test]
fn the_way_back_sits_beside_the_search(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);

    for picker in ["socket-pick-0", "change-item"] {
        dialog.click(picker);
        let (search, back) = dialog.act(|window, _| {
            let fields = window.within("surface").find_all_by_role(Role::TextInput);
            (
                fields[0].bounds(),
                window.find("back-to-configure").bounds(),
            )
        });
        assert!(
            back.top() < search.center().y && search.center().y < back.bottom(),
            "{picker}: {search:?} {back:?}"
        );
        dialog.press("escape");
    }
}

#[gpui_kit::test]
fn every_list_is_equally_wide_and_the_short_ones_get_a_smaller_window(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    let item = dialog.size();
    assert_eq!(item.width, px(1180.));

    for picker in [
        Picker::Items,
        Picker::Stash,
        Picker::Socket(0),
        Picker::Runeword,
        Picker::Affix,
        Picker::Forge,
        Picker::Augment,
    ] {
        dialog.choose(picker);
        assert_eq!(dialog.size(), size(px(760.), item.height), "{picker:?}");
    }
    for picker in SHORT_LISTS {
        dialog.choose(picker);
        assert_eq!(dialog.size(), size(px(560.), px(520.)), "{picker:?}");
    }
}

#[gpui_kit::test]
fn a_short_list_starts_with_the_empty_choice_and_marks_it_as_the_current_one(
    cx: &mut TestAppContext,
) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);

    for picker in SHORT_LISTS {
        dialog.choose(picker);
        assert_eq!(dialog.rows(|row| row.id.clone())[0], "", "{picker:?}");
        assert_eq!(dialog.highlighted().as_deref(), Some(""), "{picker:?}");
    }
}

#[gpui_kit::test]
fn a_runeword_says_its_runes_and_stats_and_is_found_by_both(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(Some(malice_sword()), cx);
    dialog.choose(Picker::Runeword);
    let malice = |dialog: &GearDialog| {
        let rows = dialog.rows(|row| (row.label.clone(), row.note.clone(), row.detail.clone()));
        rows.into_iter().find(|row| row.0 == "Malice")
    };

    let (_, runes, stats) = malice(&dialog).expect("a runeword for swords");
    assert_eq!(runes, "Uth · Ol · Eth");
    assert!(stats.contains("+[150-220]% Enhanced Damage"), "{stats}");

    dialog.type_text("eth uth");
    assert!(malice(&dialog).is_some());
    let notes = dialog.rows(|row| row.note.clone());
    assert!(
        notes
            .iter()
            .all(|runes| runes.contains("Uth") && runes.contains("Eth")),
        "{notes:?}"
    );

    dialog.choose(Picker::Runeword);
    dialog.type_text("open wounds");
    assert!(malice(&dialog).is_some());
}

#[gpui_kit::test]
fn an_affix_says_what_its_tiers_reach_and_is_found_by_a_tier_name(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item("base_sword_scimitar").ok(), cx);
    dialog.choose(Picker::Affix);
    let physical = (
        "+[3-24] to Flat Physical Damage".to_owned(),
        trf("jewelry.tiers_count", &[("count", "5".into())]),
    );

    let rows = dialog.rows(|row| (row.label.clone(), row.note.clone()));
    assert!(rows.contains(&physical), "{rows:?}");

    dialog.type_text("ferocious");
    assert_eq!(
        dialog.rows(|row| (row.label.clone(), row.note.clone())),
        [physical]
    );
}

#[::core::prelude::v1::test]
fn the_tiers_of_a_cast_reach_its_level_and_not_its_chance() {
    let struck = data::get_affix("chance_when_struck_to_cast_x_level_x_t1_juggernaut_s");
    assert_eq!(
        widest_effect(struck.expect("a known affix")),
        "[3-6]% Chance when Struck to cast Random Skill Level [3-50]"
    );
}

#[gpui_kit::test]
fn affixes_are_sorted_by_their_stat_in_groups_that_filter_the_list(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item("base_sword_scimitar").ok(), cx);
    dialog.choose(Picker::Affix);

    let stat = |label: &str| {
        let stat = description_without_value(label).to_lowercase();
        stat.strip_prefix("to ").unwrap_or(&stat).to_owned()
    };
    let rows = dialog.rows(|row| (row.group, stat(&row.label)));
    let mut groups: Vec<&str> = rows.iter().map(|row| row.0).collect();
    groups.dedup();
    assert_eq!(groups, ["Prefixes", "Suffixes", "Other"]);
    for pair in rows.windows(2).filter(|pair| pair[0].0 == pair[1].0) {
        assert!(pair[0].1 <= pair[1].1, "{pair:?}");
    }
    assert_eq!(
        dialog.label("picker-group-all"),
        format!("All {}", rows.len())
    );

    dialog.click("picker-group-Suffixes");
    let shown = dialog.rows(|row| row.group);
    assert!(shown.len() > 1 && shown.iter().all(|group| *group == "Suffixes"));
}

#[gpui_kit::test]
fn a_crystal_shows_its_name_only_when_the_effect_does_not_say_it(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.choose(Picker::Forge);

    let rows = dialog.rows(|row| (row.label.clone(), row.note.clone()));
    for (effect, name) in [
        ("+[10-25] to All Attributes", ""),
        ("+[15-25]% Ignore Fire Resistance", "Pierce Fire"),
    ] {
        assert!(rows.contains(&(effect.into(), name.into())), "{rows:?}");
    }
    assert!(
        !dialog.shows("picker-group-all"),
        "one group needs no filter"
    );

    dialog.type_text("pierce fire");
    assert_eq!(dialog.names(), ["+[15-25]% Ignore Fire Resistance"]);
}

#[gpui_kit::test]
fn an_augment_says_what_it_gives_from_the_first_level_to_the_last(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.choose(Picker::Augment);

    let rows = dialog.rows(|row| (row.id.clone(), row.detail.clone()));
    for (id, stat) in [
        ("artful_dodger", "+[8-56]% Enhanced Damage"),
        ("berserkers_rage", "-[6-30]% All Resistances"),
    ] {
        let (_, detail) = rows.iter().find(|row| row.0 == id).expect("an augment");
        assert!(detail.contains(stat), "{detail}");
    }
}

#[gpui_kit::test]
fn skills_are_grouped_by_class_only_when_the_build_has_none(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    let list = |dialog: &mut GearDialog, class: Option<&str>| {
        let session = dialog
            .gear
            .read_with(dialog.window.cx, |gear, _| gear.session.clone());
        session.update(dialog.window.cx, |session, _| {
            session.edit(|draft| draft.snapshot.class_id = class.map(Into::into));
        });
        dialog.choose(Picker::Subskill);
        dialog.rows(|row| row.group)
    };

    let all = list(&mut dialog, None);
    assert_eq!(all[0], "", "the empty choice belongs to no class");
    assert!(all.contains(&"Pyromancer") && all.contains(&"Viking"));
    assert!(!dialog.shows("picker-group-all"), "24 filters are no help");

    let own = list(&mut dialog, Some("pyromancer"));
    assert!(own.len() > 1 && own.iter().all(|group| group.is_empty()));
}

#[gpui_kit::test]
fn a_stash_with_nothing_to_offer_says_why(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    let reason = |dialog: &mut GearDialog| {
        dialog.choose(Picker::Stash);
        dialog
            .gear
            .read_with(dialog.window.cx, |gear, cx| gear.no_items_text(cx))
    };
    let session = dialog
        .gear
        .read_with(dialog.window.cx, |gear, _| gear.session.clone());
    let stash = |dialog: &mut GearDialog, base: &str| {
        let item = gear::make_item(base).expect("a known item");
        session.update(dialog.window.cx, |session, _| {
            session.edit(|draft| gear::stash(draft, &item));
        });
    };

    assert_eq!(reason(&mut dialog), tr("gear.stash_empty"));
    stash(&mut dialog, "potion_satanic_blood_of_spartan");
    assert_eq!(reason(&mut dialog), tr("gear.stash_no_fit"));
    stash(&mut dialog, COOKING_CLEAVER);
    assert_eq!(reason(&mut dialog), tr("gear.no_items_match"));
}

#[gpui_kit::test]
fn arrows_and_enter_pick_an_item_too(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(None, cx);

    dialog.type_text("sword");
    let third = dialog.gear.read_with(dialog.window.cx, |gear, _| {
        gear.item_rows[gear.visible_items[2]].id.clone()
    });
    dialog.press("down");
    dialog.press("down");
    dialog.press("enter");

    let base = dialog.gear.read_with(dialog.window.cx, |gear, _| {
        gear.candidate.as_ref().map(|item| item.base_id.clone())
    });
    assert_eq!(base, Some(third));
    assert!(!dialog.is_picking());
}
