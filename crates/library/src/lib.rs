use hsplanner_ui::i18n::{Locale, error_for, language, tr, trf};
use hsplanner_ui::scroll::{PageScroll, side_scroll};
mod create;
mod dialogs;
mod import;
mod places;
mod query;
pub mod share;
pub mod site;
use dialogs::EditKind;
mod presentation;
#[cfg(test)]
mod view_tests;
use gpui_kit::base::{Disableable, Selectable, TestSupportExt};
use gpui_kit::component::{
    Sizable,
    button::{Button, ButtonCustomVariant, ButtonVariants},
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};
use hsplanner_build::{library::SavedBuild, session::Session};
use hsplanner_ui::controls::PlannerControl;
use hsplanner_ui::theme::TooltipTheme;
use presentation::{class_name, label, navigation, portrait, toolbar_button};
use std::{cell::RefCell, cmp::Reverse};

// Column widths in the design's 13 px units.
const PLACES: f32 = 240.;
const PREVIEW: f32 = 360.;
const STAR: f32 = 28.;
const CLASS: f32 = 130.;
const LEVEL: f32 = 64.;
const MODIFIED: f32 = 140.;
/// A star, a portrait, a readable name and a level.
const NARROW_LIST: f32 = 320.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SortColumn {
    Favorite,
    Name,
    Class,
    Level,
    #[default]
    Modified,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum SortDirection {
    Ascending,
    #[default]
    Descending,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LibrarySort {
    column: SortColumn,
    direction: SortDirection,
}

impl LibrarySort {
    fn select(&mut self, column: SortColumn) {
        self.direction = if self.column == column {
            match self.direction {
                SortDirection::Ascending => SortDirection::Descending,
                SortDirection::Descending => SortDirection::Ascending,
            }
        } else if matches!(column, SortColumn::Name | SortColumn::Class) {
            SortDirection::Ascending
        } else {
            SortDirection::Descending
        };
        self.column = column;
    }

    fn apply_indices(self, indices: &mut Vec<usize>, builds: &[SavedBuild], recent: bool) {
        if recent {
            indices.sort_by(|&a, &b| builds[b].updated_at.cmp(&builds[a].updated_at));
            indices.truncate(12);
        }
        match self.direction {
            SortDirection::Ascending => indices.sort_by_cached_key(|&i| self.key(&builds[i])),
            SortDirection::Descending => {
                indices.sort_by_cached_key(|&i| Reverse(self.key(&builds[i])))
            }
        }
    }

    #[cfg(test)]
    fn apply(self, builds: &mut Vec<SavedBuild>, recent: bool) {
        let mut indices: Vec<_> = (0..builds.len()).collect();
        self.apply_indices(&mut indices, builds, recent);
        *builds = indices.into_iter().map(|i| builds[i].clone()).collect();
    }

    fn key(self, build: &SavedBuild) -> SortKey {
        match self.column {
            SortColumn::Favorite => SortKey::Number(u32::from(build.favorite)),
            SortColumn::Name => SortKey::Text(build.name.to_lowercase()),
            SortColumn::Class => {
                SortKey::Text(class_name(build.class_id.as_deref()).to_lowercase())
            }
            SortColumn::Level => SortKey::Number(query::build_summary(build).0),
            SortColumn::Modified => SortKey::Text(build.updated_at.clone()),
        }
    }
}

/// What fits beside the preview; the date and then the class give way to the name.
struct Fit {
    /// Folders sit above the list instead of beside it.
    stacked: bool,
    class: bool,
    modified: bool,
}

impl Fit {
    fn new(window: &Window) -> Self {
        let list = window.viewport_size().width / window.rem_size() * 13. - PREVIEW - PLACES;
        let stacked = list < NARROW_LIST;
        let list = if stacked { list + PLACES } else { list };
        Self {
            stacked,
            class: list >= NARROW_LIST + CLASS,
            modified: list >= NARROW_LIST + CLASS + MODIFIED,
        }
    }
}

fn column(width: f32) -> Div {
    div().w(rems(width / 13.)).flex_none().flex()
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Number(u32),
    Text(String),
}

pub struct Opened;
pub struct LibraryView {
    session: Entity<Session>,
    search: Entity<InputState>,
    selected: Option<String>,
    folder: Option<String>,
    favorites: bool,
    sort: LibrarySort,
    page: usize,
    error: Option<String>,
    preview_snapshot: Option<hsplanner_build::BuildSnapshot>,
    performance: Option<hsplanner_engine::calc::planner::PlannerPerformance>,
    preview_task: Option<Task<()>>,
    preview_revision: u64,
    active: bool,
    recent: bool,
    high_level: bool,
    unfiled: bool,
    active_tag: Option<String>,
    columns_scroll: ScrollHandle,
    query_cache: RefCell<query::Cache>,
    list_scroll: ScrollHandle,
    preview_scroll: ScrollHandle,
    folder_scroll: ScrollHandle,
    _subscriptions: Vec<Subscription>,
}
impl EventEmitter<Opened> for LibraryView {}

/// An error is a translation key or, from the build crate, a text in English.
fn render_error(error: &str) -> String {
    if error.starts_with("library.") || error.starts_with("site.") {
        return tr(error).to_owned();
    }
    error_for(language(), error)
        .unwrap_or_else(|| trf("library.error.action", &[("detail", error.to_owned())]))
}

fn localized_input(
    placeholder: &'static str,
    window: &mut Window,
    cx: &mut Context<InputState>,
) -> InputState {
    // The observer follows the input entity, including inputs hosted in dialogs.
    // Updating only the placeholder preserves text, selection and undo history.
    cx.observe_global_in::<Locale>(window, move |input, window, cx| {
        input.set_placeholder(tr(placeholder), window, cx);
    })
    .detach();
    InputState::new(window, cx).placeholder(tr(placeholder))
}
impl LibraryView {
    pub fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| localized_input("library.search_placeholder", window, cx));
        let subscriptions = vec![
            cx.observe(&session, |this, _, cx| {
                this.query_cache.get_mut().invalidate();
                if this.active && !this.reconcile_selection(cx) {
                    this.refresh_preview(cx);
                }
                cx.notify();
            }),
            cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.page = 0;
                    this.reconcile_selection(cx);
                    cx.notify();
                }
            }),
        ];
        let initial = session
            .read(cx)
            .draft()
            .build_id
            .as_ref()
            .and_then(|id| session.read(cx).state().library.build(id))
            .or_else(|| session.read(cx).state().library.builds.first())
            .cloned();
        let mut view = Self {
            session,
            search,
            selected: None,
            folder: None,
            favorites: false,
            sort: LibrarySort::default(),
            page: 0,
            error: None,
            preview_snapshot: None,
            performance: None,
            preview_task: None,
            preview_revision: 0,
            active: true,
            recent: true,
            high_level: false,
            unfiled: false,
            active_tag: None,
            columns_scroll: ScrollHandle::default(),
            query_cache: RefCell::default(),
            list_scroll: ScrollHandle::new(),
            preview_scroll: ScrollHandle::new(),
            folder_scroll: ScrollHandle::new(),
            _subscriptions: subscriptions,
        };
        if let Some(build) = initial {
            view.select(build.id, cx);
        }
        view
    }
    fn apply(
        &mut self,
        cx: &mut Context<Self>,
        action: impl FnOnce(&mut Session) -> Result<(), String>,
    ) -> bool {
        let result = self.session.update(cx, |session, cx| {
            let result = action(session);
            if result.is_ok() {
                cx.notify();
            }
            result
        });
        self.error = result.err();
        if self.error.is_none() {
            self.query_cache.get_mut().invalidate();
        }
        cx.notify();
        self.error.is_none()
    }
    fn select(&mut self, id: String, cx: &mut Context<Self>) {
        self.selected = Some(id);
        self.refresh_preview(cx);
        cx.notify();
    }
    pub fn set_active(&mut self, active: bool, cx: &mut Context<Self>) {
        if self.active == active {
            return;
        }
        self.active = active;
        self.preview_revision += 1;
        self.preview_task = None;
        if active && !self.reconcile_selection(cx) {
            self.refresh_preview(cx);
        }
        cx.notify();
    }

    fn filtered_builds<'a>(&self, cx: &'a App) -> Vec<&'a SavedBuild> {
        let library = &self.session.read(cx).state().library;
        let filter = query::Filter {
            search: self.search.read(cx).value().trim().to_lowercase(),
            favorites: self.favorites,
            unfiled: self.unfiled,
            folder: self.folder.clone(),
            tag: self.active_tag.clone(),
            high_level: self.high_level,
            recent: self.recent,
            sort: self.sort,
        };
        self.query_cache
            .borrow_mut()
            .indices(&library.builds, filter)
            .iter()
            .map(|&i| &library.builds[i])
            .collect()
    }

    fn sort_by(&mut self, column: SortColumn, cx: &mut Context<Self>) {
        self.sort.select(column);
        // Sorting changes only presentation. Keep the selected ID and preview,
        // and keep its row on the visible page after reordering.
        self.page = self
            .filtered_builds(cx)
            .iter()
            .position(|build| self.selected.as_ref() == Some(&build.id))
            .unwrap_or(0)
            / 25;
        cx.notify();
    }

    fn sort_header(&self, column: SortColumn, title: &'static str, cx: &Context<Self>) -> Button {
        let p = cx.global::<TooltipTheme>();
        let sorted = self.sort.column == column;
        let direction = self.sort.direction;
        let color = if sorted { p.accent_hot } else { p.faint };
        let muted = p.muted;
        let accessible_title = if column == SortColumn::Favorite {
            tr("library.favorite")
        } else {
            title
        };
        let accessible_label = trf(
            match (sorted, direction) {
                (true, SortDirection::Ascending) => "library.sort_ascending",
                (true, SortDirection::Descending) => "library.sort_descending",
                (false, _) => "library.sort_by",
            },
            &[("column", accessible_title.to_owned())],
        );
        let id = match column {
            SortColumn::Favorite => "sort-favorite",
            SortColumn::Name => "sort-name",
            SortColumn::Class => "sort-class",
            SortColumn::Level => "sort-level",
            SortColumn::Modified => "sort-modified",
        };
        Button::new(id)
            .custom(ButtonCustomVariant::new(cx).foreground(color))
            .h_auto()
            .min_w_0()
            .p_0()
            .border_0()
            .rounded_none()
            .font_weight(FontWeight::NORMAL)
            .accessibility_label(accessible_label)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .font_family(hsplanner_ui::theme::MONO_FONT_FAMILY)
                    .text_size(rems(10. / 13.))
                    .line_height(relative(1.5))
                    .text_color(color)
                    .hover(move |style| style.text_color(muted))
                    .child(hsplanner_ui::tooltip_text::TooltipText::new(
                        "sort-label",
                        title.to_uppercase(),
                        0.14,
                    ))
                    .when(sorted, |content| {
                        content.child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, _, window, _| {
                                    let unit = bounds.size.width / 24.;
                                    let (edge, middle) = match direction {
                                        SortDirection::Ascending => (15., 9.),
                                        SortDirection::Descending => (9., 15.),
                                    };
                                    let mut path = PathBuilder::stroke(unit * 3.);
                                    path.move_to(bounds.origin + point(unit * 6., unit * edge));
                                    path.line_to(bounds.origin + point(unit * 12., unit * middle));
                                    path.line_to(bounds.origin + point(unit * 18., unit * edge));
                                    if let Ok(path) = path.build() {
                                        window.paint_path(path, window.text_style().color);
                                    }
                                },
                            )
                            .size_2p5()
                            .flex_none(),
                        )
                    }),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.sort_by(column, cx)))
    }

    fn reconcile_selection(&mut self, cx: &mut Context<Self>) -> bool {
        let builds = self.filtered_builds(cx);
        if self
            .selected
            .as_ref()
            .is_some_and(|id| builds.iter().any(|build| &build.id == id))
        {
            return false;
        }
        self.selected = builds.first().map(|build| build.id.clone());
        self.refresh_preview(cx);
        true
    }

    fn refresh_preview(&mut self, cx: &mut Context<Self>) {
        let snapshot = self
            .selected
            .as_ref()
            .and_then(|id| self.session.read(cx).state().library.build(id))
            .map(|build| build.snapshot.clone());
        let Some(snapshot) = snapshot else {
            self.preview_task = None;
            self.performance = None;
            self.preview_snapshot = None;
            return;
        };
        self.preview_revision += 1;
        let revision = self.preview_revision;
        self.preview_snapshot = Some(snapshot);
        self.performance = None;
        self.preview_task = None;
        if let Some(snapshot) = self.preview_snapshot.clone() {
            let calculation = cx.background_spawn(async move {
                hsplanner_engine::calc::planner::evaluate(&snapshot.planner_input())
            });
            self.preview_task = Some(cx.spawn(async move |this, cx| {
                let performance = calculation.await;
                let _ = this.update(cx, |this, cx| {
                    if this.preview_revision == revision {
                        this.performance = Some(performance);
                        this.preview_task = None;
                        cx.notify();
                    }
                });
            }));
        }
    }

    pub fn location(&self, cx: &App) -> String {
        if self.recent {
            tr("library.recent").into()
        } else if self.favorites {
            tr("library.favorites").into()
        } else if self.unfiled {
            tr("library.unfiled").into()
        } else if let Some(id) = &self.folder {
            self.session
                .read(cx)
                .state()
                .library
                .folders
                .iter()
                .find(|f| &f.id == id)
                .map(|f| f.name.clone())
                .unwrap_or_else(|| tr("library.folder").into())
        } else {
            tr("library.all_builds").into()
        }
    }
    fn open(&mut self, id: String, cx: &mut Context<Self>) {
        if self.apply(cx, |session| session.open(&id)) {
            cx.emit(Opened);
        }
    }
}
impl Render for LibraryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fit = Fit::new(window);
        let palette = cx.global::<TooltipTheme>();
        let (panel, border, muted, accent, negative) = (
            palette.panel,
            palette.border,
            palette.muted,
            palette.accent,
            palette.negative,
        );
        let library = &self.session.read(cx).state().library;
        let builds = self.filtered_builds(cx);
        let count = builds.len();
        let total = library.builds.len();
        let mut all_tags = library
            .builds
            .iter()
            .flat_map(|b| b.tags.iter().cloned())
            .collect::<Vec<_>>();
        all_tags.sort();
        all_tags.dedup();
        let active_id = self.session.read(cx).draft().build_id.clone();
        let selected = self.selected.as_deref().and_then(|id| library.build(id));
        let rows = builds
            .into_iter()
            .skip(self.page * 25)
            .take(25)
            .map(|build| {
                let id = build.id.clone();
                let chosen = self.selected.as_ref() == Some(&id);
                let (level, points) = query::build_summary(build);
                let favorite_id = id.clone();
                let select_id = id.clone();
                div()
                    .id(SharedString::from(format!("build-{id}")))
                    .test_support()
                    .relative()
                    .min_h(rems(60. / 13.))
                    .py_2p5()
                    .border_b_1()
                    .border_color(border)
                    .border_l_2()
                    .bg(if chosen {
                        palette.panel
                    } else {
                        palette.background
                    })
                    .hover(|row| row.bg(palette.panel_secondary))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| this.select(select_id.clone(), cx)))
                    .px_4()
                    .flex()
                    .items_center()
                    .gap_0()
                    .when(chosen, |row| {
                        row.child(
                            div()
                                .absolute()
                                .left_0()
                                .top_0()
                                .bottom_0()
                                .w(px(2.))
                                .bg(accent),
                        )
                    })
                    .child(
                        Button::new(SharedString::from(format!("star-{id}")))
                            .planner_style(cx)
                            .small()
                            .child(presentation::action_icon(if build.favorite {
                                "star-filled"
                            } else {
                                "star"
                            }))
                            .border_0()
                            .bg(palette.background.opacity(0.))
                            .w(rems(STAR / 13.))
                            .flex_none()
                            .p_0()
                            .accessibility_label(tr("library.toggle_favorite"))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.apply(cx, |s| {
                                    s.edit_library(|l| {
                                        let b = l.build_mut(&favorite_id)?;
                                        b.favorite = !b.favorite;
                                        Ok(())
                                    })
                                });
                            })),
                    )
                    .child(portrait(build.class_id.as_deref(), false, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .ml_3()
                            .pr_2()
                            .child(
                                div()
                                    .w_full()
                                    .text_ellipsis()
                                    .font_family(hsplanner_ui::theme::FONT_FAMILY)
                                    .text_size(rems(13.5 / 13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if chosen { accent } else { palette.text })
                                    .child(build.name.clone()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_1p5()
                                    .mt(rems(5. / 13.))
                                    .overflow_hidden()
                                    .when(active_id.as_ref() == Some(&id), |v| {
                                        v.child(label(tr("library.active"), accent))
                                    })
                                    .children(build.tags.iter().map(|tag| {
                                        div()
                                            .px_1()
                                            .border_1()
                                            .border_color(border)
                                            .child(label(tag.clone(), muted))
                                    })),
                            ),
                    )
                    .when(fit.class, |row| {
                        let class = class_name(build.class_id.as_deref());
                        row.child(column(CLASS).child(label(class, muted)))
                    })
                    .child(column(LEVEL).child(label(format!("{level}/{points}"), muted)))
                    .when(fit.modified, |row| {
                        let modified: String = build.updated_at.chars().take(16).collect();
                        row.child(column(MODIFIED).child(label(modified.replace('T', " "), muted)))
                    })
            });
        let listing = div()
            .id("library-list")
            .page_scroll(&self.list_scroll)
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll()
            .children(rows)
            .when(count == 0, |container| {
                container.child(div().p_6().text_color(muted).child(tr("library.empty")))
            });
        let pagination = div()
            .p_3()
            .flex()
            .items_center()
            .gap_3()
            .child(
                Button::new("previous-page")
                    .planner_style(cx)
                    .label(tr("library.previous"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.page = this.page.saturating_sub(1);
                        cx.notify();
                    })),
            )
            .child(trf(
                "library.pagination",
                &[
                    ("count", count.to_string()),
                    ("page", (self.page + 1).to_string()),
                ],
            ))
            .child(
                Button::new("next-page")
                    .planner_style(cx)
                    .label(tr("library.next"))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if (this.page + 1) * 25 < count {
                            this.page += 1;
                        }
                        cx.notify();
                    })),
            );
        let chosen_chip = self.active_tag.as_ref().and_then(|active| {
            let position = all_tags.iter().position(|tag| tag == active);
            position.map(|index| index + 1)
        });
        let mut chips = div().id("library-filters-scroll").flex().gap_2().child(
            Button::new("clear-tags")
                .planner_style(cx)
                .small()
                .rounded_full()
                .label(tr("library.all_filter"))
                .border_color(if self.active_tag.is_none() && !self.high_level {
                    palette.accent_deep
                } else {
                    border
                })
                .text_color(palette.accent_hot)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.active_tag = None;
                    this.high_level = false;
                    this.page = 0;
                    this.reconcile_selection(cx);
                    cx.notify();
                })),
        );
        for tag in all_tags {
            let chosen = self.active_tag.as_ref() == Some(&tag);
            chips = chips.child(
                Button::new(SharedString::from(format!("tag-{tag}")))
                    .planner_style(cx)
                    .small()
                    .rounded_full()
                    .label(tag.clone())
                    .selected(chosen)
                    .border_color(if chosen { palette.accent_deep } else { border })
                    .text_color(if chosen { palette.accent_hot } else { muted })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_tag = if chosen { None } else { Some(tag.clone()) };
                        this.page = 0;
                        this.reconcile_selection(cx);
                        cx.notify();
                    })),
            );
        }
        chips = chips.child(
            Button::new("level-filter")
                .planner_style(cx)
                .small()
                .rounded_full()
                .label(tr("library.high_level_filter"))
                .selected(self.high_level)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.high_level = !this.high_level;
                    this.page = 0;
                    this.reconcile_selection(cx);
                    cx.notify();
                })),
        );
        let shown = trf(
            "library.filtered_count",
            &[("count", count.to_string()), ("total", total.to_string())],
        );
        let selected_id = selected.map(|build| build.id.clone());
        let preview = self.preview(selected, cx);
        let filters = side_scroll(chips, chosen_chip, palette.background, window, cx);
        let palette = cx.global::<TooltipTheme>();
        let filter_bar = div()
            .flex_none()
            .py_2p5()
            .px_4()
            .flex()
            .items_center()
            .gap_2()
            .border_b_1()
            .border_color(border)
            .child(label(tr("library.filter"), muted))
            .child(filters)
            .child(
                div()
                    .id("library-count")
                    .test_support()
                    .flex_none()
                    .child(label(shown, accent)),
            );
        let header = div()
            .py_2()
            .px_4()
            .flex()
            .gap_0()
            .items_center()
            .border_b_1()
            .border_color(border)
            .child(column(STAR).child(self.sort_header(SortColumn::Favorite, "★", cx)))
            .child(div().flex_1().flex().child(self.sort_header(
                SortColumn::Name,
                tr("library.name"),
                cx,
            )))
            .when(fit.class, |row| {
                let title = tr("library.class");
                row.child(column(CLASS).child(self.sort_header(SortColumn::Class, title, cx)))
            })
            .child(column(LEVEL).child(self.sort_header(
                SortColumn::Level,
                tr("library.level"),
                cx,
            )))
            .when(fit.modified, |row| {
                let title = tr("library.modified");
                row.child(column(MODIFIED).child(self.sort_header(SortColumn::Modified, title, cx)))
            });
        let import = div()
            .id("import-build-panel")
            .cursor_pointer()
            .hover(|panel| panel.border_color(accent))
            .on_click(cx.listener(|this, _, window, cx| this.import_dialog(window, cx)))
            .mx_4()
            .my_5()
            .p_6()
            .rounded_md()
            .border_1()
            .border_dashed()
            .border_color(border)
            .bg(panel)
            .child(
                div()
                    .text_color(palette.text)
                    .child(tr("library.import_heading")),
            )
            .child(
                div()
                    .text_color(muted)
                    .text_sm()
                    .child(tr("library.import_help")),
            );
        let listing = listing.child(import);
        let center = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .h_full()
            .flex()
            .flex_col()
            .bg(palette.background)
            .child(filter_bar)
            .child(
                // Below the narrowest list, header and rows scroll horizontally together.
                div().relative().flex_1().min_w_0().min_h_0().child(
                    div()
                        .id("library-columns-scroll")
                        .size_full()
                        .overflow_x_scroll()
                        .track_scroll(&self.columns_scroll)
                        .child(
                            div()
                                .w_full()
                                .min_w(rems(NARROW_LIST / 13.))
                                .h_full()
                                .flex()
                                .flex_col()
                                .child(header)
                                .child(listing),
                        ),
                ),
            )
            .when(count > 25, |v| v.child(pagination));
        let (open_id, share_id) = (selected_id.clone(), selected_id.clone());
        let details = div()
            .w(rems(PREVIEW / 13.))
            .h_full()
            .flex_none()
            .flex()
            .flex_col()
            .border_l_1()
            .border_color(border)
            .child(
                div()
                    .id("preview-scroll")
                    .page_scroll(&self.preview_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(preview),
            )
            .child(
                div()
                    .p_3()
                    .flex()
                    .gap_2()
                    .border_t_1()
                    .border_color(border)
                    .child(
                        Button::new("share-selected")
                            .planner_style(cx)
                            .flex_1()
                            .label(tr("library.share"))
                            .disabled(share_id.is_none())
                            .opacity(if share_id.is_none() { 0.4 } else { 1. })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let session = this.session.clone();
                                share::open(session, share_id.clone(), window, cx);
                            })),
                    )
                    .child(
                        Button::new("open-selected")
                            .planner_style(cx)
                            .flex_1()
                            .label(tr("library.open_build"))
                            .disabled(open_id.is_none())
                            .opacity(if open_id.is_none() { 0.4 } else { 1. })
                            .bg(hsplanner_ui::theme::chrome_gold_surface())
                            .text_color(accent)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(id) = &open_id {
                                    this.open(id.clone(), cx);
                                }
                            })),
                    ),
            );
        let sidebar = div()
            .w(rems(PLACES / 13.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(border)
            .child(
                div()
                    .id("folder-scroll")
                    .page_scroll(&self.folder_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(self.places(false, cx)),
            )
            .child(
                div()
                    .p_3()
                    .border_t_1()
                    .border_color(border)
                    .child(label(tr("library.local_library"), muted))
                    .child(
                        div()
                            .text_sm()
                            .text_color(muted)
                            .child(trf("library.total_count", &[("count", total.to_string())])),
                    ),
            );
        let main = div()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .flex()
            .child(center)
            .child(details);
        let body = div().w_full().flex_1().min_h_0().flex();
        let body = if fit.stacked {
            let places = div()
                .id("places-scroll")
                .page_scroll(&self.folder_scroll)
                .max_h(relative(0.3))
                .flex_none()
                .overflow_y_scroll()
                .border_b_1()
                .border_color(border)
                .child(self.places(true, cx));
            body.flex_col().child(places).child(main)
        } else {
            body.child(sidebar).child(main)
        };
        let duplicate_id = selected_id.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(panel)
            .child(
                div()
                    .min_h(rems(38. / 13.))
                    .flex_none()
                    .px_3()
                    .py_1()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_2()
                    .border_b_1()
                    .border_color(border)
                    .child(
                        Button::new("toolbar-new")
                            .planner_style(cx)
                            .label(tr("library.toolbar_new"))
                            .text_color(accent)
                            .bg(hsplanner_ui::theme::chrome_gold_surface())
                            .on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.new_build_dialog(window, cx)
                                }),
                            ),
                    )
                    .child(
                        toolbar_button(
                            "toolbar-import",
                            tr("library.toolbar_import"),
                            "import",
                            cx,
                        )
                        .on_click(
                            cx.listener(|this, _, window, cx| this.import_dialog(window, cx)),
                        ),
                    )
                    .child(
                        toolbar_button("toolbar-copy", tr("library.copy"), "copy", cx)
                            .disabled(duplicate_id.is_none())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(id) = &duplicate_id {
                                    this.apply(cx, |s| {
                                        s.edit_library(|l| l.duplicate(id).map(|_| ()))
                                    });
                                }
                            })),
                    )
                    .child(
                        toolbar_button("toolbar-rename", tr("library.rename"), "rename", cx)
                            .disabled(selected_id.is_none())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.edit_dialog(EditKind::Rename, window, cx)
                            })),
                    )
                    .child(
                        toolbar_button("toolbar-delete", tr("library.delete"), "delete", cx)
                            .disabled(selected_id.is_none())
                            .on_click(
                                cx.listener(|this, _, window, cx| this.delete_dialog(window, cx)),
                            ),
                    )
                    .child(
                        toolbar_button(
                            "toolbar-folder",
                            tr("library.toolbar_folder"),
                            "newfolder",
                            cx,
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.edit_dialog(EditKind::NewFolder, window, cx)
                        })),
                    )
                    .child(
                        toolbar_button("toolbar-organize", tr("library.organize"), "tag", cx)
                            .disabled(selected_id.is_none())
                            .on_click(
                                cx.listener(|this, _, window, cx| this.organize_dialog(window, cx)),
                            ),
                    )
                    .child(
                        div().flex_1().min_w(rems(12.)).flex().justify_end().child(
                            div().w_full().max_w(rems(24.)).child(
                                Input::new(&self.search)
                                    .planner_style(cx)
                                    .prefix(presentation::action_icon("search")),
                            ),
                        ),
                    ),
            )
            .children(self.error.as_ref().map(|error| {
                div()
                    .px_4()
                    .py_2()
                    .text_color(negative)
                    .child(render_error(error))
            }))
            .child(body)
    }
}

