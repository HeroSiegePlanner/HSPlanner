//! The "choose one" lists: every picker of the gear dialog and the tree's socket dialog.
use crate::gear_sections::{chip, group_header, row_background, units};
use crate::item_tooltip::{SocketStats, description_without_value, socketable_tooltip};
use gpui_kit::component::{
    Icon, IconName,
    input::{Input, InputState},
};
use gpui_kit::{prelude::*, *};
use hsplanner_ui::controls::{PlannerControl, segment};
use hsplanner_ui::i18n::{tr, trf};
use hsplanner_ui::theme::{self, TooltipTheme};
use hsplanner_ui::tooltip::CursorTooltipExt;
use std::{cmp::Reverse, collections::BTreeMap, ops::Range, rc::Rc};

pub(crate) const PREFIXES: &str = "Prefixes";
pub(crate) const SUFFIXES: &str = "Suffixes";
pub(crate) const UNHOLY: &str = "Unholy";
pub(crate) const OTHER: &str = "Other";
pub(crate) const LIST_WIDTH: f32 = 760.;
const ROWS_ABOVE_CURRENT: usize = 2;
const OVERDRAW: Pixels = px(200.);
pub(crate) const ICON_SIZE: f32 = 36.;
const SOCKETABLE_ICON_SIZE: f32 = 22.;

#[derive(Clone, Default)]
pub(crate) struct Choice {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) detail: String,
    pub(crate) note: String,
    pub(crate) keywords: String,
    pub(crate) icon: Option<ImageSource>,
    pub(crate) tone: Option<Hsla>,
    pub(crate) tier: Option<u32>,
    pub(crate) group: &'static str,
    pub(crate) rank: u32,
    pub(crate) stats: SocketStats,
    pub(crate) is_effect: bool,
}

impl Choice {
    pub(crate) fn new(id: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: name.into(),
            ..Self::default()
        }
    }

    pub(crate) fn none(name: &str) -> Self {
        Self {
            rank: 1,
            ..Self::new("", name)
        }
    }

    pub(crate) fn effect(id: &str, effect: &str) -> Self {
        Self {
            is_effect: true,
            ..Self::new(id, effect)
        }
    }

    pub(crate) fn named(mut self, name: &str) -> Self {
        if !self.label.to_lowercase().contains(&name.to_lowercase()) {
            self.note = name.to_owned();
        }
        self
    }

    pub(crate) fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }

    pub(crate) fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    pub(crate) fn group(mut self, group: &'static str) -> Self {
        self.group = group;
        self
    }

    pub(crate) fn icon(mut self, icon: Option<impl Into<ImageSource>>) -> Self {
        self.icon = icon.map(Into::into);
        self
    }

    pub(crate) fn tone(mut self, tone: Hsla) -> Self {
        self.tone = Some(tone);
        self
    }

    /// The words of the query in any order, but together: all in the name, or all in the stats.
    fn matches(&self, query: &str) -> bool {
        [&self.label, &self.detail, &self.note, &self.keywords]
            .into_iter()
            .any(|text| has_words(text, query))
    }

    /// How far a match is from the name: the name itself, its beginning, or anything else.
    fn distance(&self, query: &str) -> u8 {
        let name = sort_name(&self.label);
        if name == query {
            0
        } else if name.starts_with(query) || self.detail.to_lowercase().starts_with(query) {
            1
        } else {
            2
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        self.id == other.id
            && self.label == other.label
            && self.detail == other.detail
            && self.group == other.group
    }
}

pub(crate) struct Choices {
    rows: Vec<Choice>,
    /// The groups of the whole list, each with its number of matches.
    groups: Vec<(&'static str, usize)>,
    pub(crate) group: Option<&'static str>,
    pub(crate) has_icons: bool,
    pub(crate) list: ListState,
    pub(crate) cursor: Option<usize>,
}

impl Choices {
    pub(crate) fn new() -> Self {
        Self {
            rows: vec![],
            groups: vec![],
            group: None,
            has_icons: false,
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
            cursor: None,
        }
    }

    pub(crate) fn rows(&self) -> &[Choice] {
        &self.rows
    }

    pub(crate) fn current(&self) -> Option<&Choice> {
        self.rows.get(self.cursor?)
    }

    /// Sorts the rows, counts each group's matches and keeps those of the chosen group.
    /// A search puts the closest name first, with its group: Enter takes "Ol", not a gem with "Cold".
    pub(crate) fn show(&mut self, mut rows: Vec<Choice>, query: &str) {
        let query = query.trim().to_lowercase();
        let mut closest = BTreeMap::new();
        for row in &rows {
            let group = closest.entry((row.group == OTHER, row.group));
            let distance = group.or_insert(u8::MAX);
            *distance = row.distance(&query).min(*distance);
        }
        rows.sort_by_cached_key(|row| {
            let group = (row.group == OTHER, row.group);
            (
                closest[&group],
                group,
                row.distance(&query),
                Reverse(row.rank),
                sort_name(&row.label),
                row.id.clone(),
            )
        });
        self.has_icons = rows.iter().any(|row| row.icon.is_some());
        rows.retain(|row| row.matches(&query));
        self.groups = closest
            .into_keys()
            .map(|(_, group)| (group, rows.iter().filter(|row| row.group == group).count()))
            .collect();
        rows.retain(|row| self.group.is_none_or(|group| group == row.group));
        let is_same =
            rows.len() == self.rows.len() && rows.iter().zip(&self.rows).all(|(a, b)| a.is_same(b));
        self.rows = rows;
        if !is_same {
            self.reset(self.rows.len(), !query.is_empty());
        }
    }

