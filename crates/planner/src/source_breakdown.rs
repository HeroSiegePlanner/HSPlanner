//! Stat source tooltip over the engine breakdown contract.
use crate::hitbox::AreaPreview;
use crate::projectile::FlightPreview;
use gpui_kit::{
    base::Disableable,
    component::{WindowExt, button::Button},
    prelude::*,
    *,
};
use hsplanner_build::{BuildSnapshot, session::Session};
use hsplanner_engine::calc::stats::{
    CUSTOM_SOURCE_LABEL, SourceContribution, SourceType, StatBreakdown, StatTypeSubtotal,
};
use hsplanner_ui::components::{
    ModalSize, PlannerDialogExt, modal_eyebrow, modal_footer, modal_header, modal_layout,
    modal_status,
};
use hsplanner_ui::i18n::{tr, trf};
use hsplanner_ui::numbers::{number, range};
use hsplanner_ui::scroll::PageScroll;
use hsplanner_ui::tooltip::CursorTooltipExt;
use hsplanner_ui::{
    theme::{self, TooltipTheme},
    tooltip_text::TooltipText,
};
use std::sync::Arc;

#[cfg(test)]
#[path = "source_window_tests.rs"]
mod window_tests;

fn units(value: f32) -> Rems {
    rems(value / 13.)
}

pub(crate) fn format_total(value: (f64, f64), percent: bool) -> String {
    let sign = if value.0 >= 0. { "+" } else { "" };
    let total = range(&number(value.0, 2), &number(value.1, 2));
    format!("{sign}{total}{}", if percent { "%" } else { "" })
}

fn multiplier(value: (f64, f64)) -> String {
    let factor = |percent: f64| number(1. + percent / 100., 3);
    format!("×{}", range(&factor(value.0), &factor(value.1)))
}

fn source_label(kind: SourceType) -> &'static str {
    match kind {
        SourceType::Class => tr("planner.sources.class"),
        SourceType::Allocated => tr("planner.sources.allocated"),
        SourceType::Level => tr("planner.sources.level"),
        SourceType::Attribute => tr("planner.sources.attribute"),
        SourceType::Item => tr("planner.sources.item"),
        SourceType::Socket => tr("planner.sources.socket"),
        SourceType::Skill => tr("planner.sources.skill"),
        SourceType::Subskill => tr("planner.sources.subtree"),
        SourceType::Custom => tr("planner.sources.config"),
        SourceType::Tree => tr("planner.sources.tree"),
    }
}
fn source_color(kind: SourceType, p: &TooltipTheme) -> Hsla {
    match kind {
        SourceType::Class => p.text.opacity(0.7),
        SourceType::Allocated => p.accent,
        SourceType::Level => p.muted,
        SourceType::Attribute => p.source_attribute,
        SourceType::Item => p.source_item,
        SourceType::Socket => p.source_socket,
        SourceType::Skill | SourceType::Subskill => p.source_skill,
        SourceType::Custom => p.source_custom,
        SourceType::Tree => p.source_tree,
    }
}
fn display_label(source: &SourceContribution) -> String {
    if let Some(forge) = &source.forge {
        return trf(
            "planner.sources.forged_modifier",
            &[("0", (forge.mod_name).to_string())],
        );
    }
    if source.label == CUSTOM_SOURCE_LABEL {
        return tr("planner.config.custom").to_owned();
    }
    if source.source_type != SourceType::Tree {
        return source.label.clone();
    }
    let label = source
        .label
        .strip_prefix("Tree: ")
        .or_else(|| source.label.strip_prefix("Incarnation: "))
        .unwrap_or(&source.label);
    let Some(start) = label.find(" #") else {
        return label.to_owned();
    };
    let digits = label[start + 2..]
        .chars()
        .take_while(char::is_ascii_digit)
        .count();
    if digits == 0 {
        return label.to_owned();
    }
    format!("{}{}", &label[..start], &label[start + 2 + digits..])
}

