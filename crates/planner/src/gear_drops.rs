//! Drop sources: where the game drops what the build is made of, and everything else.
use super::*;
use crate::choice_list::{has_words, list_page, no_rows, search_field};
use crate::drop_text::{general_odds, place_names, source_lines};
use crate::item_tooltip::{base_tooltip, equipped_ids, socketable_stats, socketable_tooltip};
use hsplanner_build::drops::{Pool, UsedIn, Wanted, catalog, wanted};
use hsplanner_ui::components::{
    ModalSize, PlannerDialogExt, modal_eyebrow, modal_header, modal_height, modal_label,
    modal_layout,
};
use hsplanner_ui::controls::segment;
use hsplanner_ui::scroll::PageScroll;
use hsplanner_ui::tooltip::CursorTooltipExt;

const OVERDRAW: Pixels = px(200.);

#[cfg(test)]
#[path = "gear_drops_tests.rs"]
mod tests;

impl GearView {
    pub(super) fn open_drops(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        open(&self.session, window, cx);
    }
}

fn open(session: &Entity<Session>, window: &mut Window, cx: &mut App) {
    let view = cx.new(|cx| DropsView::new(session.clone(), window, cx));
    let search = view.read(cx).search.clone();
    window.open_planner_modal(cx, ModalSize::Large, move |dialog, window, _| {
        dialog
            .h(modal_height(window))
            .overlay_closable(false)
            .on_ok(|_, _, _| false)
            .child(view.clone())
    });
    search.update(cx, |search, cx| search.focus(window, cx));
}

struct DropsView {
    session: Entity<Session>,
    /// Everything there is, or only what the build has.
    shows_all: bool,
    rows: Vec<Wanted>,
    search: Entity<InputState>,
    list: ListState,
    _subscription: Subscription,
}

impl DropsView {
    fn new(session: Entity<Session>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(tr("gear.drops.search")));
        let _subscription = cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.refresh(cx);
            }
        });
        let mut view = Self {
            session,
            shows_all: true,
            rows: vec![],
            search,
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
            _subscription,
        };
        view.refresh(cx);
        view
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let mut rows = if self.shows_all {
            catalog()
        } else {
            wanted(self.session.read(cx).snapshot())
        };
        let query = self.search.read(cx).value().to_lowercase();
        rows.retain(|wanted| has_words(&search_text(wanted), &query));
        self.list.reset(rows.len());
        self.rows = rows;
        cx.notify();
    }

    fn filter(&self, id: &'static str, label: &str, all: bool, cx: &Context<Self>) -> Button {
        segment(id, label.to_owned(), self.shows_all == all, cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.shows_all = all;
                this.refresh(cx);
            },
        ))
    }

    fn row(&mut self, index: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(wanted) = self.rows.get(index) else {
            return div().into_any_element();
        };
        let starts = index == 0 || self.rows[index - 1].pool != wanted.pool;
        div()
            .w_full()
            .px_6()
            .children(starts.then(|| heading(wanted.pool, cx)))
            .child(self.source(wanted, cx))
            .into_any_element()
    }

    fn source(&self, wanted: &Wanted, cx: &App) -> impl IntoElement + use<> {
        let p = cx.global::<TooltipTheme>();
        let odds = match wanted.source {
            Some(source) => general_odds(source).unwrap_or_default(),
            None => "—".to_owned(),
        };
        let lines = wanted.source.map(source_lines).unwrap_or_default();
        let lines = lines.into_iter().enumerate().map(|(index, (text, odds))| {
            let id = format!("gear-drops-{}-{index}", wanted.id);
            let text = div()
                .id(SharedString::from(id))
                .test_support()
                .text_color(p.muted)
                .child(text);
            line(text, odds, p.positive).text_size(rems(11. / 13.))
        });
        let used_in: Vec<_> = wanted.used_in.iter().map(used_in_text).collect();
        div()
            .id(SharedString::from(format!("gear-drops-{}", wanted.id)))
            .test_support()
            .flex()
            .flex_col()
            .gap_1()
            .py_3()
            .border_b_1()
            .border_color(p.border)
            .child(line(self.name(wanted, cx).test_support(), odds, p.text))
            .children((!used_in.is_empty()).then(|| {
                div()
                    .text_size(rems(11. / 13.))
                    .text_color(p.faint)
                    .child(used_in.join(", "))
            }))
            .children(lines)
    }

    fn name(&self, wanted: &Wanted, cx: &App) -> Stateful<Div> {
        let base = data::get_item(&wanted.id);
        let color = base.map_or(cx.global::<TooltipTheme>().text, |base| {
            theme::rarity_color(&base.rarity, cx)
        });
        let name = name(&wanted.id);
        let title = if wanted.count > 1 {
            format!("{name} ×{}", wanted.count)
        } else {
            name
        };
        let title = div()
            .id(SharedString::from(format!("gear-drops-name-{}", wanted.id)))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(color)
            .child(title);
        match base {
            Some(base) => {
                let equipped = equipped_ids(&self.session.read(cx).snapshot().inventory);
                title.cursor_tooltip_view(base_tooltip(base, equipped))
            }
            None => {
                let stats = socketable_stats(&wanted.id).unwrap_or_default();
                title.cursor_tooltip_view(socketable_tooltip(wanted.id.clone(), stats))
            }
        }
    }
}

