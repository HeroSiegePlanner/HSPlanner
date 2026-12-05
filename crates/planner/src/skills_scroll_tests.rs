use super::{DETAILS_SCROLLBAR, details_has_scrollbar, units};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext, Bounds, Context, InteractiveElement, IntoElement, ParentElement, Render,
    ScrollHandle, StatefulInteractiveElement, Styled, TestAppContext, Window, WindowBounds,
    WindowOptions, div, px, size,
};

/// The details panel's width and a height its content passes by 2.5 px without the scrollbar.
const PANEL: (f32, f32) = (440., 345.);
/// What the panel holds under its 16:9 preview.
const REST: f32 = 100.;
const FRAMES: usize = 12;

struct Panel {
    scroll: ScrollHandle,
    shown: bool,
    flips: usize,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (scroll, shown) = (self.scroll.clone(), self.shown);
        let panel = cx.entity().downgrade();
        div().w(px(PANEL.0)).h(px(PANEL.1)).child(
            div()
                .on_children_prepainted(move |_, window, cx| {
                    let has_scroll = details_has_scrollbar(&scroll, shown, window);
                    if has_scroll != shown {
                        let panel = panel.clone();
                        cx.defer(move |cx| {
                            let _ = panel.update(cx, |panel, cx| {
                                // A scrollbar that keeps coming and going would never settle.
                                if panel.flips == FRAMES {
                                    return;
                                }
                                panel.shown = has_scroll;
                                panel.flips += 1;
                                cx.notify();
                            });
                        });
                    }
                })
                .id("details")
                .size_full()
                .track_scroll(&self.scroll)
                .scrollbar_width(units(if shown { DETAILS_SCROLLBAR } else { 0. }))
                .child(
                    div()
                        .child(div().w_full().aspect_ratio(16. / 9.))
                        .child(div().h(px(REST))),
                )
                .overflow_y_scroll(),
        )
    }
}

#[gpui_kit::test]
fn a_preview_that_barely_overflows_gets_its_scrollbar_once(cx: &mut TestAppContext) {
    let window = cx.update(|cx| {
        let bounds = Bounds::centered(None, size(px(800.), px(600.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        };
        cx.open_window(options, |_, cx| {
            cx.new(|_| Panel {
                scroll: ScrollHandle::new(),
                shown: false,
                flips: 0,
            })
        })
        .expect("open test window")
    });

    for _ in 0..FRAMES {
        cx.update_window(window.into(), |_, window, cx| window.render_frame(cx))
            .expect("render a frame");
        cx.run_until_parked();
    }

    let (shown, flips) = window
        .read_with(cx, |panel, _| (panel.shown, panel.flips))
        .expect("read the panel");
    assert_eq!(flips, 1, "the scrollbar came and went");
    assert!(shown, "the content overflows without the scrollbar");
}
