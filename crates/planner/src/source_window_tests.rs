//! The stat sources: equal rows, and the window that previews each of them.
use super::{merged_rows, ordered_sources};
use crate::test_window::{DESKTOP, TestWindow, build_session};
use crate::tree::Graph;
use gpui_kit::{AppContext, ElementId, EmptyView, SharedString, TestAppContext};
use hsplanner_engine::calc::{
    data::ForgeKind,
    stats::{Forge, SourceContribution, SourceMap, SourceType, compute_stat_breakdown},
};
use std::sync::Arc;

fn tree_source(name: &str, node: usize, value: f64) -> SourceContribution {
    SourceContribution {
        label: format!("Tree: {name} #{node}"),
        source_type: SourceType::Tree,
        value: (value, value),
        forge: None,
    }
}

fn forged(item: &str) -> SourceContribution {
    SourceContribution {
        label: "Crystal".into(),
        source_type: SourceType::Item,
        value: (5., 5.),
        forge: Some(Forge {
            item_name: item.into(),
            mod_name: "Damage".into(),
            kind: ForgeKind::SatanicCrystal,
        }),
    }
}

#[test]
fn equal_sources_share_a_row_with_their_sum() {
    let sources = [
        tree_source("All Attributes", 1, 5.),
        tree_source("Strength", 2, 5.),
        tree_source("All Attributes", 3, 5.),
        tree_source("All Attributes", 4, 3.),
    ];

    let rows = merged_rows(ordered_sources(&sources));

    let shown: Vec<_> = rows
        .iter()
        .map(|row| (row.label.as_str(), row.sources.len(), row.value()))
        .collect();
    assert_eq!(
        shown,
        [
            ("All Attributes", 2, (10., 10.)),
            ("Strength", 1, (5., 5.)),
            ("All Attributes", 1, (3., 3.)),
        ]
    );
}

#[test]
fn rows_follow_their_sums_and_then_their_names() {
    let sources = [
        tree_source("Strength", 1, 5.),
        tree_source("Vitality", 2, 5.),
        tree_source("Vitality", 3, 5.),
        tree_source("Dexterity", 4, 5.),
    ];

    let rows = merged_rows(ordered_sources(&sources));

    let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
    assert_eq!(labels, ["Vitality", "Dexterity", "Strength"]);
}

#[test]
fn equal_rolls_forged_on_two_items_stay_apart() {
    let sources = [forged("Axe"), forged("Ring"), forged("Axe")];

    let rows = merged_rows(ordered_sources(&sources));

    let counts: Vec<_> = rows.iter().map(|row| row.sources.len()).collect();
    assert_eq!(counts, [2, 1]);
}

/// The rows with a preview, in the order they are shown.
fn row_ids(sources: &[SourceContribution]) -> Vec<ElementId> {
    merged_rows(ordered_sources(sources))
        .iter()
        .map(|row| SharedString::from(format!("preview-additive-{}", row.id)).into())
        .collect()
}

fn open_sources(sources: Vec<SourceContribution>, cx: &mut TestAppContext) -> TestWindow<'_> {
    let session = build_session(cx, |_| {});
    TestWindow::open(DESKTOP, 1., cx, |window, cx| {
        let view = cx.new(|_| EmptyView);
        let sources = SourceMap::from([("strength".to_owned(), sources)]);
        let breakdown = compute_stat_breakdown(&sources, "strength", None);
        window.defer(cx, |window, cx| {
            super::open(Arc::new(breakdown), None, session, window, cx);
        });
        view
    })
}

#[gpui_kit::test]
fn a_long_name_wraps_beside_its_value(cx: &mut TestAppContext) {
    let node = Graph::load().nodes[0].id;
    let sources = vec![
        tree_source("Strength", node, 5.),
        tree_source(&"Strength of the Ancients ".repeat(6), node, 3.),
    ];
    let rows = row_ids(&sources);
    let mut window = open_sources(sources, cx);

    let [short, long] = [0, 1].map(|index| window.bounds(rows[index].clone()).size.height);

    assert!(long > short, "{long:?} after {short:?}");
}

#[gpui_kit::test]
fn a_clicked_source_shows_its_card_once(cx: &mut TestAppContext) {
    let nodes = Graph::load().nodes;
    let sources = vec![
        tree_source("Strength", nodes[0].id, 5.),
        tree_source("Strength", nodes[1].id, 5.),
    ];
    let row = row_ids(&sources).remove(0);
    let mut window = open_sources(sources, cx);
    assert_eq!(window.count("source-node-card"), 0);

    window.hover(row.clone());
    assert_eq!(window.count("source-node-card"), 1);

    window.click(row);
    assert_eq!(window.count("source-node-card"), 1);

    window.press("escape");
    assert!(window.is_open(), "Escape closes the card first");
    window.press("escape");
    assert!(!window.is_open());
}