impl Render for DropsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = if self.rows.is_empty() {
            let is_searching = !self.search.read(cx).value().is_empty();
            let text = if is_searching {
                "gear.no_matching_items"
            } else {
                "gear.drops.empty"
            };
            no_rows(tr(text), cx).into_any_element()
        } else {
            list(self.list.clone(), cx.processor(Self::row))
                .size_full()
                .into_any_element()
        };
        let controls = div()
            .flex()
            .items_center()
            .gap_2()
            .child(self.filter("gear-drops-all", tr("gear.drops.all"), true, cx))
            .child(self.filter("gear-drops-build", tr("gear.drops.build"), false, cx))
            .child(search_field(&self.search, cx));
        modal_layout(window)
            .id("gear-drops-body")
            .page_scroll_list(&self.list)
            .child(modal_header(
                modal_eyebrow("gear-drops-eyebrow", tr("gear.gear")),
                tr("gear.drops.title"),
                Some(tr("gear.drops.subtitle").into()),
                cx,
            ))
            .child(
                list_page([controls.into_any_element()], rows, cx)
                    .flex_1()
                    .min_h_0(),
            )
    }
}

fn name(id: &str) -> String {
    data::get_item(id).map_or_else(|| editor::socketable_name(id), |base| base.name.clone())
}

fn search_text(wanted: &Wanted) -> String {
    let mut words = vec![name(&wanted.id)];
    if let Some(source) = wanted.source {
        words.extend(source_lines(source).into_iter().map(|(text, _)| text));
        words.extend(place_names(source).map(str::to_owned));
    }
    words.join(" ")
}

fn heading(pool: Pool, cx: &App) -> Div {
    let (id, label) = match pool {
        Pool::Equipment => ("equipment", "gear.equipment"),
        Pool::Bosses => ("bosses", "gear.drops.bosses"),
        Pool::Special => ("special", "gear.drops.special"),
        Pool::Runes => ("runes", "gear.group_runes"),
        Pool::AngelicRunes => ("angelic-runes", "gear.drops.angelic_runes"),
        Pool::Gems => ("gems", "gear.group_gems"),
        Pool::Soulgems => ("soulgems", "gear.group_soulgems"),
        Pool::NoOdds => ("no-odds", "gear.drops.unknown"),
    };
    div()
        .child(
            div()
                .id(SharedString::from(format!("gear-drops-{id}")))
                .test_support()
                .pt_4()
                .child(modal_label("gear-drops-label", tr(label), cx)),
        )
        .children((pool == Pool::Gems).then(|| {
            note("gear.drops.gems_note", cx)
                .id("gear-drops-gems-note")
                .test_support()
                .pt_1()
        }))
}

fn note(key: &str, cx: &App) -> Div {
    div()
        .text_size(rems(11. / 13.))
        .line_height(relative(1.45))
        .text_color(cx.global::<TooltipTheme>().muted)
        .child(tr(key))
}

fn line(left: impl IntoElement + Styled, right: String, color: Hsla) -> Div {
    div()
        .flex()
        .items_start()
        .gap_4()
        .child(div().flex_1().min_w_0().flex().child(left.min_w_0()))
        .child(
            div()
                .flex_none()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_color(color)
                .child(right),
        )
}

fn used_in_text(used_in: &UsedIn) -> String {
    match used_in {
        UsedIn::Slot(slot) => crate::gear_stash::slot_label(slot),
        UsedIn::MercenarySlot(slot) => format!(
            "{} · {}",
            tr("planner.common.mercenary"),
            crate::gear_stash::slot_label(slot)
        ),
        UsedIn::Tree => tr("loadouts.incarnation").to_owned(),
    }
}
