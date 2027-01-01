//! The Suggest panel's second goal: take the weakest points back and find them a better place.
use super::*;
use crate::tree_suggest::{Phase, SuggestPanel, signed_dps};
use gpui_kit::base::TestSupportExt;
use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::{Div, SharedString, Stateful, rems, uniform_list};
use hsplanner_build::tree_refund::{Refund, TreeRefunds, tree_refunds, without_nodes};
use hsplanner_ui::{controls::segment, numbers};

/// Smaller gains are rounding: the same nodes, added up in another order.
const NOISE: f64 = 1e-9;
const GOALS: [(bool, &str); 2] = [
    (false, "tree.optimizer.goal_add"),
    (true, "tree.optimizer.goal_move"),
];
const ROW_HEIGHT: f32 = 3.2;
const LIST_HEIGHT: f32 = 24.;
const POINTS_WIDTH: f32 = 3.6;
const SHARE_WIDTH: f32 = 6.2;

impl SuggestPanel {
    /// The weak nodes are on screen, waiting for a pick.
    pub(super) fn lists_weak_nodes(&self) -> bool {
        self.phase == Phase::Done && self.result.is_none() && self.refunds.is_some()
    }

    /// Stepping back shows the weak nodes with their picks again.
    pub(super) fn returns_to_picks(&self) -> bool {
        self.refunds.is_some() && !self.lists_weak_nodes()
    }

    pub(super) fn can_apply(&self) -> bool {
        self.result.as_ref().is_some_and(|result| {
            if self.moves {
                result.final_dps > result.base_dps * (1. + NOISE)
            } else {
                !result.added_nodes.is_empty()
            }
        })
    }

    /// How the build's DPS changes when the picked points go, before they find a new place.
    pub(super) fn taken_back_change(&self) -> f64 {
        self.result.as_ref().map_or(0., |result| {
            let first = result.sequence.first();
            first.map_or(result.final_dps, |step| step.dps_before) - result.base_dps
        })
    }

    /// Nodes that Apply would add.
    pub(super) fn ready(&self) -> usize {
        if self.can_apply() {
            self.added.len()
        } else {
            0
        }
    }

    /// One step back: from a better place to the weak nodes, and from those to the start.
    pub(super) fn back(&mut self) {
        if self.returns_to_picks() {
            self.stop();
            self.phase = Phase::Done;
        } else {
            self.clear();
        }
    }
}

impl TreeView {
    /// The picked nodes with all that only they connect.
    pub(super) fn taken_back(&self) -> HashSet<u32> {
        if self.suggest.picked.is_empty() {
            return HashSet::new();
        }
        let graph = &self.scene.graph;
        let id = |index: usize| graph.nodes[index].id as u32;
        let picks = self.selected.iter().copied();
        let picks: HashSet<_> = picks
            .filter(|&index| self.suggest.picked.contains(&id(index)))
            .collect();
        let cut_off = graph.cut_off(&self.selected, &picks);
        picks.into_iter().chain(cut_off).map(id).collect()
    }

    /// The nodes the tree would lose: taken back and not chosen again.
    pub(super) fn leaving(&self) -> HashSet<u32> {
        let mut nodes = self.taken_back();
        let result = self.suggest.result.iter();
        for id in result.flat_map(|result| &result.added_nodes) {
            nodes.remove(id);
        }
        nodes
    }

    /// The offhand needs one of the picks, and a search without it would compare two builds.
    pub(super) fn picks_hold_offhand(&self) -> bool {
        if self.suggest.picked.is_empty() {
            return false;
        }
        let nodes: Vec<u32> = self.taken_back().into_iter().collect();
        let rest = without_nodes(&self.build_input, &nodes);
        rest.inventory.len() < self.build_input.inventory.len()
    }

