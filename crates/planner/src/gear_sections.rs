//! Quiet-modern building blocks for the gear slot editor, after the reference SectionCard.
use gpui_kit::component::button::Button;
use gpui_kit::{prelude::*, *};
use hsplanner_ui::controls::{self, ButtonSize, ButtonTone, command_button};
use hsplanner_ui::{
    theme::{self, TooltipTheme},
    tooltip::CursorTooltipExt,
    tooltip_text::TooltipText,
};

pub(crate) fn units(value: f32) -> Rems {
    rems(value / 13.)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tone {
    Default,
    Satanic,
    Angelic,
    Set,
}

pub(crate) struct ToneColors {
    pub border: Hsla,
    pub dot: Hsla,
    pub label: Hsla,
    pub bg: Hsla,
}

pub(crate) fn tone_colors(tone: Tone, cx: &App) -> ToneColors {
    let p = cx.global::<TooltipTheme>();
    match tone {
        Tone::Default => ToneColors {
            border: p.border,
            dot: p.accent,
            label: p.text,
            bg: p.panel_secondary,
        },
        Tone::Satanic => ToneColors {
            border: p.negative.opacity(0.25),
            dot: p.negative,
            label: p.negative.opacity(0.9),
            bg: p.negative.opacity(0.06),
        },
        Tone::Angelic => ToneColors {
            border: p.angelic.opacity(0.25),
            dot: p.angelic,
            label: p.angelic.opacity(0.9),
            bg: p.angelic.opacity(0.06),
        },
        Tone::Set => ToneColors {
            border: p.positive.opacity(0.25),
            dot: p.positive,
            label: p.positive.opacity(0.9),
            bg: p.positive.opacity(0.06),
        },
    }
}

pub(crate) struct Section {
    pub id: &'static str,
    pub label: String,
    pub tone: Tone,
    pub default_open: bool,
    pub right: Option<AnyElement>,
    pub body: Option<Div>,
}

impl Section {
    pub(crate) fn new(id: &'static str, label: impl Into<String>, tone: Tone) -> Self {
        Self {
            id,
            label: label.into(),
            tone,
            default_open: false,
            right: None,
            body: None,
        }
    }

    pub(crate) fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    pub(crate) fn right(mut self, right: impl IntoElement) -> Self {
        self.right = Some(right.into_any_element());
        self
    }

    pub(crate) fn body(mut self, body: Div) -> Self {
        self.body = Some(body);
        self
    }
}

/// Card with a darker header bar: a dot, the label, a slot for summary and controls. Only a
/// section with a body folds and shows a chevron.
pub(crate) fn section_card(
    section: Section,
    open: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Stateful<Div> {
    let Section {
        id,
        label,
        tone,
        right,
        body,
        ..
    } = section;
    let p = cx.global::<TooltipTheme>();
    let colors = tone_colors(tone, cx);
    let folds = body.is_some();
    div()
        .id(id)
        .flex()
        .flex_col()
        .rounded_lg()
        .border_1()
        .border_color(colors.border)
        .bg(colors.bg)
        .overflow_hidden()
        .child(
            div()
                .id(SharedString::from(format!("{id}-header")))
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .min_h(units(38.))
                .px_4()
                .py_1p5()
                .bg(p.shadow.opacity(0.2))
                .when(folds, |view| {
                    view.hover(|v| v.bg(p.shadow.opacity(0.1)))
                        .cursor_pointer()
                        .on_click(on_toggle)
                })
                .child(
                    div()
                        .flex_none()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().size(units(6.)).rounded_full().bg(colors.dot))
                        .child(
                            div()
                                .text_size(units(12.))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(colors.label)
                                .child(label),
                        ),
                )
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap_2p5()
                        .children(right.map(|right| {
                            // Header actions must not toggle the card.
                            div()
                                .min_w_0()
                                .flex()
                                .items_center()
                                .gap_2()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(right)
                        }))
                        .when(folds, |view| {
                            view.child(
                                div()
                                    .flex_none()
                                    .font_family(theme::MONO_FONT_FAMILY)
                                    .text_size(units(13.))
                                    .line_height(relative(1.))
                                    .text_color(p.muted)
                                    .child(if open { "▾" } else { "▸" }),
                            )
                        }),
                ),
        )
        .when(open, |card| {
            card.children(
                body.map(|body| div().border_t_1().border_color(colors.border).child(body)),
            )
        })
}

