//! Read-only source previews use the same item cards and tree renderer as the planner.
use crate::{
    item_tooltip,
    scene::{Scene, Selection},
    tree::{Camera, Graph},
};
use gpui_kit::{
    base::{Selectable, TestSupportExt},
    component::{
        button::{Button, ButtonVariants},
        popover::Popover,
    },
    prelude::*,
    *,
};
use hsplanner_build::BuildSnapshot;
use hsplanner_engine::calc::{
    data,
    stats::{SourceContribution, SourceType},
    types::EquippedItem,
};
use hsplanner_ui::i18n::trf;
use hsplanner_ui::theme::TreeTheme;
use hsplanner_ui::tooltip::CursorTooltipExt;
use std::{collections::HashSet, sync::LazyLock};

/// World units a map shows on each side of its node.
const MAP_REACH: [f32; 2] = [180., 120.];
const MIN_MARKER_RADIUS: f32 = 5.;
/// The engine's mark on a ring that Rakhul's Ritual Band counts twice.
const MIRRORED: &str = " (mirrored)";

static TREE: LazyLock<Scene> = LazyLock::new(Scene::load);

fn is_from(source: &SourceContribution, name: &str) -> bool {
    let label = match &source.forge {
        Some(forge) => &forge.item_name,
        None => &source.label,
    };
    label.match_indices(name).any(|(at, _)| {
        let (before, after) = (&label[..at], &label[at + name.len()..]);
        let after = after.strip_prefix(MIRRORED).unwrap_or(after);
        (before.is_empty() && after.is_empty())
            || (before.ends_with('(') && after.starts_with(')'))
            || (before.ends_with(" in ") && after.starts_with(" #"))
    })
}

fn find_item<'a>(
    source: &SourceContribution,
    snapshot: &'a BuildSnapshot,
) -> Option<&'a EquippedItem> {
    if source.forge.is_none()
        && !matches!(source.source_type, SourceType::Item | SourceType::Socket)
    {
        return None;
    }
    let mut matches = snapshot.inventory.values().filter(|item| {
        data::get_item(&item.base_id).is_some_and(|base| is_from(source, &base.name))
    });
    let item = matches.next()?;
    // Source labels contain no slot ID. Never present an arbitrary roll for duplicate names.
    if matches.next().is_some() {
        return None;
    }
    Some(item)
}

fn find_node(source: &SourceContribution, graph: &Graph) -> Option<usize> {
    if source.source_type != SourceType::Tree
        || !(source.label.starts_with("Tree:")
            || source.label.starts_with("Incarnation:")
            || source.label.contains("(Tree Socket #"))
    {
        return None;
    }
    if let Some((_, suffix)) = source.label.rsplit_once('#') {
        let digits: String = suffix.chars().take_while(char::is_ascii_digit).collect();
        let id = digits.parse::<usize>().ok()?;
        return graph.nodes.iter().position(|node| node.id == id);
    }
    let name = source
        .label
        .strip_prefix("Tree: ")
        .or_else(|| source.label.strip_prefix("Incarnation: "))?
        .split(['(', ':'])
        .next()?
        .trim();
    let mut matches = graph
        .nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| graph.info.get(&node.id).is_some_and(|info| info.t == name));
    let (index, _) = matches.next()?;
    matches.next().is_none().then_some(index)
}

/// What a row is about: the item it came from, or its nodes on the tree.
#[derive(Clone)]
enum Card {
    Item {
        item: Box<EquippedItem>,
        equipped: Vec<String>,
    },
    Nodes(NodePreview),
}

impl Card {
    fn new(sources: &[&SourceContribution], snapshot: &BuildSnapshot) -> Option<Self> {
        if let Some(item) = find_item(sources.first()?, snapshot) {
            let inventory = snapshot.inventory.values();
            return Some(Self::Item {
                item: Box::new(item.clone()),
                equipped: inventory.map(|item| item.base_id.clone()).collect(),
            });
        }
        let find = |source: &&SourceContribution| find_node(source, &TREE.graph);
        let nodes: Vec<_> = sources.iter().filter_map(find).collect();
        (!nodes.is_empty()).then(|| Self::Nodes(NodePreview::new(nodes, snapshot)))
    }

