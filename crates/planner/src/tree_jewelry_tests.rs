//! The tree's socket dialog, used the way a player does: clicks, typing and keys.
use super::JewelryEditor;
use crate::choice_list::Choice;
use crate::test_window::{DESKTOP, TestWindow, build_session};
use gpui_kit::{AppContext, EmptyView, Entity, Focusable, TestAppContext};
use hsplanner_build::{gear::jewel_affix_allowed, jewelry, session::Session};
use hsplanner_engine::calc::{
    data,
    types::{EquippedAffix, TreeSocketContent},
};
use std::ops::{Deref, DerefMut};

const PRISTINE_RUBY: &str = "gem_pristine_ruby";

struct SocketDialog<'a> {
    editor: Entity<JewelryEditor>,
    session: Entity<Session>,
    node: u32,
    window: TestWindow<'a>,
}

impl<'a> Deref for SocketDialog<'a> {
    type Target = TestWindow<'a>;

    fn deref(&self) -> &Self::Target {
        &self.window
    }
}

impl DerefMut for SocketDialog<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.window
    }
}

impl<'a> SocketDialog<'a> {
    fn open(content: Option<TreeSocketContent>, cx: &'a mut TestAppContext) -> Self {
        let sockets = data::tree_jewelry_ids().iter();
        let node = *sockets.min().expect("the tree has sockets");
        let session = build_session(cx, |build| {
            build.allocated_tree_nodes = vec![node];
            build
                .tree_socketed
                .extend(content.map(|content| (node, content)));
        });
        let mut window = TestWindow::open(DESKTOP, 1., cx, |_, cx| cx.new(|_| EmptyView));
        let editor = window
            .act(|window, cx| super::open(session.clone(), node, cx.focus_handle(), window, cx));
        Self {
            editor,
            session,
            node,
            window,
        }
    }

    fn rows<R>(&self, read: impl Fn(&Choice) -> R) -> Vec<R> {
        self.editor.read_with(self.window.cx, |editor, _| {
            editor.choices.rows().iter().map(read).collect()
        })
    }

    fn highlighted(&self) -> Option<String> {
        self.editor.read_with(self.window.cx, |editor, _| {
            editor.choices.current().map(|row| row.id.clone())
        })
    }

    fn socket(&self) -> Option<TreeSocketContent> {
        self.session.read_with(self.window.cx, |session, _| {
            session.snapshot().tree_socketed.get(&self.node).cloned()
        })
    }

    fn socketed_gem(&self) -> Option<String> {
        match self.socket()? {
            TreeSocketContent::Item { id } => Some(id),
            TreeSocketContent::Uncut { .. } => None,
        }
    }

    fn jewel_affixes(&self) -> Vec<EquippedAffix> {
        match self.socket() {
            Some(TreeSocketContent::Uncut { affixes }) => affixes,
            _ => vec![],
        }
    }
}

fn gem() -> TreeSocketContent {
    TreeSocketContent::Item {
        id: PRISTINE_RUBY.into(),
    }
}

fn uncut_jewel() -> TreeSocketContent {
    let affixes = data::data().affixes.values();
    let affix = affixes
        .filter(|affix| jewel_affix_allowed(affix) && affix.value_min < affix.value_max)
        .filter(|affix| affix.tier == 2)
        .min_by_key(|affix| &affix.id)
        .expect("a jewel affix that rolls and has a lower tier");
    let mut content = None;
    jewelry::add_affix(&mut content, &affix.id).expect("a jewel takes it");
    content.expect("the jewel has an affix")
}

