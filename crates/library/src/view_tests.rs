//! The library page, used the way a player does: clicks, typing and keys.
use super::{LibraryView, presentation::shown_stat, render_error};
use gpui_kit::component::{Root, WindowExt};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ClipboardItem, Entity, Pixels, SharedString, Size,
    TestAppContext, Window, WindowHandle, px, size,
};
use hsplanner_build::{
    codec,
    library::SavedBuild,
    notes::Notes,
    session::{Session, WorkspaceState},
};
use hsplanner_engine::calc::build::BuildPerformance;

const DESKTOP: Size<Pixels> = size(px(1440.), px(960.));
const SMALLEST: Size<Pixels> = size(px(960.), px(600.));
const TOOLBAR: [&str; 7] = [
    "toolbar-new",
    "toolbar-import",
    "toolbar-copy",
    "toolbar-rename",
    "toolbar-delete",
    "toolbar-folder",
    "toolbar-organize",
];

struct Page<'a> {
    session: Entity<Session>,
    window: AnyWindowHandle,
    cx: &'a mut TestAppContext,
}

impl<'a> Page<'a> {
    /// Two builds, "Bone Spear" and the open one, "Frozen Orb", with one folder to file them in.
    fn open(size: Size<Pixels>, cx: &'a mut TestAppContext) -> Self {
        cx.update(|cx| {
            gpui_kit::init(cx);
            hsplanner_ui::theme::init(cx);
            hsplanner_ui::scroll::init(cx);
        });
        let session = cx.new(|_| {
            let mut session = Session::new(WorkspaceState::default());
            for name in ["Bone Spear", "Frozen Orb"] {
                session
                    .create_build(name, "necromancer", 90, None)
                    .expect("a build");
            }
            session
                .edit_library(|library| library.create_folder("Season", None))
                .expect("a folder");
            session
        });
        let page = session.clone();
        let window: WindowHandle<Root> = cx.open_window(size, |window, cx| {
            let view = cx.new(|cx| LibraryView::new(page, window, cx));
            Root::new(view, window, cx)
        });
        Self {
            session,
            window: window.into(),
            cx,
        }
    }

    fn act<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let result = self
            .cx
            .update_window(self.window, |_, window, cx| {
                window.render_frame(cx);
                act(window, cx)
            })
            .expect("the window is open");
        self.cx.run_until_parked();
        result
    }

    fn click(&mut self, id: impl Into<SharedString>) {
        let id = id.into();
        self.act(|window, cx| window.click(id, cx));
    }

    fn press(&mut self, key: &str) {
        self.act(|window, cx| window.press(key, cx));
    }

    fn type_text(&mut self, text: &str) {
        self.act(|window, cx| window.input(text, cx));
    }

    fn bounds(&mut self, id: impl Into<SharedString>) -> Bounds<Pixels> {
        let id = id.into();
        self.act(|window, _| window.find(id).bounds())
    }

    fn asks(&mut self) -> bool {
        self.act(|window, cx| window.has_active_dialog(cx))
    }

    fn build(&self, name: &str) -> SavedBuild {
        self.session.read_with(self.cx, |session, _| {
            let builds = &session.state().library.builds;
            let build = builds.iter().find(|build| build.name == name);
            build.expect("a saved build").clone()
        })
    }

    fn names(&self) -> Vec<String> {
        self.session.read_with(self.cx, |session, _| {
            let builds = &session.state().library.builds;
            let mut names: Vec<_> = builds.iter().map(|build| build.name.clone()).collect();
            names.sort();
            names
        })
    }

    fn clipboard(&mut self) -> Option<String> {
        self.act(|_, cx| cx.read_from_clipboard()?.text())
    }
}

#[gpui_kit::test]
fn deleting_a_build_asks_first(cx: &mut TestAppContext) {
    let mut page = Page::open(DESKTOP, cx);

    page.click("toolbar-delete");
    assert!(page.asks());
    assert_eq!(page.names(), ["Bone Spear", "Frozen Orb"]);

    page.click("delete-build");
    assert!(!page.asks());
    assert_eq!(page.names(), ["Bone Spear"]);
}

#[gpui_kit::test]
fn enter_and_escape_do_not_delete_the_build(cx: &mut TestAppContext) {
    let mut page = Page::open(DESKTOP, cx);

    page.click("toolbar-delete");
    page.press("enter");
    page.press("escape");

    assert!(!page.asks());
    assert_eq!(page.names(), ["Bone Spear", "Frozen Orb"]);
}

