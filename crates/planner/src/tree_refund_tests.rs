//! The Suggest panel's "Move weak points" goal, from the list of weak nodes to the applied move.
use crate::TreeView;
use crate::build_session::example_input;
use crate::test_window::{DESKTOP, TestWindow, build_session};
use crate::tree_suggest::Phase;
use gpui_kit::{AppContext, Entity, Pixels, Size, TestAppContext, px, size};
use hsplanner_build::tree_refund::{Refund, TreeRefunds};
use hsplanner_build::{BuildSnapshot, gear, session::Session};
use std::collections::HashSet;

/// Two magic damage nodes for the example's Charged Bolts.
const MAGIC: [u32; 2] = [39, 40];
/// A life root and the movement speed node behind it.
const IDLE: [u32; 2] = [0, 18];
/// Two ways lead from the root 66 to node 294, over 117 and over 504.
const LOOP: [u32; 12] = [66, 67, 68, 69, 70, 137, 664, 663, 118, 117, 504, 294];
/// The path to Hercules Grip, which allows a two handed offhand.
const GRIP: [u32; 19] = [
    0, 18, 19, 20, 21, 213, 1683, 1682, 100, 101, 102, 893, 297, 298, 270, 728, 729, 730, 731,
];

struct Tree<'a> {
    window: TestWindow<'a>,
    view: Entity<TreeView>,
    session: Entity<Session>,
}

impl<'a> Tree<'a> {
    fn open(nodes: &[u32], size: Size<Pixels>, cx: &'a mut TestAppContext) -> Self {
        let session = build_session(cx, |build| {
            *build = example_input();
            build.set_tree_nodes(nodes);
        });
        let shown = session.clone();
        let mut view = None;
        let window = TestWindow::open(size, 1., cx, |window, cx| {
            let tree = cx.new(|cx| TreeView::new(shown, window, cx));
            view = Some(tree.clone());
            tree
        });
        let view = view.expect("the window builds the tree");
        Self {
            window,
            view,
            session,
        }
    }

    fn pick(&mut self, nodes: &[u32]) {
        self.view.update(self.window.cx, |tree, cx| {
            tree.suggest.picked = nodes.iter().copied().collect();
            cx.notify();
        });
    }

    fn edit(&mut self, edit: impl FnOnce(&mut BuildSnapshot)) {
        self.session.update(self.window.cx, |session, cx| {
            session.edit(|draft| edit(&mut draft.snapshot));
            cx.notify();
        });
        self.window.cx.run_until_parked();
    }

    /// Hercules Grip is what allows this offhand.
    fn wear_two_weapons(&mut self) {
        self.edit(|build| {
            for (slot, id) in [
                ("weapon", "base_sword_war_sword"),
                ("offhand", "base_mace_ogre_maul"),
            ] {
                let item = gear::make_item(id).unwrap();
                build.inventory.insert(slot.into(), item);
            }
        });
    }

    fn find_weak_nodes(&mut self) {
        self.window.click("tree-suggest-toggle");
        self.window.click("tree.optimizer.goal_move");
        self.window.click("suggest-run");
    }

    fn read<T>(&mut self, read: impl FnOnce(&TreeView) -> T) -> T {
        self.view.read_with(self.window.cx, |tree, _| read(tree))
    }

    fn leaving(&mut self) -> HashSet<u32> {
        self.read(|tree| tree.leaving())
    }

    fn nodes(&mut self) -> Vec<u32> {
        self.session.read_with(self.window.cx, |session, _| {
            session.snapshot().allocated_tree_nodes.clone()
        })
    }
}

#[gpui_kit::test]
fn picked_points_move_to_a_better_place(cx: &mut TestAppContext) {
    let start = [MAGIC, IDLE].concat();
    let mut tree = Tree::open(&start, DESKTOP, cx);
    tree.find_weak_nodes();
    let (weakest, unchanged) = tree.read(|tree| {
        let refunds = tree.suggest.refunds.as_ref().expect("measured nodes");
        let nodes = |refunds: &[Refund]| -> Vec<Vec<u32>> {
            refunds.iter().map(|refund| refund.nodes.clone()).collect()
        };
        (nodes(&refunds.weakest), nodes(&refunds.unchanged))
    });
    assert_eq!(weakest.len(), 2);
    assert!(weakest.contains(&MAGIC.to_vec()));
    assert_eq!(unchanged, [vec![18], IDLE.to_vec()]);
    assert!(tree.window.is_disabled("suggest-find-place"));

    tree.window.click(("suggest-take-back", 0usize));
    assert_eq!(tree.leaving(), HashSet::from(IDLE));
    assert_eq!(tree.nodes(), start, "a pick changes nothing yet");
    tree.window.click("suggest-find-place");
    tree.window.click("suggest-apply");

    let nodes = tree.nodes();
    assert_eq!(nodes.len(), start.len());
    assert_eq!(nodes[..2], MAGIC);
    assert!(nodes.iter().all(|id| !IDLE.contains(id)), "{nodes:?}");
}

#[gpui_kit::test]
fn points_in_the_best_place_stay_there(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&[], DESKTOP, cx);
    tree.view
        .update(tree.window.cx, |tree, _| tree.suggest.budget = 1);
    tree.window.click("tree-suggest-toggle");
    tree.window.click("suggest-run");
    tree.window.click("suggest-apply");
    let best = tree.nodes();
    assert_eq!(best.len(), 1);

    tree.window.click("tree.optimizer.goal_move");
    tree.window.click("suggest-run");
    tree.window.click(("suggest-take-back", best[0] as usize));
    tree.window.click("suggest-find-place");

    assert!(tree.read(|tree| tree.suggest.result.is_some()));
    assert!(tree.window.is_disabled("suggest-apply"));
    assert_eq!(tree.read(|tree| tree.suggest.ready()), 0);
    tree.window.click("suggest-reset");
    let picked = tree.read(|tree| tree.suggest.picked.clone());
    assert_eq!(
        picked,
        HashSet::from([best[0]]),
        "the picks are still there"
    );
    assert!(!tree.window.is_disabled("suggest-find-place"));
}

