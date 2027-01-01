//! Keyboard paging for the application's scrollable panels.
use gpui_kit::{prelude::*, *};

actions!(panel_scroll, [PageUp, PageDown]);

pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("pageup", PageUp, Some("ScrollablePanel")),
        KeyBinding::new("pagedown", PageDown, Some("ScrollablePanel")),
    ]);
}

/// Adds page navigation to a panel using its retained scroll state.
pub trait PageScroll: StatefulInteractiveElement + Sized {
    fn page_scroll(self, scroll: &ScrollHandle) -> Self {
        let up = scroll.clone();
        let down = scroll.clone();
        self.track_scroll(scroll)
            .focusable()
            .key_context("ScrollablePanel")
            .on_action(move |_: &PageUp, window, cx| page(&up, false, window, cx))
            .on_action(move |_: &PageDown, window, cx| page(&down, true, window, cx))
    }

    /// Adds the same navigation to a panel backed by a virtualized list.
    fn page_scroll_list(self, list: &ListState) -> Self {
        let up = list.clone();
        let down = list.clone();
        self.focusable()
            .key_context("ScrollablePanel")
            .on_action(move |_: &PageUp, window, _| {
                up.scroll_by(-up.viewport_bounds().size.height * 0.9);
                window.refresh();
            })
            .on_action(move |_: &PageDown, window, _| {
                down.scroll_by(down.viewport_bounds().size.height * 0.9);
                window.refresh();
            })
    }
}

impl<T: StatefulInteractiveElement> PageScroll for T {}

/// A row that scrolls sideways: the chosen item comes into view when the choice or the
/// width changes, and an edge fades while more waits behind it.
pub fn side_scroll(
    mut row: Stateful<Div>,
    chosen: Option<usize>,
    background: Hsla,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let id = row.interactivity().element_id.clone().expect("a row id");
    let target = chosen.map(|index| (index, window.viewport_size().width / window.rem_size()));
    let state = window.use_keyed_state(id, cx, |_, _| (ScrollHandle::new(), None));
    let scroll = state.update(cx, |(scroll, revealed), _| {
        if let Some((index, _)) = target
            && *revealed != target
        {
            scroll.scroll_to_item(index);
        }
        *revealed = target;
        scroll.clone()
    });
    div()
        .relative()
        .flex_1()
        .min_w_0()
        .child(row.w_full().overflow_x_scroll().track_scroll(&scroll))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| fade_edges(&scroll, bounds, background, window),
            )
            .absolute()
            .top_0()
            .left_0()
            .size_full(),
        )
}

fn fade_edges(scroll: &ScrollHandle, row: Bounds<Pixels>, background: Hsla, window: &mut Window) {
    let edge = size(window.rem_size() * 2., row.size.height);
    let before = -scroll.offset().x;
    let after = scroll.max_offset().x - before;
    for (hidden, left, angle) in [
        (before, row.left(), 270.),
        (after, row.right() - edge.width, 90.),
    ] {
        if hidden > px(1.) {
            let fade = linear_gradient(
                angle,
                linear_color_stop(background.opacity(0.), 0.),
                linear_color_stop(background, 1.),
            );
            window.paint_quad(fill(Bounds::new(point(left, row.top()), edge), fade));
        }
    }
}

fn page(scroll: &ScrollHandle, down: bool, window: &mut Window, cx: &mut App) {
    if scroll.max_offset().y <= px(0.) {
        cx.propagate();
        return;
    }
    let mut offset = scroll.offset();
    // Keep some overlapping content so the reader can follow the next page.
    let step = scroll.bounds().size.height * 0.9;
    offset.y = (offset.y + if down { -step } else { step }).clamp(-scroll.max_offset().y, px(0.));
    scroll.set_offset(offset);
    window.refresh();
}

#[cfg(test)]
mod tests {
    use super::side_scroll;
    use gpui_kit::component::{Root, button::Button};
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
        ParentElement, Pixels, Render, ScrollDelta, Styled, TestAppContext, Window, WindowHandle,
        black, div, point, px, size,
    };

    const LAST: usize = 11;
    const WIDTH: Pixels = px(400.);

    struct Tabs {
        chosen: usize,
    }

    impl Render for Tabs {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let tabs = (0..=LAST).map(|index| Button::new(("tab", index)).w(px(80.)).flex_none());
            let row = div().id("tabs").flex().children(tabs);
            div()
                .flex()
                .w_full()
                .child(side_scroll(row, Some(self.chosen), black(), window, cx))
        }
    }

    fn act<R>(
        window: AnyWindowHandle,
        cx: &mut TestAppContext,
        act: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> R {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.render_frame(cx);
            act(window, cx)
        })
        .expect("the window is open")
    }

    #[gpui_kit::test]
    fn a_newly_chosen_item_comes_into_view_and_the_row_still_scrolls(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::theme::init(cx);
        });
        let mut tabs: Option<Entity<Tabs>> = None;
        let window: WindowHandle<Root> = cx.open_window(size(WIDTH, px(80.)), |window, cx| {
            let view = tabs.insert(cx.new(|_| Tabs { chosen: 0 })).clone();
            Root::new(view, window, cx)
        });
        let (window, tabs) = (window.into(), tabs.expect("the tabs"));
        let edges = |cx: &mut TestAppContext, index: usize| {
            act(window, cx, |window, _| {
                let tab = window.find(("tab", index)).bounds();
                (tab.left(), tab.right())
            })
        };
        assert!(edges(cx, LAST).1 > WIDTH);

        tabs.update(cx, |tabs, cx| {
            tabs.chosen = LAST;
            cx.notify();
        });
        assert!(edges(cx, LAST).1 <= WIDTH);

        act(window, cx, |window, cx| {
            let back = ScrollDelta::Pixels(point(px(5000.), px(0.)));
            window.scroll(("tab", LAST), back, cx);
        });
        assert_eq!(edges(cx, 0).0, px(0.));
    }
}
