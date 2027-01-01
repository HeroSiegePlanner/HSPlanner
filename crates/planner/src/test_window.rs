//! A real window for tests: clicks, typing and keys, each on a freshly drawn frame.
use gpui_kit::component::{Root, WindowExt};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ElementId, Entity, Pixels, Render, Size,
    TestAppContext, Window, WindowHandle, px, size,
};
use hsplanner_build::{
    BuildSnapshot,
    session::{Session, WorkspaceState},
};

pub(crate) const DESKTOP: Size<Pixels> = size(px(1440.), px(1000.));

pub(crate) struct TestWindow<'a> {
    handle: AnyWindowHandle,
    pub(crate) cx: &'a mut TestAppContext,
}

impl<'a> TestWindow<'a> {
    pub(crate) fn open<V: Render>(
        size: Size<Pixels>,
        zoom: f32,
        cx: &'a mut TestAppContext,
        view: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
    ) -> Self {
        cx.update(|cx| {
            gpui_kit::init(cx);
            hsplanner_ui::theme::init(cx);
            hsplanner_ui::theme::apply_zoom(zoom, cx);
            hsplanner_ui::scroll::init(cx);
        });
        let window: WindowHandle<Root> = cx.open_window(size, |window, cx| {
            let view = view(window, cx);
            Root::new(view, window, cx)
        });
        Self {
            handle: window.into(),
            cx,
        }
    }

    pub(crate) fn act<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = self
            .cx
            .update_window(self.handle, |_, window, cx| {
                window.render_frame(cx);
                act(window, cx)
            })
            .expect("the window is open");
        self.cx.run_until_parked();
        result
    }

    pub(crate) fn click(&mut self, id: impl Into<ElementId>) {
        self.act(|window, cx| window.click(id, cx));
    }

    pub(crate) fn hover(&mut self, id: impl Into<ElementId>) {
        self.act(|window, cx| window.hover(id, cx));
    }

    pub(crate) fn press(&mut self, key: &str) {
        self.act(|window, cx| window.press(key, cx));
    }

    pub(crate) fn type_text(&mut self, text: &str) {
        self.act(|window, cx| window.input(text, cx));
    }

    pub(crate) fn shows(&mut self, id: impl Into<ElementId>) -> bool {
        self.act(|window, _| window.try_find(id).is_some())
    }

    pub(crate) fn count(&mut self, id: impl Into<ElementId>) -> usize {
        self.act(|window, _| window.find_all(id).len())
    }

    pub(crate) fn label(&mut self, id: impl Into<ElementId>) -> String {
        self.act(|window, _| window.find(id).label().unwrap_or_default().to_owned())
    }

    pub(crate) fn bounds(&mut self, id: impl Into<ElementId>) -> Bounds<Pixels> {
        self.act(|window, _| window.find(id).bounds())
    }

    pub(crate) fn is_disabled(&mut self, id: impl Into<ElementId>) -> bool {
        self.act(|window, _| window.find(id).disabled() == Some(true))
    }

    pub(crate) fn is_open(&mut self) -> bool {
        self.act(|window, cx| window.has_active_dialog(cx))
    }
}

pub(crate) fn build_session(
    cx: &mut TestAppContext,
    edit: impl FnOnce(&mut BuildSnapshot),
) -> Entity<Session> {
    cx.new(|_| {
        let mut session = Session::new(WorkspaceState::default());
        session.new_build("Test build").expect("create a build");
        session.edit(|draft| edit(&mut draft.snapshot));
        session
    })
}