    /// Only a search highlights a row by itself: Enter in a list just opened changes nothing.
    pub(crate) fn reset(&mut self, count: usize, is_searching: bool) {
        self.list.reset(count);
        self.cursor = (is_searching && count > 0).then_some(0);
    }

    pub(crate) fn clear(&mut self) {
        self.rows.clear();
        self.groups.clear();
        self.group = None;
        self.reset(0, false);
    }

    pub(crate) fn highlight(&mut self, id: Option<&str>) {
        self.cursor = id.and_then(|id| self.rows.iter().position(|row| row.id == id));
        if let Some(index) = self.cursor {
            self.list.scroll_to(ListOffset {
                item_ix: index.saturating_sub(ROWS_ABOVE_CURRENT),
                offset_in_item: px(0.),
            });
        }
    }

    pub(crate) fn move_highlight(&mut self, rows: isize) {
        let Some(last) = self.list.item_count().checked_sub(1) else {
            return;
        };
        let index = self
            .cursor
            .map_or(0, |index| index.saturating_add_signed(rows).min(last));
        self.cursor = Some(index);
        self.list.scroll_to_reveal_item(index);
    }

    pub(crate) fn with_header(&self, index: usize, row: Stateful<Div>, cx: &App) -> AnyElement {
        let header = self.header(index).map(|label| group_header(label, cx));
        div()
            .w_full()
            .children(header)
            .child(row)
            .into_any_element()
    }

    fn header(&self, index: usize) -> Option<&'static str> {
        let group = self.rows.get(index)?.group;
        let starts = index == 0 || self.rows[index - 1].group != group;
        (starts && self.groups.len() > 1 && !group.is_empty()).then(|| group_label(group))
    }

    pub(crate) fn filters(
        &self,
        on_choose: impl Fn(&Option<&'static str>, &mut Window, &mut App) + 'static,
        cx: &App,
    ) -> Option<Div> {
        if self.groups.len() < 2 {
            return None;
        }
        let on_choose = Rc::new(on_choose);
        let filter = |id: &str, label: &str, count: usize, group: Option<&'static str>| {
            let on_choose = on_choose.clone();
            segment(
                SharedString::from(format!("picker-group-{id}")),
                format!("{label} {count}"),
                self.group == group,
                cx,
            )
            .on_click(move |_, window, cx| on_choose(&group, window, cx))
        };
        let all = self.groups.iter().map(|(_, count)| count).sum();
        Some(
            div()
                .flex()
                .flex_wrap()
                .gap_1p5()
                .child(filter("all", tr("planner.stats.all"), all, None))
                .children(
                    self.groups.iter().map(|&(group, count)| {
                        filter(group, group_label(group), count, Some(group))
                    }),
                ),
        )
    }
}

/// Every word of the lowercase query, in any order.
pub(crate) fn has_words(text: &str, query: &str) -> bool {
    let text = text.to_lowercase();
    query.split_whitespace().all(|word| text.contains(word))
}

/// A row goes by what it is about: "+[3-24] to Strength" is under S.
fn sort_name(label: &str) -> String {
    let name = description_without_value(label).to_lowercase();
    match name.strip_prefix("to ") {
        Some(stat) => stat.to_owned(),
        None => name,
    }
}

fn group_label(group: &'static str) -> &'static str {
    match group {
        PREFIXES => tr("gear.prefixes"),
        SUFFIXES => tr("gear.suffixes"),
        UNHOLY => tr("gear.unholy_affixes"),
        OTHER => tr("planner.stats.other"),
        "Gems" => tr("gear.group_gems"),
        "Jewels" => tr("gear.group_jewels"),
        "Soulgems" => tr("gear.group_soulgems"),
        "Runes" => tr("gear.group_runes"),
        group => group,
    }
}

/// Where an effect says its number: "+[10-25]%" in "+[10-25]% to Fire Resistance".
fn number_span(effect: &str) -> Option<Range<usize>> {
    let number = effect.split_whitespace().find(|word| {
        word.starts_with(['+', '-', '[']) || word.starts_with(|c: char| c.is_ascii_digit())
    })?;
    let start = effect.find(number)?;
    Some(start..start + number.len())
}

pub(crate) fn row_frame(
    id: &str,
    name: &str,
    selected: bool,
    highlighted: bool,
    cx: &App,
) -> Stateful<Div> {
    let p = cx.global::<TooltipTheme>();
    let row = div()
        .id(SharedString::from(format!("choice-{id}")))
        .role(Role::ListBoxOption)
        .aria_label(name.to_owned())
        .aria_selected(selected)
        .relative()
        .w_full()
        .flex_none()
        .flex()
        .items_center()
        .gap_3()
        .px_6()
        .py_2()
        .border_b_1()
        .border_color(p.border)
        .cursor_pointer()
        .child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w_0p5()
                .bg(p.accent)
                .when(!selected, |bar| bar.invisible()),
        );
    row_background(row, selected, highlighted, cx)
}

