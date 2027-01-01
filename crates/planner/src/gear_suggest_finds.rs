//! What to look for next: single changes to the worn gear, in the Suggest upgrades window.
use super::*;
use hsplanner_build::gear_suggest::{Find, SlotFinds, changes_between};

impl SuggestView {
    /// The option chips of the goal, by their index in `OPTIONS`.
    pub(super) fn kinds(&self) -> impl Iterator<Item = (usize, &'static str)> + use<> {
        let finds = self.finds;
        let kinds = OPTIONS.into_iter().enumerate();
        kinds
            .filter(move |(index, _)| !finds || FIND_OPTIONS.contains(index))
            .map(move |(index, key)| match key {
                "gear.suggest.affixes" if finds => (index, "gear.suggest.finds_affixes"),
                key => (index, key),
            })
    }

    pub(super) fn goals(&self, cx: &Context<Self>) -> Div {
        let goals = GOALS.map(|(finds, key)| {
            segment(key, tr(key), self.finds == finds, cx)
                .disabled(matches!(self.phase, Phase::Running))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.finds != finds {
                        this.finds = finds;
                        this.phase = Phase::Idle;
                        this.error = None;
                        cx.notify();
                    }
                }))
        });
        div().flex().flex_wrap().gap_2().children(goals)
    }

    pub(super) fn found(&self, found: &Finds, cx: &Context<Self>) -> Div {
        let list = div().flex().flex_col();
        if found.slots.is_empty() {
            let p = cx.global::<TooltipTheme>();
            return list
                .py_4()
                .text_center()
                .text_sm()
                .text_color(p.muted)
                .child(tr("gear.suggest.finds_none"));
        }
        let slots = found.slots.iter();
        list.children(slots.map(|slot| self.slot_finds(slot, found.base_dps, cx)))
    }

    fn slot_finds(
        &self,
        found: &SlotFinds,
        base_dps: f64,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let p = cx.global::<TooltipTheme>();
        let (name, color) = item_title(&found.worn, cx);
        let equipped = equipped_ids(&self.session.read(cx).snapshot().inventory);
        let find_row = |find: &Find| {
            let changes = changes_between(Some(&found.worn), &find.item);
            div()
                .flex()
                .items_baseline()
                .gap_4()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap_0p5()
                        .children(change_lines(&find.item, changes, p)),
                )
                .child(
                    div()
                        .flex_none()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.positive)
                        .child(crate::tree_suggest::gain_percent(base_dps, find.dps)),
                )
        };
        div()
            .id(SharedString::from(format!("gear-finds-{}", found.slot)))
            .test_support()
            .flex()
            .flex_col()
            .gap_1()
            .py_3()
            .border_b_1()
            .border_color(p.border)
            .child(modal_label(
                SharedString::from(format!("gear-finds-slot-{}", found.slot)),
                crate::gear_stash::slot_label(found.slot),
                cx,
            ))
            .child(with_item_tooltip(
                SharedString::from(format!("gear-finds-item-{}", found.slot)),
                &found.worn,
                equipped,
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(name),
            ))
            .child(
                div()
                    .mt_1()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .children(found.finds.iter().map(find_row)),
            )
    }
}
