//! Small dialogs over the library: names, tags and folder, and deleting a build.
use super::*;
use crate::create::dialog_error;
use gpui_kit::component::{
    IndexPath, WindowExt,
    select::{SearchableVec, Select, SelectItem, SelectState},
};
use hsplanner_ui::{
    components::{
        ModalSize, PlannerDialogExt, modal_body, modal_eyebrow, modal_footer, modal_header,
        modal_label, modal_layout, name_form,
    },
    controls::{ButtonTone, modal_button},
};

#[derive(Clone, Copy)]
pub(super) enum EditKind {
    NewFolder,
    RenameFolder,
    Rename,
}

impl LibraryView {
    pub(super) fn edit_dialog(
        &mut self,
        kind: EditKind,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let title_key = match kind {
            EditKind::NewFolder => "library.new_folder",
            EditKind::RenameFolder => "library.rename_folder",
            EditKind::Rename => "library.rename_build",
        };
        self.error = None;
        let input = cx.new(|cx| localized_input("library.name", window, cx));
        let build_id = self.selected.clone();
        if matches!(kind, EditKind::Rename) {
            let name = build_id
                .as_ref()
                .and_then(|id| self.session.read(cx).state().library.build(id))
                .map(|b| b.name.clone())
                .unwrap_or_default();
            input.update(cx, |input, cx| input.set_value(name, window, cx));
        }
        if matches!(kind, EditKind::RenameFolder) {
            let name = self
                .session
                .read(cx)
                .state()
                .library
                .folders
                .iter()
                .find(|folder| Some(&folder.id) == self.folder.as_ref())
                .map(|folder| folder.name.clone())
                .unwrap_or_default();
            input.update(cx, |input, cx| input.set_value(name, window, cx));
        }
        let focus = input.read(cx).focus_handle(cx);
        let weak = cx.entity().downgrade();
        window.open_planner_modal(cx, ModalSize::Form, move |dialog, _, cx| {
            let title = tr(title_key);
            let target = weak.clone();
            let input_for_save = input.clone();
            let build_id = build_id.clone();
            let error = weak.upgrade().and_then(|view| view.read(cx).error.clone());
            let content = name_form(
                tr("chrome.builds"),
                title,
                tr("library.name"),
                &input,
                error.map(|error| render_error(&error).into()),
                title,
                cx,
            );
            dialog
                .overlay_closable(false)
                .child(content)
                .on_ok(move |_, _, cx| {
                    // Both the button and Enter use Dialog's confirm action. A
                    // failed validation keeps the same input and focus mounted;
                    // successful dismissal restores focus through the modal host.
                    let name = input_for_save.read(cx).value().to_string();
                    target
                        .update(cx, |this, cx| {
                            let folder = this.folder.clone();
                            this.apply(cx, |session| match kind {
                                EditKind::NewFolder => session.edit_library(|library| {
                                    library.create_folder(&name, folder).map(|_| ())
                                }),
                                EditKind::RenameFolder => session.edit_library(|library| {
                                    library.rename_folder(
                                        folder.as_deref().ok_or("library.select_folder")?,
                                        &name,
                                    )
                                }),
                                EditKind::Rename => session.edit_library(|library| {
                                    library.rename(
                                        build_id.as_deref().ok_or("library.select_build")?,
                                        &name,
                                    )
                                }),
                            })
                        })
                        .unwrap_or(false)
                })
        });
        window.focus(&focus, cx);
    }
}

impl LibraryView {
    pub(super) fn delete_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let library = &self.session.read(cx).state().library;
        let Some(build) = self.selected.as_deref().and_then(|id| library.build(id)) else {
            return;
        };
        let id = build.id.clone();
        let title = trf("library.delete_title", &[("name", build.name.clone())]);
        let view = cx.entity().downgrade();
        // A dialog focuses its first button, and Enter there would delete.
        let focus = cx.focus_handle();
        let body = focus.clone();
        window.open_planner_modal(cx, ModalSize::Form, move |dialog, window, cx| {
            let (view, id) = (view.clone(), id.clone());
            dialog.overlay_closable(false).on_ok(|_, _, _| false).child(
                modal_layout(window)
                    .child(modal_header(
                        modal_eyebrow("delete-build-eyebrow", tr("chrome.builds")),
                        title.clone(),
                        None,
                        cx,
                    ))
                    .child(
                        modal_body("delete-build-body")
                            .track_focus(&body)
                            .child(tr("library.delete_detail")),
                    )
                    .child(
                        modal_footer(cx).child(
                            modal_button(
                                "delete-build",
                                tr("library.delete_build"),
                                ButtonTone::Danger,
                                cx,
                            )
                            .on_click(move |_, window, cx| {
                                let _ = view.update(cx, |this, cx| this.remove(&id, cx));
                                window.close_dialog(cx);
                            }),
                        ),
                    ),
            )
        });
        window.focus(&focus, cx);
    }

    fn remove(&mut self, id: &str, cx: &mut Context<Self>) {
        self.apply(cx, |session| {
            session.remove_build(id);
            Ok(())
        });
        self.reconcile_selection(cx);
    }

    pub(super) fn organize_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let library = &self.session.read(cx).state().library;
        let Some(build) = self.selected.as_deref().and_then(|id| library.build(id)) else {
            return;
        };
        let build = build.clone();
        let library = cx.entity().downgrade();
        let session = self.session.clone();
        let view = cx.new(|cx| OrganizeView::new(library, &session, build, window, cx));
        let focus = view.read(cx).tags.read(cx).focus_handle(cx);
        window.open_planner_modal(cx, ModalSize::Form, move |dialog, _, _| {
            let target = view.clone();
            dialog
                .overlay_closable(false)
                .child(view.clone())
                .on_ok(move |_, _, cx| target.update(cx, |view, cx| view.commit(cx)))
        });
        window.focus(&focus, cx);
    }
}

