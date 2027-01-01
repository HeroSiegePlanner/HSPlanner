//! The two windows that edit as text: the text on the left, the stats it can take on the right.
use crate::choice_list::{Choice, Choices, choice_row, list_page, no_rows, search_field};
use crate::stat_labels::stat_name;
use gpui_kit::base::TestSupportExt;
use gpui_kit::component::input::{InputEvent, InputState, MoveDown, MoveUp};
use gpui_kit::{prelude::*, *};
use hsplanner_ui::components::{modal_footer, modal_label, modal_status};
use hsplanner_ui::controls::commit_button;
use hsplanner_ui::i18n::tr;
use hsplanner_ui::theme::TooltipTheme;

/// A stat to put in the text, by the English name the text is read by.
#[derive(Clone)]
pub(crate) struct InsertStat {
    pub(crate) key: String,
    pub(crate) name: String,
    is_percent: bool,
}

impl InsertStat {
    /// The value a new line starts with; its number is the second character.
    pub(crate) fn value(&self) -> &'static str {
        if self.is_percent { "+1%" } else { "+1" }
    }
}

/// The searchable list of stats; it emits the one the player picks.
pub(crate) struct StatList {
    title: &'static str,
    stats: Vec<InsertStat>,
    search: Entity<InputState>,
    choices: Choices,
    _subscription: Subscription,
}

impl EventEmitter<InsertStat> for StatList {}

impl StatList {
    pub(crate) fn new(
        title: &'static str,
        stats: Vec<(String, String, bool)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(tr("gear.search_stats")));
        let _subscription = cx.subscribe(&search, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Change => {
                this.refresh(cx);
                let is_searching = !this.search.read(cx).value().is_empty();
                this.choices.reset(this.choices.rows().len(), is_searching);
            }
            InputEvent::PressEnter { .. } => {
                if let Some(key) = this.choices.current().map(|row| row.id.clone()) {
                    this.pick(&key, cx);
                }
            }
            _ => {}
        });
        let stats = stats.into_iter().map(|(key, name, is_percent)| InsertStat {
            key,
            name,
            is_percent,
        });
        let mut list = Self {
            title,
            stats: stats.collect(),
            search,
            choices: Choices::new(),
            _subscription,
        };
        list.refresh(cx);
        list
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let rows = self.stats.iter().map(|stat| {
            let label = stat_name(&stat.key, &stat.name);
            let is_translated = label != stat.name;
            let row = Choice::new(&stat.key, label).note(if stat.is_percent { "%" } else { "" });
            Choice {
                keywords: stat.key.clone(),
                detail: if is_translated {
                    stat.name.clone()
                } else {
                    String::new()
                },
                ..row
            }
        });
        let query = self.search.read(cx).value();
        self.choices.show(rows.collect(), &query);
        cx.notify();
    }

    fn pick(&self, key: &str, cx: &mut Context<Self>) {
        if let Some(stat) = self.stats.iter().find(|stat| stat.key == key) {
            cx.emit(stat.clone());
        }
    }

    fn move_highlight(&mut self, rows: isize, cx: &mut Context<Self>) {
        self.choices.move_highlight(rows);
        cx.notify();
    }

    fn row(&mut self, index: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(choice) = self.choices.rows().get(index) else {
            return div().into_any_element();
        };
        let key = choice.id.clone();
        choice_row(choice, false, false, self.choices.cursor == Some(index), cx)
            .on_click(cx.listener(move |this, _, _, cx| this.pick(&key, cx)))
            .into_any_element()
    }
}

impl Render for StatList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let title = modal_label("stat-list-title", tr(self.title), cx);
        let search = div()
            .id("stat-search")
            .test_support()
            .child(search_field(&self.search, cx));
        let rows = if self.choices.rows().is_empty() {
            no_rows(tr("gear.no_matching_stats"), cx).into_any_element()
        } else {
            list(self.choices.list.clone(), cx.processor(Self::row))
                .size_full()
                .into_any_element()
        };
        let controls = [title.into_any_element(), search.into_any_element()];
        list_page(controls, rows, cx)
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| this.move_highlight(-1, cx)))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| this.move_highlight(1, cx)))
    }
}

pub(crate) struct Problem {
    pub(crate) text: String,
    pub(crate) is_warning: bool,
}

fn problem_list(problems: Vec<Problem>, cx: &App) -> impl IntoElement + use<> {
    let p = cx.global::<TooltipTheme>();
    let (warning, error) = (p.accent_hot, p.negative);
    let rows = problems.into_iter().map(move |problem| {
        let color = if problem.is_warning { warning } else { error };
        div().text_xs().text_color(color).child(problem.text)
    });
    div()
        .id("text-problems")
        .test_support()
        .flex_none()
        .max_h(rems(12.))
        .overflow_y_scroll()
        .px_6()
        .py_3()
        .flex()
        .flex_col()
        .gap_1p5()
        .border_t_1()
        .border_color(p.border)
        .child(modal_label("text-problems-title", tr("gear.problems"), cx))
        .children(rows)
}

pub(crate) fn text_columns(
    text: impl IntoElement,
    problems: Vec<Problem>,
    stats: &Entity<StatList>,
    cx: &App,
) -> Div {
    let has_problems = !problems.is_empty();
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .child(div().flex_1().min_w_0().child(text))
        .child(
            div()
                .w(rems(27.))
                .max_w(relative(0.42))
                .flex_none()
                .min_w_0()
                .flex()
                .flex_col()
                .border_l_1()
                .border_color(cx.global::<TooltipTheme>().border)
                .child(div().flex_1().min_h_0().child(stats.clone()))
                // Below the list, which then keeps its place while the player types.
                .children(has_problems.then(|| problem_list(problems, cx))),
        )
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum TextState {
    Checking,
    Broken,
    Ready,
}

pub(crate) fn text_footer(
    id: &'static str,
    state: TextState,
    on_save: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let p = cx.global::<TooltipTheme>();
    let (status, color) = match state {
        TextState::Checking => (tr("gear.validating"), p.muted),
        TextState::Broken => (tr("gear.fix_errors"), p.negative),
        TextState::Ready => (tr("gear.ready_to_save"), p.muted),
    };
    modal_footer(cx)
        .child(modal_status(status, color))
        .child(commit_button(id, tr("gear.save"), state == TextState::Ready, cx).on_click(on_save))
}