    fn tooltip(&self, window: &mut Window, cx: &mut App) -> AnyView {
        match self {
            Self::Item { item, equipped } => {
                item_tooltip::item_tooltip((**item).clone(), equipped.clone())(window, cx)
            }
            Self::Nodes(nodes) => cx.new(|_| nodes.clone()).into(),
        }
    }

    fn content(&self, window: &Window, cx: &App) -> AnyElement {
        match self {
            Self::Item { item, equipped } => div()
                .w(rems(28.))
                .max_w(window.viewport_size().width * 0.9)
                .child(item_tooltip::item_card(Some(item), equipped, window, cx))
                .into_any_element(),
            Self::Nodes(nodes) => nodes.content(cx).into_any_element(),
        }
    }
}

pub(super) fn has_card(source: &SourceContribution, snapshot: &BuildSnapshot) -> bool {
    find_item(source, snapshot).is_some() || find_node(source, &TREE.graph).is_some()
}

/// Shows its card beside the pointer, unless a click or Enter has already opened it.
#[derive(IntoElement)]
struct PreviewRow {
    button: Button,
    row: Div,
    card: Card,
}

impl Selectable for PreviewRow {
    fn selected(mut self, selected: bool) -> Self {
        self.button = self.button.selected(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.button.is_selected()
    }
}

impl RenderOnce for PreviewRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let is_open = self.button.is_selected();
        let card = self.card;
        self.button.child(
            div()
                .id("preview")
                .w_full()
                .when(!is_open, |row| {
                    row.cursor_tooltip_view(move |window, cx| card.tooltip(window, cx))
                })
                .child(self.row),
        )
    }
}

pub(super) fn wrap(
    id: &str,
    label: &str,
    sources: &[&SourceContribution],
    snapshot: &BuildSnapshot,
    row: Div,
) -> AnyElement {
    let Some(card) = Card::new(sources, snapshot) else {
        return row.into_any_element();
    };
    let button = Button::new(SharedString::from(format!("preview-{id}")))
        .ghost()
        .w_full()
        .h_auto()
        .p_0()
        .rounded_none()
        .justify_start()
        .accessibility_label(trf(
            "planner.sources.preview_item",
            &[("0", label.to_owned())],
        ));
    let trigger = PreviewRow {
        button,
        row,
        card: card.clone(),
    };
    Popover::new(SharedString::from(format!("source-{id}")))
        .appearance(false)
        .w_full()
        .trigger(trigger)
        .content(move |_, window, cx| card.content(window, cx))
        .into_any_element()
}

/// The part of the tree a map shows: its nodes, with room around them.
fn map_bounds(graph: &Graph, nodes: &[usize]) -> [f32; 4] {
    let [reach_x, reach_y] = MAP_REACH;
    let start = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    nodes
        .iter()
        .fold(start, |[left, top, right, bottom], &index| {
            let node = &graph.nodes[index];
            [
                left.min(node.x - reach_x),
                top.min(node.y - reach_y),
                right.max(node.x + reach_x),
                bottom.max(node.y + reach_y),
            ]
        })
}

#[derive(Clone)]
struct NodePreview {
    nodes: Vec<usize>,
    allocated: HashSet<usize>,
    socketed: HashSet<usize>,
}

impl NodePreview {
    fn new(nodes: Vec<usize>, snapshot: &BuildSnapshot) -> Self {
        let positions = |has: &dyn Fn(&u32) -> bool| {
            let nodes = TREE.graph.nodes.iter().enumerate();
            nodes
                .filter(|(_, node)| has(&(node.id as u32)))
                .map(|(index, _)| index)
                .collect()
        };
        Self {
            nodes,
            allocated: positions(&|id| snapshot.allocated_tree_nodes.contains(id)),
            socketed: positions(&|id| snapshot.tree_socketed.contains_key(id)),
        }
    }