/// The rows of a section, in line with its header.
pub(crate) fn section_rows() -> Div {
    div().px_4().py_3().flex().flex_col().gap_3()
}

/// Group heading in picker lists: "• Unholy", "• Gems".
pub(crate) fn group_header(label: impl Into<SharedString>, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div()
        .flex()
        .items_center()
        .gap_2()
        .px_6()
        .py_1p5()
        .border_b_1()
        .border_color(p.border)
        .bg(p.panel_secondary)
        .text_size(units(11.))
        .font_weight(FontWeight::MEDIUM)
        .text_color(p.muted)
        .child(div().size_1().rounded_full().bg(p.accent))
        .child(label.into())
}

pub(crate) fn row_background(
    row: Stateful<Div>,
    selected: bool,
    highlighted: bool,
    cx: &App,
) -> Stateful<Div> {
    let accent = cx.global::<TooltipTheme>().accent_hot;
    if highlighted {
        return row.bg(accent.opacity(0.12));
    }
    row.when(selected, |row| row.bg(accent.opacity(0.05)))
        .hover(|row| row.bg(accent.opacity(0.05)))
}

pub(crate) fn mono_summary(text: impl Into<String>, color: Hsla) -> Div {
    div()
        .min_w_0()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(10.))
        .text_color(color)
        .truncate()
        .max_w(units(220.))
        .child(text.into())
}

pub(crate) fn chip(text: impl Into<String>, color: Hsla, border: Hsla) -> Div {
    div()
        .px_1()
        .py_px()
        .rounded_sm()
        .border_1()
        .border_color(border)
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(9.))
        .text_color(color)
        .child(text.into())
}

/// Square 20px control for "−", "+" and "×"; `name` is its tooltip and what a screen reader
/// says. "×" removes, so its hover reddens.
pub(crate) fn icon_button(
    id: impl Into<ElementId>,
    glyph: &str,
    name: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let name = name.into();
    controls::icon_button(id, glyph, glyph == "×", cx)
        .flex_none()
        .accessibility_label(name.clone())
        .cursor_tooltip(name)
}

pub(crate) fn ghost_button(id: impl Into<ElementId>, label: &str, cx: &App) -> Button {
    command_button(
        id,
        label.to_owned(),
        ButtonTone::Ghost,
        ButtonSize::Small,
        cx,
    )
}

/// Small action in section headers (tr("gear.add"), tr("gear.reset")).
pub(crate) fn header_action(id: impl Into<ElementId>, label: &str, cx: &App) -> Button {
    command_button(
        id,
        label.to_owned(),
        ButtonTone::Neutral,
        ButtonSize::Small,
        cx,
    )
    .flex_none()
}

pub(crate) fn row_index(index: usize, cx: &App) -> Div {
    div()
        .w_3()
        .flex_shrink_0()
        .text_center()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(10.))
        .text_color(cx.global::<TooltipTheme>().faint)
        .child(format!("{}", index + 1))
}

pub(crate) fn hint(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_size(units(11.))
        .line_height(relative(1.4))
        .text_color(cx.global::<TooltipTheme>().muted)
        .child(text.into())
}

pub(crate) fn empty_note(text: &'static str, cx: &App) -> Div {
    hint(text, cx).px_4().py_3()
}

pub(crate) fn eyebrow(id: &'static str, text: &str, cx: &App) -> Div {
    div()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(10.))
        .text_color(cx.global::<TooltipTheme>().faint)
        .child(TooltipText::new(id, text.to_uppercase(), 0.18))
}