/// A folder the build can move to; `None` leaves it unfiled.
#[derive(Clone)]
struct Destination(Option<String>, SharedString);

impl SelectItem for Destination {
    type Value = Option<String>;
    fn title(&self) -> SharedString {
        self.1.clone()
    }
    fn value(&self) -> &Option<String> {
        &self.0
    }
}

struct OrganizeView {
    library: WeakEntity<LibraryView>,
    id: String,
    name: SharedString,
    tags: Entity<InputState>,
    folder: Entity<SelectState<SearchableVec<Destination>>>,
    error: Option<String>,
}

impl OrganizeView {
    fn new(
        library: WeakEntity<LibraryView>,
        session: &Entity<Session>,
        build: SavedBuild,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let tags = cx.new(|cx| {
            localized_input("library.tags_placeholder", window, cx)
                .default_value(build.tags.join(", "))
        });
        let folders = &session.read(cx).state().library.folders;
        let choices: Vec<_> = std::iter::once(Destination(None, tr("library.unfiled").into()))
            .chain(
                folders
                    .iter()
                    .map(|folder| Destination(Some(folder.id.clone()), folder.name.clone().into())),
            )
            .collect();
        let current = choices
            .iter()
            .position(|choice| choice.0 == build.folder_id)
            .map(IndexPath::new);
        let folder =
            cx.new(|cx| SelectState::new(SearchableVec::new(choices), current, window, cx));
        Self {
            library,
            id: build.id,
            name: build.name.into(),
            tags,
            folder,
            error: None,
        }
    }

    /// Saves both fields; `false` keeps the dialog open with the reason shown.
    fn commit(&mut self, cx: &mut Context<Self>) -> bool {
        let tags = self.tags.read(cx).value();
        let folder = self.folder.read(cx).selected_value().cloned().flatten();
        let id = self.id.clone();
        self.error = self
            .library
            .update(cx, |library, cx| {
                library.apply(cx, |session| {
                    session.edit_library(|library| {
                        library.set_tags(&id, &tags)?;
                        let build = library.build_mut(&id)?;
                        build.folder_id = folder;
                        build.updated_at = hsplanner_build::library::now();
                        Ok(())
                    })
                });
                library.error.take()
            })
            .unwrap_or_else(|_| Some("library.error.missing_build".into()));
        cx.notify();
        self.error.is_none()
    }
}

impl Render for OrganizeView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        modal_layout(window)
            .child(modal_header(
                modal_eyebrow("organize-eyebrow", tr("chrome.builds")),
                tr("library.organize_title"),
                Some(self.name.clone()),
                cx,
            ))
            .child(
                modal_body("organize-body")
                    .child(modal_label("organize-tags-label", tr("library.tags"), cx))
                    .child(Input::new(&self.tags).planner_style(cx))
                    .child(modal_label(
                        "organize-folder-label",
                        tr("library.folder"),
                        cx,
                    ))
                    .child(
                        Select::new(&self.folder)
                            .id("organize-folder")
                            .planner_style(cx)
                            .h_8()
                            .py_0()
                            .accessibility_label(tr("library.folder")),
                    )
                    .children(self.error.as_ref().map(|error| dialog_error(error, cx))),
            )
            .child(
                modal_footer(cx).child(
                    modal_button("organize-save", tr("shell.save"), ButtonTone::Primary, cx)
                        // Confirm would reach the focused folder list first.
                        .on_click(cx.listener(|this, _, window, cx| {
                            if this.commit(cx) {
                                window.close_dialog(cx);
                            }
                        })),
                ),
            )
    }
}
