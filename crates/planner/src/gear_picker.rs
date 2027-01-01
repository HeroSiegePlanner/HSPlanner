//! Item picker (Change item): search, sort, rarity groups, tooltips.
//! The highlight, its keys and the way back are shared by every picker of the dialog.
use super::*;
use crate::choice_list::{
    ICON_SIZE, list_page, no_rows, row_frame, row_icon, row_name, row_text, search_field,
};
use crate::gear_sections::{chip, ghost_button, group_header, icon_button, units};
use crate::item_tooltip;
use crate::skill_details::{is_percent, stat_name};
use gpui_kit::component::select::{Select, SelectEvent, SelectState};
use gpui_kit::component::{IndexPath, Sizable};
use hsplanner_engine::calc::commands::{RankSlotItemsInput, rank_slot_items};
use hsplanner_engine::calc::planner::dps_skill_ids;
use hsplanner_engine::calc::stats;
use hsplanner_engine::calc::types::{ItemBase, RangedValue};
use hsplanner_ui::controls::segment;
use hsplanner_ui::numbers::{compact, number};
use hsplanner_ui::tooltip::CursorTooltipExt;
use hsplanner_ui::tooltip_text::TooltipText;

const RARITY_ORDER: [&str; 10] = [
    "unholy",
    "angelic",
    "heroic",
    "satanic_set",
    "satanic",
    "common",
    "relic",
    "mythic",
    "rare",
    "uncommon",
];

pub(super) type SortSelect = SelectState<Vec<SharedString>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PickerContext {
    document: DocumentKey,
    slot: String,
    mercenary: bool,
    picker: Picker,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RankingRequest {
    context: PickerContext,
    revision: u64,
}

impl RankingRequest {
    fn is_current(&self, context: Option<&PickerContext>, revision: u64) -> bool {
        context == Some(&self.context) && revision == self.revision
    }
}

fn item_bases(
    snapshot: &hsplanner_build::BuildSnapshot,
    slot: &str,
    mercenary: bool,
) -> Vec<&'static ItemBase> {
    data::data()
        .items
        .values()
        .filter(|base| gear::accepts(snapshot, slot, base, mercenary))
        .collect()
}

#[derive(Clone)]
pub(super) struct ItemRow {
    pub(super) id: String,
    base_id: String,
    name: String,
    rarity: String,
    meta: String,
    search: String,
    sort_values: HashMap<String, f64>,
    item: Option<EquippedItem>,
}

impl ItemRow {
    fn new(id: &str, base: &ItemBase, item: Option<&EquippedItem>) -> Self {
        Self {
            id: id.to_owned(),
            base_id: base.id.clone(),
            name: base.name.clone(),
            rarity: base.rarity.clone(),
            meta: String::new(),
            search: String::new(),
            sort_values: sort_values(base, item),
            item: item.cloned(),
        }
    }
}

/// Fills in the texts that follow the interface language.
fn describe(rows: &mut [ItemRow]) {
    let mut types: Vec<_> = rows
        .iter()
        .filter_map(|row| data::get_item(&row.base_id))
        .map(|base| &base.base_type)
        .collect();
    types.dedup();
    let with_type = types.len() > 1;
    for row in rows {
        if let Some(base) = data::get_item(&row.base_id) {
            row.meta = item_meta(base, row.item.as_ref(), with_type);
            row.search = base_search(base);
        }
    }
}

fn rarity_rank(rarity: &str) -> usize {
    RARITY_ORDER.iter().position(|r| *r == rarity).unwrap_or(99)
}

fn mid(value: RangedValue) -> f64 {
    let (a, b) = value.as_ranged();
    (a + b) / 2.
}

