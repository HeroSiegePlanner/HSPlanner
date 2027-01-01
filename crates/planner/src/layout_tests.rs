//! Narrow and low windows: contents stay inside their tiles and panels.
use crate::TreeView;
use crate::config::ConfigView;
use crate::gear::GearView;
use crate::stats::StatsView;
use crate::test_window::{TestWindow, build_session};
use crate::tree::Graph;
use crate::tree_suggest::Phase;
use gpui_kit::base::TestSupportExt;
use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Pixels, Render,
    SharedString, Styled, TestAppContext, Window, div, px, size,
};
use hsplanner_engine::suggest_engine::types::{SuggestResult, SuggestStep};
use hsplanner_ui::{i18n::tr, tooltip::CursorTooltipExt};
use std::time::Duration;

const SIDEBAR: Pixels = px(260.);
const HEIGHT: Pixels = px(4000.);
const NARROW: Pixels = px(720.);
const CALCULATED: Duration = Duration::from_secs(1);

struct BesideSidebar<V>(Entity<V>);

impl<V: Render> Render for BesideSidebar<V> {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .child(div().w(SIDEBAR).flex_none())
            .child(div().flex_1().min_w_0().h_full().child(self.0.clone()))
    }
}

#[gpui_kit::test]
fn resistance_tiles_keep_their_numbers_inside(cx: &mut TestAppContext) {
    let session = build_session(cx, |_| {});
    let mut window = TestWindow::open(size(px(1280.), HEIGHT), 1., cx, |window, cx| {
        let tree = cx.new(|cx| TreeView::new(session.clone(), window, cx));
        let view = cx.new(|cx| ConfigView::new(session, tree, window, cx));
        cx.new(|_| BesideSidebar(view))
    });

    for element in ["fire", "cold", "lightning", "poison", "arcane"] {
        let tile = window.bounds(SharedString::from(format!("enemy-resistance-{element}")));
        let value = window.bounds(SharedString::from(format!(
            "enemy-resistance-value-{element}"
        )));

        assert!(
            value.right() < tile.right(),
            "{element}: {value:?} in {tile:?}"
        );
    }
}

#[gpui_kit::test]
fn effective_health_tiles_have_one_width(cx: &mut TestAppContext) {
    let session = build_session(cx, |_| {});
    let mut window = TestWindow::open(size(px(960.), HEIGHT), 1., cx, |window, cx| {
        let tree = cx.new(|cx| TreeView::new(session.clone(), window, cx));
        let view = cx.new(|cx| StatsView::new(session, tree, window, cx));
        cx.new(|_| BesideSidebar(view))
    });
    window.act(|_, _| ());
    window.cx.executor().advance_clock(CALCULATED);
    window.cx.run_until_parked();

    let physical = window.bounds("ehp-physical").size.width;
    let arcane = window.bounds("ehp-arcane").size.width;

    assert_eq!(physical, arcane);
}

#[gpui_kit::test]
fn a_low_window_keeps_the_suggested_nodes_above_the_footer(cx: &mut TestAppContext) {
    let session = build_session(cx, |_| {});
    let step = SuggestStep {
        node_id: 1,
        dps_before: 100.,
        dps_after: 110.,
        gain: 10.,
        is_filler: false,
    };
    let result = SuggestResult {
        added_nodes: vec![1; 10],
        sequence: vec![step; 10],
        ..Default::default()
    };
    let mut window = TestWindow::open(size(px(700.), px(420.)), 1., cx, |window, cx| {
        cx.new(|cx| {
            let mut tree = TreeView::new(session, window, cx);
            tree.suggest_open = true;
            tree.suggest.phase = Phase::Done;
            tree.suggest.result = Some(result);
            tree
        })
    });

    let panel = window.bounds("suggest-panel");
    let apply = window.bounds("suggest-apply");

    assert!(window.shows(("suggest-step", 0usize)));
    assert!(
        !window.shows(("suggest-step", 5usize)),
        "a step is drawn over the footer"
    );
    assert!(apply.bottom() < panel.bottom(), "{apply:?} in {panel:?}");
}

