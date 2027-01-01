//! Budgeted path and beam-search optimizer for the Incarnation tree.
use super::*;
use gpui_kit::base::TestSupportExt;
use gpui_kit::component::slider::SliderState;
use gpui_kit::{Div, Entity, FontWeight, SharedString, Window, relative, rems, uniform_list};
use hsplanner_build::tree_refund::{TreeRefunds, without_nodes as take_back};
use hsplanner_engine::calc::planner::{dps_skill_ids, prepare_input};
use hsplanner_engine::suggest_engine::{
    algo::INVALID_DPS,
    command::run_suggest_controlled,
    types::{SuggestInput, SuggestResult, SuggestStep, TreeGraph},
};
use hsplanner_engine::task_control::Cancellation;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

const MIN_BUDGET: u32 = 1;
const MAX_BUDGET: u32 = 200;
const DEFAULT_BUDGET: u32 = 10;
const PROGRESS_TICK: Duration = Duration::from_millis(120);

#[derive(Default, PartialEq)]
pub(super) enum Phase {
    #[default]
    Idle,
    Computing,
    Done,
    Failed(String),
}

#[derive(Default)]
pub(super) struct SuggestPanel {
    pub budget: u32,
    pub phase: Phase,
    pub result: Option<SuggestResult>,
    pub added: HashSet<usize>,
    /// Finds weak points a better place instead of adding new ones.
    pub moves: bool,
    pub refunds: Option<TreeRefunds>,
    /// Weak nodes picked to be taken back.
    pub picked: HashSet<u32>,
    run_id: u64,
    progress: Arc<(AtomicU32, AtomicU32)>,
    cancellation: Option<Cancellation>,
    unsupported_expanded: bool,
}

impl SuggestPanel {
    pub(super) fn new() -> Self {
        Self {
            budget: DEFAULT_BUDGET,
            ..Default::default()
        }
    }

    pub(super) fn clear(&mut self) {
        self.stop();
        self.refunds = None;
        self.picked.clear();
    }

    /// Drops the running search and its answer, but not the weak nodes it started from.
    pub(super) fn stop(&mut self) {
        if let Some(cancellation) = self.cancellation.take() {
            cancellation.cancel();
        }
        self.run_id += 1;
        self.phase = Phase::Idle;
        self.result = None;
        self.added.clear();
        self.unsupported_expanded = false;
    }

    fn progress(&self) -> (u32, u32) {
        (
            self.progress.0.load(Ordering::Relaxed),
            self.progress.1.load(Ordering::Relaxed),
        )
    }
}

pub(super) fn slider_state() -> SliderState {
    SliderState::new()
        .min(MIN_BUDGET as f32)
        .max(MAX_BUDGET as f32)
        .step(1.)
        .default_value(DEFAULT_BUDGET as f32)
}

pub(super) fn tree_graph(graph: &tree::Graph) -> TreeGraph {
    let id = |index: usize| graph.nodes[index].id as u32;
    let kind = |index: usize| {
        graph
            .info
            .get(&graph.nodes[index].id)
            .map_or("", |info| info.n.as_str())
    };
    let mut adjacency: HashMap<u32, Vec<u32>> = graph
        .nodes
        .iter()
        .map(|node| (node.id as u32, Vec::new()))
        .collect();
    for [a, b] in &graph.edges {
        adjacency
            .get_mut(&id(*a))
            .expect("edge endpoint")
            .push(id(*b));
        adjacency
            .get_mut(&id(*b))
            .expect("edge endpoint")
            .push(id(*a));
    }
    let indices = 0..graph.nodes.len();
    let warp_ids: Vec<u32> = indices
        .clone()
        .filter(|&ix| kind(ix) == "warp")
        .map(id)
        .collect();
    let jewelry_ids: Vec<u32> = indices
        .clone()
        .filter(|&ix| kind(ix) == "jewelry")
        .map(id)
        .collect();
    let valuable_ids = indices
        .filter(|&ix| {
            let node = &graph.nodes[ix];
            let n = kind(ix);
            n != "warp"
                && n != "root"
                && node.t != "root"
                && (n == "jewelry" || n == "big" || node.r >= 10.)
        })
        .map(id)
        .collect();
    TreeGraph {
        adjacency,
        start_ids: graph.roots.iter().map(|&ix| id(ix)).collect(),
        warp_ids,
        valuable_ids,
        jewelry_ids,
    }
}

