//! The item window itself: small windows, an unchanged item, rolls, sections and button names.
use super::Picker;
use super::picker_tests::{COOKING_CLEAVER, GEM_KINGS_CLEAVER, GearDialog, weapon};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{Pixels, ScrollDelta, Size, TestAppContext, point, px, size};
use hsplanner_build::gear;
use hsplanner_engine::calc::types::{EquippedAffix, EquippedItem};

const BLOOD_MOON: &str = "sword_heroic_blood_moon_crescent";
const HELMET: &str = "helmet_angelic_lucifers_crown";
const STRIKING: &str = "chance_when_striking_to_cast_x_level_x_t5_brute_s";
const DESKTOP: Size<Pixels> = size(px(1440.), px(960.));
const SMALLEST: Size<Pixels> = size(px(960.), px(600.));
const ITEM_ACTIONS: [&str; 4] = [
    "item-text-edit",
    "stash-item",
    "change-item",
    "unequip-item",
];
const SECTION_ACTIONS: [&str; 5] = [
    "expand-all",
    "collapse-all",
    "sockets-minus",
    "sockets-plus",
    "socket-clear-0",
];

fn gem_cleaver(window: Size<Pixels>, zoom: f32, cx: &mut TestAppContext) -> GearDialog<'_> {
    let item = weapon(GEM_KINGS_CLEAVER, "gem_chipped_ruby");
    GearDialog::open_at(window, zoom, item, cx)
}

fn every_command_is_in_view(mut dialog: GearDialog) {
    let (surface, comparison) = (dialog.bounds("surface"), dialog.bounds("comparison"));
    for id in ITEM_ACTIONS.into_iter().chain(SECTION_ACTIONS) {
        let button = dialog.bounds(id);
        assert!(
            surface.left() <= button.left() && button.right() <= surface.right(),
            "{id} is cut: {button:?} in {surface:?}"
        );
        assert!(
            !button.intersects(&comparison),
            "{id} lies under the comparison: {button:?} and {comparison:?}"
        );
    }
}

#[gpui_kit::test]
fn the_smallest_window_shows_every_command(cx: &mut TestAppContext) {
    every_command_is_in_view(gem_cleaver(SMALLEST, 1., cx));
}

#[gpui_kit::test]
fn a_doubled_zoom_shows_every_command(cx: &mut TestAppContext) {
    every_command_is_in_view(gem_cleaver(DESKTOP, 2., cx));
}

#[gpui_kit::test]
fn a_zoomed_window_scrolls_from_the_item_to_the_whole_comparison(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 2., cx);
    assert!(dialog.bounds("socket-pick-0").bottom() < dialog.bounds("comparison").top());

    dialog.act(|window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), px(-50_000.)));
        window.scroll("gear-editor", down, cx);
    });

    let (comparison, footer) = (dialog.bounds("comparison"), dialog.bounds("apply-item"));
    assert!(comparison.bottom() <= footer.top(), "{comparison:?}");
}

/// Only the planner tab on screen calculates.
fn calculate(dialog: &mut GearDialog) {
    dialog
        .gear
        .update(dialog.window.cx, |gear, cx| gear.set_active(true, cx));
}

fn scroll_down(dialog: &mut GearDialog) {
    dialog.act(|window, cx| {
        let down = ScrollDelta::Pixels(point(px(0.), px(-100.)));
        window.scroll("gear-editor", down, cx);
    });
}

#[gpui_kit::test]
fn going_back_from_a_list_keeps_the_place_in_the_item(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 2., cx);
    let start = dialog.bounds("socket-pick-0").top();
    scroll_down(&mut dialog);
    let scrolled = dialog.bounds("socket-pick-0").top();
    assert!(scrolled < start);

    dialog.click("socket-pick-0");
    assert!(dialog.is_picking());
    dialog.press("escape");

    assert_eq!(dialog.bounds("socket-pick-0").top(), scrolled);
}

#[gpui_kit::test]
fn another_item_starts_at_its_top(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 2., cx);
    let start = dialog.bounds("change-item").top();
    scroll_down(&mut dialog);

    dialog.choose(Picker::Items);
    dialog.press("down");
    dialog.press("enter");

    assert!(!dialog.is_picking());
    assert_eq!(dialog.bounds("change-item").top(), start);
}

#[gpui_kit::test]
fn an_error_stays_beside_apply_wherever_the_item_is_scrolled(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open_at(DESKTOP, 2., gear::make_item(HELMET).ok(), cx);
    calculate(&mut dialog);
    scroll_down(&mut dialog);

    let (error, apply) = (dialog.bounds("item-error"), dialog.bounds("apply-item"));

    assert!(error.right() <= apply.left(), "{error:?} {apply:?}");
    assert!(error.top() < apply.bottom() && apply.top() < error.bottom());
}