fn sort_values(base: &ItemBase, item: Option<&EquippedItem>) -> HashMap<String, f64> {
    let mut out: HashMap<String, f64> = base
        .implicit
        .iter()
        .flatten()
        .map(|(k, v)| (k.clone(), mid(*v)))
        .filter(|(_, v)| *v != 0.)
        .collect();
    if let Some((_, defense)) = stats::item_defense(&base.slot, base, item) {
        out.insert("defense".into(), defense);
    }
    if let (Some(min), Some(max)) = (base.damage_min, base.damage_max) {
        out.insert("weapon_damage".into(), (min + max) / 2.);
    }
    if let Some((_, block)) = stats::item_block(&base.slot, base, item) {
        out.insert("block_chance".into(), block);
    }
    if let Some(sockets) = base.max_sockets.or(base.sockets).filter(|s| *s > 0) {
        out.insert("sockets".into(), f64::from(sockets));
    }
    out
}

/// What a row says beside the name; a stashed item has stars and sockets of its own.
fn item_meta(base: &ItemBase, item: Option<&EquippedItem>, with_type: bool) -> String {
    let mut parts = vec![];
    if with_type {
        parts.push(item_tooltip::base_type_label(&base.base_type).to_owned());
    }
    if base.base_type == "Potion" {
        parts.extend(
            base.skill_bonuses
                .iter()
                .flatten()
                .map(|(name, _)| name.clone())
                .filter(|skill| *skill != base.name),
        );
    }
    if let Some(grade) = &base.grade {
        parts.push(trf("gear.grade", &[("grade", grade.clone())]));
    }
    if base.base_type == "Charm" {
        parts.push(format!(
            "{}×{}",
            base.width.unwrap_or(1),
            base.height.unwrap_or(1)
        ));
    }
    if let Some(defense) = stats::item_defense(&base.slot, base, item) {
        parts.push(trf(
            "gear.defense_range",
            &[("range", item_tooltip::span(defense, ""))],
        ));
    }
    if let Some((min, max)) = base.damage_min.zip(base.damage_max) {
        parts.push(trf(
            "gear.damage_range",
            &[("range", item_tooltip::span((min, max), ""))],
        ));
    }
    let block = stats::item_block(&base.slot, base, item);
    if let Some(block) = block.filter(|_| base.block_chance.is_some()) {
        parts.push(trf(
            "gear.block_percent",
            &[("block", item_tooltip::span(block, ""))],
        ));
    }
    if let Some(stars) = item.and_then(|item| item.stars).filter(|stars| *stars > 0) {
        parts.push(trf("gear.star_count", &[("n", stars.to_string())]));
    }
    let sockets = item.map_or(base.sockets.unwrap_or(0), |item| item.socket_count);
    let max = base
        .max_sockets
        .filter(|max| item.is_none() && *max > sockets);
    if let Some(max) = max {
        parts.push(trf(
            "gear.sockets_capacity",
            &[("sockets", sockets.to_string()), ("max", max.to_string())],
        ));
    } else if sockets > 0 {
        parts.push(trf(
            "gear.sockets_count",
            &[("sockets", sockets.to_string())],
        ));
    }
    parts.join(" · ")
}

fn base_search(base: &ItemBase) -> String {
    let mut parts = vec![base.name.clone(), base.base_type.clone()];
    parts.extend(
        base.grade
            .iter()
            .map(|g| trf("gear.search_grade", &[("g", (g).to_string())])),
    );
    for (key, value) in base.implicit.iter().flatten() {
        parts.push(stat_name(key));
        parts.push(item_tooltip::format_ranged(value.as_ranged(), key));
    }
    parts.extend(base.unique_effects.iter().flatten().cloned());
    parts.extend(
        base.procs
            .iter()
            .flatten()
            .flat_map(|p| [p.trigger.clone(), p.target.clone().unwrap_or_default()]),
    );
    for (skill, value) in base.skill_bonuses.iter().flatten() {
        parts.push(skill.clone());
        parts.push(item_tooltip::format_ranged(value.as_ranged(), ""));
    }
    parts.extend(base.description.iter().cloned());
    parts.extend(base.flavor.iter().cloned());
    parts.extend(base.set_id.iter().cloned());
    parts.push(editor::rarity_label(&base.rarity));
    parts.join(" ").to_lowercase()
}