/// Drops excluded nodes so the suggester can neither allocate nor path through them.
fn without_nodes(mut graph: TreeGraph, excluded: &HashSet<u32>) -> TreeGraph {
    graph.adjacency.retain(|id, _| !excluded.contains(id));
    for neighbours in graph.adjacency.values_mut() {
        neighbours.retain(|id| !excluded.contains(id));
    }
    for ids in [
        &mut graph.start_ids,
        &mut graph.warp_ids,
        &mut graph.valuable_ids,
        &mut graph.jewelry_ids,
    ] {
        ids.retain(|id| !excluded.contains(id));
    }
    graph
}

fn apply_order(current: &[u32], sequence: &[SuggestStep]) -> Vec<u32> {
    let mut ordered = current.to_vec();
    for step in sequence {
        if !ordered.contains(&step.node_id) {
            ordered.push(step.node_id);
        }
    }
    ordered
}

pub(crate) fn gain_percent(base: f64, final_dps: f64) -> String {
    if base <= 0. {
        return if final_dps > 0. {
            "+∞%".into()
        } else {
            "0%".into()
        };
    }
    let percent = (final_dps - base) / base * 100.;
    format!("{}{percent:.1}%", if percent > 0. { "+" } else { "" })
}

pub(super) fn signed_dps(value: f64, scale: &str) -> String {
    let sign = if value > 0. { "+" } else { "" };
    format!("{sign}{}", hsplanner_ui::numbers::compact(value, scale))
}

impl TreeView {
    pub(super) fn observe_suggest_budget(
        &mut self,
        slider: &Entity<SliderState>,
        cx: &mut Context<Self>,
    ) {
        self.subscriptions
            .push(cx.observe(slider, |this, slider, cx| {
                let budget = slider.read(cx).value().end().round() as u32;
                if this.suggest.budget != budget {
                    this.suggest.clear();
                    this.suggest.budget = budget.clamp(MIN_BUDGET, MAX_BUDGET);
                    cx.notify();
                }
            }));
    }

    pub(super) fn toggle_suggest_exclusion(&mut self, index: usize, cx: &mut Context<Self>) {
        let id = self.scene.graph.nodes[index].id as u32;
        self.session.update(cx, |session, cx| {
            session.edit(|draft| {
                let excluded = &mut draft.snapshot.suggest_excluded_nodes;
                match excluded.iter().position(|&node| node == id) {
                    Some(at) => {
                        excluded.remove(at);
                    }
                    None => excluded.push(id),
                }
            });
            cx.notify();
        });
        self.sync_document(cx);
    }

