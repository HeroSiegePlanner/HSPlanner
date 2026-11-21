use gpui_kit::base::POPUP_PRIORITY;
use gpui_kit::component::{Root, WindowExt};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window, WindowBounds, WindowOptions, canvas, deferred, div, px, size,
};
use hsplanner_ui::components::PlannerDialogExt;
use hsplanner_ui::tooltip::TOOLTIP_PRIORITY;
use std::{cell::RefCell, rc::Rc};

/// Every gear slot click opens a dialog; a long planning session opens this many,
/// enough for an id-based dialog priority to pass both popups and tooltips.
const DIALOGS_IN_A_LONG_SESSION: usize = 200;

type PaintLog = Rc<RefCell<Vec<&'static str>>>;

struct Blank;

impl Render for Blank {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

fn open_window(cx: &mut TestAppContext) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        let bounds = Bounds::centered(None, size(px(800.), px(600.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        cx.open_window(options, |window, cx| {
            let view = cx.new(|_| Blank);
            cx.new(|cx| Root::new(view, window, cx))
        })
        .expect("open test window")
        .into()
    })
}

fn marker(log: &PaintLog, name: &'static str) -> impl IntoElement {
    let log = log.clone();
    canvas(|_, _, _| {}, move |_, _, _, _| log.borrow_mut().push(name)).size(px(8.))
}

fn open_marked_dialog(
    window: &mut Window,
    cx: &mut App,
    log: &PaintLog,
    body: &'static str,
    overlays: &[(&'static str, usize)],
) {
    let log = log.clone();
    let overlays = overlays.to_vec();
    window.open_planner_dialog(cx, move |dialog, _, _| {
        dialog.child(marker(&log, body)).children(
            overlays
                .iter()
                .map(|&(name, priority)| deferred(marker(&log, name)).with_priority(priority)),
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
        let overlays = [
            ("sort-popup", POPUP_PRIORITY),
            ("item-tooltip", TOOLTIP_PRIORITY),
        ];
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
