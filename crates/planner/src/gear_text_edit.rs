//! Retained text draft and validation for the item editor; Save updates only the gear draft.
use super::*;
use crate::text_window::{InsertStat, Problem, StatList, TextState, text_columns, text_footer};
use gpui_kit::component::input::{
    Editor, EditorState, GutterDecoration, GutterDecorationCollection, OverviewRulerDecoration,
    OverviewRulerDecorationCollection, OverviewRulerLane,
};
use hsplanner_build::item_text::{self, ParseResult};
use hsplanner_ui::components::{
    ModalSize, PlannerDialogExt, modal_eyebrow, modal_header, modal_height, modal_layout,
};
use hsplanner_ui::theme;
use std::ops::Range;

impl GearView {
    pub(super) fn open_text_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(original) = self.candidate.clone() else {
            return;
        };
        let title =
            data::get_item(&original.base_id).map_or(original.base_id.clone(), |b| b.name.clone());
        let owner = cx.entity().downgrade();
        let document = DocumentKey::from_session(self.session.read(cx));
        let editor = cx.new(|cx| ItemTextEditor::new(original, owner, document, window, cx));
        window.open_planner_modal(cx, ModalSize::Editor, move |dialog, window, cx| {
            dialog
                .h(modal_height(window))
                .overlay_closable(false)
                .on_ok(|_, _, _| false)
                .child(
                    modal_layout(window)
                        .child(modal_header(
                            modal_eyebrow("item-text-eyebrow", tr("gear.text_edit_heading")),
                            title.clone(),
                            None,
                            cx,
                        ))
                        .child(editor.clone()),
                )
        });
    }
}

struct ItemTextEditor {
    original: EquippedItem,
    owner: WeakEntity<GearView>,
    document: DocumentKey,
    text: Entity<EditorState>,
    gutter: GutterDecorationCollection,
    ruler: OverviewRulerDecorationCollection,
    stats: Entity<StatList>,
    result: ParseResult,
    pending: bool,
    task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}
impl ItemTextEditor {
    fn new(
        original: EquippedItem,
        owner: WeakEntity<GearView>,
        document: DocumentKey,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let value = item_text::serialize(&original).unwrap_or_default();
        let result = item_text::parse(&value, &original);
        let text = cx.new(|cx| {
            let mut state = EditorState::new(window, cx)
                .soft_wrap(true)
                .folding(false)
                .indent_guides(false);
            state.set_value(value.clone(), window, cx);
            state
        });
        let (gutter, ruler) = text.update(cx, |state, cx| {
            (
                state.create_gutter_decorations_collection(Vec::new(), cx),
                state.create_overview_ruler_decorations_collection(Vec::new(), cx),
            )
        });
        let title = "gear.custom_affixes_insert";
        let stats = cx.new(|cx| StatList::new(title, item_text::custom_stats(), window, cx));
        let subscriptions = vec![
            cx.subscribe(&text, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.validate(cx);
                }
            }),
            cx.subscribe_in(&stats, window, |this, _, stat: &InsertStat, window, cx| {
                this.insert(stat, window, cx)
            }),
        ];
        let editor = Self {
            original,
            owner,
            document,
            text,
            gutter,
            ruler,
            stats,
            result,
            pending: false,
            task: None,
            _subscriptions: subscriptions,
        };
        editor.mark_diagnostics(&value, cx);
        editor
    }
    fn validate(&mut self, cx: &mut Context<Self>) {
        self.pending = true;
        let text = self.text.read(cx).value().to_string();
        let original = self.original.clone();
        self.task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(200))
                .await;
            let parsed = text.clone();
            let result = cx
                .background_spawn(async move { item_text::parse(&parsed, &original) })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.result = result;
                this.pending = false;
                // Line offsets belong to this text; a newer edit validates again.
                if this.text.read(cx).value().as_ref() == text {
                    this.mark_diagnostics(&text, cx);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
    /// Colours the gutter and the scrollbar beside each line a diagnostic names.
    fn mark_diagnostics(&self, text: &str, cx: &mut App) {
        let p = cx.global::<TooltipTheme>();
        let (warning, error) = (p.accent_hot, p.negative);
        let (gutter, ruler) = diagnostic_marks(text, &self.result.diagnostics)
            .into_iter()
            .map(|(range, is_warning)| {
                let color = if is_warning { warning } else { error };
                (
                    GutterDecoration::new(range.clone()).with_color(color),
                    OverviewRulerDecoration::new(range)
                        .with_color(color)
                        .with_lane(OverviewRulerLane::Full),
                )
            })
            .unzip();
        self.gutter.set(gutter, cx);
        self.ruler.set(ruler, cx);
    }
    fn insert(&mut self, stat: &InsertStat, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.text.read(cx).value().to_string();
        let start = value.find("Implicit:\n").map(|p| p + "Implicit:\n".len());
        let (offset, prefix) = match start {
            Some(start) => (
                value[start..]
                    .find("--------")
                    .map_or(value.len(), |p| start + p),
                "",
            ),
            None => (value.len(), "\n--------\nImplicit:\n"),
        };
        let line = format!("{prefix}{} {} [custom]\n", stat.value(), stat.name);
        self.text.update(cx, |state, cx| {
            state.set_selected_range(offset..offset, cx);
            state.replace(line, window, cx);
            let number = offset + prefix.len() + 1;
            state.set_selected_range(number..number + 1, cx);
            state.focus(window, cx);
        });
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending {
            return;
        }
        let Some(item) = self.result.item.clone() else {
            return;
        };
        let result = self.owner.update(cx, |owner, cx| {
            if DocumentKey::from_session(owner.session.read(cx)) != self.document
                || !owner.editing
                || owner
                    .candidate
                    .as_ref()
                    .is_none_or(|c| c.base_id != self.original.base_id)
            {
                return false;
            }
            owner.candidate = Some(item);
            owner.sliders.clear();
            owner.load_icon();
            owner.changed(cx);
            true
        });
        if matches!(result, Ok(true)) {
            window.close_dialog(cx)
        } else {
            self.result.item = None;
            self.result.diagnostics.push(item_text::Diagnostic {
                line: 0,
                message: tr("gear.text_edit_changed").into(),
                warning: false,
            });
            cx.notify();
        }
    }
}
impl Render for ItemTextEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = cx.global::<TooltipTheme>();
        let text = Editor::new(&self.text)
            .h_full()
            .bordered(false)
            .aria_label(tr("gear.item_text"))
            .px_6()
            .py_4()
            .font_family(theme::MONO_FONT_FAMILY)
            .text_sm()
            .bg(p.background);
        let problems = self.result.diagnostics.iter().map(problem).collect();
        let state = if self.pending {
            TextState::Checking
        } else if self.result.item.is_none() {
            TextState::Broken
        } else {
            TextState::Ready
        };
        let save = cx.listener(|this, _: &ClickEvent, window, cx| this.save(window, cx));
        // The fixed modal height bounds the textarea and list, so Save stays in the footer.
        div()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .text_color(p.text)
            .child(text_columns(text, problems, &self.stats, cx))
            .child(text_footer("save-text-edit", state, save, cx))
    }
}