    pub(super) fn toggle_suggest(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.suggest_open = !self.suggest_open;
        if self.suggest_open {
            self.summary_open = false;
        } else {
            self.suggest.clear();
        }
        self.hovered = None;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    /// The goal's next search: the weak nodes come before a place for the picked ones.
    fn run_goal(&mut self, cx: &mut Context<Self>) {
        let suggest = &self.suggest;
        if suggest.moves && (suggest.refunds.is_none() || suggest.lists_weak_nodes()) {
            self.find_weak_nodes(cx);
        } else {
            self.run_suggest(cx);
        }
    }

    pub(super) fn run_suggest(&mut self, cx: &mut Context<Self>) {
        let taken_back: Vec<u32> = self.taken_back().into_iter().collect();
        let budget = if self.suggest.moves {
            taken_back.len() as u32
        } else {
            self.suggest.budget
        };
        let planner = take_back(&self.build_input, &taken_back).planner_input();
        let perf = prepare_input(&planner);
        let excluded: HashSet<u32> = self
            .build_input
            .suggest_excluded_nodes
            .iter()
            .copied()
            .filter(|id| !perf.allocated_tree_nodes.contains(id))
            .collect();
        let input = SuggestInput {
            perf,
            active_skill_ids: dps_skill_ids(&planner),
            graph: without_nodes(tree_graph(&self.scene.graph), &excluded),
            budget,
        };
        self.start_search(
            budget,
            move |cancellation, progress| run_suggest_controlled(&input, cancellation, progress),
            |this, mut result| {
                // A move is worth what it adds to the build as it is, not to the one without the points.
                if let Some(refunds) = &this.suggest.refunds {
                    result.base_dps = refunds.base_dps;
                }
                let nodes = this.scene.graph.nodes.iter().enumerate();
                this.suggest.added = nodes
                    .filter(|(_, node)| result.added_nodes.contains(&(node.id as u32)))
                    .map(|(ix, _)| ix)
                    .collect();
                this.suggest.result = Some(result);
            },
            cx,
        );
    }

    /// Runs a search in the background; cancelling it or starting another drops its answer.
    pub(super) fn start_search<T: Send + 'static>(
        &mut self,
        total: u32,
        search: impl FnOnce(&Cancellation, &(dyn Fn(u32, u32) + Sync)) -> Result<T, String>
        + Send
        + 'static,
        show: impl FnOnce(&mut Self, T) + 'static,
        cx: &mut Context<Self>,
    ) {
        self.suggest.stop();
        let run_id = self.suggest.run_id;
        let cancellation = Cancellation::default();
        let progress = Arc::new((AtomicU32::new(0), AtomicU32::new(total)));
        self.suggest.cancellation = Some(cancellation.clone());
        self.suggest.progress = progress.clone();
        self.suggest.phase = Phase::Computing;
        let task = cx.background_spawn(async move {
            search(&cancellation, &|current, total| {
                progress.0.store(current, Ordering::Relaxed);
                progress.1.store(total, Ordering::Relaxed);
            })
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.suggest.run_id != run_id {
                    return;
                }
                this.suggest.cancellation = None;
                match result {
                    Ok(result) => {
                        show(this, result);
                        this.suggest.phase = Phase::Done;
                    }
                    Err(error) => this.suggest.phase = Phase::Failed(error),
                }
                cx.notify();
            });
        })
        .detach();
        // ponytail: progress lives in atomics; a short timer repaints while computing
        // instead of threading a channel through the engine callback.
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(PROGRESS_TICK).await;
                let running = this
                    .update(cx, |this, cx| {
                        let running =
                            this.suggest.run_id == run_id && this.suggest.phase == Phase::Computing;
                        if running {
                            cx.notify();
                        }
                        running
                    })
                    .unwrap_or(false);
                if !running {
                    break;
                }
            }
        })
        .detach();
        cx.notify();
    }

    fn apply_suggest(&mut self, cx: &mut Context<Self>) {
        let can_apply = self.suggest.can_apply();
        let Some(result) = self.suggest.result.as_ref().filter(|_| can_apply) else {
            return;
        };
        let taken_back = self.taken_back();
        self.session.update(cx, |session, cx| {
            session.edit(|draft| {
                // Points that come back later in the sequence count as new, so the order stays legal.
                let current = &mut draft.snapshot.allocated_tree_nodes;
                current.retain(|id| !taken_back.contains(id));
                let nodes = apply_order(current, &result.sequence);
                draft.snapshot.set_tree_nodes(&nodes);
            });
            cx.notify();
        });
        self.sync_document(cx);
        self.suggest.clear();
        cx.notify();
    }

    pub(super) fn suggest_panel(&self, window: &Window, cx: &Context<Self>) -> impl IntoElement {
        let p = cx.global::<theme::TooltipTheme>();
        let accent = self.tree_theme().accent();
        let computing = self.suggest.phase == Phase::Computing;
        let (current, total) = self.suggest.progress();
        let mono = |id: &'static str, text: String, color| {
            div()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_size(rems(10. / 13.))
                .text_color(color)
                .child(tooltip_text::TooltipText::new(id, text, 0.14))
        };
        let status = match &self.suggest.phase {
            Phase::Idle => String::new(),
            Phase::Computing => trf(
                "tree.optimizer.progress",
                &[
                    ("current", current.to_string()),
                    ("total", total.to_string()),
                ],
            ),
            Phase::Done => self.suggest.result.as_ref().map_or(String::new(), |r| {
                trf(
                    "tree.optimizer.used",
                    &[
                        ("used", r.budget_used.to_string()),
                        ("total", r.budget_requested.to_string()),
                    ],
                )
            }),
            Phase::Failed(_) => tr("tree.optimizer.failed").to_string(),
        };
        let can_apply = self.suggest.can_apply();
        let lists_weak_nodes = self.suggest.lists_weak_nodes();
        let can_go_back = matches!(self.suggest.phase, Phase::Done | Phase::Failed(_));
        let mut panel = div()
            .id("suggest-panel")
            .test_support()
            .occlude()
            .w(rems(26.))
            .max_h_full()
            .flex()
            .flex_col()
            .rounded_sm()
            .border_1()
            .border_color(p.border)
            .bg(p.panel)
            .text_color(p.text)
            .child(
                div()
                    .p_4()
                    .border_b_1()
                    .border_color(p.border)
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(mono(
                        "suggest-eyebrow",
                        tr("tree.optimizer.eyebrow").into(),
                        p.faint,
                    ))
                    .child(self.suggest_goals(cx))
                    .when(!self.suggest.moves, |section| {
                        section
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(mono(
                                        "suggest-budget-label",
                                        tr("tree.optimizer.budget").into(),
                                        p.faint,
                                    ))
                                    .child(
                                        div()
                                            .font_family(theme::MONO_FONT_FAMILY)
                                            .text_color(p.accent_hot)
                                            .child(self.suggest.budget.to_string()),
                                    ),
                            )
                            .child(
                                hsplanner_ui::controls::planner_slider(
                                    &self.suggest_slider,
                                    window,
                                    cx,
                                )
                                .w_full(),
                            )
                    })
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_2()
                            .child(mono("suggest-status", status.to_uppercase(), p.faint))
                            .child(
                                div()
                                    .ml_auto()
                                    .flex()
                                    .gap_2()
                                    .when(can_go_back, |row| {
                                        row.child(
                                            hsplanner_ui::controls::planner_button(
                                                "suggest-reset",
                                                hsplanner_ui::controls::ButtonTone::Neutral,
                                                cx,
                                            )
                                            .small()
                                            .label(tr(if self.suggest.returns_to_picks() {
                                                "tree.optimizer.back"
                                            } else {
                                                "tree.reset"
                                            }))
                                            .on_click(
                                                cx.listener(|this, _, _, cx| {
                                                    this.suggest.back();
                                                    cx.notify();
                                                }),
                                            ),
                                        )
                                    })
                                    .child(
                                        hsplanner_ui::controls::planner_button(
                                            "suggest-run",
                                            match self.suggest.phase {
                                                Phase::Computing => {
                                                    hsplanner_ui::controls::ButtonTone::Danger
                                                }
                                                Phase::Done => {
                                                    hsplanner_ui::controls::ButtonTone::Neutral
                                                }
                                                _ => hsplanner_ui::controls::ButtonTone::Primary,
                                            },
                                            cx,
                                        )
                                        .small()
                                        .label(match self.suggest.phase {
                                            Phase::Computing => tr("tree.optimizer.cancel"),
                                            Phase::Done => tr("tree.optimizer.recalculate"),
                                            _ => tr("tree.optimizer.calculate"),
                                        })
                                        .on_click(
                                            cx.listener(move |this, _, _, cx| {
                                                if computing {
                                                    this.suggest.back();
                                                    cx.notify();
                                                } else {
                                                    this.run_goal(cx);
                                                }
                                            }),
                                        ),
                                    ),
                            ),
                    )
                    .when(computing, |section| {
                        let fraction = if total > 0 {
                            (current as f32 / total as f32).min(1.)
                        } else {
                            0.
                        };
                        section.child(
                            div()
                                .h(rems(6. / 13.))
                                .w_full()
                                .rounded_sm()
                                .border_1()
                                .border_color(p.border)
                                .bg(p.panel_secondary)
                                .child(
                                    div().h_full().w(relative(fraction)).rounded_sm().bg(accent),
                                ),
                        )
                    }),
            );
        if let Phase::Failed(error) = &self.suggest.phase {
            panel = panel.child(div().px_4().py_3().text_sm().text_color(p.negative).child(
                match error.as_str() {
                    "Operation cancelled." => tr("tree.optimizer.cancelled").to_owned(),
                    INVALID_DPS => tr("tree.optimizer.invalid_dps").to_owned(),
                    _ => trf("tree.optimizer.failure", &[("detail", error.clone())]),
                },
            ));
        }
        let has_damage = |refunds: &&TreeRefunds| refunds.base_dps > 0.;
        let has_nodes = !self.selected.is_empty();
        let refunds = self.suggest.refunds.as_ref();
        let weak_nodes = refunds
            .filter(|_| lists_weak_nodes && has_nodes)
            .filter(has_damage);
        panel = match (&self.suggest.phase, &self.suggest.result) {
            (Phase::Done, Some(result)) => panel.child(self.suggest_results(result, cx)),
            _ if weak_nodes.is_some() => {
                panel.children(weak_nodes.map(|refunds| self.weak_nodes(refunds, cx)))
            }
            _ => panel.child(
                div()
                    .id("suggest-help")
                    .test_support()
                    .min_h_0()
                    .overflow_y_scroll()
                    .px_4()
                    .py_5()
                    .text_sm()
                    .text_color(p.muted)
                    .child(tr(match self.suggest.moves {
                        true if !has_nodes => "tree.optimizer.no_nodes",
                        true if lists_weak_nodes => "tree.optimizer.no_damage",
                        true => "tree.optimizer.move_help",
                        false => "tree.optimizer.help",
                    })),
            ),
        };
        panel.child(
            div()
                .px_4()
                .py_3()
                .border_t_1()
                .border_color(p.border)
                .flex()
                .items_center()
                .justify_between()
                .child(mono(
                    "suggest-footer",
                    match &self.suggest.phase {
                        Phase::Done if lists_weak_nodes => trf(
                            "tree.optimizer.picked",
                            &[("count", self.taken_back().len().to_string())],
                        ),
                        Phase::Done => trf(
                            "tree.optimizer.ready",
                            &[("count", self.suggest.ready().to_string())],
                        ),
                        Phase::Computing => tr("tree.optimizer.optimizing").into(),
                        Phase::Failed(_) => tr("tree.optimizer.error").into(),
                        Phase::Idle => String::new(),
                    },
                    match &self.suggest.phase {
                        Phase::Done => p.accent_hot,
                        Phase::Failed(_) => p.negative,
                        _ => p.faint,
                    },
                ))
                .child(if lists_weak_nodes {
                    self.find_place_button(cx).into_any_element()
                } else {
                    hsplanner_ui::controls::planner_button(
                        "suggest-apply",
                        if can_apply {
                            hsplanner_ui::controls::ButtonTone::Primary
                        } else {
                            hsplanner_ui::controls::ButtonTone::Neutral
                        },
                        cx,
                    )
                    .small()
                    .label(tr("tree.optimizer.apply"))
                    .disabled(!can_apply)
                    .on_click(cx.listener(|this, _, _, cx| this.apply_suggest(cx)))
                    .into_any_element()
                }),
        )
    }

    fn suggest_results(&self, result: &SuggestResult, cx: &Context<Self>) -> Div {
        let p = cx.global::<theme::TooltipTheme>();
        let scale = self.session.read(cx).state().settings.number_scale.clone();
        let dps = |value: f64| hsplanner_ui::numbers::compact(value, &scale);
        let gain = result.final_dps - result.base_dps;
        let stat = |label: &'static str, value: String, sub: Option<String>, color| {
            div()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .text_size(rems(9. / 13.))
                        .text_color(p.faint)
                        .child(label),
                )
                .child(
                    div()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .text_color(color)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(value),
                )
                .children(sub.map(|sub| div().text_xs().text_color(color).child(sub)))
        };
        let mut section = div().flex().flex_col().min_h_0().child(
            div()
                .flex()
                .px_4()
                .py_3()
                .border_b_1()
                .border_color(p.border)
                .child(stat(
                    tr("tree.optimizer.base_dps"),
                    dps(result.base_dps),
                    None,
                    p.text,
                ))
                .child(stat(
                    tr("tree.optimizer.final_dps"),
                    dps(result.final_dps),
                    None,
                    p.accent_hot,
                ))
                .child(stat(
                    tr("tree.optimizer.gain"),
                    signed_dps(gain, &scale),
                    Some(gain_percent(result.base_dps, result.final_dps)),
                    if gain > 0. { p.positive } else { p.muted },
                )),
        );
        let found_nothing = !self.suggest.can_apply();
        section = section
            .when(self.suggest.moves && !found_nothing, |section| {
                section.child(self.leaving_note(cx))
            })
            .child(
                div()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .when(found_nothing, |view| {
                        view.child(
                            div()
                                .p_6()
                                .text_center()
                                .text_sm()
                                .text_color(p.muted)
                                .child(tr(if self.suggest.moves {
                                    "tree.optimizer.no_better_place"
                                } else {
                                    "tree.optimizer.no_improvement"
                                })),
                        )
                    })
                    .when(!found_nothing && !result.sequence.is_empty(), |view| {
                        view.child(
                            uniform_list(
                                ("suggest-sequence", self.suggest.run_id),
                                result.sequence.len(),
                                cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                                    let taken_back = this.taken_back();
                                    range
                                        .filter_map(|index| {
                                            let step = this
                                                .suggest
                                                .result
                                                .as_ref()?
                                                .sequence
                                                .get(index)?;
                                            let is_kept = taken_back.contains(&step.node_id);
                                            Some(this.suggest_row(index, step, is_kept, cx))
                                        })
                                        .collect::<Vec<_>>()
                                }),
                            )
                            .w_full()
                            .h(rems((result.sequence.len() as f32 * 2.6).min(20.))),
                        )
                    }),
            );
        if !result.unsupported_lines.is_empty() {
            let mut lines: Vec<&String> = result.unsupported_lines.iter().collect();
            lines.dedup();
            let expanded = self.suggest.unsupported_expanded;
            let shown = if expanded { lines.len() } else { 0 };
            section =
                section.child(
                    div()
                        .id("suggest-unsupported")
                        .flex_none()
                        .max_h(rems(9.))
                        .overflow_y_scroll()
                        .px_4()
                        .py_2()
                        .border_t_1()
                        .border_color(p.stat_orange.opacity(0.4))
                        .font_family(theme::MONO_FONT_FAMILY)
                        .text_size(rems(10. / 13.))
                        .text_color(p.stat_orange)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.suggest.unsupported_expanded = !this.suggest.unsupported_expanded;
                            cx.notify();
                        }))
                        .child(trf(
                            if result.unsupported_lines.len() == 1 {
                                "tree.optimizer.unsupported_one"
                            } else {
                                "tree.optimizer.unsupported_many"
                            },
                            &[
                                ("count", result.unsupported_lines.len().to_string()),
                                ("toggle", if expanded { "−" } else { "+" }.to_owned()),
                            ],
                        ))
                        .children(lines.into_iter().take(shown).map(|line| {
                            div().pl_4().text_color(p.muted).child(format!("· {line}"))
                        })),
                );
        }
        section
    }

    pub(super) fn node_name(&self, id: u32) -> String {
        let info = self.scene.graph.info.get(&(id as usize));
        info.map(|info| info.t.trim())
            .filter(|name| !name.is_empty())
            .map_or_else(
                || trf("tree.node_name", &[("id", id.to_string())]),
                str::to_string,
            )
    }

    fn suggest_row(
        &self,
        index: usize,
        step: &SuggestStep,
        is_kept: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = cx.global::<theme::TooltipTheme>();
        let info = self.scene.graph.info.get(&(step.node_id as usize));
        let name = self.node_name(step.node_id);
        let (badge, badge_color) = match info.map(|info| info.n.as_str()) {
            _ if is_kept => (tr("tree.optimizer.kept"), p.faint),
            Some("jewelry") => (tr("tree.optimizer.socket"), p.stat_blue),
            Some("big") => (tr("tree.optimizer.notable"), p.accent_hot),
            Some(_) => (tr("tree.optimizer.minor"), p.muted),
            None => (tr("tree.optimizer.node"), p.faint),
        };
        let scale = self.session.read(cx).state().settings.number_scale.clone();
        let (gain, gain_color) = if step.is_filler {
            (tr("tree.optimizer.path").to_string(), p.faint)
        } else {
            (
                trf(
                    "tree.optimizer.dps_gain",
                    &[("dps", signed_dps(step.gain, &scale))],
                ),
                if step.gain > 0. { p.positive } else { p.muted },
            )
        };
        div()
            .id(("suggest-step", index))
            .test_support()
            .w_full()
            .h(rems(2.6))
            .flex()
            .items_center()
            .gap_3()
            .px_4()
            .py_1p5()
            .border_b_1()
            .border_color(p.border)
            .child(
                div()
                    .w(rems(1.6))
                    .font_family(theme::MONO_FONT_FAMILY)
                    .text_size(rems(10. / 13.))
                    .text_color(p.faint)
                    .child(format!("{:02}", index + 1)),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .child(SharedString::from(name)),
            )
            .child(
                div()
                    .px_1p5()
                    .rounded_sm()
                    .border_1()
                    .border_color(badge_color.opacity(0.5))
                    .font_family(theme::MONO_FONT_FAMILY)
                    .text_size(rems(9. / 13.))
                    .text_color(badge_color)
                    .child(badge),
            )
            .child(
                div()
                    .w(rems(6.))
                    .text_right()
                    .font_family(theme::MONO_FONT_FAMILY)
                    .text_size(rems(11. / 13.))
                    .text_color(gain_color)
                    .child(gain),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::{SuggestStep, TreeGraph, apply_order, gain_percent, tree_graph, without_nodes};
    use crate::tree;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn graph_payload_matches_the_tauri_classification() {
        let graph = tree::Graph::load();
        let payload = tree_graph(&graph);
        assert!(!payload.start_ids.is_empty());
        assert!(!payload.jewelry_ids.is_empty());
        let valuable: HashSet<_> = payload.valuable_ids.iter().collect();
        assert!(payload.jewelry_ids.iter().all(|id| valuable.contains(id)));
        assert!(payload.warp_ids.iter().all(|id| !valuable.contains(id)));
        assert!(payload.start_ids.iter().all(|id| !valuable.contains(id)));
        for (id, neighbours) in &payload.adjacency {
            for neighbour in neighbours {
                assert!(
                    payload.adjacency[neighbour].contains(id),
                    "edge {id}-{neighbour} is one-way"
                );
            }
        }
        let notable_by_radius = graph
            .nodes
            .iter()
            .filter(|node| node.r >= 10. && node.t != "root")
            .filter(|node| graph.info.get(&node.id).is_none_or(|info| info.n != "warp"))
            .count();
        assert!(payload.valuable_ids.len() >= notable_by_radius);
    }

    #[test]
    fn engine_suggests_reachable_nodes_within_budget_for_the_example_build() {
        let graph = tree::Graph::load();
        let planner = crate::build_session::example_input().planner_input();
        let input = super::SuggestInput {
            perf: planner.build,
            active_skill_ids: planner.active_skill_ids,
            graph: tree_graph(&graph),
            budget: 2,
        };
        let cancellation = super::Cancellation::default();
        let result = super::run_suggest_controlled(&input, &cancellation, |_, _| {}).unwrap();
        assert!(result.added_nodes.len() <= 2, "{:?}", result.added_nodes);
        assert_eq!(result.added_nodes.len(), result.sequence.len());
        assert!(result.final_dps >= result.base_dps);
        assert!(
            result
                .added_nodes
                .iter()
                .all(|id| input.graph.adjacency.contains_key(id))
        );
    }

    #[test]
    fn excluded_nodes_leave_the_suggest_graph() {
        let graph = TreeGraph {
            adjacency: HashMap::from([(1, vec![2]), (2, vec![1, 3]), (3, vec![2])]),
            start_ids: vec![1],
            warp_ids: vec![],
            valuable_ids: vec![2, 3],
            jewelry_ids: vec![2],
        };
        let graph = without_nodes(graph, &HashSet::from([2]));
        assert_eq!(graph.adjacency.len(), 2);
        assert!(graph.adjacency.values().all(|next| next.is_empty()));
        assert_eq!(graph.valuable_ids, [3]);
        assert!(graph.jewelry_ids.is_empty());
    }

    #[test]
    fn apply_keeps_current_order_and_appends_new_nodes_once() {
        let step = |node_id| SuggestStep {
            node_id,
            dps_before: 0.,
            dps_after: 0.,
            gain: 0.,
            is_filler: false,
        };
        let ordered = apply_order(&[5, 7], &[step(7), step(9), step(11), step(9)]);
        assert_eq!(ordered, vec![5, 7, 9, 11]);
    }

    #[test]
    fn gain_percent_handles_zero_base() {
        assert_eq!(gain_percent(100., 125.), "+25.0%");
        assert_eq!(gain_percent(100., 90.), "-10.0%");
        assert_eq!(gain_percent(0., 5.), "+∞%");
        assert_eq!(gain_percent(0., 0.), "0%");
    }
}