#[gpui_kit::test]
fn tags_and_folder_are_set_in_one_window(cx: &mut TestAppContext) {
    let mut page = Page::open(DESKTOP, cx);

    page.click("toolbar-organize");
    page.type_text("boss, budget");
    page.click("organize-folder");
    page.press("down");
    page.press("enter");
    page.click("organize-save");

    let build = page.build("Frozen Orb");
    assert!(!page.asks());
    assert_eq!(build.tags, ["boss", "budget"]);
    assert!(build.folder_id.is_some());
}

#[gpui_kit::test]
fn share_opens_a_window_for_the_selected_build(cx: &mut TestAppContext) {
    let mut page = Page::open(DESKTOP, cx);
    page.act(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string("mine".into())));
    let other = page.build("Bone Spear").id;

    page.click(format!("build-{other}"));
    page.click("share-selected");
    assert!(page.asks());
    assert_eq!(page.clipboard().as_deref(), Some("mine"));

    page.click("share-copy-code");
    let code = page.clipboard().expect("a build code");
    let shared = codec::decode_shared(&code).expect("a readable code");
    assert_eq!(shared.name.as_deref(), Some("Bone Spear"));
}

#[gpui_kit::test]
fn the_smallest_window_shows_every_command_and_readable_names(cx: &mut TestAppContext) {
    let mut page = Page::open(SMALLEST, cx);
    let id = page.build("Frozen Orb").id;

    for command in TOOLBAR {
        assert!(page.bounds(command).right() <= SMALLEST.width, "{command}");
    }
    // The portrait takes 46 px between the star and the name.
    let star = page.bounds(format!("star-{id}"));
    let level = page.bounds("sort-level");
    let preview = page.bounds("share-selected");
    assert!(level.left() - star.right() >= px(46. + 150.));
    assert!(level.right() <= preview.left());
}

#[gpui_kit::test]
fn many_tags_do_not_push_the_count_out_of_the_list(cx: &mut TestAppContext) {
    let mut page = Page::open(SMALLEST, cx);
    let id = page.build("Frozen Orb").id;
    page.session.update(page.cx, |session, cx| {
        let tags = [
            "boss", "budget", "endgame", "leveling", "starter", "summoner",
        ];
        session
            .edit_library(|library| {
                library.build_mut(&id)?.tags = tags.map(String::from).to_vec();
                Ok(())
            })
            .expect("tags");
        cx.notify();
    });

    let (count, preview) = (page.bounds("library-count"), page.bounds("share-selected"));

    assert!(count.right() <= preview.left(), "{count:?} {preview:?}");
}

#[gpui_kit::test]
fn notes_nested_a_thousand_quotes_deep_still_draw(cx: &mut TestAppContext) {
    let mut page = Page::open(DESKTOP, cx);
    let id = page.build("Frozen Orb").id;
    page.session.update(page.cx, |session, cx| {
        session
            .edit_library(|library| {
                library.build_mut(&id)?.native_notes = Some(Notes {
                    markdown: format!("{}deep", "> ".repeat(1000)),
                    original_html: None,
                });
                Ok(())
            })
            .expect("notes");
        cx.notify();
    });

    let notes = page.bounds("preview-section-library.notes");

    assert!(notes.size.height > px(0.), "{notes:?}");
}

#[gpui_kit::test]
fn the_five_resistances_get_a_whole_row(cx: &mut TestAppContext) {
    let mut page = Page::open(DESKTOP, cx);

    let [life, mana, resists] =
        ["preview-life", "preview-mana", "preview-resists"].map(|id| page.bounds(id));

    assert_eq!(resists.left(), life.left());
    assert_eq!(resists.right(), mana.right());
}

#[test]
fn the_preview_reads_the_same_crit_damage_as_the_planner() {
    let mut performance = BuildPerformance::default();
    performance.stats.extend([
        ("crit_damage".into(), (321., 366.)),
        ("life".into(), (9., 9.)),
    ]);
    performance
        .stats_combined
        .insert("crit_damage".into(), (363., 413.));

    assert_eq!(shown_stat(&performance, "crit_damage"), Some((363., 413.)));
    assert_eq!(shown_stat(&performance, "life"), Some((9., 9.)));
    assert_eq!(shown_stat(&performance, "mana"), None);
}

#[test]
fn an_error_is_a_translation_key_a_known_text_or_a_plain_detail() {
    for (error, shown) in [
        ("library.error.missing_build", "Build no longer exists."),
        ("Enter a name.", "Enter a name."),
        ("disk full", "Could not complete this action: disk full"),
    ] {
        assert_eq!(render_error(error), shown);
    }
}