#[cfg(test)]
mod sorting_tests {
    use super::{LibrarySort, SavedBuild, SortColumn, SortDirection};
    use hsplanner_build::{BuildSnapshot, library::Library, notes::Notes};

    fn build(name: &str, level: u32) -> SavedBuild {
        let mut library = Library::default();
        library
            .create(
                name,
                &BuildSnapshot {
                    class_id: Some("stormweaver".into()),
                    level,
                    ..Default::default()
                },
                &Notes::default(),
                &[],
                None,
            )
            .unwrap();
        library.builds.remove(0)
    }

    fn names(builds: &[SavedBuild]) -> Vec<&str> {
        builds.iter().map(|build| build.name.as_str()).collect()
    }

    #[test]
    fn headers_toggle_and_choose_reference_default_directions() {
        let mut sort = LibrarySort::default();
        assert_eq!(sort.column, SortColumn::Modified);
        assert_eq!(sort.direction, SortDirection::Descending);
        sort.select(SortColumn::Modified);
        assert_eq!(sort.direction, SortDirection::Ascending);
        for column in [SortColumn::Name, SortColumn::Class] {
            sort.select(column);
            assert_eq!(sort.direction, SortDirection::Ascending);
            sort.select(column);
            assert_eq!(sort.direction, SortDirection::Descending);
        }
        for column in [
            SortColumn::Favorite,
            SortColumn::Level,
            SortColumn::Modified,
        ] {
            sort.select(column);
            assert_eq!(sort.direction, SortDirection::Descending);
        }
    }

