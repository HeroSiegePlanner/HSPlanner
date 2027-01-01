//! Custom stats as text: one stat per line, `//` notes, edited in its own dialog.
use super::*;
use crate::text_window::{InsertStat, Problem, StatList, TextState, text_columns, text_footer};
use gpui_kit::component::{
    WindowExt,
    input::{InlineToken, InputContent},
};
use hsplanner_engine::calc::skills::Ranged;
use hsplanner_ui::components::{
    ModalSize, PlannerDialogExt, modal_eyebrow, modal_header, modal_height, modal_layout,
};
use std::ops::Range;

pub(super) fn serialize_custom_stats(stats: &[CustomStat]) -> String {
    stats
        .iter()
        .map(|stat| {
            let name = data::game_config()
                .stats
                .iter()
                .find(|def| def.key == stat.stat_key)
                .map(|def| def.name.as_str())
                .unwrap_or(&stat.stat_key);
            format!("{} {name}", stat.value)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// A stat line: its stat, value, and the byte range of the stat name in the line.
struct LineMatch {
    stat: CustomStat,
    name: Range<usize>,
}

/// `None` for blank and note-only lines; `Some(None)` for a line that names no stat.
fn match_line(line: &str) -> Option<Option<LineMatch>> {
    let stat = line.split_once("//").map_or(line, |(stat, _)| stat);
    let end = stat.trim_end().len();
    let start = stat.len() - stat.trim_start().len();
    if start >= end {
        return None;
    }
    let body = &stat[start..end];
    let lower = body.to_lowercase();
    Some(
        data::game_config()
            .stats
            .iter()
            .filter(|def| def.is_on_sheet())
            .find_map(|def| {
                [def.name.as_str(), def.key.as_str()]
                    .into_iter()
                    .find_map(|name| {
                        let suffix = format!(" {}", name.to_lowercase());
                        let value = lower
                            .strip_suffix(&suffix)
                            .filter(|value| parse_custom_stat_value(value).is_some())?;
                        // Names are ASCII, so the suffix keeps its byte length in `body`.
                        let name_start = end - name.len();
                        Some(LineMatch {
                            stat: CustomStat {
                                stat_key: def.key.clone(),
                                value: value.split_whitespace().collect(),
                            },
                            name: name_start..end,
                        })
                    })
            }),
    )
}

pub(super) fn parse_custom_text(text: &str) -> (Vec<CustomStat>, Vec<String>) {
    let mut stats = Vec::new();
    let mut issues = Vec::new();
    for (ix, line) in text.lines().enumerate() {
        let Some(matched) = match_line(line) else {
            continue;
        };
        if let Some(matched) = matched {
            stats.push(matched.stat)
        } else {
            issues.push(trf(
                "planner.config.invalid_custom_line",
                &[("0", (ix + 1).to_string())],
            ))
        }
    }
    (stats, issues)
}

pub(super) fn tokenized(text: &str) -> InputContent {
    let mut content = InputContent::new(text.to_owned());
    let mut offset = 0;
    for line in text.split('\n') {
        if let Some(Some(matched)) = match_line(line) {
            let range = offset + matched.name.start..offset + matched.name.end;
            let token = InlineToken::new(matched.stat.stat_key, text[range.clone()].to_owned());
            let next = content.clone().with_token(range, token);
            content = next.unwrap_or(content);
        }
        offset += line.len() + 1;
    }
    content
}

/// The text the build was saved with, or one rebuilt from its stats when they no
/// longer match it (older builds, or stats changed outside the dialog).
pub(super) fn custom_text(snapshot: &BuildSnapshot) -> String {
    let typed = &snapshot.custom_stats_text;
    let same = |a: &[CustomStat], b: &[CustomStat]| {
        a.len() == b.len()
            && a.iter()
                .zip(b)
                .all(|(a, b)| a.stat_key == b.stat_key && a.value == b.value)
    };
    if !typed.is_empty() && same(&parse_custom_text(typed).0, &snapshot.custom_stats) {
        typed.clone()
    } else {
        serialize_custom_stats(&snapshot.custom_stats)
    }
}

impl ConfigView {
    pub(super) fn open_custom_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let owner = cx.entity().downgrade();
        let build = self.document.build.clone();
        let text = custom_text(self.session.read(cx).snapshot());
        let totals = self
            .observed_performance
            .as_ref()
            .map(|result| {
                let mut totals = result.current.stats.clone();
                totals.extend(result.current.stats_combined.clone());
                totals
            })
            .unwrap_or_default();
        let editor = cx.new(|cx| CustomStatsEditor::new(text, totals, owner, build, window, cx));
        window.open_planner_modal(cx, ModalSize::Editor, move |dialog, window, cx| {
            dialog
                .h(modal_height(window))
                .overlay_closable(false)
                .on_ok(|_, _, _| false)
                .child(
                    modal_layout(window)
                        .child(modal_header(
                            modal_eyebrow("custom-stats-eyebrow", tr("planner.config.title")),
                            tr("planner.config.custom"),
                            Some(tr("planner.config.custom_text_hint").into()),
                            cx,
                        ))
                        .child(editor.clone()),
                )
        });
    }
}

struct CustomStatsEditor {
    owner: WeakEntity<ConfigView>,
    build: Option<String>,
    text: Entity<TextareaState>,
    stats: Entity<StatList>,
    issues: Vec<String>,
    totals: HashMap<String, Ranged>,
    hovered: Option<(String, Bounds<Pixels>)>,
    _subscriptions: Vec<Subscription>,
}
impl CustomStatsEditor {
    fn new(
        value: String,
        totals: HashMap<String, Ranged>,
        owner: WeakEntity<ConfigView>,
        build: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let issues = parse_custom_text(&value).1;
        let text = cx.new(|cx| {
            let mut state = TextareaState::new(window, cx)
                .rows(24)
                .placeholder(tr("planner.config.custom_example"));
            state.set_value(tokenized(&value), window, cx);
            state
        });
        let mut stats: Vec<_> = data::game_config()
            .stats
            .iter()
            .filter(|def| def.is_on_sheet())
            .map(|def| {
                (
                    def.key.clone(),
                    def.name.clone(),
                    def.format.as_deref() == Some("percent"),
                )
            })
            .collect();
        stats.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        stats.dedup_by(|a, b| a.1.eq_ignore_ascii_case(&b.1));
        let title = "planner.config.custom_insert";
        let stats = cx.new(|cx| StatList::new(title, stats, window, cx));
        let subscriptions = vec![
            cx.subscribe(&text, |this, text, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.issues = parse_custom_text(text.read(cx).value().as_ref()).1;
                    cx.notify();
                }
            }),
            cx.subscribe_in(&stats, window, |this, _, stat: &InsertStat, window, cx| {
                this.insert(stat, window, cx)
            }),
        ];
        Self {
            owner,
            build,
            text,
            stats,
            issues,
            totals,
            hovered: None,
            _subscriptions: subscriptions,
        }
    }
    fn insert(&mut self, stat: &InsertStat, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.text.read(cx).value().to_string();
        let offset = value.len();
        let prefix = if value.is_empty() || value.ends_with('\n') {
            ""
        } else {
            "\n"
        };
        let line = format!("{prefix}{} ", stat.value());
        let token = InlineToken::new(stat.key.clone(), stat.name.clone());
        self.text.update(cx, |state, cx| {
            state.set_selected_range(offset..offset, cx);
            state.replace(line, window, cx);
            if state.replace_with_token(token, window, cx).is_err() {
                state.replace(stat.name.clone(), window, cx);
            }
            let number = offset + prefix.len() + 1;
            state.set_selected_range(number..number + 1, cx);
            state.focus(window, cx);
        });
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.text.read(cx).value().trim_end().to_string();
        let (stats, issues) = parse_custom_text(&text);
        if !issues.is_empty() {
            self.issues = issues;
            cx.notify();
            return;
        }
        let build = self.build.clone();
        let saved = self.owner.update(cx, |owner, cx| {
            if owner.document.build != build {
                return false;
            }
            owner.edit(cx, |snapshot| {
                snapshot.custom_stats = stats;
                snapshot.custom_stats_text = text;
            });
            true
        });
        if matches!(saved, Ok(true)) {
            window.close_dialog(cx);
        } else {
            self.issues = vec![tr("gear.text_edit_changed").into()];
            cx.notify();
        }
    }
}
impl Render for CustomStatsEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.global::<TooltipTheme>();
        let (border, muted, text, background) = (p.border, p.muted, p.text, p.background);
        let hover_card = self.hovered.as_ref().map(|(key, bounds)| {
            let def = data::game_config().stats.iter().find(|def| &def.key == key);
            let percent = def.is_some_and(|def| def.format.as_deref() == Some("percent"));
            let name =
                crate::stat_labels::stat_name(key, def.map_or(key.as_str(), |def| &def.name));
            let total = self.totals.get(key).copied().unwrap_or_default();
            deferred(
                anchored()
                    .position(bounds.bottom_left())
                    .snap_to_window()
                    .child(
                        div()
                            .mt_1()
                            .px_2p5()
                            .py_1p5()
                            .rounded_sm()
                            .border_1()
                            .border_color(border)
                            .bg(p.panel)
                            .text_xs()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_color(text)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .font_family(theme::MONO_FONT_FAMILY)
                                    .text_color(muted)
                                    .child(key.clone()),
                            )
                            .child(div().text_color(muted).child(trf(
                                "planner.config.custom_current",
                                &[(
                                    "value",
                                    crate::source_breakdown::format_total(total, percent),
                                )],
                            ))),
                    ),
            )
            .with_priority(2)
        });
        let editor = cx.entity().downgrade();
        let input = Textarea::new(&self.text)
            .on_token_hover(move |event, _, cx| {
                let token = || (event.token().id().to_string(), event.bounds());
                let hovered = event.is_hovered().then(token);
                let _ = editor.update(cx, |this, cx| {
                    this.hovered = hovered;
                    cx.notify();
                });
            })
            .h_full()
            .bordered(false)
            .aria_label(tr("planner.config.custom"))
            // The field adds as much again, which puts the text under the title.
            .px_3()
            .py_4()
            .font_family(theme::MONO_FONT_FAMILY)
            .text_sm()
            .bg(background);
        let problems = self.issues.iter().map(|issue| Problem {
            text: issue.clone(),
            is_warning: false,
        });
        let state = if self.issues.is_empty() {
            TextState::Ready
        } else {
            TextState::Broken
        };
        let save = cx.listener(|this, _: &ClickEvent, window, cx| this.save(window, cx));
        // The fixed modal height bounds the textarea and list, so Save stays in the footer.
        div()
            .children(hover_card)
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .text_color(text)
            .child(text_columns(input, problems.collect(), &self.stats, cx))
            .child(text_footer("save-custom-stats", state, save, cx))
    }
}