fn magnitude((low, high): (f64, f64)) -> f64 {
    low.abs().max(high.abs())
}

// Stable magnitude ordering, with forged contributions immediately below their item.
fn ordered_sources(sources: &[SourceContribution]) -> Vec<&SourceContribution> {
    let mut sorted: Vec<_> = sources.iter().collect();
    sorted.sort_by(|a, b| {
        magnitude(b.value)
            .total_cmp(&magnitude(a.value))
            .then_with(|| a.label.cmp(&b.label))
    });
    let mut result = Vec::with_capacity(sorted.len());
    for source in sorted.iter().filter(|s| s.forge.is_none()) {
        result.push(*source);
        if source.source_type == SourceType::Item {
            for child in &sorted {
                if child
                    .forge
                    .as_ref()
                    .is_some_and(|forge| forge.item_name == source.label)
                    && !result.iter().any(|s| std::ptr::eq(*s, *child))
                {
                    result.push(*child);
                }
            }
        }
    }
    for source in sorted {
        if !result.iter().any(|s| std::ptr::eq(*s, source)) {
            result.push(source);
        }
    }
    result
}

/// Equal contributions drawn as one row: the tree gives dozens of them.
struct SourceRow<'a> {
    id: String,
    label: String,
    sources: Vec<&'a SourceContribution>,
}

impl SourceRow<'_> {
    fn value(&self) -> (f64, f64) {
        self.sources.iter().fold((0., 0.), |sum, source| {
            (sum.0 + source.value.0, sum.1 + source.value.1)
        })
    }
}

fn merged_rows<'a>(
    sources: impl IntoIterator<Item = &'a SourceContribution>,
) -> Vec<SourceRow<'a>> {
    let mut rows: Vec<SourceRow<'a>> = vec![];
    for source in sources {
        let label = display_label(source);
        let item = source.forge.as_ref().map(|forge| &forge.item_name);
        let id = format!(
            "{:?}-{label}-{:?}-{item:?}",
            source.source_type, source.value
        );
        match rows.iter_mut().find(|row| row.id == id) {
            Some(row) => row.sources.push(source),
            None => rows.push(SourceRow {
                id,
                label,
                sources: vec![source],
            }),
        }
    }
    // Forged rows stay below their item; without them the largest sum comes first.
    if rows.iter().all(|row| row.sources[0].forge.is_none()) {
        rows.sort_by(|a, b| magnitude(b.value()).total_cmp(&magnitude(a.value())));
    }
    rows
}

/// The dialog's rows start where its title does; the tooltip stays dense.
fn inset(in_dialog: bool) -> Rems {
    rems(if in_dialog { 1.5 } else { 0.75 })
}

fn section(key: &str, value: Option<String>, in_dialog: bool, cx: &App) -> Div {
    let title = tr(key);
    let p = cx.global::<TooltipTheme>();
    div()
        .flex()
        .items_baseline()
        .justify_between()
        .gap_2()
        .px(inset(in_dialog))
        .py_1()
        .bg(p.accent_deep.opacity(0.1))
        .border_b_1()
        .border_color(p.border.opacity(0.4))
        .text_size(units(if in_dialog { 12. } else { 10. }))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.accent_hot.opacity(0.8))
        .child(div().text_size(units(10.)).child(TooltipText::new(
            SharedString::from(format!("source-section-{key}")),
            title.to_uppercase(),
            0.12,
        )))
        .children(value.map(|value| {
            div()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_color(p.accent_hot)
                .child(value)
        }))
}