    fn place(&self) -> String {
        let (key, text) = match self.nodes.as_slice() {
            [index] => (
                "planner.sources.incarnation_tree",
                TREE.graph.nodes[*index].id.to_string(),
            ),
            nodes => ("planner.sources.incarnation_nodes", nodes.len().to_string()),
        };
        trf(key, &[("0", text)])
    }

    fn content(&self, cx: &App) -> impl IntoElement + use<> {
        use gpui_kit::component::ActiveTheme;
        let node = &TREE.graph.nodes[self.nodes[0]];
        let name = TREE.graph.info.get(&node.id).map_or_else(
            || trf("planner.sources.node", &[("0", node.id.to_string())]),
            |info| info.t.clone(),
        );
        let map = self.clone();
        div()
            .id("source-node-card")
            .test_support()
            .w_80()
            .bg(cx.theme().popover)
            .text_color(cx.theme().popover_foreground)
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius)
            .child(
                div().p_3().child(name).child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(self.place()),
                ),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| map.paint(bounds, window),
                )
                .w_full()
                .h(rems(40. / 3.)),
            )
    }

    fn paint(&self, bounds: Bounds<Pixels>, window: &mut Window) {
        let viewport = [f32::from(bounds.size.width), f32::from(bounds.size.height)];
        let camera = Camera::fit(map_bounds(&TREE.graph, &self.nodes), viewport);
        let theme = TreeTheme::incarnation();
        let none = HashSet::new();
        let selection = Selection {
            allocated: &self.allocated,
            preview: &none,
            matches: &none,
            searching: false,
            socketed: &self.socketed,
            excluded: &none,
            progression_marker: None,
        };
        TREE.paint(camera, selection, theme, bounds, window);
        // The scene's own rings shrink with the tree; these stay visible on any map.
        for &index in &self.nodes {
            let node = &TREE.graph.nodes[index];
            let [x, y] = camera.screen([node.x, node.y]);
            let radius = px(((node.r + 6.) * camera.scale).max(MIN_MARKER_RADIUS));
            let center = bounds.origin + point(px(x), px(y));
            let ring = Bounds::centered_at(center, size(radius * 2., radius * 2.));
            window.paint_quad(
                fill(ring, theme.accent().opacity(0.))
                    .corner_radii(radius)
                    .border_widths(px(2.))
                    .border_color(theme.accent()),
            );
        }
    }
}