    pub(super) fn suggest_goals(&self, cx: &Context<Self>) -> Div {
        let goals = GOALS.map(|(moves, key)| {
            segment(key, tr(key), self.suggest.moves == moves, cx)
                .disabled(self.suggest.phase == Phase::Computing)
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.suggest.moves != moves {
                        this.suggest.clear();
                        this.suggest.moves = moves;
                        cx.notify();
                    }
                }))
        });
        div().flex().flex_wrap().gap_2().children(goals)
    }

    pub(super) fn find_weak_nodes(&mut self, cx: &mut Context<Self>) {
        self.suggest.clear();
        let graph = &self.scene.graph;
        let id = |index: usize| graph.nodes[index].id as u32;
        let branches: Vec<Vec<u32>> = graph
            .branches(&self.selected)
            .into_iter()
            .map(|nodes| nodes.into_iter().map(id).collect())
            .collect();
        let build = self.build_input.clone();
        self.start_search(
            branches.len() as u32,
            move |cancellation, progress| tree_refunds(&build, branches, cancellation, progress),
            |this, refunds| this.suggest.refunds = Some(refunds),
            cx,
        );
    }

    pub(super) fn weak_nodes(&self, refunds: &TreeRefunds, cx: &Context<Self>) -> Div {
        let p = cx.global::<theme::TooltipTheme>();
        let column = |label: &'static str| div().text_right().child(tr(label));
        let columns = div()
            .flex()
            .gap_3()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(p.border)
            .font_family(theme::MONO_FONT_FAMILY)
            .text_size(rems(9. / 13.))
            .text_color(p.faint)
            .child(div().flex_1().child(tr("tree.optimizer.node")))
            .child(column("tree.optimizer.column_points").w(rems(POINTS_WIDTH)))
            .child(column("tree.optimizer.column_share").w(rems(SHARE_WIDTH)));
        // The heading of the nodes that change no DPS takes a row of its own.
        let headings = usize::from(!refunds.unchanged.is_empty());
        let rows = refunds.weakest.len() + headings + refunds.unchanged.len();
        let list = uniform_list(
            "suggest-weak-nodes",
            rows,
            cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                range
                    .filter_map(|index| this.weak_row(index, cx))
                    .collect::<Vec<_>>()
            }),
        );
        let offhand = div()
            .id("suggest-holds-offhand")
            .test_support()
            .px_4()
            .py_2()
            .border_t_1()
            .border_color(p.border)
            .text_xs()
            .text_color(p.stat_orange)
            .child(tr("tree.optimizer.holds_offhand"));
        let list = list
            .w_full()
            .h(rems((rows as f32 * ROW_HEIGHT).min(LIST_HEIGHT)));
        let section = div().flex().flex_col().min_h_0().child(columns).child(list);
        section.when(self.picks_hold_offhand(), |section| section.child(offhand))
    }

    fn weak_row(&self, index: usize, cx: &Context<Self>) -> Option<Stateful<Div>> {
        let refunds = self.suggest.refunds.as_ref()?;
        let p = cx.global::<theme::TooltipTheme>();
        let row = div()
            .w_full()
            .h(rems(ROW_HEIGHT))
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .border_b_1()
            .border_color(p.border);
        let Some(below) = index.checked_sub(refunds.weakest.len()) else {
            return Some(self.refund_row(row, &refunds.weakest[index], cx));
        };
        let Some(below) = below.checked_sub(1) else {
            let count = refunds.unchanged.len().to_string();
            let title = trf("tree.optimizer.unchanged", &[("count", count)]);
            let text = two_lines(title, tr("tree.optimizer.unchanged_help").into(), p.muted);
            let heading = row.id("weak-nodes-unchanged").bg(p.panel_secondary);
            return Some(heading.child(text));
        };
        Some(self.refund_row(row, refunds.unchanged.get(below)?, cx))
    }

    fn refund_row(&self, row: Div, refund: &Refund, cx: &Context<Self>) -> Stateful<Div> {
        let p = cx.global::<theme::TooltipTheme>();
        let node = refund.nodes[0];
        let info = self.scene.graph.info.get(&(node as usize));
        let effects = info.map_or_else(String::new, |info| {
            let lines = info.l.iter().chain(&info.note).map(String::as_str);
            lines.collect::<Vec<_>>().join(", ")
        });
        let name = self.node_name(node);
        let percent = refund.share_per_point * 100.;
        let number = |text: String, width: f32| {
            div()
                .w(rems(width))
                .flex_none()
                .text_right()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_size(rems(11. / 13.))
                .child(text)
        };
        let pick = Checkbox::new(("suggest-take-back", node as usize))
            .checked(self.suggest.picked.contains(&node))
            .accessibility_label(name.clone())
            .flex_1()
            .min_w_0()
            .child(two_lines(name, effects.clone(), p.muted))
            .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                if *checked {
                    this.suggest.picked.insert(node);
                } else {
                    this.suggest.picked.remove(&node);
                }
                cx.notify();
            }));
        row.id(("weak-node", node as usize))
            .when(!effects.is_empty(), |row| row.cursor_tooltip(effects))
            .child(pick)
            .child(number(refund.nodes.len().to_string(), POINTS_WIDTH).text_color(p.muted))
            .child(
                number(numbers::signed_stat((percent, percent), true), SHARE_WIDTH)
                    .text_color(if percent < 0. { p.negative } else { p.text }),
            )
    }

    /// What the move costs, above the list of nodes it adds.
    pub(super) fn leaving_note(&self, cx: &Context<Self>) -> Div {
        let p = cx.global::<theme::TooltipTheme>();
        let count = self.leaving().len().to_string();
        let change = self.suggest.taken_back_change();
        let scale = self.session.read(cx).state().settings.number_scale.clone();
        let color = match change {
            change if change < 0. => p.negative,
            change if change > 0. => p.positive,
            _ => p.muted,
        };
        div()
            .flex()
            .gap_3()
            .px_4()
            .py_2()
            .border_b_1()
            .border_color(p.border)
            .text_xs()
            .text_color(p.muted)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(trf("tree.optimizer.leaving", &[("count", count)])),
            )
            .child(
                div()
                    .flex_none()
                    .font_family(theme::MONO_FONT_FAMILY)
                    .text_color(color)
                    .child(trf(
                        "tree.optimizer.dps_gain",
                        &[("dps", signed_dps(change, &scale))],
                    )),
            )
    }

    pub(super) fn find_place_button(&self, cx: &Context<Self>) -> impl IntoElement + use<> {
        let can_search = !self.suggest.picked.is_empty() && !self.picks_hold_offhand();
        hsplanner_ui::controls::planner_button(
            "suggest-find-place",
            if can_search {
                hsplanner_ui::controls::ButtonTone::Primary
            } else {
                hsplanner_ui::controls::ButtonTone::Neutral
            },
            cx,
        )
        .small()
        .label(tr("tree.optimizer.find_place"))
        .disabled(!can_search)
        .on_click(cx.listener(|this, _, _, cx| this.run_suggest(cx)))
    }
}

fn two_lines(title: String, detail: String, muted: gpui_kit::Hsla) -> Div {
    div()
        .min_w_0()
        .flex()
        .flex_col()
        .child(div().truncate().text_sm().child(SharedString::from(title)))
        .child(
            div()
                .truncate()
                .text_xs()
                .text_color(muted)
                .child(SharedString::from(detail)),
        )
}
