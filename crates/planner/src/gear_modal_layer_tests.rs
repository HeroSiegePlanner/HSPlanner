use gpui_kit::base::{POPUP_PRIORITY, layer_priority};
use gpui_kit::component::{Root, WindowExt};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext, AvailableSpace, Context, IntoElement,
    ParentElement, Render, Styled, TestAppContext, Window, canvas, div, point, px, size,
};
use hsplanner_ui::components::PlannerDialogExt;
use hsplanner_ui::tooltip::defer_tooltip;
use std::{cell::RefCell, rc::Rc};

/// Every gear slot click opens a dialog; a long planning session opens this many,
/// enough for an id-based dialog priority to pass both popups and tooltips.
const DIALOGS_IN_A_LONG_SESSION: usize = 200;

type PaintLog = Rc<RefCell<Vec<&'static str>>>;
type Defer = fn(AnyElement, &mut Window, &mut App);

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn open_window(cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.update(gpui_kit::init);
    cx.open_window(size(px(800.), px(600.)), |window, cx| {
        let view = cx.new(|_| Blank);
        Root::new(view, window, cx)
    })
    .into()
}

fn marker(log: &PaintLog, name: &'static str) -> impl IntoElement {
    let log = log.clone();
    canvas(|_, _, _| {}, move |_, _, _, _| log.borrow_mut().push(name)).size(px(8.))
}

/// Defers like gpui-kit's own popups, such as the selector's sort dropdown.
fn defer_popup(mut popup: AnyElement, window: &mut Window, cx: &mut App) {
    popup.layout_as_root(AvailableSpace::min_size(), window, cx);
    window.defer_draw(
        popup,
        point(px(0.), px(0.)),
        layer_priority(POPUP_PRIORITY),
        None,
    );
}

fn overlay(log: &PaintLog, name: &'static str, defer: Defer) -> impl IntoElement {
    let log = log.clone();
    canvas(
        move |_, window, cx| defer(marker(&log, name).into_any_element(), window, cx),
        |_, _, _, _| {},
    )
}

fn open_marked_dialog(
    window: &mut Window,
    cx: &mut App,
    log: &PaintLog,
    body: &'static str,
    overlays: &[(&'static str, Defer)],
) {
    let log = log.clone();
    let overlays = overlays.to_vec();
    window.open_planner_dialog(cx, move |dialog, _, _| {
        dialog.child(marker(&log, body)).children(
            overlays
                .iter()
                .map(|&(name, defer)| overlay(&log, name, defer)),
        )
    });
}

fn painted(window: AnyWindowHandle, log: &PaintLog, cx: &mut TestAppContext) -> Vec<&'static str> {
    log.borrow_mut().clear();
    cx.update_window(window, |_, window, cx| window.render_frame(cx))
        .expect("render a frame");
    log.borrow().clone()
}

#[gpui_kit::test]
fn sort_popup_and_tooltips_paint_above_the_gear_selector_late_in_a_session(
    cx: &mut TestAppContext,
) {
    let window = open_window(cx);
    let log = PaintLog::default();
    cx.update_window(window, |_, window, cx| {
        for _ in 0..DIALOGS_IN_A_LONG_SESSION {
            window.open_planner_dialog(cx, |dialog, _, _| dialog);
            window.close_dialog(cx);
        }
        let overlays: [(&'static str, Defer); 2] =
            [("sort-popup", defer_popup), ("item-tooltip", defer_tooltip)];
        open_marked_dialog(window, cx, &log, "selector", &overlays);
    })
    .expect("open dialogs");

    assert_eq!(
        painted(window, &log, cx),
        ["selector", "sort-popup", "item-tooltip"]
    );
}

#[gpui_kit::test]
fn a_stacked_dialog_paints_above_the_one_below(cx: &mut TestAppContext) {
    let window = open_window(cx);
    let log = PaintLog::default();
    cx.update_window(window, |_, window, cx| {
        open_marked_dialog(window, cx, &log, "selector", &[]);
        open_marked_dialog(window, cx, &log, "text-edit", &[]);
    })
    .expect("open dialogs");

    assert_eq!(painted(window, &log, cx), ["selector", "text-edit"]);
}
