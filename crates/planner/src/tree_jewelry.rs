//! The tree's socket dialog: a gem goes in with one click, an Uncut Jewel once its affixes are set.
use super::*;
use crate::choice_list::{
    Choice, Choices, LIST_WIDTH, choice_row, list_page, no_rows, refocus, search_field,
    socketable_row,
};
use crate::gear::{
    choices::{affix_choice, socketables},
    editor::socketable_name,
};
use crate::gear_sections::{
    ghost_button, header_action, icon_button, mono_summary, row_index, units,
};
use crate::item_tooltip::{
    description_without_value, format_affix_value, socketable_stats, span, stat_line,
};
use crate::skill_details::{format_value, stat_name};
use gpui_kit::base::{TestSupportExt, actions::Cancel};
use gpui_kit::component::{
    WindowExt,
    input::{InputEvent, MoveDown, MoveUp},
};
use gpui_kit::{prelude::*, *};
use hsplanner_build::{
    gear::{jewel_affix_allowed, jewel_affix_offered},
    jewelry,
};
use hsplanner_engine::calc::{
    affix::rolled_affix_value,
    data,
    types::{Affix, AffixSign, EquippedAffix, TreeSocketContent},
};
use hsplanner_ui::components::{
    ModalSize, PlannerDialogExt, modal_eyebrow, modal_footer, modal_header, modal_height,
    modal_layout, modal_status,
};
use hsplanner_ui::controls::{ButtonTone, commit_button, modal_button, segment};
use hsplanner_ui::theme::TooltipTheme;

#[cfg(test)]
#[path = "tree_jewelry_tests.rs"]
mod tests;

pub(super) fn description(content: Option<&TreeSocketContent>) -> (String, Vec<String>) {
    match content {
        None => (tr("gear.empty_socket").into(), vec![]),
        Some(TreeSocketContent::Item { id }) => {
            let Some(stats) = socketable_stats(id) else {
                let id = ("id", id.clone());
                return (trf("jewelry.unknown_socketable", &[id]), vec![]);
            };
            let mut stats: Vec<_> = stats.iter().collect();
            stats.sort_by_key(|(key, _)| *key);
            let line = |(key, value): (&String, &_)| stat_line(key, *value);
            (socketable_name(id), stats.into_iter().map(line).collect())
        }
        Some(TreeSocketContent::Uncut { affixes }) => (
            tr("jewelry.uncut_jewel").into(),
            affixes.iter().map(affix_line).collect(),
        ),
    }
}

fn affix_line(eq: &EquippedAffix) -> String {
    let Some(affix) = data::get_affix(&eq.affix_id) else {
        return trf("jewelry.unknown_affix", &[("arg0", eq.affix_id.clone())]);
    };
    let key = affix.stat_key.as_deref().unwrap_or("");
    trf(
        "jewelry.stat_tier",
        &[
            ("arg0", format_value(rolled_value(affix, eq), key, true)),
            ("arg1", stat_name(key)),
            ("arg2", affix.tier.to_string()),
        ],
    )
}

fn rolled_value(affix: &Affix, eq: &EquippedAffix) -> f64 {
    eq.custom_value
        .unwrap_or_else(|| rolled_affix_value(affix, eq.roll))
}

impl TreeView {
    pub(super) fn open_jewelry(
        &mut self,
        node_id: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.scene.graph.kind != TreeKind::Incarnation
            || self.progression.is_preview()
            || !jewelry::can_edit(self.session.read(cx).snapshot(), node_id)
        {
            return;
        }
        self.hovered = None;
        self.example = None;
        self.drag = None;
        let (session, focus) = (self.session.clone(), self.focus.clone());
        open(session, node_id, focus, window, cx);
        cx.notify();
    }
}