pub(crate) fn value_row(label: &str, value: String, combined: bool, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div()
        .flex()
        .items_baseline()
        .justify_between()
        .gap_2()
        .text_size(units(12.))
        .text_color(if combined {
            p.accent_hot
        } else {
            p.text.opacity(0.7)
        })
        .child(div().min_w_0().child(label.to_owned()))
        .child(
            div()
                .flex_shrink_0()
                .font_family(theme::MONO_FONT_FAMILY)
                .child(value),
        )
}
/// A curve that changes nothing below its cap is a plain cap, so its raw total reads as overcap.
fn is_hard_cap(key: &str) -> bool {
    hsplanner_engine::calc::data::game_config()
        .diminishing_returns
        .as_ref()
        .and_then(|defs| defs.get(key))
        .is_some_and(|def| def.cap == Some(def.threshold))
}

/// The total, with the steps to it unless the sources simply add up.
fn calculation(b: &StatBreakdown, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    let total = format_total(b.combined, b.is_percent);
    let before_cap = b.pre_diminish.map(|raw| {
        let label = if is_hard_cap(&b.stat_key) {
            "planner.sources.overcap"
        } else {
            "planner.sources.before_returns"
        };
        value_row(tr(label), format_total(raw, b.is_percent), false, cx)
    });
    let rows = || div().px(inset(true)).py_2().flex().flex_col().gap_1();
    if !b.has_more && !b.has_increased {
        return div()
            .child(section("planner.sources.total", Some(total), true, cx))
            .children(before_cap.map(|row| rows().child(row)));
    }
    let flat = b.has_increased || !b.is_percent;
    let step = |key: &str, value: String| value_row(tr(key), value, false, cx);
    let [additive, more, formula] = if flat {
        [
            "planner.sources.additive_flat",
            "planner.sources.more",
            "planner.sources.flat_formula",
        ]
    } else {
        [
            "planner.sources.additive",
            "planner.sources.multiplicative_symbol",
            "planner.sources.percent_formula",
        ]
    };
    let steps = rows()
        .child(step(additive, format_total(b.additive_sum, !flat)))
        .when(b.has_increased, |rows| {
            let increased = format_total(b.increased_sum, true);
            rows.child(step("planner.sources.increased_percent", increased))
        })
        .when(b.has_more, |rows| {
            rows.child(step(more, multiplier(b.more_sum)))
        })
        .child(
            div()
                .border_t_1()
                .border_dashed()
                .border_color(p.border.opacity(0.6))
                .pt_1()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_size(units(11.))
                .text_color(p.text.opacity(0.4))
                .child(tr(formula)),
        )
        .child(
            value_row(tr("planner.sources.combined"), total, true, cx)
                .border_t_1()
                .border_color(p.border.opacity(0.4))
                .pt_1(),
        )
        .children(before_cap);
    div()
        .child(section("planner.sources.calculation", None, true, cx))
        .child(steps)
}

fn count_text(count: usize, cx: &App) -> Div {
    div()
        .flex_shrink_0()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_color(cx.global::<TooltipTheme>().text.opacity(0.5))
        .child(format!("×{count}"))
}

fn source_line(name: Div, value: Option<Div>, in_dialog: bool) -> Div {
    div()
        .w_full()
        .px(inset(in_dialog))
        // A row with a preview lies in a button, which has its own size and never wraps.
        .text_size(units(if in_dialog { 12. } else { 11. }))
        .whitespace_normal()
        .line_height(relative(1.5))
        .flex()
        .items_baseline()
        .justify_between()
        .gap_2()
        .child(name.flex_1().min_w_0().flex().items_baseline().gap_1p5())
        .children(value.map(|value| value.flex_shrink_0().font_family(theme::MONO_FONT_FAMILY)))
}

