use gpui_kit::{
    App, Div, FontWeight, InteractiveElement, ParentElement, Stateful, Styled, div, relative, rems,
};
use hsplanner_engine::calc::{performance_diff::PerformanceDiff, skills::Ranged};
use hsplanner_ui::{
    i18n::{tr, trf},
    numbers::{number, range},
};

use crate::{build_session::PreviewResult, theme::TooltipTheme};

pub fn format_number(value: f64, percent: bool) -> String {
    format_range((value, value), percent)
}

pub fn format_range(value: Ranged, percent: bool) -> String {
    let text = range(&number(value.0, 1), &number(value.1, 1));
    if percent { format!("{text}%") } else { text }
}

pub(crate) fn change_row(change: &PerformanceDiff, palette: &TooltipTheme) -> Stateful<Div> {
    div()
        .id(gpui_kit::SharedString::from(change.key().to_owned()))
        .text_color(change_color(change, palette))
        .child(gpui_kit::text!(id = "change", format_change(change)))
}

pub fn format_change(change: &PerformanceDiff) -> String {
    let delta = format_number(change.delta(), change.is_percent());
    let sign = if change.delta() > 0. { "+" } else { "" };
    let base = (change.before().0 + change.before().1) / 2.;
    let relative = if base > 0. && !change.is_percent() {
        format!(" ({:+.1}%)", change.delta() / base * 100.)
    } else {
        String::new()
    };
    let label = crate::stat_labels::performance_name(change);
    format!("{sign}{delta} {label}{relative}")
}

fn change_color(change: &PerformanceDiff, palette: &TooltipTheme) -> gpui_kit::Hsla {
    let key = change.key().split(':').next_back().unwrap_or(change.key());
    let direction = match key {
        "hit_dps" | "combined_dps" | "avg_hit" | "life" | "mana" | "armor" | "strength"
        | "dexterity" | "intelligence" | "energy" | "vitality" | "attack_speed" | "cast_speed"
        | "life_regen" | "mana_regen" | "critical_chance" | "critical_damage"
        | "damage_reduction" | "block_chance" | "dodge_chance" => 1.,
        "mana_cost" | "cooldown" | "damage_taken" => -1.,
        _ => return palette.neutral,
    };
    if change.delta() * direction > 0. {
        palette.positive
    } else {
        palette.negative
    }
}

pub fn preview_changes(
    preview: Option<&PreviewResult>,
    pending: bool,
    limit: Option<usize>,
    cx: &App,
) -> Div {
    let palette = cx.global::<TooltipTheme>();
    let mut panel = div()
        .flex()
        .flex_col()
        .gap_2()
        .text_size(rems(12. / 13.))
        .line_height(relative(1.25))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(palette.muted)
                .child(tr("tree.changes.heading")),
        );
    let Some(preview) = preview else {
        return panel.child(div().text_color(palette.faint).child(if pending {
            tr("tree.changes.calculating")
        } else {
            tr("tree.changes.unavailable")
        }));
    };
    let path_label = if preview.removed > 0 {
        trf(
            "tree.changes.removing",
            &[("count", preview.removed.to_string())],
        )
    } else {
        trf(
            "tree.changes.allocating",
            &[("count", preview.added.to_string())],
        )
    };
    let mut groups = vec![(
        "single",
        tr("tree.changes.node").to_owned(),
        &preview.single,
    )];
    if preview.added > 1 || preview.removed > 1 {
        groups.push(("path", path_label, &preview.path));
    }
    for (id, label, changes) in groups {
        let mut group = div()
            .id(id)
            .flex()
            .flex_col()
            .gap_1()
            .child(div().text_xs().text_color(palette.accent).child(label));
        if changes.is_empty() {
            group = group.child(
                div()
                    .text_color(palette.faint)
                    .child(tr("tree.changes.none")),
            );
        } else {
            let count = limit.unwrap_or(changes.len()).min(changes.len());
            group = group.children(
                changes
                    .iter()
                    .take(count)
                    .map(|change| change_row(change, palette)),
            );
            if count < changes.len() {
                group = group.child(div().text_xs().text_color(palette.muted).child(trf(
                    "tree.changes.more",
                    &[("count", (changes.len() - count).to_string())],
                )));
            }
        }
        panel = panel.child(group);
    }
    panel
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn a_range_says_its_unit_once() {
        assert_eq!(format_range((25., 35.), true), "25–35%");
        assert_eq!(format_range((-33.4, -12.3), true), "-33.4 – -12.3%");
        assert_eq!(format_range((12_345., 12_345.), false), "12,345");
        assert_eq!(format_range((1.71, 1.88), false), "1.7–1.9");
    }
}