/// An empty slot with one item of a long-named set chosen for it.
fn choose_set_sword(size: Size<Pixels>, cx: &mut TestAppContext) -> GearDialog<'_> {
    let mut dialog = GearDialog::open_at(size, 1., None, cx);
    dialog.type_text("Steve's Mighty Sword");
    dialog.press("enter");
    dialog
}

#[gpui_kit::test]
fn the_selected_card_counts_its_set_as_after_apply(cx: &mut TestAppContext) {
    let mut dialog = choose_set_sword(DESKTOP, cx);

    assert_eq!(dialog.label("section-count"), "1/6 pieces");
}

#[gpui_kit::test]
fn a_long_set_name_keeps_the_count_inside_the_card(cx: &mut TestAppContext) {
    let mut dialog = choose_set_sword(SMALLEST, cx);

    let (card, count) = (
        dialog.bounds("compare-after-card"),
        dialog.bounds("section-count"),
    );

    assert!(count.right() <= card.right(), "{count:?} in {card:?}");
}

#[gpui_kit::test]
fn an_unchanged_item_is_shown_once_with_nothing_to_apply(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 1., cx);
    calculate(&mut dialog);
    assert!(dialog.is_disabled("apply-item") && dialog.is_disabled("revert-item"));
    assert!(dialog.shows("compare-selected-card") && !dialog.shows("compare-before-card"));
    assert!(!dialog.shows("verdict"));

    dialog.click("socket-clear-0");
    assert!(!dialog.is_disabled("apply-item") && !dialog.is_disabled("revert-item"));
    assert!(dialog.shows("compare-before-card") && dialog.shows("compare-after-card"));
    assert!(dialog.shows("verdict"));

    dialog.click("revert-item");
    assert!(dialog.is_disabled("apply-item") && dialog.is_disabled("revert-item"));
}

#[gpui_kit::test]
fn a_fresh_item_opens_on_what_there_is_to_fill_in(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item(COOKING_CLEAVER).ok(), cx);

    assert!(dialog.shows("socket-pick-0"));
    assert!(dialog.shows("roll-control-implicit:enhanced_damage"));
}

#[gpui_kit::test]
fn every_roll_slider_starts_and_ends_at_the_same_place(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item(COOKING_CLEAVER).ok(), cx);

    let [a, b, c] = [
        "roll-control-implicit:enhanced_damage",
        "roll-control-implicit:fire_skills",
        "roll-control-implicit:flat_fire_skill_damage",
    ]
    .map(|id| dialog.bounds(id));

    assert!(a.left() == b.left() && b.left() == c.left());
    assert!(
        a.right() == b.right() && b.right() == c.right(),
        "{a:?} {b:?} {c:?}"
    );
}

#[gpui_kit::test]
fn a_filled_and_an_empty_socket_are_equally_wide(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 1., cx);

    let (filled, empty) = (
        dialog.bounds("socket-pick-0"),
        dialog.bounds("socket-pick-1"),
    );

    assert_eq!(
        (filled.left(), filled.right()),
        (empty.left(), empty.right())
    );
}

#[gpui_kit::test]
fn one_click_opens_the_list_of_a_single_choice(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item(BLOOD_MOON).ok(), cx);

    dialog.click("random_skill_element");

    assert!(dialog.is_picking());
}

#[gpui_kit::test]
fn one_click_opens_the_runewords_of_a_plain_item(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item("base_sword_scimitar").ok(), cx);

    dialog.click("pick-runeword");

    assert!(dialog.is_picking());
}

fn rolled(affix: &str) -> Option<EquippedItem> {
    let mut item = gear::make_item("base_sword_scimitar").expect("a known base");
    gear::add_affix(&mut item, affix).expect("an affix for swords");
    Some(item)
}

fn first_affix(dialog: &GearDialog) -> EquippedAffix {
    dialog.item().expect("an item").affixes.remove(0)
}

#[gpui_kit::test]
fn the_skill_an_affix_rolled_is_picked_in_its_row(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(rolled("to_x_t4_atlantis"), cx);
    let label = |dialog: &mut GearDialog| dialog.label("affix-skill-0");
    assert_eq!(label(&mut dialog), "to Random Skill (Atlantis): Pick…");

    // The list then opens on the picked skill; "No skill" takes it back.
    for (typed, picked, named) in [
        ("meteor", Some("meteor"), "to Meteor (Atlantis): Change…"),
        ("", Some("meteor"), "to Meteor (Atlantis): Change…"),
        ("no skill", None, "to Random Skill (Atlantis): Pick…"),
    ] {
        dialog.click("affix-skill-0");
        dialog.type_text(typed);
        dialog.press("enter");

        assert!(!dialog.is_picking());
        assert_eq!(first_affix(&dialog).skill_id.as_deref(), picked);
        assert_eq!(label(&mut dialog), named);
    }
}