    #[test]
    fn level_sort_uses_the_composed_build_snapshot() {
        let mut edited = build("Edited", 2);
        edited.snapshot.level = 90;
        let middle = build("Middle", 40);
        let early = build("Early", 10);
        let mut builds = vec![early, middle, edited];
        LibrarySort {
            column: SortColumn::Level,
            direction: SortDirection::Descending,
        }
        .apply(&mut builds, false);
        assert_eq!(names(&builds), ["Edited", "Middle", "Early"]);
    }

    #[test]
    fn favorite_sort_is_stable_in_both_directions() {
        let first = build("First", 1);
        let mut favorite = build("Favorite", 1);
        favorite.favorite = true;
        let second = build("Second", 1);
        let source = vec![first, favorite, second];
        for (direction, expected) in [
            (SortDirection::Ascending, ["First", "Second", "Favorite"]),
            (SortDirection::Descending, ["Favorite", "First", "Second"]),
        ] {
            let mut builds = source.clone();
            LibrarySort {
                column: SortColumn::Favorite,
                direction,
            }
            .apply(&mut builds, false);
            assert_eq!(names(&builds), expected);
        }
    }

    #[test]
    fn recent_membership_precedes_sorting_and_keeps_selected_document_identity() {
        let mut builds = (1..=13)
            .map(|index| {
                let mut build = build(&format!("Build {index:02}"), index);
                build.updated_at = format!("2026-09-{index:02}T10:00:00Z");
                build
            })
            .collect::<Vec<_>>();
        let selected = builds[7].id.clone();
        let selected_loadouts = builds[7].loadouts.clone();
        LibrarySort {
            column: SortColumn::Name,
            direction: SortDirection::Ascending,
        }
        .apply(&mut builds, true);
        assert_eq!(builds.len(), 12);
        assert_eq!(builds.first().unwrap().name, "Build 02");
        assert_eq!(builds.last().unwrap().name, "Build 13");
        let selected = builds.iter().find(|build| build.id == selected).unwrap();
        for kind in [
            hsplanner_build::loadout::LoadoutKind::Incarnation,
            hsplanner_build::loadout::LoadoutKind::Ether,
            hsplanner_build::loadout::LoadoutKind::Gear,
            hsplanner_build::loadout::LoadoutKind::Skills,
        ] {
            assert_eq!(
                selected.loadouts.active_id(kind),
                selected_loadouts.active_id(kind)
            );
        }
    }

    #[test]
    fn text_columns_use_case_insensitive_names_and_displayed_class_names() {
        let mut unknown = build("alpha", 1);
        unknown.class_id = Some("aaa-invalid-class".into());
        let known = build("Zulu", 1);
        let mut builds = vec![known, unknown];
        LibrarySort {
            column: SortColumn::Name,
            direction: SortDirection::Ascending,
        }
        .apply(&mut builds, false);
        assert_eq!(names(&builds), ["alpha", "Zulu"]);
        LibrarySort {
            column: SortColumn::Class,
            direction: SortDirection::Ascending,
        }
        .apply(&mut builds, false);
        assert_eq!(names(&builds), ["Zulu", "alpha"]);
    }
}
