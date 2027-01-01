use crate::item_tooltip::ALT_CHECK;
use crate::test_window::{TestWindow, build_session};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext, EmptyView, InputEvent, Modifiers, ModifiersChangedEvent, Pixels, Size,
    TestAppContext, px, size,
};
use hsplanner_build::{BuildSnapshot, gear};

/// Tall enough for a row of every list at once.
const WINDOW: Size<Pixels> = size(px(1440.), px(1600.));
const STONE: &str = "amulet_heroic_philosopher_s_stone";
const SPEAR: &str = "base_polearm_spear";
const BOOTS: &str = "boots_heroic_grimbone_s_marchers";
const FEATHER: &str = "charm_satanic_crow_s_feather";
/// The longest odds of all.
const CROWN: &str = "helmet_angelic_lucifers_crown";
const ODDS_IN_CARD: &str = "section-Drop sources";

fn worn(snapshot: &mut BuildSnapshot) {
    for (slot, id) in [("weapon", SPEAR), ("amulet", STONE)] {
        let item = gear::make_item(id).unwrap();
        snapshot.inventory.insert(slot.into(), item);
    }
}

fn open<'a>(edit: fn(&mut BuildSnapshot), cx: &'a mut TestAppContext) -> TestWindow<'a> {
    let session = build_session(cx, edit);
    let mut window = TestWindow::open(WINDOW, 1., cx, |_, cx| cx.new(|_| EmptyView));
    window.act(|window, cx| super::open(&session, window, cx));
    window
}

fn open_build<'a>(edit: fn(&mut BuildSnapshot), cx: &'a mut TestAppContext) -> TestWindow<'a> {
    let mut window = open(edit, cx);
    window.click("gear-drops-build");
    window
}

fn hold_alt(alt: bool, window: &mut TestWindow) {
    window.act(|window, cx| {
        let event = ModifiersChangedEvent {
            modifiers: Modifiers {
                alt,
                ..Default::default()
            },
            ..Default::default()
        };
        window.dispatch_event(event.to_platform_input(), cx);
    });
    window.cx.executor().advance_clock(ALT_CHECK);
    window.cx.run_until_parked();
}

/// What the last frame shows, without drawing one as `TestWindow` does.
fn already_shows(id: &'static str, window: &mut TestWindow) -> bool {
    let handle = window.cx.windows()[0];
    let shows = |window: &mut gpui_kit::Window| window.try_find(id).is_some();
    let shown = window
        .cx
        .update_window(handle, |_, window, _| shows(window));
    shown.expect("the window is open")
}

#[gpui_kit::test]
fn the_window_opens_on_everything_that_drops(cx: &mut TestAppContext) {
    let mut window = open(|_| {}, cx);
    assert!(window.shows(format!("gear-drops-{CROWN}")));

    window.click("gear-drops-build");
    assert!(!window.shows(format!("gear-drops-{CROWN}")));

    window.click("gear-drops-all");
    assert!(window.shows(format!("gear-drops-{CROWN}")));
}

#[gpui_kit::test]
fn typing_right_away_finds_items_by_name_place_and_boss(cx: &mut TestAppContext) {
    let mut window = open(|_| {}, cx);

    window.type_text("lucifer crown");
    assert!(window.shows(format!("gear-drops-{CROWN}")));

    for _ in 0.."lucifer crown".len() {
        window.press("backspace");
    }
    window.type_text("captain grimtide");
    assert!(window.shows("gear-drops-bosses"));
    assert!(window.shows("gear-drops-s10_captains_anchor"));
    assert!(!window.shows(format!("gear-drops-{CROWN}")));

    window.type_text(" nowhere");
    assert!(!window.shows("gear-drops-bosses"));
}

#[gpui_kit::test]
fn a_place_inside_a_whole_act_is_found_too(cx: &mut TestAppContext) {
    let mut window = open_build(worn, cx);
    window.type_text("sand cave");
    assert!(window.shows(format!("gear-drops-{STONE}")));
    assert!(!window.shows(format!("gear-drops-{SPEAR}")));
}

#[gpui_kit::test]
fn page_down_scrolls_the_list_from_the_search_field(cx: &mut TestAppContext) {
    let mut window = open(|_| {}, cx);
    assert!(window.shows(format!("gear-drops-{CROWN}")));
    window.press("pagedown");
    window.press("pagedown");
    assert!(!window.shows(format!("gear-drops-{CROWN}")));
}

#[gpui_kit::test]
fn alt_adds_the_odds_to_an_item_card_under_a_still_pointer(cx: &mut TestAppContext) {
    let mut window = open(|_| {}, cx);
    window.hover(format!("gear-drops-name-{CROWN}"));
    assert!(!window.shows(ODDS_IN_CARD));

    hold_alt(true, &mut window);
    assert!(already_shows(ODDS_IN_CARD, &mut window));

    hold_alt(false, &mut window);
    assert!(!already_shows(ODDS_IN_CARD, &mut window));
}

#[gpui_kit::test]
fn a_card_opened_with_alt_held_shows_the_odds_at_once(cx: &mut TestAppContext) {
    let mut window = open(|_| {}, cx);
    hold_alt(true, &mut window);
    window.hover(format!("gear-drops-name-{CROWN}"));
    assert!(window.shows(ODDS_IN_CARD));
}

#[gpui_kit::test]
fn each_list_stands_under_its_own_heading(cx: &mut TestAppContext) {
    let socketed = |snapshot: &mut BuildSnapshot| {
        worn(snapshot);
        for (slot, id) in [("boots", BOOTS), ("charm_1", FEATHER)] {
            let item = gear::make_item(id).unwrap();
            snapshot.inventory.insert(slot.into(), item);
        }
        let sockets = ["rune_jah", "rune_fawn", "gem_ruby", "gem_anubis_soulgem"];
        let spear = snapshot.inventory.get_mut("weapon").unwrap();
        spear.socketed = sockets.map(|id| Some(id.to_owned())).into();
    };
    let mut window = open_build(socketed, cx);
    let tops = [
        "equipment",
        STONE,
        "bosses",
        BOOTS,
        "special",
        FEATHER,
        "runes",
        "rune_jah",
        "angelic-runes",
        "rune_fawn",
        "gems",
        "gems-note",
        "gem_ruby",
        "soulgems",
        "gem_anubis_soulgem",
        "no-odds",
        SPEAR,
    ]
    .map(|id| window.bounds(format!("gear-drops-{id}")).top());
    assert!(tops.is_sorted_by(|above, below| above < below), "{tops:?}");
}

#[gpui_kit::test]
fn a_long_list_of_places_wraps_beside_its_odds(cx: &mut TestAppContext) {
    let mut window = open_build(worn, cx);
    let row = window.bounds(format!("gear-drops-{STONE}"));
    let places = window.bounds(format!("gear-drops-{STONE}-0"));
    assert!(places.right() < row.right(), "{places:?} in {row:?}");
}

#[gpui_kit::test]
fn an_empty_build_shows_no_rows(cx: &mut TestAppContext) {
    let mut window = open_build(|_| {}, cx);
    assert!(!window.shows("gear-drops-equipment"));
    assert!(!window.shows("gear-drops-no-odds"));
}