fn problem(diagnostic: &item_text::Diagnostic) -> Problem {
    let key = if diagnostic.warning {
        "gear.warning_line"
    } else {
        "gear.error_line"
    };
    let line = diagnostic.line.to_string();
    let message = tr_error(&diagnostic.message);
    Problem {
        // Line 0 stands for the whole item.
        text: if diagnostic.line == 0 {
            message
        } else {
            trf(key, &[("line", line), ("message", message)])
        },
        is_warning: diagnostic.warning,
    }
}

/// Byte range of the 1-based line `number`, counted the way `str::lines` counts it.
fn line_range(text: &str, number: usize) -> Option<Range<usize>> {
    let mut start = 0;
    for (index, segment) in text.split_inclusive('\n').enumerate() {
        if index + 1 == number {
            let line = segment
                .strip_suffix('\n')
                .map_or(segment, |line| line.strip_suffix('\r').unwrap_or(line));
            return Some(start..start + line.len());
        }
        start += segment.len();
    }
    None
}

/// The line range and warning flag of every diagnostic that names a line of `text`.
fn diagnostic_marks(
    text: &str,
    diagnostics: &[item_text::Diagnostic],
) -> Vec<(Range<usize>, bool)> {
    diagnostics
        .iter()
        .filter_map(|d| Some((line_range(text, d.line)?, d.warning)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diagnostic(line: usize, warning: bool) -> item_text::Diagnostic {
        item_text::Diagnostic {
            line,
            message: String::new(),
            warning,
        }
    }

    #[::core::prelude::v1::test]
    fn diagnostics_mark_the_lines_they_name() {
        let text = "Name\r\n--------\n+5% Damage\n";
        assert_eq!(line_range(text, 1), Some(0..4));
        assert_eq!(line_range(text, 3), Some(15..25));
        assert_eq!(line_range(text, 4), None);
        assert_eq!(
            diagnostic_marks(
                text,
                &[
                    diagnostic(0, false),
                    diagnostic(3, true),
                    diagnostic(9, false)
                ]
            ),
            vec![(15..25, true)]
        );
    }
}