fn sort_label(key: &str) -> String {
    match key {
        "defense" => tr("gear.defense").into(),
        "weapon_damage" => tr("gear.weapon_damage").into(),
        "block_chance" => tr("gear.block_chance").into(),
        "sockets" => tr("gear.sockets").into(),
        _ => stat_name(key),
    }
}

fn fmt_sort_value(value: f64, key: &str) -> String {
    let text = if value.abs() < 1e4 {
        number(value, 1)
    } else {
        compact(value, "billions")
    };
    format!("{text}{}", if is_percent(key) { "%" } else { "" })
}

/// Keep the catalog in place. Sorting and filtering only rearrange its indices.
fn item_indices(
    items: &[ItemRow],
    query: &str,
    sort_key: &str,
    dps_values: Option<&HashMap<String, f64>>,
) -> Vec<usize> {
    let mut rows: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, row)| query.is_empty() || row.search.contains(query))
        .map(|(index, _)| index)
        .collect();
    let value = |row: &ItemRow| -> f64 {
        match sort_key {
            "dps" => dps_values
                .and_then(|v| v.get(&row.base_id))
                .copied()
                .unwrap_or(-1.),
            key => row
                .sort_values
                .get(key)
                .copied()
                .unwrap_or(f64::NEG_INFINITY),
        }
    };
    if sort_key != "default" {
        rows.sort_by(|a, b| value(&items[*b]).total_cmp(&value(&items[*a])));
    }
    rows
}

impl GearView {
    pub(super) fn reset_picker_list(&mut self, count: usize, cx: &App) {
        let is_searching = !self.search.read(cx).value().is_empty();
        self.choices.reset(count, is_searching);
    }

    pub(super) fn focus_search(&self, window: &mut Window, cx: &mut App) {
        let hint = if self.picker.is_short() {
            "component.List.search_placeholder"
        } else {
            "gear.search"
        };
        self.search
            .update(cx, |input, cx| input.set_placeholder(tr(hint), window, cx));
        window.focus(&self.search.read(cx).focus_handle(cx), cx);
    }

    pub(super) fn move_highlight(&mut self, rows: isize, cx: &mut Context<Self>) {
        self.choices.move_highlight(rows);
        cx.notify();
    }

    pub(super) fn pick_highlighted(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = if matches!(self.picker, Picker::Items | Picker::Stash) {
            let item = self
                .choices
                .cursor
                .and_then(|row| self.visible_items.get(row));
            item.map(|&index| self.item_rows[index].id.clone())
        } else {
            self.choices.current().map(|row| row.id.clone())
        };
        if let Some(id) = id {
            self.pick(&id, window, cx);
        }
    }

    pub(super) fn search_row(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(search_field(&self.search, cx))
            .when(self.can_leave_picker(cx), |row| {
                row.child(
                    ghost_button("back-to-configure", tr("gear.back"), cx)
                        .on_click(cx.listener(|this, _, window, cx| this.leave_picker(window, cx))),
                )
            })
    }

    /// Also true over a removed item, as its removal still waits for Apply.
    pub(super) fn can_leave_picker(&self, cx: &App) -> bool {
        self.choosing && (self.candidate.is_some() || self.editor_dirty(cx))
    }