fn source_row(
    row: &SourceRow,
    percent: bool,
    group: &str,
    snapshot: Option<&BuildSnapshot>,
    cx: &App,
) -> AnyElement {
    let p = cx.global::<TooltipTheme>();
    let label = div()
        .min_w_0()
        .text_color(if row.sources[0].forge.is_some() {
            p.negative
        } else {
            p.text.opacity(0.8)
        })
        .when(snapshot.is_none(), |label| label.truncate())
        .child(row.label.clone());
    let count = row.sources.len();
    let name = div()
        .child(label)
        .when(count > 1, |name| name.child(count_text(count, cx)));
    let value = div()
        .text_color(p.accent_hot)
        .child(format_total(row.value(), percent));
    let line = source_line(name, Some(value), snapshot.is_some());
    match snapshot {
        Some(snapshot) => {
            let id = format!("{group}-{}", row.id);
            crate::source_preview::wrap(&id, &row.label, &row.sources, snapshot, line)
        }
        None => line.into_any_element(),
    }
}

/// The sources under the name of their kind; a kind with several rows also says its sum.
fn source_rows(
    sources: &[SourceContribution],
    by_type: &[StatTypeSubtotal],
    percent: bool,
    group: &str,
    snapshot: Option<&BuildSnapshot>,
    cx: &App,
) -> Div {
    let p = cx.global::<TooltipTheme>();
    let in_dialog = snapshot.is_some();
    let ordered = ordered_sources(sources);
    let kinds = by_type.iter().map(|kind| {
        let own = ordered.iter().copied();
        let rows = merged_rows(own.filter(|source| source.source_type == kind.source_type));
        let has_sum = rows.len() > 1;
        let name = div()
            .text_size(units(10.))
            .child(
                div()
                    .text_color(source_color(kind.source_type, p))
                    .child(source_label(kind.source_type)),
            )
            .when(has_sum, |name| {
                name.child(count_text(kind.count as usize, cx))
            });
        let sum = has_sum.then(|| {
            div()
                .text_color(p.text.opacity(0.5))
                .child(format_total(kind.sum, percent))
        });
        div()
            .flex()
            .flex_col()
            .gap_0p5()
            .child(source_line(name, sum, in_dialog))
            .children(
                rows.iter()
                    .map(|row| source_row(row, percent, group, snapshot, cx)),
            )
    });
    div().flex().flex_col().gap_2().py_2().children(kinds)
}

/// The main skill drawn beside a stat's sources.
pub(crate) enum Diagram {
    Area(AreaPreview),
    Flight(FlightPreview),
}

fn diagram(diagram: &Diagram, cx: &App) -> Div {
    match diagram {
        Diagram::Area(area) => div()
            .child(section(
                "planner.sources.area",
                crate::area_diagram::headline(area),
                true,
                cx,
            ))
            .child(crate::area_diagram::body(area, cx)),
        Diagram::Flight(flight) => div()
            .child(section(
                "planner.sources.flight",
                crate::flight_diagram::headline(flight),
                true,
                cx,
            ))
            .child(crate::flight_diagram::body(flight, cx)),
    }
}

/// Everything about the stat: the dialog, which has the build at hand, adds the calculation.
fn body(
    b: &StatBreakdown,
    snapshot: Option<&BuildSnapshot>,
    preview: Option<&Diagram>,
    cx: &App,
) -> Div {
    let in_dialog = snapshot.is_some();
    let is_percent = b.is_percent && !b.has_increased;
    let additive = if is_percent {
        "planner.sources.additive"
    } else {
        "planner.sources.additive_flat"
    };
    let band = |key: &str, value: String| section(key, Some(value), in_dialog, cx);
    let rows = |sources, by_type, percent, group| {
        source_rows(sources, by_type, percent, group, snapshot, cx)
    };
    div()
        .when(in_dialog, |v| v.child(calculation(b, cx)))
        .children(preview.map(|preview| diagram(preview, cx)))
        .when(b.has_more || b.has_increased, |v| {
            v.child(band(additive, format_total(b.additive_sum, is_percent)))
        })
        .child(rows(
            &b.additive_sources,
            &b.additive_by_type,
            is_percent,
            "additive",
        ))
        .when(b.has_increased, |v| {
            let sum = format_total(b.increased_sum, true);
            v.child(band("planner.sources.increased_percent", sum))
                .child(rows(
                    &b.increased_sources,
                    &b.increased_by_type,
                    true,
                    "increased",
                ))
        })
        .when(b.has_more, |v| {
            let product = multiplier(b.more_sum);
            v.child(band("planner.sources.multiplicative_total", product))
                .child(rows(&b.more_sources, &b.more_by_type, true, "more"))
        })
}