impl Render for NodePreview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.content(cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hsplanner_engine::calc::{planner::evaluate, types::AugmentRef};
    fn source(label: &str, kind: SourceType) -> SourceContribution {
        SourceContribution {
            label: label.into(),
            source_type: kind,
            value: (1., 1.),
            forge: None,
        }
    }
    #[::core::prelude::v1::test]
    fn item_preview_uses_player_equipment_and_rejects_ambiguous_slots() {
        let base = data::get_item("ring_heroic_signet_of_shadows_arcane").unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            ..Default::default()
        };
        let mut snapshot = BuildSnapshot::default();
        snapshot.inventory.insert("helmet".into(), item.clone());
        snapshot
            .merc_inventory
            .insert("helmet".into(), item.clone());
        let contribution = source(&base.name, SourceType::Item);
        assert!(find_item(&contribution, &snapshot).is_some());
        snapshot.inventory.insert("ring_1".into(), item);
        assert!(find_item(&contribution, &snapshot).is_none());
        snapshot.inventory.clear();
        assert!(find_item(&contribution, &snapshot).is_none());
    }
    #[::core::prelude::v1::test]
    fn every_stat_an_item_gives_leads_back_to_it() {
        let worn = |base: &str| EquippedItem {
            base_id: base.into(),
            socket_count: 1,
            socketed: vec![Some("gem_chipped_ruby".into())],
            augment: Some(AugmentRef {
                id: "titans_power".into(),
                level: 1,
            }),
            ..Default::default()
        };
        let mut snapshot = BuildSnapshot::default();
        for (slot, base) in [
            ("weapon", "base_dagger_dirge"),
            ("ring_1", "ring_heroic_signet_of_shadows_arcane"),
            ("ring_2", "ring_heroic_rakhul_s_ritual_band"),
        ] {
            snapshot.inventory.insert(slot.into(), worn(base));
        }

        let computed = evaluate(&snapshot.planner_input()).computed;
        let labels = |name: &str| -> HashSet<&str> {
            let found = computed.stat_sources.values().flatten();
            let found = found.filter(|source| source.label.contains(name));
            for source in found.clone() {
                let item = find_item(source, &snapshot);
                assert!(item.is_some(), "{} has no item", source.label);
            }
            found.map(|source| source.label.as_str()).collect()
        };

        assert!(labels("Dirge").len() > 2);
        assert!(labels("Signet of Shadows (Arcane)").len() > 2);
    }
    #[::core::prelude::v1::test]
    fn one_map_shows_every_node_of_a_row_with_room_around_it() {
        let graph = Graph::load();
        let node = |index: usize| (graph.nodes[index].x, graph.nodes[index].y);
        let (x, y) = node(7);
        assert_eq!(
            map_bounds(&graph, &[7]),
            [x - 180., y - 120., x + 180., y + 120.]
        );

        let row = [7, 0, graph.nodes.len() - 1];
        let [left, top, right, bottom] = map_bounds(&graph, &row);
        for (x, y) in row.map(node) {
            assert!(left + 180. <= x && x <= right - 180.);
            assert!(top + 120. <= y && y <= bottom - 120.);
        }
    }
    #[::core::prelude::v1::test]
    fn ether_ids_cannot_resolve_to_incarnation_nodes() {
        let graph = Graph::load();
        let label = format!("Ether: Any #{}", graph.nodes[0].id);
        assert_eq!(find_node(&source(&label, SourceType::Tree), &graph), None);
    }
    #[::core::prelude::v1::test]
    fn a_label_names_its_item_whatever_the_name_contains() {
        for name in ["Crown", "Signet of Shadows (Arcane)", "Storm in a Vial"] {
            for label in [
                name.to_owned(),
                format!("Bonus ({name})"),
                format!("Ruby in {name} #2 (Rainbow)"),
                format!("Augment: Titan's Power Lv 3 ({name}), uptime 50%"),
                format!("{name} (mirrored)"),
                format!("Bonus ({name} (mirrored))"),
                format!("Ruby in {name} (mirrored) #1"),
            ] {
                assert!(is_from(&source(&label, SourceType::Item), name), "{label}");
                assert!(
                    !is_from(&source(&label, SourceType::Item), "Row"),
                    "{label}"
                );
            }
        }
        assert!(!is_from(
            &source("Bonus (Old Crown)", SourceType::Item),
            "Crown"
        ));
    }
    #[::core::prelude::v1::test]
    fn resolves_exact_tree_and_socket_ids_without_name_guessing() {
        let graph = Graph::load();
        let id = graph.nodes[0].id;
        for label in [
            format!("Tree: Any name #{id} (conditional)"),
            format!("Jewel (Tree Socket #{id})"),
        ] {
            assert_eq!(
                find_node(&source(&label, SourceType::Tree), &graph),
                Some(0)
            );
        }
        assert_eq!(
            find_node(&source("Tree: Missing #999999", SourceType::Tree), &graph),
            None
        );
        assert_eq!(
            find_node(&source(&format!("Item #{id}"), SourceType::Item), &graph),
            None
        );
    }
}