#[gpui_kit::test]
fn a_low_window_keeps_the_suggestion_help_above_the_footer(cx: &mut TestAppContext) {
    let session = build_session(cx, |_| {});
    let mut window = TestWindow::open(size(px(700.), px(320.)), 1., cx, |window, cx| {
        cx.new(|cx| {
            let mut tree = TreeView::new(session, window, cx);
            tree.suggest_open = true;
            tree
        })
    });

    let panel = window.bounds("suggest-panel");
    let help = window.bounds("suggest-help");
    let apply = window.bounds("suggest-apply");

    assert!(help.bottom() < apply.top(), "{help:?} over {apply:?}");
    assert!(apply.bottom() < panel.bottom(), "{apply:?} in {panel:?}");
}

/// A tree with some allocated nodes, before and after its Suggest panel opens.
fn bars_beside_suggestions(width: Pixels, cx: &mut TestAppContext) -> [[bool; 2]; 2] {
    let graph = Graph::load();
    let roots = graph.roots.iter().take(2);
    let nodes = roots.map(|&root| graph.nodes[root].id as u32).collect();
    let session = build_session(cx, |build| build.allocated_tree_nodes = nodes);
    let mut tree = None;
    let mut window = TestWindow::open(size(width, px(600.)), 1., cx, |window, cx| {
        let view = cx.new(|cx| TreeView::new(session, window, cx));
        tree = Some(view.clone());
        view
    });
    let tree = tree.expect("the window builds the tree");
    [false, true].map(|is_open| {
        window.act(|_, cx| {
            tree.update(cx, |tree, cx| {
                tree.suggest_open = is_open;
                cx.notify();
            })
        });
        ["tree-status", "tree-progression"].map(|bar| window.shows(bar))
    })
}

#[gpui_kit::test]
fn a_wide_tree_keeps_its_bars_beside_the_suggestions(cx: &mut TestAppContext) {
    assert_eq!(bars_beside_suggestions(px(1180.), cx), [[true; 2]; 2]);
}

#[gpui_kit::test]
fn the_suggestions_replace_the_bars_they_would_cover(cx: &mut TestAppContext) {
    assert_eq!(
        bars_beside_suggestions(px(700.), cx),
        [[true, true], [true, false]]
    );
    assert_eq!(
        bars_beside_suggestions(px(460.), cx),
        [[true, true], [false, false]]
    );
}

#[gpui_kit::test]
fn the_equipment_board_shrinks_to_a_narrow_page(cx: &mut TestAppContext) {
    let session = build_session(cx, |_| {});
    let mut window = TestWindow::open(size(NARROW, HEIGHT), 1., cx, |window, cx| {
        let view = cx.new(|cx| GearView::new(session, false, window, cx));
        cx.new(|_| BesideSidebar(view))
    });
    window.act(|_, _| ());

    let offhand = window.bounds("slot-offhand");

    assert!(offhand.right() < NARROW, "{offhand:?}");
}

struct LongHint;

impl Render for LongHint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("long-hint")
            .test_support()
            .size(px(40.))
            .cursor_tooltip(tr("planner.sidebar.speed_step_hint"))
    }
}

#[gpui_kit::test]
fn a_long_tooltip_wraps_inside_a_zoomed_window(cx: &mut TestAppContext) {
    let area = size(px(960.), px(600.));
    let mut window = TestWindow::open(area, 2., cx, |_, cx| cx.new(|_| LongHint));

    window.hover("long-hint");

    let right = window.act(|window, _| {
        let edges = window.painted_quads().into_iter();
        let right = edges.map(|quad| quad.bounds.right().0).reduce(f32::max);
        right.expect("the tooltip is painted") / window.scale_factor()
    });
    assert!(px(right) <= area.width, "{right}");
}