fn open(
    session: Entity<Session>,
    node_id: u32,
    tree: FocusHandle,
    window: &mut Window,
    cx: &mut App,
) -> Entity<JewelryEditor> {
    let editor = cx.new(|cx| JewelryEditor::new(session, node_id, window, cx));
    let view = editor.clone();
    window.open_planner_modal(
        cx,
        ModalSize::Custom(LIST_WIDTH),
        move |dialog, window, _| {
            let tree = tree.clone();
            dialog
                .h(modal_height(window))
                .overlay_closable(false)
                .on_ok(|_, _, _| false)
                .on_close(move |_, window, cx| window.focus(&tree, cx))
                .child(view.clone())
        },
    );
    editor.update(cx, |editor, cx| editor.show(editor.page, window, cx));
    editor
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Gems,
    Jewel,
    /// The affixes the jewel can still take.
    Affixes,
}

struct AffixInput {
    group: String,
    input: Entity<InputState>,
    _subscription: Subscription,
}

struct JewelryEditor {
    session: Entity<Session>,
    document: DocumentKey,
    node_id: u32,
    original: Option<TreeSocketContent>,
    /// The Uncut Jewel being made; a gem goes in at once.
    jewel: Option<TreeSocketContent>,
    page: Page,
    search: Entity<InputState>,
    choices: Choices,
    affix_inputs: Vec<AffixInput>,
    error: Option<String>,
    invalid_rolls: HashMap<String, String>,
    focus: FocusHandle,
    _subscription: Subscription,
}

fn jewel_tiers(group: &str) -> Vec<&'static Affix> {
    let mut tiers: Vec<_> = data::data()
        .affixes
        .values()
        .filter(|a| a.group_id == group && jewel_affix_allowed(a))
        .collect();
    tiers.sort_by_key(|a| a.tier);
    tiers
}

fn family(eq: &EquippedAffix) -> &str {
    data::get_affix(&eq.affix_id).map_or(&eq.affix_id, |affix| &affix.group_id)
}

fn is_uncut(content: &TreeSocketContent) -> bool {
    matches!(content, TreeSocketContent::Uncut { .. })
}

