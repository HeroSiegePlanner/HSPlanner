//! The places a build can be found in, smart lists and folders: a column, or a wrapped
//! row above the list when the window is narrow.
use super::*;

#[derive(Clone, PartialEq, Eq)]
enum Place {
    Recent,
    All,
    Favorites,
    Unfiled,
    Folder(String),
}

impl LibraryView {
    fn place(&self) -> Place {
        match &self.folder {
            _ if self.recent => Place::Recent,
            _ if self.favorites => Place::Favorites,
            _ if self.unfiled => Place::Unfiled,
            Some(id) => Place::Folder(id.clone()),
            None => Place::All,
        }
    }

    fn show(&mut self, place: Place, cx: &mut Context<Self>) {
        self.recent = place == Place::Recent;
        self.favorites = place == Place::Favorites;
        self.unfiled = place == Place::Unfiled;
        self.folder = match place {
            Place::Folder(id) => Some(id),
            _ => None,
        };
        self.page = 0;
        self.reconcile_selection(cx);
        cx.notify();
    }

    fn place_button(
        &self,
        id: impl Into<ElementId>,
        title: &str,
        count: usize,
        place: Place,
        cx: &Context<Self>,
    ) -> Button {
        navigation(id, title, count, self.place() == place, cx)
            .on_click(cx.listener(move |this, _, _, cx| this.show(place.clone(), cx)))
    }

    fn smart_lists(&self, cx: &Context<Self>) -> [Button; 4] {
        let builds = &self.session.read(cx).state().library.builds;
        let favorites = builds.iter().filter(|build| build.favorite).count();
        let unfiled = builds.iter().filter(|build| build.folder_id.is_none());
        [
            ("recent", builds.len().min(12), Place::Recent),
            ("all-builds", builds.len(), Place::All),
            ("favorites", favorites, Place::Favorites),
            ("unfiled", unfiled.count(), Place::Unfiled),
        ]
        .map(|(id, count, place)| {
            let title = match place {
                Place::Recent => tr("library.nav_recent"),
                Place::Favorites => tr("library.nav_favorites"),
                Place::Unfiled => tr("library.nav_unfiled"),
                _ => tr("library.nav_all"),
            };
            self.place_button(id, title, count, place, cx)
        })
    }

    fn folders(&self, cx: &Context<Self>) -> Vec<Button> {
        let library = &self.session.read(cx).state().library;
        let mut counts = std::collections::HashMap::new();
        for folder in library
            .builds
            .iter()
            .filter_map(|build| build.folder_id.as_deref())
        {
            *counts.entry(folder).or_insert(0) += 1;
        }
        let folders = library.folders.iter().map(|folder| {
            self.place_button(
                SharedString::from(format!("folder-{}", folder.id)),
                &format!("▱ {}", folder.name),
                counts.get(folder.id.as_str()).copied().unwrap_or(0),
                Place::Folder(folder.id.clone()),
                cx,
            )
        });
        folders.collect()
    }

    /// Commands of the open folder.
    fn folder_commands(&self, cx: &Context<Self>) -> Vec<Button> {
        let Some(id) = self.folder.clone() else {
            return vec![];
        };
        vec![
            Button::new("rename-folder")
                .planner_style(cx)
                .label(tr("library.rename_folder"))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.edit_dialog(EditKind::RenameFolder, window, cx)
                })),
            Button::new("delete-folder")
                .planner_style(cx)
                .label(tr("library.remove_folder"))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply(cx, |session| {
                        session.edit_library(|library| {
                            library.remove_folder(&id, false);
                            Ok(())
                        })
                    });
                    this.folder = None;
                })),
        ]
    }

    pub(super) fn places(&self, stacked: bool, cx: &Context<Self>) -> Div {
        let p = cx.global::<TooltipTheme>();
        if stacked {
            let places = self.smart_lists(cx).into_iter().chain(self.folders(cx));
            return div()
                .flex()
                .flex_wrap()
                .gap_1()
                .px_3()
                .py_2()
                .children(places.map(|place| place.w_auto()))
                .children(self.folder_commands(cx));
        }
        div()
            .w_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .border_r_1()
            .border_color(p.border)
            .child(label(tr("library.sidebar_title"), p.accent))
            .child(div().pt_3().child(label(tr("library.smart"), p.muted)))
            .children(self.smart_lists(cx))
            .child(div().pt_3().child(label(tr("library.folders"), p.muted)))
            .children(self.folders(cx))
            .children(self.folder_commands(cx))
    }
}