#[gpui_kit::test]
fn picks_take_back_what_only_they_connect_together(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&LOOP, DESKTOP, cx);
    tree.find_weak_nodes();
    tree.pick(&[117]);
    assert_eq!(tree.leaving(), HashSet::from([117]));
    tree.pick(&[117, 504]);
    assert_eq!(tree.leaving(), HashSet::from([117, 504, 294]));
}

#[gpui_kit::test]
fn a_move_says_what_the_picked_points_gave(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&MAGIC, DESKTOP, cx);
    tree.find_weak_nodes();
    tree.pick(&MAGIC);
    tree.window.click("suggest-find-place");
    let (result, change) = tree.read(|tree| {
        let result = tree.suggest.result.clone().expect("a searched place");
        (result, tree.suggest.taken_back_change())
    });
    assert!(change < 0., "magic damage nodes add DPS: {change}");
    let gains: f64 = result.sequence.iter().map(|step| step.gain).sum();
    let gain = result.final_dps - result.base_dps;
    assert!((change + gains - gain).abs() < 1e-6 * result.base_dps);
}

#[gpui_kit::test]
fn a_node_that_allows_the_offhand_stays(cx: &mut TestAppContext) {
    let start = [&GRIP[..], &MAGIC[..1]].concat();
    let mut tree = Tree::open(&start, DESKTOP, cx);
    tree.wear_two_weapons();
    tree.find_weak_nodes();
    let grip = GRIP[GRIP.len() - 1];
    for on_the_way in [grip, GRIP[0]] {
        tree.pick(&[on_the_way]);
        assert!(tree.window.is_disabled("suggest-find-place"));
        assert!(tree.window.shows("suggest-holds-offhand"));
    }
    tree.pick(&MAGIC[..1]);
    assert!(!tree.window.is_disabled("suggest-find-place"));
    assert!(!tree.window.shows("suggest-holds-offhand"));
}

#[gpui_kit::test]
fn a_failed_search_leads_back_to_the_picks(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&MAGIC, DESKTOP, cx);
    tree.find_weak_nodes();
    tree.pick(&MAGIC);
    tree.view.update(tree.window.cx, |tree, cx| {
        tree.suggest.phase = Phase::Failed("broken".into());
        cx.notify();
    });
    tree.window.click("suggest-reset");
    assert!(tree.read(|tree| tree.suggest.lists_weak_nodes()));
    assert_eq!(tree.leaving(), HashSet::from(MAGIC));
}

#[gpui_kit::test]
fn a_tree_or_a_build_without_anything_to_rank_says_so(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&[], DESKTOP, cx);
    tree.find_weak_nodes();
    assert!(tree.window.shows("suggest-help"), "no nodes");

    tree.edit(|build| {
        build.set_tree_nodes(&MAGIC);
        build.active_skill_ids.clear();
        build.inventory.clear();
    });
    tree.window.click("suggest-run");
    assert!(tree.window.shows("suggest-help"), "no damage");
    assert!(!tree.window.shows(("suggest-take-back", MAGIC[0] as usize)));
}

#[gpui_kit::test]
fn a_low_window_keeps_the_weak_nodes_above_the_footer(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&MAGIC, size(px(700.), px(420.)), cx);
    let refund = |node| Refund {
        nodes: vec![node],
        share_per_point: 0.01,
    };
    let refunds = TreeRefunds {
        base_dps: 100.,
        weakest: (0..10).map(refund).collect(),
        unchanged: Vec::new(),
    };
    tree.view.update(tree.window.cx, |tree, _| {
        tree.suggest_open = true;
        tree.suggest.moves = true;
        tree.suggest.phase = Phase::Done;
        tree.suggest.refunds = Some(refunds);
    });

    let panel = tree.window.bounds("suggest-panel");
    let button = tree.window.bounds("suggest-find-place");

    assert!(tree.window.shows(("suggest-take-back", 0usize)));
    assert!(
        !tree.window.shows(("suggest-take-back", 6usize)),
        "a node is drawn over the footer"
    );
    assert!(button.bottom() < panel.bottom(), "{button:?} in {panel:?}");
}

#[gpui_kit::test]
fn a_low_window_keeps_the_offhand_note_above_the_footer(cx: &mut TestAppContext) {
    let mut tree = Tree::open(&GRIP, size(px(700.), px(420.)), cx);
    tree.wear_two_weapons();
    tree.find_weak_nodes();
    tree.pick(&GRIP[GRIP.len() - 1..]);

    let panel = tree.window.bounds("suggest-panel");
    let note = tree.window.bounds("suggest-holds-offhand");
    let button = tree.window.bounds("suggest-find-place");

    assert!(note.bottom() <= button.top(), "{note:?} over {button:?}");
    assert!(button.bottom() < panel.bottom(), "{button:?} in {panel:?}");
    let first = tree.read(|tree| {
        let refunds = tree.suggest.refunds.as_ref().expect("measured nodes");
        refunds.weakest[0].nodes[0] as usize
    });
    assert!(tree.window.shows(("suggest-take-back", first)));
}