pub(crate) fn row_icon(icon: Option<ImageSource>, size: f32) -> Div {
    div()
        .size(units(size))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .children(icon.map(|icon| img(icon).size_full().object_fit(ObjectFit::Contain)))
}

pub(crate) fn row_name(name: impl IntoElement, tone: Hsla) -> Div {
    div()
        .min_w_0()
        .truncate()
        .text_size(units(12.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(tone)
        .child(name)
}

pub(crate) fn row_text(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .min_w_0()
        .truncate()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(11.))
        .text_color(color)
        .child(text.into())
}

pub(crate) fn choice_row(
    choice: &Choice,
    has_icons: bool,
    selected: bool,
    highlighted: bool,
    cx: &App,
) -> Stateful<Div> {
    let p = cx.global::<TooltipTheme>();
    let number = choice
        .is_effect
        .then(|| number_span(&choice.label))
        .flatten();
    let label = StyledText::new(choice.label.clone()).with_highlights(number.map(|span| {
        let gold = HighlightStyle {
            color: Some(p.accent_hot),
            ..HighlightStyle::default()
        };
        (span, gold)
    }));
    row_frame(&choice.id, &choice.label, selected, highlighted, cx)
        .children(has_icons.then(|| row_icon(choice.icon.clone(), ICON_SIZE)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_3()
                        .child(row_name(label, choice.tone.unwrap_or(p.text)).flex_1())
                        .when(!choice.note.is_empty(), |line| {
                            line.child(row_text(choice.note.clone(), p.muted).flex_none())
                        }),
                )
                .when(!choice.detail.is_empty(), |lines| {
                    lines.child(row_text(choice.detail.clone(), p.muted))
                }),
        )
}

pub(crate) fn socketable_row(
    choice: &Choice,
    selected: bool,
    highlighted: bool,
    cx: &App,
) -> Stateful<Div> {
    let p = cx.global::<TooltipTheme>();
    let stats = if choice.detail.is_empty() {
        div()
            .truncate()
            .text_size(units(11.))
            .italic()
            .text_color(p.faint)
            .child(tr("item.socketable_no_stats"))
    } else {
        row_text(choice.detail.clone(), p.muted)
    };
    row_frame(&choice.id, &choice.label, selected, highlighted, cx)
        .child(row_icon(choice.icon.clone(), SOCKETABLE_ICON_SIZE))
        .child(
            row_name(choice.label.clone(), p.text)
                .w(units(128.))
                .flex_none(),
        )
        .children(choice.tier.map(|tier| {
            div()
                .min_w(units(28.))
                .flex_none()
                .child(tier_chip(tier, cx))
        }))
        .child(stats.flex_1().min_w_0())
        .cursor_tooltip_view(socketable_tooltip(choice.id.clone(), choice.stats.clone()))
}

fn tier_chip(tier: u32, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    let tone = if tier >= 4 {
        theme::rarity_color("relic", cx)
    } else {
        p.accent_hot
    };
    chip(
        trf("item.tier_short", &[("tier", tier.to_string())]),
        tone,
        p.accent_deep,
    )
    .whitespace_nowrap()
    .px_2()
    .py_0p5()
    .text_size(units(11.))
}

pub(crate) fn no_rows(text: &'static str, cx: &App) -> Div {
    div()
        .px_6()
        .py_10()
        .text_center()
        .text_size(units(13.))
        .text_color(cx.global::<TooltipTheme>().muted)
        .child(text)
}

pub(crate) fn search_field(search: &Entity<InputState>, cx: &App) -> Div {
    let faint = cx.global::<TooltipTheme>().faint;
    div().flex_1().min_w_0().child(
        Input::new(search)
            .planner_style(cx)
            .prefix(Icon::new(IconName::Search).size_3p5().text_color(faint)),
    )
}

/// A click on a blank area gives the keys back to the search.
pub(crate) fn refocus(
    search: &Entity<InputState>,
) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let search = search.clone();
    move |_, window, cx| {
        if !window.default_prevented() {
            window.focus(&search.read(cx).focus_handle(cx), cx);
            window.prevent_default();
        }
    }
}

pub(crate) fn list_page(
    controls: impl IntoIterator<Item = AnyElement>,
    rows: AnyElement,
    cx: &App,
) -> Div {
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap_2()
                .px_6()
                .py_3()
                .border_b_1()
                .border_color(cx.global::<TooltipTheme>().border)
                .children(controls),
        )
        .child(div().id("choices").flex_1().min_h_0().child(rows))
}