    /// Focus goes back to the socket's button; for other pickers the dialog keeps it.
    pub(super) fn leave_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.choosing = false;
        window.focus(&self.socket_focus, cx);
        cx.notify();
    }

    pub(super) fn invalidate_item_picker(&mut self) {
        self.ranking_revision += 1;
        self.picker_context = None;
        self.item_rows.clear();
        self.visible_items.clear();
        if matches!(self.picker, Picker::Items | Picker::Stash) {
            self.choices.list.reset(0);
        }
        self.sort_subscription = None;
        self.sort_select = None;
        self.sort_options.clear();
        self.sort_key = "default".into();
        self.dps_values = None;
        self.dps_pending = false;
    }

    /// Builds the rows and sort options for the Items / Stash tabs.
    pub(super) fn prepare_item_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.invalidate_item_picker();
        let session = self.session.read(cx);
        let snapshot = session.snapshot();
        self.picker_context = Some(PickerContext {
            document: DocumentKey::from_session(session),
            slot: self.slot.clone(),
            mercenary: self.mercenary,
            picker: self.picker,
        });
        let mut rows: Vec<ItemRow> = match self.picker {
            Picker::Items => item_bases(snapshot, &self.slot, self.mercenary)
                .into_iter()
                .map(|base| ItemRow::new(&base.id, base, None))
                .collect(),
            Picker::Stash => session
                .draft()
                .stash
                .iter()
                .filter_map(|entry| {
                    let base = data::get_item(&entry.item.base_id)?;
                    gear::accepts(snapshot, &self.slot, base, self.mercenary)
                        .then(|| ItemRow::new(&entry.id, base, Some(&entry.item)))
                })
                .collect(),
            _ => return,
        };
        describe(&mut rows);
        if self.picker == Picker::Items {
            rows.sort_by(|a, b| {
                rarity_rank(&a.rarity)
                    .cmp(&rarity_rank(&b.rarity))
                    .then_with(|| a.name.cmp(&b.name))
            });
        }
        self.item_rows = rows;
        self.refresh_item_results(cx);
        if self.sort_select.is_none() {
            self.build_sort_select(window, cx);
        }
    }

    pub(super) fn refresh_item_language(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        describe(&mut self.item_rows);
        if self.sort_select.is_some() {
            self.build_sort_select(window, cx);
        }
        self.reset_picker_list(self.visible_items.len(), cx);
        self.refresh_item_results(cx);
    }

    fn build_sort_select(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let mut counts: HashMap<&str, usize> = HashMap::new();
        for row in &self.item_rows {
            for key in row.sort_values.keys() {
                *counts.entry(key.as_str()).or_default() += 1;
            }
        }
        let mut stats: Vec<(String, String, usize)> = counts
            .into_iter()
            .map(|(key, count)| (key.to_owned(), sort_label(key), count))
            .collect();
        stats.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
        let mut options = vec![("default".to_owned(), tr("gear.default_sort").to_owned())];
        if !self.mercenary {
            options.push(("dps".into(), tr("gear.dps").into()));
        }
        options.extend(stats.into_iter().map(|(key, label, _)| (key, label)));
        let labels: Vec<SharedString> = options
            .iter()
            .map(|(_, label)| SharedString::from(label.clone()))
            .collect();
        let selected_index = options
            .iter()
            .position(|(key, _)| key == &self.sort_key)
            .unwrap_or(0);
        if let Some(select) = &self.sort_select {
            select.update(cx, |select, cx| {
                select.set_items(labels, window, cx);
                select.set_selected_index(Some(IndexPath::new(selected_index)), window, cx);
            });
            self.sort_options = options;
            return;
        }
        let select =
            cx.new(|cx| SelectState::new(labels, Some(IndexPath::new(selected_index)), window, cx));
        self.sort_subscription = Some(cx.subscribe(
            &select,
            |this, _, event: &SelectEvent<Vec<SharedString>>, cx| {
                let SelectEvent::Confirm(Some(label)) = event else {
                    return;
                };
                let Some((key, _)) = this.sort_options.iter().find(|(_, l)| *l == label.as_ref())
                else {
                    return;
                };
                this.sort_key = key.clone();
                this.reset_picker_list(this.visible_items.len(), cx);
                if this.sort_key == "dps" && this.dps_values.is_none() {
                    this.rank_dps(cx);
                }
                this.refresh_item_results(cx);
                cx.notify();
            },
        ));
        self.sort_options = options;
        self.sort_select = Some(select);
    }

    fn rank_dps(&mut self, cx: &mut Context<Self>) {
        let Some(context) = self.picker_context.clone() else {
            return;
        };
        self.ranking_revision += 1;
        let request = RankingRequest {
            context,
            revision: self.ranking_revision,
        };
        self.dps_pending = true;
        let planner = self.session.read(cx).snapshot().planner_input();
        let active_skill_ids = dps_skill_ids(&planner);
        let input = RankSlotItemsInput {
            perf: planner.build,
            slot: self.slot.clone(),
            base_ids: self
                .item_rows
                .iter()
                .map(|row| row.base_id.clone())
                .collect(),
            active_skill_ids,
        };
        let task = cx.background_spawn(async move { rank_slot_items(input) });
        cx.spawn(async move |this, cx| {
            let values = task.await;
            let _ = this.update(cx, |this, cx| {
                if !request.is_current(this.picker_context.as_ref(), this.ranking_revision)
                    || request.context.document != DocumentKey::from_session(this.session.read(cx))
                {
                    return;
                }
                this.dps_pending = false;
                this.dps_values = Some(values);
                this.refresh_item_results(cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn sort_badge(&self, row: &ItemRow) -> Option<String> {
        match self.sort_key.as_str() {
            "default" => None,
            "dps" => self
                .dps_values
                .as_ref()?
                .get(&row.base_id)
                .map(|v| fmt_sort_value(*v, "dps")),
            key => row.sort_values.get(key).map(|v| fmt_sort_value(*v, key)),
        }
    }

    pub(super) fn refresh_item_results(&mut self, cx: &App) {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let rows = item_indices(
            &self.item_rows,
            &query,
            &self.sort_key,
            self.dps_values.as_ref(),
        );
        if rows != self.visible_items {
            self.reset_picker_list(rows.len(), cx);
            self.visible_items = rows;
        }
    }

    /// Why the item picker has nothing to list.
    pub(super) fn no_items_text(&self, cx: &App) -> &'static str {
        if self.picker == Picker::Stash && self.session.read(cx).draft().stash.is_empty() {
            tr("gear.stash_empty")
        } else if self.picker == Picker::Stash && self.item_rows.is_empty() {
            tr("gear.stash_no_fit")
        } else {
            tr("gear.no_items_match")
        }
    }

    pub(super) fn item_picker(&self, cx: &Context<Self>) -> Div {
        let tabs = (!self.is_relic_slot()).then(|| {
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(self.picker_tab("items", tr("gear.items"), Picker::Items, cx))
                .child(self.picker_tab("stash", tr("gear.stash"), Picker::Stash, cx))
        });
        let rows = if self.visible_items.is_empty() {
            no_rows(self.no_items_text(cx), cx).into_any_element()
        } else {
            let row = cx.processor(Self::render_item_choice);
            list(self.choices.list.clone(), row)
                .size_full()
                .into_any_element()
        };
        let sort = (self.picker == Picker::Items).then(|| self.sort_control(cx));
        list_page(
            tabs.into_iter()
                .chain([self.search_row(cx)])
                .chain(sort)
                .map(IntoElement::into_any_element),
            rows,
            cx,
        )
    }

    fn sort_control(&self, cx: &App) -> Div {
        let faint = cx.global::<TooltipTheme>().faint;
        let label = |id: &'static str, text: &str, spacing: f32| {
            div()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_size(units(9.))
                .text_color(faint)
                .child(TooltipText::new(id, text, spacing))
        };
        div()
            .flex()
            .items_center()
            .gap_2()
            .child(label("sort-label", tr("gear.sort"), 0.18))
            .children(self.sort_select.as_ref().map(|state| {
                div()
                    .w(units(200.))
                    .child(Select::new(state).small().menu_width(units(260.)))
            }))
            .when(self.sort_key == "dps" && self.dps_pending, |row| {
                row.child(label("sort-computing", tr("gear.computing"), 0.14))
            })
    }

    /// The rarity that starts at row `index`; relics share one, so theirs says nothing.
    pub(super) fn rarity_header(&self, index: usize) -> Option<String> {
        let rarity = |index: usize| Some(&self.item_rows[*self.visible_items.get(index)?].rarity);
        let is_grouped =
            self.picker == Picker::Items && self.sort_key == "default" && !self.is_relic_slot();
        let starts = index == 0 || rarity(index - 1) != rarity(index);
        rarity(index)
            .filter(|_| is_grouped && starts)
            .map(|rarity| editor::rarity_label(rarity))
    }

    fn render_item_choice(
        &mut self,
        index: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(&item_index) = self.visible_items.get(index) else {
            return div().into_any_element();
        };
        let row = &self.item_rows[item_index];
        let header = self.rarity_header(index);
        let selected = self
            .candidate
            .as_ref()
            .is_some_and(|item| item.base_id == row.base_id);
        let equipped_ids = item_tooltip::equipped_ids(&self.session.read(cx).snapshot().inventory);
        div()
            .w_full()
            .children(header.map(|rarity| group_header(rarity, cx)))
            .child(self.item_row(
                row,
                selected,
                self.choices.cursor == Some(index),
                &equipped_ids,
                cx,
            ))
            .into_any_element()
    }

    fn picker_tab(
        &self,
        id: &'static str,
        label: &str,
        picker: Picker,
        cx: &Context<Self>,
    ) -> Button {
        segment(id, label.to_owned(), self.picker == picker, cx).on_click(
            cx.listener(move |this, _, window, cx| this.choose_picker(picker, window, cx)),
        )
    }

    fn item_row(
        &self,
        row: &ItemRow,
        selected: bool,
        highlighted: bool,
        equipped_ids: &[String],
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let id = row.id.clone();
        let frame = row_frame(&row.id, &row.name, selected, highlighted, cx)
            .on_click(cx.listener(move |this, _, window, cx| this.pick(&id, window, cx)));
        let frame = match (&row.item, data::get_item(&row.base_id)) {
            (Some(item), _) => frame.cursor_tooltip_view(item_tooltip::item_tooltip(
                item.clone(),
                equipped_ids.to_vec(),
            )),
            (None, Some(base)) => {
                frame.cursor_tooltip_view(item_tooltip::base_tooltip(base, equipped_ids.to_vec()))
            }
            (None, None) => frame,
        };
        let icon = presentation::item_icon(&row.base_id).map(ImageSource::from);
        let color = theme::rarity_color(&row.rarity, cx);
        frame
            .child(row_icon(icon, ICON_SIZE))
            .child(row_name(row.name.clone(), color).flex_1())
            .children(self.sort_badge(row).map(|badge| {
                chip(badge, p.accent_hot, p.accent_deep.opacity(0.4))
                    .flex_none()
                    .px_1p5()
                    .py_0p5()
                    .text_size(units(10.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .bg(p.accent_deep.opacity(0.1))
            }))
            .child(
                row_text(row.meta.clone(), p.muted)
                    .flex_none()
                    .max_w(relative(0.6)),
            )
            .when(row.item.is_some(), |frame| {
                frame.child(self.unstash_button(&row.id, cx))
            })
    }

    fn unstash_button(&self, id: &str, cx: &Context<Self>) -> Button {
        let entry_id = id.to_owned();
        icon_button(
            SharedString::from(format!("stash-remove-{id}")),
            "×",
            tr("gear.remove_from_stash"),
            cx,
        )
        .on_click(cx.listener(move |this, _, window, cx| {
            this.session.update(cx, |session, cx| {
                session.edit(|draft| draft.stash.retain(|entry| entry.id != entry_id));
                cx.notify();
            });
            this.prepare_item_picker(window, cx);
            cx.notify();
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hsplanner_build::{BuildSnapshot, session::WorkspaceState};

    fn catalog_row(id: &str, search: &str, value: Option<f64>) -> ItemRow {
        ItemRow {
            id: id.into(),
            base_id: id.into(),
            name: id.into(),
            rarity: "common".into(),
            meta: String::new(),
            search: search.into(),
            sort_values: value
                .map(|v| HashMap::from([("strength".into(), v)]))
                .unwrap_or_default(),
            item: None,
        }
    }

    #[::core::prelude::v1::test]
    #[ignore = "manual picker model benchmark; excludes GPUI layout and GPU work"]
    fn benchmark_picker_redraw_model() {
        use std::{hint::black_box, time::Instant};
        let snapshot = BuildSnapshot::default();
        let mut rows: Vec<_> = item_bases(&snapshot, "weapon", false)
            .into_iter()
            .map(|base| ItemRow::new(&base.id, base, None))
            .collect();
        describe(&mut rows);
        let indices = item_indices(&rows, "", "default", None);
        assert_eq!(indices, (0..rows.len()).collect::<Vec<_>>());
        let frames = 1000;
        let start = Instant::now();
        for _ in 0..frames {
            // Previous visible_item_rows: clone every matched record each redraw.
            let query = black_box("");
            let visible: Vec<_> = rows
                .iter()
                .filter(|row| query.is_empty() || row.search.contains(query))
                .cloned()
                .collect();
            black_box(visible);
        }
        let eager = start.elapsed();
        let start = Instant::now();
        for _ in 0..frames {
            // Current redraw consumes the retained index model; events rebuild it.
            black_box(&indices);
        }
        let cached = start.elapsed();
        eprintln!(
            "{} weapon rows, {frames} redraws: old model {eager:?}, retained model {cached:?}; excludes row rendering",
            rows.len()
        );
    }

    #[::core::prelude::v1::test]
    fn an_item_row_says_only_what_tells_the_items_apart() {
        let meta = |id: &str, with_type| item_meta(data::get_item(id).unwrap(), None, with_type);
        assert_eq!(
            meta("sword_unholy_stormflix_cooking_cleaver", true),
            "Sword · Grade SS · Dmg 68–76 · 4 sockets"
        );
        // Every potion is a potion without sockets; the skill it grants is the difference.
        assert_eq!(
            meta("potion_satanic_blood_of_spartan", false),
            "Spartan Defense · Grade S · Def 37"
        );
        assert_eq!(meta("potion_unholy_amun_ras_demise", false), "Grade SS");
    }

    #[::core::prelude::v1::test]
    fn a_stashed_item_says_its_own_stars_and_sockets() {
        let base = data::get_item("base_flask_acid_flask").unwrap();
        let item = |stars, socket_count| EquippedItem {
            stars,
            socket_count,
            ..gear::make_item(&base.id).unwrap()
        };
        let meta = |item: &EquippedItem| item_meta(base, Some(item), false);
        assert!(meta(&item(Some(3), 2)).ends_with(" · 3 of 5 stars · 2 sockets"));
        assert!(!meta(&item(None, 0)).contains("sockets"));

        let mut armor = gear::make_item("armors_normal_steel_armor").unwrap();
        armor.stars = Some(5);
        let base = data::get_item(&armor.base_id).unwrap();
        assert!(item_meta(base, Some(&armor), false).contains("Def 29–64"));
        let row = ItemRow::new("stashed", base, Some(&armor));
        assert_eq!(row.sort_values["defense"], 64.);
    }

    #[::core::prelude::v1::test]
    fn items_are_listed_with_the_defense_and_block_they_give() {
        let mut shield = gear::make_item("shields_normal_kite_shield").unwrap();
        gear::add_affix(
            &mut shield,
            "5_10_increased_chance_of_blocking_t5_shieldwall",
        )
        .unwrap();
        for (id, item, said, key, value) in [
            // 115-155% and 50% per level of its own.
            (
                "helmet_satanic_helm_of_dominator",
                None,
                "Def 69–116",
                "defense",
                116.,
            ),
            (
                "shields_normal_kite_shield",
                Some(&shield),
                "Block 83%",
                "block_chance",
                83.,
            ),
            // 40% and 30-50% more of it.
            (
                "shield_satanic_bob_s_piece_of_plywood",
                None,
                "",
                "block_chance",
                60.,
            ),
        ] {
            let base = data::get_item(id).unwrap();
            let meta = item_meta(base, item, false);
            assert!(meta.contains(said), "{id}: {meta}");
            let row = ItemRow::new("row", base, item);
            assert_eq!(row.sort_values[key], value, "{id}");
        }
    }

    #[::core::prelude::v1::test]
    fn item_results_keep_catalog_order_for_ties_and_search_effects() {
        let rows = vec![
            catalog_row("a", "sword fire damage", Some(10.)),
            catalog_row("b", "axe ignore fire resistance", Some(20.)),
            catalog_row("c", "wand fire damage", Some(20.)),
            catalog_row("d", "bow cold", None),
        ];
        assert_eq!(item_indices(&rows, "fire", "default", None), vec![0, 1, 2]);
        assert_eq!(item_indices(&rows, "", "strength", None), vec![1, 2, 0, 3]);
        assert_eq!(
            item_indices(&rows, "ignore fire", "strength", None),
            vec![1]
        );
        assert!(item_indices(&rows, "missing", "default", None).is_empty());
    }

    #[::core::prelude::v1::test]
    fn item_results_reorder_when_dps_arrives_and_preserve_duplicate_stash_bases() {
        let mut rows = vec![
            catalog_row("a", "sword", None),
            catalog_row("b", "axe", None),
            catalog_row("stash-copy", "sword", None),
        ];
        rows[2].base_id = "a".into();
        assert_eq!(item_indices(&rows, "", "dps", None), vec![0, 1, 2]);
        let dps = HashMap::from([("a".into(), 10.), ("b".into(), 25.)]);
        assert_eq!(item_indices(&rows, "", "dps", Some(&dps)), vec![1, 0, 2]);
        assert_eq!(item_indices(&rows, "sword", "dps", Some(&dps)), vec![0, 2]);
    }

    #[::core::prelude::v1::test]
    fn initial_and_changed_slots_use_only_their_eligible_items() {
        let mut snapshot = BuildSnapshot::default();
        let weapons = item_bases(&snapshot, "weapon", false);
        let armors = item_bases(&snapshot, "armor", false);
        assert!(!weapons.is_empty() && !armors.is_empty());
        assert!(weapons.iter().all(|base| base.slot == "weapon"));
        assert!(armors.iter().all(|base| base.slot == "armor"));
        let two_handed = weapons
            .iter()
            .find(|base| base.two_handed == Some(true))
            .unwrap();
        snapshot
            .merc_inventory
            .insert("weapon".into(), gear::make_item(&two_handed.id).unwrap());
        assert!(item_bases(&snapshot, "offhand", true).is_empty());
        let belts = item_bases(&snapshot, "belt", true);
        assert!(!belts.is_empty() && belts.iter().all(|base| base.slot == "belt"));
    }

    #[::core::prelude::v1::test]
    fn ranking_rejects_changed_slot_loadout_document_and_superseded_requests() {
        let mut session = Session::new(WorkspaceState::default());
        session.new_build("Gear ranking").unwrap();
        let original_gear = session
            .draft()
            .loadouts
            .active_id(LoadoutKind::Gear)
            .to_owned();
        let context = PickerContext {
            document: DocumentKey::from_session(&session),
            slot: "weapon".into(),
            mercenary: false,
            picker: Picker::Items,
        };
        let request = RankingRequest {
            context: context.clone(),
            revision: 4,
        };
        assert!(request.is_current(Some(&context), 4));
        assert!(!request.is_current(Some(&context), 5));
        assert!(!request.is_current(None, 4));
        let mut changed = context.clone();
        changed.slot = "armor".into();
        assert!(!request.is_current(Some(&changed), 4));
        changed = context.clone();
        changed.picker = Picker::Stash;
        assert!(!request.is_current(Some(&changed), 4));
        session
            .add_loadout(LoadoutKind::Gear, "Other gear")
            .unwrap();
        changed = context.clone();
        changed.document = DocumentKey::from_session(&session);
        assert!(!request.is_current(Some(&changed), 4));
        session
            .switch_loadout(LoadoutKind::Gear, &original_gear)
            .unwrap();
        changed.document = DocumentKey::from_session(&session);
        assert!(!request.is_current(Some(&changed), 4));
    }
}
