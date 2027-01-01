use super::{Phase, SuggestView, text::affix_text};
use crate::build_session::example_input;
use crate::test_window::{DESKTOP, TestWindow, build_session};
use gpui_kit::{AppContext, TestAppContext};
use hsplanner_build::{BuildSnapshot, gear};
use hsplanner_engine::calc::types::EquippedAffix;

const TOPAZ: &str = "gem_chipped_topaz";

fn worn_weapon(snapshot: &mut BuildSnapshot) {
    *snapshot = example_input();
    let mut weapon = gear::make_item("base_polearm_spear").unwrap();
    gear::set_socket_count(&mut weapon, 2);
    gear::set_socket(&mut weapon, 0, Some(TOPAZ)).unwrap();
    gear::commit(snapshot, "weapon", Some(weapon), false, false).unwrap();
}

#[::core::prelude::v1::test]
fn a_changed_affix_names_the_skill_it_raises() {
    let ranks = EquippedAffix {
        affix_id: "to_x_t5_anunnaki".into(),
        skill_id: Some("meteor".into()),
        ..Default::default()
    };
    assert_eq!(affix_text(&ranks), "+8 to Meteor");
}

#[gpui_kit::test]
fn what_to_look_for_lists_single_changes_and_leaves_the_build_alone(cx: &mut TestAppContext) {
    let session = build_session(cx, worn_weapon);
    let before = session.read_with(cx, |session, _| session.calculation_revision());
    let opened = session.clone();
    let mut view = None;
    let mut window = TestWindow::open(DESKTOP, 1., cx, |_, cx| {
        let suggest = cx.new(|_| SuggestView::new(opened));
        view = Some(suggest.clone());
        suggest
    });
    let view = view.expect("the window built its view");
    assert!(window.shows("gear-suggest-option-0"));
    window.click("gear.suggest.goal_finds");
    assert!(
        !window.shows("gear-suggest-option-0"),
        "other items are no single change"
    );
    assert!(window.shows("gear-suggest-option-4"));
    window.click("gear-suggest-run");
    let slots = view.read_with(window.cx, |view, _| match &view.phase {
        Phase::Found(found) => found.slots.len(),
        Phase::Failed(message) => panic!("{message}"),
        _ => panic!("the search has not finished"),
    });
    assert_eq!(slots, 1);
    assert!(window.shows("gear-finds-weapon"));
    assert!(!window.shows("gear-suggest-apply-all"));
    let after = session.read_with(window.cx, |session, _| session.calculation_revision());
    assert_eq!(before, after);
    window.click("gear.suggest.goal_set");
    assert!(
        !window.shows("gear-finds-weapon"),
        "another goal starts empty"
    );
}
