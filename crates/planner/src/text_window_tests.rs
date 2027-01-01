//! The two windows that edit as text, used the way a player does.
use crate::TreeView;
use crate::config::ConfigView;
use crate::gear::GearView;
use crate::test_window::{DESKTOP, TestWindow, build_session};
use gpui_kit::{AppContext, Entity, Pixels, Size, TestAppContext, px, size};
use hsplanner_build::{gear, item_text, session::Session};
use std::time::Duration;

const COOKING_CLEAVER: &str = "sword_unholy_stormflix_cooking_cleaver";
/// Tall enough for the card at the bottom of the config page.
const CONFIG_PAGE: Size<Pixels> = size(px(1440.), px(3200.));
/// Longer than the pause before a text is checked and than a window takes to close.
const SETTLED: Duration = Duration::from_millis(500);

fn item_text_window(cx: &mut TestAppContext) -> (TestWindow<'_>, Entity<Session>) {
    let session = build_session(cx, |build| {
        let item = gear::make_item(COOKING_CLEAVER).expect("a known item");
        build.inventory.insert("weapon".into(), item);
    });
    let gear_session = session.clone();
    let mut window = TestWindow::open(DESKTOP, 1., cx, |window, cx| {
        cx.new(|cx| GearView::new(gear_session, false, window, cx))
    });
    window.click("slot-weapon");
    window.click("item-text-edit");
    (window, session)
}

fn custom_stats_window(cx: &mut TestAppContext) -> (TestWindow<'_>, Entity<Session>) {
    let session = build_session(cx, |_| {});
    let config_session = session.clone();
    let mut window = TestWindow::open(CONFIG_PAGE, 1., cx, |window, cx| {
        let tree = cx.new(|cx| TreeView::new(config_session.clone(), window, cx));
        cx.new(|cx| ConfigView::new(config_session, tree, window, cx))
    });
    window.click("edit-custom-stats");
    (window, session)
}

fn settle(window: &mut TestWindow) {
    window.cx.executor().advance_clock(SETTLED);
    window.cx.run_until_parked();
}

#[gpui_kit::test]
fn a_custom_affix_goes_in_by_keyboard(cx: &mut TestAppContext) {
    let (mut window, session) = item_text_window(cx);

    window.click("stat-search");
    window.type_text("light radius");
    window.press("enter");
    window.type_text("7");
    settle(&mut window);
    assert!(!window.shows("text-problems"));
    window.click("save-text-edit");
    settle(&mut window);
    window.click("apply-item");

    let text = session.read_with(window.cx, |session, _| {
        item_text::serialize(&session.snapshot().inventory["weapon"]).expect("a known item")
    });
    assert!(text.contains("+7 Light Radius [custom]"), "{text}");
}

#[gpui_kit::test]
fn a_broken_item_text_names_the_problem_and_cannot_be_saved(cx: &mut TestAppContext) {
    let (mut window, _) = item_text_window(cx);
    settle(&mut window);
    assert!(!window.shows("text-problems"));

    window.click("stat-search");
    window.type_text("light radius");
    window.press("enter");
    window.type_text("much");
    settle(&mut window);

    assert!(window.shows("text-problems"));
    assert!(window.is_disabled("save-text-edit"));
}

#[gpui_kit::test]
fn a_custom_stat_goes_in_by_keyboard(cx: &mut TestAppContext) {
    let (mut window, session) = custom_stats_window(cx);

    window.click("stat-search");
    window.type_text("light radius");
    window.press("enter");
    window.type_text("8");
    assert!(!window.shows("text-problems"));
    window.click("save-custom-stats");

    let stats = session.read_with(window.cx, |session, _| {
        let stats = session.snapshot().custom_stats.iter();
        stats
            .map(|stat| (stat.stat_key.clone(), stat.value.clone()))
            .collect::<Vec<_>>()
    });
    assert_eq!(stats, [("light_radius".to_owned(), "+8".to_owned())]);
}

#[gpui_kit::test]
fn a_line_that_names_no_stat_is_a_problem(cx: &mut TestAppContext) {
    let (mut window, _) = custom_stats_window(cx);

    window.type_text("lots of luck");

    assert!(window.shows("text-problems"));
    assert!(window.is_disabled("save-custom-stats"));
}