impl JewelryEditor {
    fn new(
        session: Entity<Session>,
        node_id: u32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let document = DocumentKey::from_session(session.read(cx));
        let sockets = &session.read(cx).snapshot().tree_socketed;
        let original = sockets.get(&node_id).cloned();
        let jewel = original.clone().filter(is_uncut);
        let search = cx.new(|cx| InputState::new(window, cx).placeholder(tr("gear.search")));
        let _subscription = cx.subscribe_in(
            &search,
            window,
            |this, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.refresh(cx);
                    let is_searching = !this.search.read(cx).value().is_empty();
                    this.choices.reset(this.choices.rows().len(), is_searching);
                }
                InputEvent::PressEnter { .. } => this.pick_highlighted(window, cx),
                _ => {}
            },
        );
        let mut editor = Self {
            session,
            document,
            node_id,
            original,
            page: jewel.as_ref().map_or(Page::Gems, |_| Page::Jewel),
            jewel,
            search,
            choices: Choices::new(),
            affix_inputs: vec![],
            error: None,
            invalid_rolls: HashMap::new(),
            focus: cx.focus_handle(),
            _subscription,
        };
        editor.rebuild_affix_inputs(window, cx);
        editor
    }

    fn show(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        self.page = page;
        self.error = None;
        self.choices.clear();
        self.search
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.refresh(cx);
        if page == Page::Jewel {
            window.focus(&self.focus, cx);
        } else {
            let gem = self.gem().map(str::to_owned);
            self.choices.highlight(gem.as_deref());
            self.focus_search(window, cx);
        }
    }

    fn focus_search(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.search.read(cx).focus_handle(cx), cx);
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let rows = match self.page {
            Page::Gems => socketables(|id| socketable_stats(id).unwrap_or_default()),
            Page::Affixes => self.free_affixes(),
            Page::Jewel => vec![],
        };
        self.choices.show(rows, &self.search.read(cx).value());
        cx.notify();
    }

    fn free_affixes(&self) -> Vec<Choice> {
        let mut families: HashMap<&str, Vec<&'static Affix>> = HashMap::new();
        let affixes = data::data().affixes.values();
        for affix in affixes.filter(|affix| jewel_affix_offered(affix)) {
            families.entry(&affix.group_id).or_default().push(affix);
        }
        for eq in self.affixes() {
            families.remove(family(eq));
        }
        families.into_values().map(affix_choice).collect()
    }

    fn gem(&self) -> Option<&str> {
        match &self.original {
            Some(TreeSocketContent::Item { id }) => Some(id),
            _ => None,
        }
    }

    fn affixes(&self) -> &[EquippedAffix] {
        match &self.jewel {
            Some(TreeSocketContent::Uncut { affixes }) => affixes,
            _ => &[],
        }
    }

    fn affix_mut(&mut self, group: &str) -> Option<&mut EquippedAffix> {
        match &mut self.jewel {
            Some(TreeSocketContent::Uncut { affixes }) => {
                affixes.iter_mut().find(|eq| family(eq) == group)
            }
            _ => None,
        }
    }

    fn rebuild_affix_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.invalid_rolls.clear();
        let affixes = self.affixes().to_vec();
        self.affix_inputs = affixes
            .iter()
            .filter_map(|eq| affix_input(eq, window, cx))
            .collect();
        cx.notify();
    }

    fn set_roll(&mut self, group: &str, value: Option<f64>) {
        let Some(eq) = self.affix_mut(group) else {
            return;
        };
        let bounds = data::get_affix(&eq.affix_id).and_then(|a| a.value_min.zip(a.value_max));
        let (lo, hi) = bounds.unwrap_or_default();
        if let Some(value) = value.filter(|value| (lo..=hi).contains(value)) {
            eq.roll = if hi == lo {
                1.
            } else {
                (value - lo) / (hi - lo)
            };
            eq.custom_value = None;
            self.invalid_rolls.remove(group);
        } else {
            let range = [("lo", lo.to_string()), ("hi", hi.to_string())];
            let error = trf("jewelry.roll_out_of_range", &range);
            self.invalid_rolls.insert(group.to_owned(), error);
        }
    }

    fn tier_step(&mut self, group: &str, next: bool, window: &mut Window, cx: &mut Context<Self>) {
        let tiers = jewel_tiers(group);
        if let Some(eq) = self.affix_mut(group)
            && let Some(index) = tiers.iter().position(|a| a.id == eq.affix_id)
        {
            let index = if next {
                (index + 1).min(tiers.len() - 1)
            } else {
                index.saturating_sub(1)
            };
            eq.affix_id = tiers[index].id.clone();
            eq.tier = tiers[index].tier;
            eq.custom_value = None;
        }
        self.rebuild_affix_inputs(window, cx);
    }

    fn remove_affix(&mut self, group: &str, window: &mut Window, cx: &mut Context<Self>) {
        let mut affixes = self.affixes().to_vec();
        affixes.retain(|eq| family(eq) != group);
        self.jewel = (!affixes.is_empty()).then_some(TreeSocketContent::Uncut { affixes });
        self.rebuild_affix_inputs(window, cx);
    }

    fn move_highlight(&mut self, rows: isize, cx: &mut Context<Self>) {
        self.choices.move_highlight(rows);
        cx.notify();
    }

    fn pick_highlighted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(id) = self.choices.current().map(|row| row.id.clone()) {
            self.pick(&id, window, cx);
        }
    }

    fn pick(&mut self, id: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Affixes {
            let added = jewelry::add_affix(&mut self.jewel, id);
            self.rebuild_affix_inputs(window, cx);
            self.show(Page::Jewel, window, cx);
            self.error = added.err();
        } else {
            let gem = TreeSocketContent::Item { id: id.into() };
            self.insert(Some(gem), window, cx);
        }
    }

    fn insert(
        &mut self,
        content: Option<TreeSocketContent>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.document != DocumentKey::from_session(self.session.read(cx)) {
            self.error = Some(tr("jewelry.build_changed").into());
            cx.notify();
            return;
        }
        if jewelry::same_content(self.original.as_ref(), content.as_ref()) {
            window.close_dialog(cx);
            return;
        }
        let node_id = self.node_id;
        let result = self.session.update(cx, |session, cx| {
            let mut snapshot = session.snapshot().clone();
            jewelry::commit(&mut snapshot, node_id, content)?;
            session.edit(|draft| draft.snapshot.tree_socketed = snapshot.tree_socketed);
            cx.notify();
            Ok::<_, String>(())
        });
        match result {
            Ok(()) => window.close_dialog(cx),
            Err(error) => {
                self.error = Some(error);
                cx.notify();
            }
        }
    }

    fn can_insert_jewel(&self) -> bool {
        self.jewel.is_some()
            && self.invalid_rolls.is_empty()
            && !jewelry::same_content(self.original.as_ref(), self.jewel.as_ref())
    }

    fn on_escape(&mut self, _: &Cancel, window: &mut Window, cx: &mut Context<Self>) {
        if self.page == Page::Affixes {
            self.show(Page::Jewel, window, cx);
        } else {
            cx.propagate();
        }
    }

    fn header(&self, cx: &App) -> Div {
        let socket = tr("jewelry.socket");
        let (title, target) = if self.page == Page::Affixes {
            let title = format!("{socket} · {}", tr("gear.suggest.kind_affix"));
            (title, tr("jewelry.uncut_jewel").to_owned())
        } else {
            (socket.to_owned(), description(self.original.as_ref()).0)
        };
        let eyebrow = modal_eyebrow("jewelry-eyebrow", tr("loadouts.incarnation"));
        modal_header(eyebrow, title, Some(target.into()), cx)
    }

    fn tabs(&self, cx: &Context<Self>) -> Div {
        let tab = |id: &'static str, label: &'static str, page: Page| {
            segment(id, label, self.page == page, cx)
                .on_click(cx.listener(move |this, _, window, cx| this.show(page, window, cx)))
        };
        div()
            .flex()
            .flex_wrap()
            .gap_2()
            .child(tab("jewelry-gems", tr("jewelry.items_tab"), Page::Gems))
            .child(tab("jewelry-uncut", tr("jewelry.uncut_jewel"), Page::Jewel))
    }

    fn list_page(&self, cx: &Context<Self>) -> Div {
        let choose_group = cx.listener(|this, group: &Option<&'static str>, window, cx| {
            this.choices.group = *group;
            this.refresh(cx);
            this.focus_search(window, cx);
        });
        let is_affixes = self.page == Page::Affixes;
        let back = is_affixes.then(|| {
            ghost_button("back-to-jewel", tr("gear.back"), cx)
                .on_click(cx.listener(|this, _, window, cx| this.show(Page::Jewel, window, cx)))
        });
        let search = div()
            .flex()
            .items_center()
            .gap_2()
            .child(search_field(&self.search, cx))
            .children(back);
        let rows = if self.choices.rows().is_empty() {
            no_rows(tr("gear.no_matches"), cx).into_any_element()
        } else {
            list(self.choices.list.clone(), cx.processor(Self::list_row))
                .size_full()
                .into_any_element()
        };
        let controls = (!is_affixes)
            .then(|| self.tabs(cx))
            .into_iter()
            .chain([search])
            .chain(self.choices.filters(choose_group, cx));
        list_page(controls.map(IntoElement::into_any_element), rows, cx)
    }

    fn list_row(&mut self, index: usize, _: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let Some(choice) = self.choices.rows().get(index) else {
            return div().into_any_element();
        };
        let highlighted = self.choices.cursor == Some(index);
        let row = if self.page == Page::Affixes {
            let tiers = choice.keywords.clone();
            choice_row(choice, false, false, highlighted, cx)
                .when(!tiers.is_empty(), |row| row.cursor_tooltip(tiers))
        } else {
            let selected = self.gem() == Some(&choice.id);
            socketable_row(choice, selected, highlighted, cx)
        };
        let id = choice.id.clone();
        let row = row.on_click(cx.listener(move |this, _, window, cx| this.pick(&id, window, cx)));
        self.choices.with_header(index, row, cx)
    }

    fn jewel_page(&self, cx: &Context<Self>) -> Div {
        let affixes = self.affixes();
        let count = format!("{} / {}", affixes.len(), jewelry::MAX_AFFIXES);
        let accent = cx.global::<TooltipTheme>().accent_hot.opacity(0.8);
        let add = header_action("add-affix", tr("gear.add"), cx)
            .disabled(affixes.len() >= jewelry::MAX_AFFIXES)
            .on_click(cx.listener(|this, _, window, cx| this.show(Page::Affixes, window, cx)));
        let title = div()
            .flex_1()
            .font_weight(FontWeight::MEDIUM)
            .child(tr("gear.affixes"));
        let bar = div()
            .flex()
            .items_center()
            .gap_2()
            .child(title)
            .child(mono_summary(count, accent))
            .child(add);
        let rows = if affixes.is_empty() {
            no_rows(tr("jewelry.no_affixes"), cx).into_any_element()
        } else {
            let rows = affixes.iter().enumerate();
            div()
                .id("jewelry-affixes")
                .size_full()
                .overflow_y_scroll()
                .children(rows.map(|(index, eq)| self.affix_row(index, eq, cx)))
                .into_any_element()
        };
        let controls = [self.tabs(cx), bar];
        list_page(controls.map(IntoElement::into_any_element), rows, cx)
    }

    fn affix_row(&self, index: usize, eq: &EquippedAffix, cx: &Context<Self>) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let group = family(eq).to_owned();
        let affix = data::get_affix(&eq.affix_id);
        let value = affix.map(|affix| format_affix_value(affix, rolled_value(affix, eq)));
        let label = affix.map_or_else(
            || affix_line(eq),
            |affix| description_without_value(&affix.description),
        );
        let name = trf("jewelry.remove_affix_named", &[("stat", affix_name(eq))]);
        let remove = icon_button("remove-affix", "×", name, cx).on_click(cx.listener({
            let group = group.clone();
            move |this, _, window, cx| this.remove_affix(&group, window, cx)
        }));
        let effect = div()
            .flex()
            .items_center()
            .gap_2()
            .child(row_index(index, cx))
            .children(value.map(|value| {
                div()
                    .flex_none()
                    .font_family(theme::MONO_FONT_FAMILY)
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.accent_hot)
                    .child(value)
            }))
            .child(div().flex_1().min_w_0().truncate().child(label))
            .child(remove);
        div()
            .id(SharedString::from(format!("jewel-affix-{group}")))
            .px_6()
            .py_3()
            .border_b_1()
            .border_color(p.border)
            .flex()
            .flex_col()
            .gap_2()
            .child(effect)
            .children(affix.map(|affix| self.roll_controls(affix, eq, cx)))
    }

    fn roll_controls(&self, affix: &Affix, eq: &EquippedAffix, cx: &Context<Self>) -> Div {
        let p = cx.global::<TooltipTheme>();
        let tiers = jewel_tiers(&affix.group_id);
        let is_at = |end: Option<&&Affix>| end.is_none_or(|end| end.id == affix.id);
        let step = |id: &'static str, glyph: &str, name: &'static str, next: bool| {
            let group = affix.group_id.clone();
            let name = trf(name, &[("stat", affix_name(eq))]);
            icon_button(id, glyph, name, cx).on_click(
                cx.listener(move |this, _, window, cx| this.tier_step(&group, next, window, cx)),
            )
        };
        let tier = trf("item.tier_short", &[("tier", eq.tier.to_string())]);
        let lower = step("tier-down", "−", "jewelry.lower_tier", false);
        let higher = step("tier-up", "+", "jewelry.higher_tier", true);
        let bounds = affix.value_min.zip(affix.value_max);
        let roll = bounds.filter(|(lo, hi)| lo < hi).and_then(|bounds| {
            let mut inputs = self.affix_inputs.iter();
            let roll = inputs.find(|roll| roll.group == affix.group_id)?;
            let input = Input::new(&roll.input).planner_style(cx);
            let range = mono_summary(span(bounds, ""), p.faint);
            Some(
                control(tr("jewelry.roll"))
                    .child(div().w(rems(6.)).child(input))
                    .child(range),
            )
        });
        div()
            .pl(units(18.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_4()
            .text_size(units(11.))
            .text_color(p.muted)
            .child(
                control(tr("jewelry.tier"))
                    .child(lower.disabled(is_at(tiers.first())))
                    .child(mono_summary(tier, p.accent_hot))
                    .child(higher.disabled(is_at(tiers.last()))),
            )
            .children(roll)
    }

    fn footer(&self, cx: &Context<Self>) -> Option<Div> {
        let error = self.error.as_ref();
        let error = error.or_else(|| self.invalid_rolls.values().next());
        let (is_filled, on_jewel) = (self.original.is_some(), self.page == Page::Jewel);
        if self.page == Page::Affixes || !(is_filled || on_jewel || error.is_some()) {
            return None;
        }
        let negative = cx.global::<TooltipTheme>().negative;
        let clear = tr("gear.clear_socket");
        let clear = modal_button("clear-jewelry", clear, ButtonTone::Neutral, cx)
            .on_click(cx.listener(|this, _, window, cx| this.insert(None, window, cx)));
        Some(
            modal_footer(cx)
                .children(error.map(|error| {
                    modal_status(tr_error(error), negative)
                        .id("jewelry-error")
                        .test_support()
                }))
                .when(is_filled, |footer| footer.child(clear))
                .when(on_jewel, |footer| footer.child(self.insert_button(cx))),
        )
    }

    fn insert_button(&self, cx: &Context<Self>) -> Button {
        let label = if self.original.as_ref().is_some_and(is_uncut) {
            tr("gear.apply")
        } else {
            tr("jewelry.insert")
        };
        commit_button("apply-jewelry", label, self.can_insert_jewel(), cx).on_click(cx.listener(
            |this, _, window, cx| {
                this.insert(this.jewel.clone(), window, cx);
            },
        ))
    }
}

fn control(label: &'static str) -> Div {
    div().flex().items_center().gap_2().child(label)
}

fn affix_name(eq: &EquippedAffix) -> String {
    let affix = data::get_affix(&eq.affix_id);
    let key = affix.and_then(|affix| affix.stat_key.as_deref());
    key.map_or_else(|| eq.affix_id.clone(), stat_name)
}

fn affix_input(
    eq: &EquippedAffix,
    window: &mut Window,
    cx: &mut Context<JewelryEditor>,
) -> Option<AffixInput> {
    let affix = data::get_affix(&eq.affix_id)?;
    let (lo, hi) = affix.value_min.zip(affix.value_max).unwrap_or_default();
    let value = match eq.custom_value {
        Some(value) if affix.sign == AffixSign::Minus => -value,
        Some(value) => value,
        None => lo + (hi - lo) * eq.roll,
    };
    let input = cx.new(|cx| {
        InputState::new(window, cx)
            .placeholder(trf("gear.named_roll", &[("arg0", affix_name(eq))]))
            .default_value(((value * 100.).round() / 100.).to_string())
    });
    let group = affix.group_id.clone();
    let _subscription = cx.subscribe(&input, {
        let group = group.clone();
        move |this, input, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.set_roll(&group, input.read(cx).value().parse().ok());
                cx.notify();
            }
        }
    });
    Some(AffixInput {
        group,
        input,
        _subscription,
    })
}

impl Render for JewelryEditor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_list = self.page != Page::Jewel;
        let page = if is_list {
            self.list_page(cx)
        } else {
            self.jewel_page(cx)
        };
        let footer = self.footer(cx);
        modal_layout(window)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::on_escape))
            .on_action(cx.listener(|this, _: &MoveUp, _, cx| this.move_highlight(-1, cx)))
            .on_action(cx.listener(|this, _: &MoveDown, _, cx| this.move_highlight(1, cx)))
            .when(is_list, |view| {
                view.on_mouse_down(MouseButton::Left, refocus(&self.search))
            })
            .child(self.header(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .line_height(relative(1.5))
                    .child(page),
            )
            .children(footer.map(|footer| footer.line_height(relative(1.5))))
    }
}