fn has_previews(b: &StatBreakdown, snapshot: &BuildSnapshot) -> bool {
    [&b.additive_sources, &b.increased_sources, &b.more_sources]
        .into_iter()
        .flatten()
        .any(|source| crate::source_preview::has_card(source, snapshot))
}

struct SourcesTooltip(Arc<StatBreakdown>);
impl Render for SourcesTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.global::<TooltipTheme>();
        div()
            .w(units(320.))
            .max_w(window.viewport_size().width - window.rem_size())
            .max_h(window.viewport_size().height - window.rem_size())
            .overflow_hidden()
            .rounded(units(4.))
            .border_1()
            .border_color(p.accent_deep.opacity(0.6))
            .bg(p.panel)
            .text_color(p.text)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .px_3()
                    .py_1p5()
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(p.accent.opacity(0.14), 0.),
                        linear_color_stop(p.accent.opacity(0.04), 1.),
                    ))
                    .child(
                        div()
                            .text_size(units(10.))
                            .text_color(p.accent_hot)
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(TooltipText::new(
                                "sources-title",
                                tr("planner.sources.title"),
                                0.12,
                            )),
                    )
                    .child(
                        div()
                            .text_size(units(9.))
                            .text_color(p.text.opacity(0.4))
                            .child(tr("planner.sources.pin_hint")),
                    ),
            )
            .child(body(&self.0, None, None, cx))
    }
}
struct SourceDialog {
    snapshot: BuildSnapshot,
    breakdown: Arc<StatBreakdown>,
    diagram: Option<Arc<Diagram>>,
    scroll: ScrollHandle,
    _subscription: Subscription,
}
impl Render for SourceDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.global::<TooltipTheme>();
        modal_layout(window)
            .text_color(p.text)
            .child(modal_header(
                modal_eyebrow("breakdown-eyebrow", tr("planner.sources.title")),
                crate::stat_labels::stat_name(&self.breakdown.stat_key, &self.breakdown.stat_name),
                None,
                cx,
            ))
            .child(
                div()
                    .id("source-breakdown-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .page_scroll(&self.scroll)
                    .child(body(
                        &self.breakdown,
                        Some(&self.snapshot),
                        self.diagram.as_deref(),
                        cx,
                    )),
            )
            .when(has_previews(&self.breakdown, &self.snapshot), |dialog| {
                let hint = modal_status(tr("planner.sources.preview_hint"), p.faint);
                dialog.child(modal_footer(cx).child(hint))
            })
    }
}
fn open(
    breakdown: Arc<StatBreakdown>,
    diagram: Option<Arc<Diagram>>,
    session: Entity<Session>,
    window: &mut Window,
    cx: &mut App,
) {
    let revision = session.read(cx).calculation_revision();
    let view = cx.new(|cx| {
        let subscription = cx.observe_in(&session, window, move |_, session, window, cx| {
            if session.read(cx).calculation_revision() != revision {
                window.close_dialog(cx);
            }
        });
        SourceDialog {
            snapshot: session.read(cx).snapshot().clone(),
            breakdown,
            diagram,
            scroll: ScrollHandle::new(),
            _subscription: subscription,
        }
    });
    window.open_planner_modal(cx, ModalSize::Standard, move |dialog, _, _| {
        dialog.child(view.clone())
    });
}