#[gpui_kit::test]
fn typing_right_after_opening_finds_a_gem_and_enter_puts_it_in(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(None, cx);

    dialog.type_text("pristine ruby");
    assert_eq!(dialog.rows(|row| row.label.clone()), ["Pristine Ruby"]);
    dialog.press("enter");

    assert_eq!(dialog.socketed_gem().as_deref(), Some(PRISTINE_RUBY));
    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn undo_brings_back_the_jewel_a_gem_replaced(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(Some(uncut_jewel()), cx);
    let affixes = |dialog: &SocketDialog<'_>| {
        let affixes = dialog.jewel_affixes().into_iter();
        affixes.map(|affix| affix.affix_id).collect::<Vec<_>>()
    };
    let before = affixes(&dialog);

    dialog.click("jewelry-gems");
    dialog.type_text("pristine ruby");
    dialog.press("enter");
    assert_eq!(dialog.socketed_gem().as_deref(), Some(PRISTINE_RUBY));
    let session = dialog.session.clone();
    dialog.act(|_, cx| session.update(cx, |session, _| session.undo()));

    assert!(!before.is_empty());
    assert_eq!(affixes(&dialog), before);
}

#[gpui_kit::test]
fn the_socket_lists_the_same_gems_as_an_item(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(None, cx);

    let rows = dialog.rows(|row| (row.group, row.label.clone(), row.tier));
    assert_eq!(rows[0], ("Gems", "Angelic Gem".into(), Some(5)));
    let is_real_tier = |tier: Option<u32>| tier.is_none_or(|tier| (1..=5).contains(&tier));
    assert!(rows.iter().all(|row| is_real_tier(row.2)));

    dialog.click("picker-group-Runes");
    assert!(
        dialog
            .rows(|row| row.group)
            .iter()
            .all(|group| *group == "Runes")
    );
}

#[gpui_kit::test]
fn a_filled_socket_opens_on_its_gem_and_empties_in_one_click(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(Some(gem()), cx);
    assert_eq!(dialog.highlighted().as_deref(), Some(PRISTINE_RUBY));

    dialog.click("clear-jewelry");

    assert!(dialog.socket().is_none());
    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn an_empty_socket_has_nothing_to_clear(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(None, cx);
    assert!(!dialog.shows("clear-jewelry"));
    assert!(!dialog.shows("apply-jewelry"));
}

#[gpui_kit::test]
fn an_uncut_jewel_takes_affixes_from_the_list_and_goes_in_with_one_button(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(None, cx);

    dialog.click("jewelry-uncut");
    assert!(dialog.is_disabled("apply-jewelry"));

    dialog.click("add-affix");
    assert!(!dialog.shows("apply-jewelry"), "one task at a time");
    let affixes = dialog.rows(|row| row.id.clone()).len();
    dialog.press("down");
    dialog.press("enter");
    assert!(dialog.jewel_affixes().is_empty(), "still only a draft");

    dialog.click("add-affix");
    let left = dialog.rows(|row| row.id.clone()).len();
    assert_eq!(left, affixes - 1, "a jewel takes each affix once");
    dialog.press("escape");
    assert!(dialog.is_open(), "Escape goes back to the jewel first");

    dialog.click("apply-jewelry");
    assert_eq!(dialog.jewel_affixes().len(), 1);
    assert!(!dialog.is_open());
}

#[gpui_kit::test]
fn a_roll_outside_its_range_cannot_go_in(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(Some(uncut_jewel()), cx);
    assert!(dialog.is_disabled("apply-jewelry"), "nothing changed yet");
    dialog.click("tier-down");
    assert!(!dialog.is_disabled("apply-jewelry"));

    let input = dialog.editor.read_with(dialog.window.cx, |editor, _| {
        editor.affix_inputs[0].input.clone()
    });
    dialog.act(|window, cx| window.focus(&input.focus_handle(cx), cx));
    dialog.type_text("999999");

    assert!(dialog.is_disabled("apply-jewelry"));
    assert!(dialog.shows("jewelry-error"));
}

#[gpui_kit::test]
fn a_build_changed_underneath_keeps_its_socket(cx: &mut TestAppContext) {
    let mut dialog = SocketDialog::open(None, cx);
    let session = dialog.session.clone();
    session.update(dialog.window.cx, |session, _| {
        session.new_build("Another build").expect("create a build");
    });

    dialog.type_text("pristine ruby");
    dialog.press("enter");

    assert!(dialog.socket().is_none());
    assert!(dialog.is_open());
    assert!(dialog.shows("jewelry-error"));
}