#[gpui_kit::test]
fn a_cast_lists_its_own_skills_and_rolls_its_chance(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(rolled(STRIKING), cx);
    dialog.click("affix-skill-0");
    let names = dialog.names();
    assert!(names.iter().any(|name| name == "Meteor"));
    assert!(names.iter().all(|name| name != "Frost Sunder"));
    dialog.press("escape");

    let [chance, level] =
        ["roll-control-affix-chance-0", "roll-control-affix-roll-0"].map(|id| dialog.bounds(id));
    assert!(chance.left() == level.left() && chance.right() == level.right());

    dialog.click("roll-control-affix-chance-0");
    for (key, kept) in [("end", None), ("home", Some(3.)), ("right", Some(4.))] {
        dialog.press(key);
        let affix = first_affix(&dialog);
        assert_eq!((affix.chance, affix.affix_id.as_str()), (kept, STRIKING));
    }
}

#[gpui_kit::test]
fn the_smallest_window_shows_the_whole_text_of_a_cast(cx: &mut TestAppContext) {
    let mut slider_below_the_button = |window| {
        let mut dialog = GearDialog::open_at(window, 1., rolled(STRIKING), cx);
        let slider = dialog.bounds("roll-control-affix-chance-0");
        slider.top() - dialog.bounds("affix-skill-0").bottom()
    };

    let wide = slider_below_the_button(DESKTOP);
    let narrow = slider_below_the_button(SMALLEST);

    // A text cut to one line would leave the row as low as in a wide window.
    assert!(narrow > wide, "{narrow:?} and {wide:?}");
}

#[gpui_kit::test]
fn an_affix_rolled_anew_starts_at_its_highest_chance(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(rolled(STRIKING), cx);
    dialog.click("roll-control-affix-chance-0");
    dialog.press("home");

    dialog.click("affix-remove-0");
    assert!(!dialog.shows("roll-control-affix-chance-0"));
    dialog.choose(Picker::Affix);
    dialog.type_text("when striking");
    dialog.press("enter");

    assert_eq!(first_affix(&dialog).chance, None);
    let shown = dialog.gear.read_with(dialog.window.cx, |gear, cx| {
        let slider = &gear.sliders["affix-chance-0"];
        slider.state.read(cx).value().start()
    });
    assert_eq!(shown, 8.);
}

#[gpui_kit::test]
fn stars_are_set_and_taken_off_in_one_click(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(gear::make_item(COOKING_CLEAVER).ok(), cx);

    dialog.click("star-3");
    assert_eq!(dialog.item().and_then(|item| item.stars), Some(3));

    dialog.click("star-3");
    assert_eq!(dialog.item().and_then(|item| item.stars), Some(2));
}

#[gpui_kit::test]
fn the_stash_button_says_when_this_item_is_already_there(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 1., cx);
    assert_eq!(dialog.label("stash-item"), "Save to stash");

    dialog.click("stash-item");
    assert_eq!(dialog.label("stash-item"), "In stash");
    assert!(dialog.is_disabled("stash-item"));

    dialog.click("socket-clear-0");
    assert_eq!(dialog.label("stash-item"), "Save to stash");
    assert!(!dialog.is_disabled("stash-item"));
}

#[gpui_kit::test]
fn an_emptied_slot_has_one_button_that_chooses_an_item(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 1., cx);

    dialog.click("unequip-item");
    assert!(!dialog.shows("change-item"));
    dialog.click("choose-empty-item");

    assert!(dialog.is_picking());
}

#[gpui_kit::test]
fn removing_the_item_comes_after_the_other_commands(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 1., cx);

    let starts = ITEM_ACTIONS.map(|id| dialog.bounds(id).left());

    assert!(starts.is_sorted(), "{starts:?}");
}

#[gpui_kit::test]
fn glyph_buttons_have_a_name(cx: &mut TestAppContext) {
    let mut dialog = GearDialog::open(weapon(COOKING_CLEAVER, "gem_chipped_ruby"), cx);
    dialog.click("star-2");

    let unnamed: Vec<_> = [
        "sockets-minus",
        "sockets-plus",
        "socket-type-0",
        "socket-clear-0",
        "star-1",
        "stars-clear",
    ]
    .into_iter()
    .filter(|id| dialog.label(*id).chars().count() < 3)
    .collect();

    assert_eq!(unnamed, Vec::<&str>::new());
}

#[gpui_kit::test]
fn escape_closes_a_stashed_item_opened_over_an_empty_slot(cx: &mut TestAppContext) {
    let mut dialog = gem_cleaver(DESKTOP, 1., cx);
    dialog.click("stash-item");
    dialog.press("escape");
    let session = dialog
        .gear
        .read_with(dialog.window.cx, |gear, _| gear.session.clone());
    dialog.act(|_, cx| {
        session.update(cx, |session, cx| {
            session.edit(|draft| draft.snapshot.inventory.clear());
            cx.notify();
        })
    });

    dialog.click("equip-weapon");
    assert!(dialog.is_open() && !dialog.is_picking());
    dialog.press("escape");

    assert!(!dialog.is_open());
}