pub(crate) fn trigger(
    id: impl Into<ElementId>,
    button: Button,
    breakdown: StatBreakdown,
    diagram: Option<Diagram>,
    session: Entity<Session>,
) -> Stateful<Div> {
    let available =
        !breakdown.additive_sources.is_empty() || breakdown.has_increased || breakdown.has_more;
    let breakdown = Arc::new(breakdown);
    let diagram = diagram.map(Arc::new);
    let click_data = breakdown.clone();
    let click_diagram = diagram.clone();
    let click_session = session.clone();
    div()
        .id(id)
        .w_full()
        .when(available, |v| {
            let hover_data = breakdown.clone();
            v.cursor_tooltip_view(move |_, cx| {
                cx.new(|_| SourcesTooltip(hover_data.clone())).into()
            })
            .on_mouse_down(MouseButton::Right, move |_, window, cx| {
                cx.stop_propagation();
                open(
                    breakdown.clone(),
                    diagram.clone(),
                    session.clone(),
                    window,
                    cx,
                );
            })
        })
        .child(button.disabled(!available).on_click(move |_, window, cx| {
            if available {
                open(
                    click_data.clone(),
                    click_diagram.clone(),
                    click_session.clone(),
                    window,
                    cx,
                );
            }
        }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use hsplanner_engine::calc::stats::{Forge, compute_stat_breakdown};
    #[::core::prelude::v1::test]
    fn attack_speed_uses_engine_totals_and_formats_factors_not_percent_sums() {
        let source = |kind, value| SourceContribution {
            label: "Attack Speed".into(),
            source_type: kind,
            value,
            forge: None,
        };
        let sources = std::collections::HashMap::from([
            (
                "increased_attack_speed".into(),
                vec![source(SourceType::Item, (170., 227.))],
            ),
            (
                "increased_attack_speed_more".into(),
                vec![source(SourceType::Tree, (5., 5.))],
            ),
        ]);
        let b = compute_stat_breakdown(&sources, "increased_attack_speed", Some((178.5, 238.35)));
        assert_eq!(format_total(b.combined, true), "+178.5–238.35%");
        assert_eq!(format_total(b.additive_sum, true), "+170–227%");
        assert_eq!(multiplier(b.more_sum), "×1.05");
        assert_eq!(b.additive_by_type[0].count, 1);
        assert_eq!(multiplier((-5., 10.)), "×0.95–1.1");
        assert_eq!(format_total((0., 0.), false), "+0");
        assert_eq!(format_total((-1.25, 2.5), true), "-1.25 – 2.5%");
    }
    #[::core::prelude::v1::test]
    fn plain_caps_read_as_overcap_and_curves_as_diminishing_returns() {
        assert!(is_hard_cap("ignore_fire_res"));
        assert!(is_hard_cap("ignore_all_res"));
        assert!(!is_hard_cap("faster_cast_rate"));
        assert!(!is_hard_cap("deadly_blow"));
    }
    #[::core::prelude::v1::test]
    fn ordering_retains_duplicates_and_keeps_forge_below_parent() {
        let source = |label: &str, value| SourceContribution {
            label: label.into(),
            source_type: SourceType::Item,
            value: (value, value),
            forge: None,
        };
        let parent = source("Axe", 5.);
        let mut forge = source("Crystal", 50.);
        forge.forge = Some(Forge {
            item_name: "Axe".into(),
            mod_name: "Damage".into(),
            kind: hsplanner_engine::calc::data::ForgeKind::SatanicCrystal,
        });
        let sources = vec![parent, source("Other", 10.), forge, source("Other", 10.)];
        let ordered = ordered_sources(&sources);
        assert_eq!(
            ordered.iter().map(|s| s.label.as_str()).collect::<Vec<_>>(),
            ["Other", "Other", "Axe", "Crystal"]
        );
    }
    #[::core::prelude::v1::test]
    fn tree_labels_remove_identity_but_preserve_condition() {
        let s = SourceContribution {
            label: "Tree: Attack Speed #123 (conditional)".into(),
            source_type: SourceType::Tree,
            value: (3., 3.),
            forge: None,
        };
        assert_eq!(display_label(&s), "Attack Speed (conditional)");
    }
}
