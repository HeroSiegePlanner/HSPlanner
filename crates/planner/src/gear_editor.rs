//! Equipped-item editor presentation; draft and calculation operations remain in GearView.
use super::*;
use crate::gear_sections::{
    Section, Tone, chip, empty_note, eyebrow, ghost_button, header_action, hint, icon_button,
    mono_summary, row_index, section_card, section_rows, units,
};
use crate::item_tooltip;
use crate::skill_details::stat_name;
use gpui_kit::base::TestSupportExt;
use gpui_kit::component::{
    Icon, IconName,
    button::{ButtonCustomVariant, ButtonVariants},
};
use hsplanner_engine::calc::affix::{apply_stars_to_ranged_value, rolled_affix_value_with_stars};
use hsplanner_engine::calc::affix_skills::{as_rolled, chance_range, rolled_chance, rolls_a_skill};
use hsplanner_engine::calc::rank::{
    RANDOM_SKILL_NAME, item_skill_bonus_override, item_skill_rank_range,
};
use hsplanner_engine::calc::stats::is_rainbow_socket;
use hsplanner_engine::calc::types::{Affix, EquippedAffix, ItemBase, ItemSet};
use hsplanner_ui::components::modal_footer;
use hsplanner_ui::controls::{ButtonSize, ButtonTone, command_button, commit_button, modal_button};
use hsplanner_ui::scroll::PageScroll;
use hsplanner_ui::tooltip::CursorTooltipExt;
use hsplanner_ui::tooltip_text::TooltipText;

const KEY: &str = "relic-tier";

const MAX_STARS: u32 = 5;
const COMPARISON_WIDTH: f32 = 37.5;
/// Below this window width, in rems, the comparison goes under the sections.
const STACKED_BELOW: f32 = 72.;

fn is_stacked(window: &Window) -> bool {
    window.viewport_size().width < window.rem_size() * STACKED_BELOW
}

/// The affix's text without its first number, and its name where the text does not say it.
fn affix_label(affix: &Affix, worn: &EquippedAffix, value: f64) -> String {
    let rolled = as_rolled(affix, worn, RANDOM_SKILL_NAME);
    let level = chance_range(affix);
    let level = level.and_then(|_| item_tooltip::describe_affix_value(&rolled, value));
    let text = level.as_deref().unwrap_or(&rolled.description);
    let label = item_tooltip::description_without_value(text);
    if label.to_lowercase().contains(&affix.name.to_lowercase()) {
        return label;
    }
    format!("{label} ({})", affix.name)
}

/// One rolled stat: its value and label over a slider as wide as the row.
#[derive(Default)]
struct RollRow {
    index: Option<usize>,
    value: String,
    label: String,
    tier: Option<u32>,
    range: Option<String>,
    is_set: bool,
    /// The slider's key and what a screen reader calls it.
    slider: Option<(String, String)>,
    /// Picks the skill the roll landed on.
    pick: Option<Button>,
    remove: Option<Button>,
}

impl GearView {
    fn card(&self, section: Section, cx: &Context<Self>) -> Stateful<Div> {
        let (key, default_open) = (section.id, section.default_open);
        let open = self.section_open(key, default_open);
        section_card(
            section,
            open,
            cx.listener(move |this, _, _, cx| this.toggle_section(key, default_open, cx)),
            cx,
        )
    }

    fn sections_action(
        &self,
        id: &'static str,
        label: &str,
        expanded: bool,
        cx: &Context<Self>,
    ) -> Button {
        command_button(
            id,
            label.to_owned(),
            ButtonTone::Ghost,
            ButtonSize::Small,
            cx,
        )
        .on_click(cx.listener(move |this, _, _, cx| this.set_sections_mode(expanded, cx)))
    }

    pub(super) fn inspector(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
        let p = cx.global::<TooltipTheme>();
        let (faint, muted) = (p.faint, p.muted);
        let mut content = div()
            .flex()
            .flex_col()
            .gap_4()
            .px_6()
            .py_5()
            .text_size(units(12.));
        let Some(item) = self.candidate.clone() else {
            return content.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap_5()
                    .p_8()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap_1p5()
                            .child(
                                div()
                                    .text_size(units(14.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(tr("gear.no_item_selected")),
                            )
                            .child(div().text_color(muted).child(tr("gear.slot_will_empty"))),
                    )
                    .child(
                        header_action("choose-empty-item", tr("gear.choose_item"), cx).on_click(
                            cx.listener(|this, _, window, cx| {
                                this.choose_picker(Picker::Items, window, cx)
                            }),
                        ),
                    ),
            );
        };
        let Some(base) = data::get_item(&item.base_id) else {
            return content.child(tr("gear.unknown_base"));
        };
        content = content.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .gap_3()
                .child(eyebrow("configure", tr("gear.configure"), cx))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(self.sections_action("expand-all", tr("gear.expand_all"), true, cx))
                        .child(div().text_color(faint.opacity(0.5)).child("|"))
                        .child(self.sections_action(
                            "collapse-all",
                            tr("gear.collapse_all"),
                            false,
                            cx,
                        )),
                ),
        );
        if let Some(set) = base.set_id.as_deref().and_then(data::get_set)
            && !set.bonuses.is_empty()
        {
            content = content.child(self.set_section(set, &item, cx));
        }
        if gear::max_sockets(&item) > 0 || !item.socketed.is_empty() {
            content = content.child(self.sockets_section(&item, base, cx));
        }
        if gear::is_relic(base) {
            content = content.child(self.relic_tier_section(&item, window, cx));
        } else {
            content = content.children(self.rolls_section(&item, base, window, cx));
        }
        content = content.children(self.runeword_section(&item, base, cx));
        if data::can_star_forge(&self.slot, &base.rarity) {
            content = content.child(self.stars_section(&item, cx));
        }
        for (key, label, picker, picked) in [
            (
                "random_skill_element",
                tr("gear.random_skill_element"),
                Picker::RandomElement,
                item.random_skill_element.clone(),
            ),
            (
                "random_skill",
                tr("gear.random_skill"),
                Picker::RandomSkill,
                item.random_skill_id
                    .as_deref()
                    .and_then(data::skill_name_by_id)
                    .map(str::to_owned),
            ),
            (
                "grant_subskills",
                tr("gear.subskill_bonus"),
                Picker::Subskill,
                item.subskill_boost_skill_id
                    .as_deref()
                    .and_then(data::skill_name_by_id)
                    .map(str::to_owned),
            ),
            (
                "all_skills_class",
                tr("gear.class_bonus"),
                Picker::Class,
                item.all_skills_class_id
                    .as_deref()
                    .and_then(data::get_class)
                    .map(|class| class.name.clone()),
            ),
        ] {
            let present = (key == "random_skill" && base.random_skill_pool.is_some())
                || base
                    .implicit
                    .as_ref()
                    .is_some_and(|stats| stats.contains_key(key))
                || item.implicit_overrides.contains_key(key)
                || (matches!(key, "all_skills_class" | "random_skill_element")
                    && item.affixes.iter().any(|affix| {
                        data::get_affix(&affix.affix_id)
                            .is_some_and(|affix| affix.stat_key.as_deref() == Some(key))
                    }));
            if present {
                content = content.child(self.choice_section(
                    key,
                    label,
                    picker,
                    picked,
                    tr("gear.not_rolled"),
                    cx,
                ));
            }
        }
        if hsplanner_build::gear::accepts_affixes(base) || !item.affixes.is_empty() {
            content = content.child(self.affixes_section(&item, base, window, cx));
        }
        if data::accepts_crystal(&self.slot, &base.rarity) {
            content = content.child(self.forged_section(&item, window, cx));
        }
        if self.slot == "armor" {
            content = content.child(self.augment_section(&item, cx));
        }
        content
    }

    fn roll_row(&self, row: RollRow, window: &Window, cx: &Context<Self>) -> Div {
        let p = cx.global::<TooltipTheme>();
        let indent = row.index.is_some();
        div()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .children(row.index.map(|index| row_index(index, cx)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .items_baseline()
                            .gap_1p5()
                            .children((!row.value.is_empty()).then(|| {
                                div()
                                    .flex_none()
                                    .font_family(theme::MONO_FONT_FAMILY)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(p.accent_hot)
                                    .child(row.value)
                            }))
                            .child(
                                // The picked skill comes last, so its text wraps.
                                div()
                                    .min_w_0()
                                    .when(row.pick.is_none(), |label| label.truncate())
                                    .text_color(p.text.opacity(0.85))
                                    .child(row.label),
                            )
                            .children(row.tier.map(|tier| {
                                chip(
                                    trf("item.tier_short", &[("tier", tier.to_string())]),
                                    p.accent_hot.opacity(0.75),
                                    p.accent_deep.opacity(0.4),
                                )
                                .flex_none()
                            })),
                    )
                    .children(row.pick)
                    .children(row.range.map(|range| {
                        div()
                            .flex_none()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_size(units(10.))
                            .text_color(p.faint)
                            .child(range)
                    }))
                    .children(row.remove),
            )
            .children(row.slider.map(|(key, label)| {
                div()
                    .mt_1()
                    .when(indent, |view| view.pl(units(18.)))
                    .when(!row.is_set, |view| view.opacity(0.45))
                    .flex()
                    .child(self.roll_control(&key, &label, window, cx))
            }))
    }

    /// The bases worn once `item` is applied to its slot.
    fn worn_with(&self, item: Option<&EquippedItem>, cx: &App) -> Vec<String> {
        let snapshot = self.session.read(cx).snapshot();
        let inventory = if self.mercenary {
            &snapshot.merc_inventory
        } else {
            &snapshot.inventory
        };
        inventory
            .iter()
            .filter(|(slot, _)| **slot != self.slot)
            .map(|(_, equipped)| equipped)
            .chain(item)
            .map(|equipped| equipped.base_id.clone())
            .collect()
    }

    fn set_section(&self, set: &ItemSet, item: &EquippedItem, cx: &Context<Self>) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let equipped_ids = self.worn_with(Some(item), cx);
        let count = equipped_ids
            .iter()
            .filter(|id| data::get_item(id).is_some_and(|b| b.set_id.as_deref() == Some(&set.id)))
            .count();
        let mut body = section_rows().gap_1p5();
        for bonus in &set.bonuses {
            let active = count >= bonus.pieces as usize;
            body = body.child(
                div()
                    .text_size(units(11.))
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap_2()
                            .child(
                                div()
                                    .font_family(theme::MONO_FONT_FAMILY)
                                    .text_size(units(9.))
                                    .text_color(if active { p.positive } else { p.faint })
                                    .child(TooltipText::new(
                                        SharedString::from(format!("set-bonus-{}", bonus.pieces)),
                                        trf(
                                            "gear.set_bonus_count",
                                            &[("arg0", (bonus.pieces).to_string())],
                                        ),
                                        0.14,
                                    )),
                            )
                            .when(active, |v| {
                                v.child(
                                    div()
                                        .font_family(theme::MONO_FONT_FAMILY)
                                        .text_size(units(10.))
                                        .text_color(p.positive)
                                        .child("✓"),
                                )
                            }),
                    )
                    .children(bonus.descriptions.iter().flatten().map(|line| {
                        div()
                            .ml_3()
                            .text_size(units(10.5))
                            .line_height(relative(1.35))
                            .text_color(if active {
                                p.positive.opacity(0.9)
                            } else {
                                p.muted.opacity(0.55)
                            })
                            .child(line.clone())
                    })),
            );
        }
        body = body.child(
            div()
                .mt_1()
                .pt_2()
                .border_t_1()
                .border_color(p.text.opacity(0.05))
                .child(eyebrow("set-items", tr("gear.set_items"), cx))
                .child(div().ml_3().mt_1().flex().flex_col().gap_0p5().children(
                    set.items.iter().map(|piece| {
                        let worn = equipped_ids.contains(&piece.item_id);
                        div()
                            .text_size(units(10.5))
                            .line_height(relative(1.35))
                            .text_color(if worn {
                                p.positive
                            } else {
                                p.muted.opacity(0.6)
                            })
                            .child(format!(
                                "{} {} ({})",
                                if worn { "✓" } else { "·" },
                                piece.name,
                                piece.slot
                            ))
                    }),
                )),
        );
        self.card(
            Section::new("set-summary", &set.name, Tone::Set)
                .default_open(count >= 2)
                .right(
                    mono_summary(
                        trf(
                            "gear.set_pieces",
                            &[
                                ("count", (count).to_string()),
                                ("arg0", (set.items.len()).to_string()),
                            ],
                        ),
                        p.positive.opacity(0.8),
                    )
                    .into_any_element(),
                )
                .body(body),
            cx,
        )
    }

    fn sockets_section(
        &self,
        item: &EquippedItem,
        base: &ItemBase,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let max = gear::max_sockets(item);
        let names: Vec<String> = item
            .socketed
            .iter()
            .flatten()
            .map(|id| socketable_name(id))
            .collect();
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        let summary = match (names.len(), unique.len()) {
            (0, _) => None,
            (n, 1) => Some(format!("{} ×{n}", unique[0])),
            (n, _) => Some(trf("gear.socketed_count", &[("n", (n).to_string())])),
        };
        let right = div()
            .flex()
            .items_center()
            .gap_2()
            .children(summary.map(|text| mono_summary(text, p.faint)))
            .child(
                icon_button("sockets-minus", "−", tr("gear.socket_remove"), cx)
                    .disabled(item.socket_count == 0)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.edit(cx, |item| {
                            gear::set_socket_count(item, item.socket_count.saturating_sub(1))
                        })
                    })),
            )
            .child(
                div()
                    .flex_none()
                    .min_w(units(30.))
                    .text_center()
                    .font_family(theme::MONO_FONT_FAMILY)
                    .text_size(units(11.))
                    .text_color(p.accent_hot)
                    .child(format!("{}/{max}", item.socket_count)),
            )
            .child(
                icon_button("sockets-plus", "+", tr("gear.socket_add"), cx)
                    .disabled(item.socket_count >= max)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.edit(cx, |item| {
                            gear::set_socket_count(item, item.socket_count + 1)
                        })
                    })),
            );
        let body = if item.socket_count == 0 {
            empty_note(tr("gear.no_sockets"), cx)
        } else {
            let mut rows = section_rows().gap_2();
            for index in 0..item.socket_count as usize {
                rows = rows.child(self.socket_row(item, base, index, cx));
            }
            if let Some(count) = base.sockets.filter(|count| *count != item.socket_count) {
                rows = rows.child(hint(
                    trf("gear.base_socket_count", &[("count", (count).to_string())]),
                    cx,
                ));
            }
            rows
        };
        self.card(
            Section::new("sockets", tr("gear.sockets"), Tone::Default)
                .default_open(true)
                .right(right)
                .body(body),
            cx,
        )
    }

    fn socket_row(
        &self,
        item: &EquippedItem,
        base: &ItemBase,
        index: usize,
        cx: &Context<Self>,
    ) -> Div {
        let p = cx.global::<TooltipTheme>();
        let socketed = item.socketed.get(index).and_then(|id| id.clone());
        let built_in = base
            .rainbow_sockets
            .as_ref()
            .is_some_and(|slots| slots.contains(&(index as u32 + 1)));
        let rainbow = is_rainbow_socket(item, base, index);
        let (name, tier) = match socketed.as_deref() {
            Some(id) => (Some(socketable_name(id)), socketable_tier(id)),
            None => (None, None),
        };
        let icon = name
            .as_deref()
            .and_then(super::presentation::socketable_icon);
        let (kind, color) = if rainbow {
            (tr("gear.socket_rainbow"), p.angelic)
        } else {
            (tr("gear.socket_normal"), p.muted)
        };
        let toggle = if built_in {
            div()
                .flex_none()
                .min_w(units(72.))
                .text_center()
                .text_color(color)
                .child(kind)
                .into_any_element()
        } else {
            ghost_button(SharedString::from(format!("socket-type-{index}")), kind, cx)
                .flex_none()
                .min_w(units(72.))
                .text_color(color)
                .cursor_tooltip(if rainbow {
                    tr("gear.rainbow_socket_hint")
                } else {
                    tr("gear.normal_socket_hint")
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit(cx, |item| {
                        item.socket_types
                            .resize(item.socket_count as usize, SocketType::Normal);
                        item.socket_types[index] = if rainbow {
                            SocketType::Normal
                        } else {
                            SocketType::Rainbow
                        };
                    })
                }))
                .into_any_element()
        };
        let content = name.as_deref().unwrap_or(tr("gear.empty_socket"));
        let trigger_label = trf(
            "gear.socket_named",
            &[("n", (index + 1).to_string()), ("name", content.to_owned())],
        );
        let placeholder = div()
            .size(units(12.))
            .flex_shrink_0()
            .rounded_sm()
            .border_1()
            .border_dashed()
            .border_color(p.accent_deep.opacity(0.4));
        let trigger = Button::new(SharedString::from(format!("socket-pick-{index}")))
            .when(self.picker == Picker::Socket(index), |button| {
                button.track_focus(&self.socket_focus)
            })
            .custom(
                ButtonCustomVariant::new(cx)
                    .color(p.panel_secondary.opacity(0.4))
                    .foreground(p.text)
                    .hover(p.panel_secondary),
            )
            .accessibility_label(trigger_label)
            .flex_1()
            .min_w_0()
            .h_auto()
            .px_2()
            .py_1()
            .rounded_sm()
            .border_1()
            .border_color(p.accent_deep.opacity(0.25))
            .child(
                div()
                    .w_full()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .min_w_0()
                            .flex()
                            .items_center()
                            .gap_1p5()
                            .map(|v| match icon {
                                Some(icon) => v.child(
                                    img(icon)
                                        .size(units(16.))
                                        .flex_shrink_0()
                                        .object_fit(ObjectFit::Contain),
                                ),
                                None => v.child(placeholder),
                            })
                            .child(
                                div()
                                    .truncate()
                                    .text_size(units(12.))
                                    .when(name.is_none(), |v| v.italic().text_color(p.faint))
                                    .child(content.to_owned()),
                            )
                            .children(tier.map(|tier| {
                                chip(
                                    trf("item.tier_short", &[("tier", (tier).to_string())]),
                                    p.accent_hot.opacity(0.75),
                                    p.accent_deep.opacity(0.4),
                                )
                            })),
                    )
                    .child(
                        Icon::new(IconName::ChevronDown)
                            .flex_none()
                            .size(units(12.))
                            .text_color(p.faint),
                    ),
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.choose_picker(Picker::Socket(index), window, cx)
            }));
        div()
            .flex()
            .items_center()
            .gap_1p5()
            .child(row_index(index, cx))
            .child(toggle)
            .child(trigger)
            .child(
                icon_button(
                    SharedString::from(format!("socket-clear-{index}")),
                    "×",
                    tr("gear.clear_socket"),
                    cx,
                )
                .when(socketed.is_none(), |button| button.invisible())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.edit(cx, |item| {
                        let _ = gear::set_socket(item, index, None);
                    })
                })),
            )
    }

    fn rolls_section(
        &mut self,
        item: &EquippedItem,
        base: &ItemBase,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let entries = roll_entries(item, base);
        if entries.is_empty() {
            return None;
        }
        let p = cx.global::<TooltipTheme>();
        let (accent_hot, faint) = (p.accent_hot, p.faint);
        let mut rows = section_rows();
        for entry in &entries {
            let key = entry.key.clone();
            let (lo, hi) = entry.bounds;
            self.roll_slider(
                key.clone(),
                (lo, hi),
                entry.pinned.unwrap_or(hi).clamp(lo, hi),
                RollTarget {
                    stat: entry.stat.clone(),
                    skill: entry.is_skill,
                    runeword: entry.is_runeword,
                    ..Default::default()
                },
                cx,
            );
            let range = item_tooltip::format_ranged((lo, hi), &entry.format_key);
            let pinned = entry
                .pinned
                .map(|value| item_tooltip::format_ranged((value, value), &entry.format_key));
            let is_set = pinned.is_some();
            let reset = entry.clone();
            let remove = icon_button(
                SharedString::from(format!("reset-{key}")),
                "×",
                tr("gear.reset_full_range"),
                cx,
            )
            .when(!is_set, |button| button.invisible())
            .on_click(cx.listener(move |this, _, window, cx| this.unpin_roll(&reset, window, cx)));
            rows = rows.child(self.roll_row(
                RollRow {
                    index: None,
                    range: is_set.then(|| range.clone()),
                    value: pinned.unwrap_or(range),
                    label: entry.label.clone(),
                    tier: None,
                    is_set,
                    slider: Some((key, entry.label.clone())),
                    remove: Some(remove),
                    ..Default::default()
                },
                window,
                cx,
            ));
        }
        rows = rows.child(hint(tr("gear.roll_hint"), cx));
        let total = entries.len();
        let pinned_count = entries.iter().filter(|e| e.pinned.is_some()).count();
        let right =
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(mono_summary(
                    if pinned_count > 0 {
                        trf(
                            "gear.pinned_count",
                            &[
                                ("pinned_count", (pinned_count).to_string()),
                                ("total", (total).to_string()),
                            ],
                        )
                    } else {
                        trf("gear.rollable_count", &[("total", (total).to_string())])
                    },
                    if pinned_count > 0 {
                        accent_hot.opacity(0.8)
                    } else {
                        faint
                    },
                ))
                .when(pinned_count > 0, |v| {
                    v.child(header_action("rolls-reset", tr("gear.reset"), cx).on_click(
                        cx.listener(move |this, _, window, cx| {
                            for entry in entries.iter().filter(|e| e.pinned.is_some()) {
                                this.unpin_roll(entry, window, cx);
                            }
                        }),
                    ))
                });
        Some(
            self.card(
                Section::new("stat-rolls", tr("gear.stat_rolls"), Tone::Default)
                    .default_open(true)
                    .right(right)
                    .body(rows),
                cx,
            ),
        )
    }

    fn relic_tier_section(
        &mut self,
        item: &EquippedItem,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let (accent_hot, faint) = (p.accent_hot, p.faint);
        let tier = gear::relic_tier(item);
        self.roll_slider(
            KEY.to_owned(),
            (1., f64::from(gear::RELIC_MAX_TIER)),
            f64::from(tier),
            RollTarget {
                relic_tier: true,
                ..Default::default()
            },
            cx,
        );
        let body = section_rows()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(self.roll_control(KEY, tr("gear.relic_tier"), window, cx))
                    .child(
                        div()
                            .flex_none()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_size(units(10.))
                            .text_color(faint)
                            .child(format!("1–{}", gear::RELIC_MAX_TIER)),
                    ),
            )
            .child(hint(tr("gear.relic_tier_hint"), cx));
        self.card(
            Section::new("relic-tier", tr("gear.relic_tier"), Tone::Default)
                .default_open(true)
                .right(mono_summary(
                    trf("item.tier_short", &[("tier", (tier).to_string())]),
                    accent_hot,
                ))
                .body(body),
            cx,
        )
    }

    fn unpin_roll(&mut self, entry: &RollEntry, window: &mut Window, cx: &mut Context<Self>) {
        let reset = entry.clone();
        self.edit(cx, move |item| {
            reset.clear_pin(item);
        });
        self.set_slider(&entry.key, entry.bounds.1, window, cx);
    }

    fn runeword_section(
        &self,
        item: &EquippedItem,
        base: &ItemBase,
        cx: &Context<Self>,
    ) -> Option<Stateful<Div>> {
        let count = compatible_runeword_count(base, gear::max_sockets(item));
        if count == 0 {
            return None;
        }
        let active = item_tooltip::runeword_for(base, Some(item)).map(|r| r.name.clone());
        let compatible = trf("gear.compatible_count", &[("count", count.to_string())]);
        Some(self.choice_section(
            "pick-runeword",
            tr("gear.runeword_presets"),
            Picker::Runeword,
            active,
            &compatible,
            cx,
        ))
    }

    /// A header with the current choice and the button that opens its list.
    fn choice_section(
        &self,
        id: &'static str,
        label: &str,
        picker: Picker,
        choice: Option<String>,
        empty: &str,
        cx: &Context<Self>,
    ) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let action = if choice.is_some() {
            tr("gear.change")
        } else {
            tr("gear.pick")
        };
        let summary = match choice {
            Some(choice) => mono_summary(choice, p.accent_hot),
            None => mono_summary(empty, p.faint),
        };
        self.card(
            Section::new(id, label, Tone::Default).right(
                div()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(summary)
                    .child(
                        header_action(id, action, cx)
                            .accessibility_label(format!("{label}: {action}"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.choose_picker(picker, window, cx)
                            })),
                    ),
            ),
            cx,
        )
    }

    fn stars_section(&self, item: &EquippedItem, cx: &Context<Self>) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let stars = item.stars.unwrap_or(0);
        let mut right = div().flex().flex_none().items_center().gap_1p5();
        for target in 1..=MAX_STARS {
            let filled = target <= stars;
            let count = trf("gear.star_count", &[("n", target.to_string())]);
            right = right.child(
                Button::new(SharedString::from(format!("star-{target}")))
                    .ghost()
                    .h_auto()
                    .p_0()
                    .text_size(units(18.))
                    .line_height(relative(1.))
                    .text_color(if filled {
                        p.accent_hot
                    } else {
                        p.muted.opacity(0.3)
                    })
                    .label("★")
                    .accessibility_label(count.clone())
                    .cursor_tooltip(count)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.edit(cx, |item| {
                            let current = item.stars.unwrap_or(0);
                            item.stars = Some(if current == target {
                                target - 1
                            } else {
                                target
                            });
                        })
                    })),
            );
        }
        let clear = icon_button("stars-clear", "×", tr("gear.stars_clear"), cx)
            .when(stars == 0, |button| button.invisible())
            .on_click(cx.listener(|this, _, _, cx| this.edit(cx, |item| item.stars = Some(0))));
        self.card(
            Section::new("stars", tr("gear.stars"), Tone::Default)
                .right(right.child(clear))
                .body(section_rows().child(hint(tr("gear.stars_hint"), cx))),
            cx,
        )
    }

    fn affixes_section(
        &mut self,
        item: &EquippedItem,
        base: &ItemBase,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let accent_hot = cx.global::<TooltipTheme>().accent_hot;
        let stars = data::effective_stars(&base.slot, base, item);
        let at_cap = base
            .max_affixes
            .is_some_and(|max| item.affixes.len() as u32 >= max);
        let right = div()
            .flex()
            .items_center()
            .gap_2()
            .child(mono_summary(
                match base.max_affixes {
                    Some(max) => format!("{} / {max}", item.affixes.len()),
                    None => item.affixes.len().to_string(),
                },
                accent_hot.opacity(0.8),
            ))
            .child(
                header_action("affix-add", tr("gear.add"), cx)
                    .disabled(at_cap)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.choose_picker(Picker::Affix, window, cx)
                    })),
            );
        let body = if item.affixes.is_empty() {
            empty_note(tr("gear.no_affixes"), cx)
        } else {
            let mut rows = section_rows();
            for (index, worn) in item.affixes.iter().enumerate() {
                if let Some(affix) = data::get_affix(&worn.affix_id) {
                    rows = rows.children(self.affix_rows(index, worn, affix, stars, window, cx));
                }
            }
            rows
        };
        self.card(
            Section::new(
                "affixes",
                if is_unholy_slot(base) {
                    tr("gear.unholy_affixes")
                } else {
                    tr("gear.affixes")
                },
                Tone::Default,
            )
            .default_open(true)
            .right(right)
            .body(body),
            cx,
        )
    }

    /// The rows of one affix. One that casts a skill has its chance above its level.
    fn affix_rows(
        &mut self,
        index: usize,
        worn: &EquippedAffix,
        affix: &Affix,
        stars: Option<f64>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Vec<Div> {
        let value = worn
            .custom_value
            .unwrap_or_else(|| rolled_affix_value_with_stars(affix, worn.roll, stars));
        let key = format!("affix-roll-{index}");
        let bounds = gear::affix_roll_bounds(&affix.id, stars).filter(|(lo, hi)| lo < hi);
        if let Some(bounds) = bounds {
            let target = RollTarget {
                affix: Some(index),
                ..Default::default()
            };
            let value = value.abs().clamp(bounds.0, bounds.1);
            self.roll_slider(key.clone(), bounds, value, target, cx);
        }
        let range = bounds.map(|bounds| item_tooltip::span(bounds, ""));
        let label = affix_label(affix, worn, value);
        let row = RollRow {
            index: Some(index),
            tier: Some(affix.tier),
            is_set: true,
            pick: rolls_a_skill(affix).then(|| self.pick_affix_skill(index, worn, &label, cx)),
            remove: Some(self.remove_affix(index, cx)),
            label: label.clone(),
            ..Default::default()
        };
        let cast = rolled_chance(affix, worn).zip(chance_range(affix));
        let Some((chance, chances)) = cast else {
            let name = trf("gear.named_roll", &[("arg0", affix.name.clone())]);
            let row = RollRow {
                value: item_tooltip::format_affix_value(affix, value),
                range,
                slider: bounds.map(|_| (key, name)),
                ..row
            };
            return vec![self.roll_row(row, window, cx)];
        };
        let chance_key = format!("affix-chance-{index}");
        let target = RollTarget {
            affix: Some(index),
            chance: true,
            ..Default::default()
        };
        self.roll_slider(chance_key.clone(), chances, chance, target, cx);
        let chance = RollRow {
            value: format!("{chance}%"),
            range: Some(item_tooltip::span(chances, "%")),
            slider: Some((chance_key, label)),
            ..row
        };
        let level_label = stat_name(affix.stat_key.as_deref().unwrap_or_default());
        let level = RollRow {
            value: value.to_string(),
            label: level_label.clone(),
            range,
            is_set: true,
            slider: bounds.map(|_| (key, level_label)),
            ..Default::default()
        };
        let level = self.roll_row(level, window, cx).pl(units(18.));
        vec![self.roll_row(chance, window, cx), level]
    }

    fn pick_affix_skill(
        &self,
        index: usize,
        worn: &EquippedAffix,
        label: &str,
        cx: &Context<Self>,
    ) -> Button {
        let picker = Picker::AffixSkill(index);
        let action = match worn.skill_id {
            Some(_) => tr("gear.change"),
            None => tr("gear.pick"),
        };
        let id = SharedString::from(format!("affix-skill-{index}"));
        header_action(id, action, cx)
            .when(self.picker == picker, |button| {
                button.track_focus(&self.socket_focus)
            })
            .accessibility_label(format!("{label}: {action}"))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.choose_picker(picker, window, cx);
            }))
    }

    fn remove_affix(&self, index: usize, cx: &Context<Self>) -> Button {
        let id = SharedString::from(format!("affix-remove-{index}"));
        icon_button(id, "×", tr("gear.remove_affix"), cx).on_click(cx.listener(
            move |this, _, _, cx| {
                this.edit(cx, |item| {
                    item.affixes.remove(index);
                });
                this.sliders.retain(|key, _| !key.starts_with("affix-"));
            },
        ))
    }

    fn forged_section(
        &mut self,
        item: &EquippedItem,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let negative = cx.global::<TooltipTheme>().negative;
        let right =
            if item.forged_mods.is_empty() {
                header_action("forge-add", tr("gear.add"), cx)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.choose_picker(Picker::Forge, window, cx)
                    }))
                    .into_any_element()
            } else {
                mono_summary(
                    trf(
                        "gear.forged_count",
                        &[("arg0", (item.forged_mods.len()).to_string())],
                    ),
                    negative.opacity(0.9),
                )
                .into_any_element()
            };
        let body = if item.forged_mods.is_empty() {
            empty_note(tr("gear.no_forged"), cx)
        } else {
            let mut rows = section_rows();
            for (index, eq) in item.forged_mods.iter().enumerate() {
                let (name, tier) = data::get_crystal_mod(&eq.affix_id)
                    .map(|m| (m.name.clone(), Some(m.tier)))
                    .unwrap_or_else(|| (eq.affix_id.clone(), None));
                let definition = data::get_item(&item.base_id)
                    .and_then(|base| data::get_crystal_mod_on(base, &eq.affix_id));
                let definition = definition.as_deref();
                let range = definition
                    .filter(|a| a.value_min.is_some() && a.value_max.is_some())
                    .map(hsplanner_engine::calc::affix::rolled_affix_range);
                let bounds = range
                    .map(|(a, b)| (a.abs().min(b.abs()), a.abs().max(b.abs())))
                    .filter(|(lo, hi)| lo < hi);
                let key = format!("forge-roll-{index}");
                if let Some(bounds) = bounds {
                    self.roll_slider(
                        key.clone(),
                        bounds,
                        eq.custom_value.map(f64::abs).unwrap_or(bounds.1),
                        RollTarget {
                            affix: Some(index),
                            forged: true,
                            ..Default::default()
                        },
                        cx,
                    );
                }
                let shown = definition.zip(range).map(|(a, range)| {
                    let value = eq.custom_value.map(|v| (v, v)).unwrap_or(range);
                    a.stat_key.as_ref().map_or_else(
                        || item_tooltip::span(value, ""),
                        |key| item_tooltip::format_ranged(value, key),
                    )
                });
                let remove = icon_button(
                    SharedString::from(format!("forge-remove-{index}")),
                    "×",
                    tr("gear.remove_forged"),
                    cx,
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.edit(cx, |item| {
                        let _ = gear::set_forge(item, None);
                    });
                    this.sliders
                        .retain(|key, _| !key.starts_with("forge-roll-"));
                }));
                let slider_label = trf("gear.forged_roll", &[("name", name.clone())]);
                rows = rows.child(self.roll_row(
                    RollRow {
                        index: Some(index),
                        value: shown.unwrap_or_default(),
                        label: name,
                        tier,
                        range: bounds.map(|bounds| item_tooltip::span(bounds, "")),
                        is_set: eq.custom_value.is_some(),
                        slider: bounds.map(|_| (key, slider_label)),
                        remove: Some(remove),
                        ..Default::default()
                    },
                    window,
                    cx,
                ));
            }
            rows
        };
        self.card(
            Section::new("forged", tr("gear.forged_crystal"), Tone::Satanic)
                .default_open(!item.forged_mods.is_empty())
                .right(right)
                .body(body),
            cx,
        )
    }

    fn augment_section(&self, item: &EquippedItem, cx: &Context<Self>) -> Stateful<Div> {
        let p = cx.global::<TooltipTheme>();
        let augment = item
            .augment
            .as_ref()
            .and_then(|a| data::get_augment(&a.id).map(|augment| (augment, a.level)));
        let right = match augment {
            Some((augment, level)) => div()
                .flex()
                .items_center()
                .gap_2()
                .child(mono_summary(
                    trf(
                        "gear.augment_level",
                        &[
                            ("arg0", augment.name.clone()),
                            ("level", (level).to_string()),
                        ],
                    ),
                    p.angelic.opacity(0.9),
                ))
                .child(
                    header_action("augment-remove", tr("gear.remove"), cx).on_click(
                        cx.listener(|this, _, _, cx| this.edit(cx, |item| item.augment = None)),
                    ),
                )
                .into_any_element(),
            None => header_action("augment-add", tr("gear.add"), cx)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.choose_picker(Picker::Augment, window, cx)
                }))
                .into_any_element(),
        };
        let body = match augment {
            None => empty_note(tr("gear.no_augment"), cx),
            Some((augment, level)) => self.augment_body(augment, level, cx),
        };
        self.card(
            Section::new("augment", tr("gear.angelic_augment"), Tone::Angelic)
                .default_open(augment.is_some())
                .right(right)
                .body(body),
            cx,
        )
    }

    fn augment_body(
        &self,
        augment: &hsplanner_engine::calc::types::AngelicAugment,
        level: u32,
        cx: &Context<Self>,
    ) -> Div {
        let p = cx.global::<TooltipTheme>();
        let index = (level.max(1) as usize - 1).min(augment.levels.len().saturating_sub(1));
        let mut stats: Vec<(&String, &f64)> = augment
            .levels
            .get(index)
            .map(|tier| tier.stats.iter().filter(|(_, v)| **v != 0.).collect())
            .unwrap_or_default();
        stats.sort_by(|a, b| a.0.cmp(b.0));
        let boxed = || {
            div()
                .rounded_sm()
                .border_1()
                .border_color(p.angelic.opacity(0.15))
                .bg(p.background.opacity(0.4))
        };
        let label = |id: &'static str, text: &str| {
            div()
                .font_family(theme::MONO_FONT_FAMILY)
                .text_size(units(9.))
                .text_color(p.angelic.opacity(0.7))
                .child(TooltipText::new(id, text.to_owned(), 0.18))
        };
        div()
            .p_3()
            .flex()
            .flex_col()
            .gap_2p5()
            .child(
                boxed()
                    .flex()
                    .items_center()
                    .gap_2p5()
                    .px_2p5()
                    .py_1p5()
                    .child(label("augment-level-label", tr("gear.level")))
                    .child(
                        icon_button("augment-minus", "−", tr("gear.level_down"), cx)
                            .disabled(level <= 1)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.edit(cx, |item| {
                                    if let Some(a) = &mut item.augment {
                                        a.level = a.level.saturating_sub(1).max(1);
                                    }
                                })
                            })),
                    )
                    .child(
                        div()
                            .w_7()
                            .text_center()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_size(units(12.))
                            .text_color(p.angelic)
                            .child(level.to_string()),
                    )
                    .child(
                        icon_button("augment-plus", "+", tr("gear.level_up"), cx)
                            .disabled(level >= 7)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.edit(cx, |item| {
                                    if let Some(a) = &mut item.augment {
                                        a.level = (a.level + 1).min(7);
                                    }
                                })
                            })),
                    )
                    .child(
                        div()
                            .font_family(theme::MONO_FONT_FAMILY)
                            .text_size(units(10.))
                            .text_color(p.faint)
                            .child("/ 7"),
                    ),
            )
            .when(!stats.is_empty(), |v| {
                v.child(
                    boxed()
                        .p_2()
                        .child(
                            div()
                                .mb_1()
                                .child(label("augment-stats-label", tr("gear.stats"))),
                        )
                        .children(stats.into_iter().map(|(key, value)| {
                            div()
                                .flex()
                                .justify_between()
                                .text_size(units(11.))
                                .child(div().text_color(p.text.opacity(0.8)).child(stat_name(key)))
                                .child(
                                    div()
                                        .font_family(theme::MONO_FONT_FAMILY)
                                        .text_color(p.angelic)
                                        .child(item_tooltip::format_ranged((*value, *value), key)),
                                )
                        })),
                )
            })
    }

    /// The draft beside the equipped item and what it changes; an unchanged draft shows once.
    pub(super) fn comparison(
        &self,
        stacked: bool,
        window: &Window,
        cx: &Context<Self>,
    ) -> AnyElement {
        let p = cx.global::<TooltipTheme>();
        let snapshot = self.session.read(cx).snapshot();
        let baseline = snapshot.inventory.get(&self.slot);
        let candidate = self.candidate.as_ref();
        let same = same_item(baseline, candidate);
        // Both cards repeat the same TooltipText ids; an id'd wrapper keeps a11y nodes distinct.
        let card = |id: &'static str, item: Option<&EquippedItem>| {
            div()
                .id(id)
                .test_support()
                .min_w_0()
                .child(item_tooltip::item_card(
                    item,
                    &self.worn_with(item, cx),
                    window,
                    cx,
                ))
        };
        let titled = |id: &'static str, title: &str| {
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .child(compare_heading(id, title, None, cx))
        };
        let details = div().flex().flex_col().gap_4().px_6().pt_4().pb_5();
        let details = if same {
            details.child(card("compare-selected-card", candidate))
        } else {
            details
                .child(
                    div()
                        .min_w_0()
                        .flex()
                        .items_start()
                        .gap_3()
                        .child(
                            titled("current-item", tr("gear.currently_equipped"))
                                .child(card("compare-before-card", baseline)),
                        )
                        .child(
                            titled("selected-item", tr("gear.selected"))
                                .child(card("compare-after-card", candidate)),
                        ),
                )
                .child(self.changed_numbers(cx))
        };
        let title = if same {
            tr("gear.no_changes")
        } else {
            tr("gear.net_change")
        };
        let header = div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .px_6()
            .py_4()
            .border_b_1()
            .border_color(p.border)
            .bg(linear_gradient(
                180.,
                linear_color_stop(p.muted.opacity(0.04), 0.),
                linear_color_stop(p.shadow.opacity(0.), 1.),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(editor_eyebrow(
                        "comparison-heading",
                        tr("gear.comparison"),
                        cx,
                    ))
                    .child(
                        div()
                            .text_size(rems(16. / 13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(p.text.opacity(0.85))
                            .child(title),
                    ),
            )
            .children(verdict_badge(self.verdict.filter(|_| !same), cx));
        let panel = div()
            .id("comparison")
            .test_support()
            .flex()
            .flex_col()
            .bg(p.shadow.opacity(0.15))
            .border_color(p.border)
            .child(header);
        if stacked {
            return panel.border_t_1().child(details).into_any_element();
        }
        panel
            .w(rems(COMPARISON_WIDTH))
            .flex_none()
            .h_full()
            .min_h_0()
            .border_l_1()
            .child(self.scrolling_details(details, cx))
            .into_any_element()
    }

    fn changed_numbers(&self, cx: &Context<Self>) -> Div {
        let note = |text: &'static str| {
            div()
                .text_size(units(11.))
                .text_color(cx.global::<TooltipTheme>().faint)
                .child(text)
        };
        let numbers = div().flex().flex_col().gap_4();
        let Some(rows) = &self.differences else {
            return numbers.child(note(tr("gear.calculating_changes")));
        };
        if rows.is_empty() {
            return numbers.child(note(tr("gear.no_calculated_change")));
        }
        let damage = |row: &&PerformanceDiff| {
            matches!(
                row.key().split(':').next_back().unwrap_or(row.key()),
                "hit_dps" | "combined_dps" | "avg_hit"
            )
        };
        let scale = &self.session.read(cx).state().settings.number_scale;
        let (damage_rows, stat_rows): (Vec<_>, Vec<_>) = rows.iter().partition(damage);
        numbers.children(
            [
                ("damage-changes", tr("gear.active_skill"), damage_rows),
                ("build-changes", tr("gear.build_stats"), stat_rows),
            ]
            .into_iter()
            .filter(|(_, _, changes)| !changes.is_empty())
            .map(|(id, title, changes)| {
                let count = trf(
                    "gear.changes_count",
                    &[("count", changes.len().to_string())],
                );
                div()
                    .id(id)
                    .flex()
                    .flex_col()
                    .child(compare_heading(id, title, Some(&count), cx))
                    .children(changes.into_iter().map(|row| diff_row(row, scale, cx)))
            }),
        )
    }

    /// The comparison's own scroll area; its bar takes room only while there is something to scroll.
    fn scrolling_details(&self, details: Div, cx: &Context<Self>) -> Stateful<Div> {
        let scroll = self.comparison_scroll.clone();
        let weak = cx.entity().downgrade();
        let had_vertical_scroll = self.comparison_has_vertical_scroll;
        div()
            .on_children_prepainted(move |_, _, cx| {
                let has_vertical_scroll = scroll.max_offset().y > px(0.);
                if has_vertical_scroll != had_vertical_scroll {
                    let weak = weak.clone();
                    cx.defer(move |cx| {
                        let _ = weak.update(cx, |view, cx| {
                            if view.comparison_has_vertical_scroll != has_vertical_scroll {
                                view.comparison_has_vertical_scroll = has_vertical_scroll;
                                cx.notify();
                            }
                        });
                    });
                }
            })
            .id("gear-comparison")
            .flex_1()
            .min_h_0()
            .scrollbar_width(rems(if had_vertical_scroll { 10. / 13. } else { 0. }))
            .page_scroll(&self.comparison_scroll)
            .overflow_y_scroll()
            .child(details)
    }
}
impl GearView {
    pub(super) fn editor(&mut self, window: &Window, cx: &mut Context<Self>) -> Div {
        if self.picker_rem != window.rem_size() {
            self.picker_rem = window.rem_size();
            self.reset_picker_list(self.choices.list.item_count(), cx);
        }
        if !self.choosing {
            let stacked = is_stacked(window);
            let comparison = (!self.mercenary).then(|| self.comparison(stacked, window, cx));
            let identity = self.item_identity(cx);
            let editor = div()
                .id("gear-editor")
                .test_support()
                .flex_1()
                .min_h_0()
                .w_full()
                .page_scroll(&self.editor_scroll)
                .overflow_y_scroll();
            let column = div().size_full().min_w_0().flex().flex_col();
            if stacked {
                return column.child(
                    editor
                        .child(identity)
                        .child(self.inspector(window, cx))
                        .children(comparison),
                );
            }
            return div()
                .size_full()
                .flex()
                .items_stretch()
                .child(
                    column
                        .flex_1()
                        .child(identity)
                        .child(editor.child(self.inspector(window, cx))),
                )
                .children(comparison);
        }
        match self.picker {
            Picker::Items | Picker::Stash => self.item_picker(cx),
            _ => self.choice_picker(cx),
        }
    }
}

/// Whether the base's own affix slot takes only Unholy affixes.
pub(super) fn is_unholy_slot(base: &ItemBase) -> bool {
    base.random_affix_group_id
        .as_deref()
        .is_some_and(gear::is_unholy_group)
}

fn editor_eyebrow(id: &'static str, text: &'static str, cx: &App) -> Div {
    div()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(rems(10. / 13.))
        .text_color(cx.global::<TooltipTheme>().faint)
        .child(TooltipText::new(id, text.to_uppercase(), 0.18))
}

impl GearView {
    fn item_identity(&self, cx: &Context<Self>) -> Div {
        let p = cx.global::<TooltipTheme>();
        let base = self
            .candidate
            .as_ref()
            .and_then(|item| data::get_item(&item.base_id));
        div()
            .flex_none()
            .flex()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap_x_3()
            .gap_y_2()
            .px_6()
            .py_3()
            .border_b_1()
            .border_color(p.border)
            .bg(p.panel_secondary)
            .child(
                div()
                    .flex_1()
                    .min_w(rems(14.))
                    .child(
                        div()
                            .truncate()
                            .text_size(rems(14. / 13.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(
                                base.map_or(p.faint, |base| theme::rarity_color(&base.rarity, cx)),
                            )
                            .child(
                                base.map_or(tr("gear.empty_slot"), |base| base.name.as_str())
                                    .to_owned(),
                            ),
                    )
                    .children(base.map(|base| {
                        div()
                            .text_size(rems(11. / 13.))
                            .text_color(p.muted)
                            .child(rarity_label(&base.rarity))
                    })),
            )
            .child(
                gpui_kit::component::toolbar::Toolbar::new("gear-item-actions")
                    .p_0()
                    // The first label, not its padding, lines up with the name above it.
                    .ml(rems(-8. / 13.))
                    .min_h_0()
                    .min_w_0()
                    .flex_shrink(1.)
                    .flex_wrap()
                    .gap_1()
                    .when(base.is_some(), |v| {
                        v.content(
                            ghost_button("item-text-edit", tr("gear.text_edit"), cx).on_click(
                                cx.listener(|this, _, window, cx| this.open_text_edit(window, cx)),
                            ),
                        )
                        .when(!self.is_relic_slot(), |v| v.content(self.stash_button(cx)))
                        .content(
                            ghost_button("change-item", tr("gear.change_item"), cx).on_click(
                                cx.listener(|this, _, window, cx| {
                                    this.choose_picker(Picker::Items, window, cx)
                                }),
                            ),
                        )
                        .content(
                            ghost_button("unequip-item", tr("gear.remove"), cx).on_click(
                                cx.listener(|this, _, _, cx| {
                                    this.candidate = None;
                                    this.load_icon();
                                    this.changed(cx);
                                }),
                            ),
                        )
                    }),
            )
    }

    fn stash_button(&self, cx: &Context<Self>) -> Button {
        let draft = self.session.read(cx).draft();
        let is_stashed = self
            .candidate
            .as_ref()
            .is_some_and(|item| gear::is_stashed(draft, item));
        let label = if is_stashed {
            tr("gear.in_stash")
        } else {
            tr("gear.save_to_stash")
        };
        ghost_button("stash-item", label, cx)
            .disabled(is_stashed)
            .on_click(cx.listener(|this, _, _, cx| {
                let Some(item) = this.candidate.clone() else {
                    return;
                };
                this.session.update(cx, |session, cx| {
                    session.edit(|draft| gear::stash(draft, &item));
                    cx.notify();
                });
            }))
    }

    pub(super) fn editor_dirty(&self, cx: &App) -> bool {
        let snapshot = self.session.read(cx).snapshot();
        let inventory = if self.mercenary {
            &snapshot.merc_inventory
        } else {
            &snapshot.inventory
        };
        !same_item(self.candidate.as_ref(), inventory.get(&self.slot))
    }

    pub(super) fn editor_footer(&self, cx: &Context<Self>) -> Div {
        let p = cx.global::<TooltipTheme>();
        let is_dirty = self.editor_dirty(cx);
        let unsaved = is_dirty.then(|| {
            (
                "item-unsaved",
                tr("gear.unsaved").to_owned(),
                p.muted,
                p.accent_hot,
            )
        });
        let status = match &self.error {
            Some(error) => Some(("item-error", tr_error(error), p.negative, p.negative)),
            None => unsaved,
        };
        modal_footer(cx)
            .bg(p.shadow.opacity(0.2))
            .children(status.map(|(id, text, color, dot)| {
                div()
                    .id(id)
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .items_center()
                    .gap_2()
                    .text_size(units(12.))
                    .text_color(color)
                    .child(div().size_1p5().flex_none().rounded_full().bg(dot))
                    .child(div().min_w_0().child(text))
            }))
            .child(
                modal_button("revert-item", tr("gear.revert"), ButtonTone::Neutral, cx)
                    .disabled(!is_dirty)
                    .on_click(cx.listener(|this, _, _, cx| this.revert(cx))),
            )
            .child(
                commit_button("apply-item", tr("gear.apply"), is_dirty, cx).on_click(cx.listener(
                    |this, _, window, cx| {
                        this.apply(cx);
                        if this.error.is_none() {
                            this.editing = false;
                            this.revert(cx);
                            window.close_dialog(cx);
                        }
                    },
                )),
            )
    }
}

pub(crate) fn rarity_label(rarity: &str) -> String {
    match rarity {
        "common" => tr("gear.rarity_common").into(),
        "rare" => tr("gear.rarity_rare").into(),
        "mythic" => tr("gear.rarity_mythic").into(),
        "uncommon" => tr("gear.rarity_superior").into(),
        "satanic_set" => tr("gear.rarity_satanic_set").into(),
        "unholy" => tr("gear.rarity_unholy").into(),
        "relic" => tr("gear.rarity_relic").into(),
        "satanic" => tr("gear.rarity_satanic").into(),
        "heroic" => tr("gear.rarity_heroic").into(),
        "angelic" => tr("gear.rarity_angelic").into(),
        _ => rarity.into(),
    }
}

fn compare_heading(id: &'static str, title: &str, trailing: Option<&str>, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    div()
        .mb_2()
        .flex()
        .items_center()
        .gap_2p5()
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(10.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.muted)
        .child(TooltipText::new(id, title.to_uppercase(), 0.18))
        .child(div().flex_1().h_px().bg(p.border))
        .children(trailing.map(|trailing| {
            div()
                .font_weight(FontWeight::NORMAL)
                .text_color(p.faint)
                .child(TooltipText::new(
                    SharedString::from(format!("{id}-trailing")),
                    trailing.to_uppercase(),
                    0.14,
                ))
        }))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Verdict {
    Upgrade,
    Downgrade,
    Sidegrade,
}

/// The reference's Hit DPS priority, 2% tolerance and count-based stat fallback.
pub(super) fn comparison_verdict(
    before: &hsplanner_engine::calc::build::BuildPerformance,
    after: &hsplanner_engine::calc::build::BuildPerformance,
) -> Verdict {
    if let (Some(bmin), Some(bmax), Some(amin), Some(amax)) = (
        before.hit_dps_min,
        before.hit_dps_max,
        after.hit_dps_min,
        after.hit_dps_max,
    ) {
        let (b, a) = ((bmin + bmax) / 2., (amin + amax) / 2.);
        if b > 0. {
            return if (a - b) / b > 0.02 {
                Verdict::Upgrade
            } else if (a - b) / b < -0.02 {
                Verdict::Downgrade
            } else {
                Verdict::Sidegrade
            };
        }
        if a > b {
            return Verdict::Upgrade;
        }
        if a < b {
            return Verdict::Downgrade;
        }
    }
    let mut balance = 0i32;
    let mut count = |b: Option<&(f64, f64)>, a: Option<&(f64, f64)>| {
        let b = b.map_or(0., |(lo, hi)| (lo + hi) / 2.);
        let a = a.map_or(0., |(lo, hi)| (lo + hi) / 2.);
        if b.abs() < 0.001 && a.abs() < 0.001 {
            return;
        }
        if b.abs() < 0.001 {
            balance += 1;
        } else if a.abs() < 0.001 {
            balance -= 1;
        } else if (a - b).abs() >= 0.001 {
            balance += if a > b { 1 } else { -1 };
        }
    };
    for key in [
        "defense",
        "enhanced_defense",
        "all_skills",
        "enhanced_damage",
        "life",
        "mana",
        "crit_chance",
        "crit_damage",
        "fire_resist",
        "cold_resist",
        "lightning_resist",
        "poison_resist",
        "magic_find",
        "gold_find",
    ] {
        count(before.stats.get(key), after.stats.get(key));
    }
    for attr in &data::game_config().attributes {
        count(
            before.attributes.get(&attr.key),
            after.attributes.get(&attr.key),
        );
    }
    if balance >= 2 {
        Verdict::Upgrade
    } else if balance <= -2 {
        Verdict::Downgrade
    } else {
        Verdict::Sidegrade
    }
}

fn verdict_badge(verdict: Option<Verdict>, cx: &App) -> Option<impl IntoElement> {
    let p = cx.global::<TooltipTheme>();
    let (label, arrow, color, glow) = match verdict? {
        Verdict::Upgrade => (tr("gear.upgrade"), "▲", p.positive, true),
        Verdict::Downgrade => (tr("gear.downgrade"), "▼", p.negative, true),
        Verdict::Sidegrade => (tr("gear.sidegrade"), "≈", p.muted, false),
    };
    Some(
        div()
            .id("verdict")
            .test_support()
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .px_3()
            .py_1p5()
            .rounded_sm()
            .border_1()
            .border_color(if glow { color } else { p.border_strong })
            .bg(if glow {
                color.opacity(0.08)
            } else {
                p.panel_secondary.opacity(0.6)
            })
            .when(glow, |v| {
                v.shadow(vec![BoxShadow {
                    color: color.opacity(0.12),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(18.),
                    spread_radius: px(0.),
                    inset: false,
                }])
            })
            .font_family(theme::MONO_FONT_FAMILY)
            .text_size(units(11.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(color)
            .child(
                div()
                    .text_size(units(14.))
                    .line_height(relative(1.))
                    .child(arrow),
            )
            .child(TooltipText::new(
                "verdict-label",
                label.to_uppercase(),
                0.22,
            )),
    )
}

fn diff_value(value: (f64, f64), percent: bool, scale: &str) -> String {
    if percent {
        crate::build_panel::format_range(value, true)
    } else {
        hsplanner_ui::numbers::compact_range(value, scale)
    }
}

fn diff_row(row: &PerformanceDiff, scale: &str, cx: &App) -> Div {
    let p = cx.global::<TooltipTheme>();
    let color = if row.delta() > 0. {
        p.positive
    } else {
        p.negative
    };
    let format = |value: (f64, f64)| diff_value(value, row.is_percent(), scale);
    let sign = if row.delta() >= 0. { "+" } else { "" };
    let delta = match row.delta_pct() {
        Some(pct) => format!("{sign}{pct:.1}%"),
        None => format!("{sign}{}", format((row.delta(), row.delta()))),
    };
    div()
        .flex()
        .items_center()
        .gap_2p5()
        .px_1()
        .py_1p5()
        .border_b_1()
        .border_dashed()
        .border_color(p.border)
        .font_family(theme::MONO_FONT_FAMILY)
        .text_size(units(11.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_family(theme::FONT_FAMILY)
                .text_size(units(12.))
                .text_color(p.text.opacity(0.85))
                .child(crate::stat_labels::performance_name(row)),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_right()
                .text_color(p.faint)
                .child(format(row.before())),
        )
        .child(div().text_color(p.faint).child("→"))
        .child(
            div()
                .flex_shrink_0()
                .text_right()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(format(row.after())),
        )
        .child(
            div()
                .flex_shrink_0()
                .min_w(units(62.))
                .px_1p5()
                .py_0p5()
                .rounded_sm()
                .border_1()
                .border_color(color.opacity(0.35))
                .bg(color.opacity(0.08))
                .text_right()
                .text_size(units(10.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(color)
                .child(delta),
        )
}

#[derive(Clone)]
struct RollEntry {
    key: String,
    stat: String,
    label: String,
    format_key: String,
    bounds: (f64, f64),
    pinned: Option<f64>,
    is_skill: bool,
    is_runeword: bool,
}

impl RollEntry {
    fn clear_pin(&self, item: &mut EquippedItem) {
        if self.is_skill {
            item.skill_bonus_overrides.remove(&self.stat);
        } else if self.is_runeword {
            item.runeword_overrides.remove(&self.stat);
        } else {
            let resolved = resolved_implicit_key(item, &self.stat);
            item.implicit_overrides.remove(&self.stat);
            item.implicit_overrides.remove(&resolved);
        }
    }
}

use hsplanner_build::item_text::resolved_implicit_key;

// Ranged implicits, runeword stats and skill bonuses the user can pin; stars skip the
// runeword's own.
fn roll_entries(item: &EquippedItem, base: &ItemBase) -> Vec<RollEntry> {
    let stars = data::effective_stars(&base.slot, base, item);
    let mut entries = Vec::new();
    if let Some(implicit) = &base.implicit {
        for key in item_tooltip::implicit_keys(base) {
            let (min, max) = implicit[key].as_ranged();
            let resolved = resolved_implicit_key(item, key);
            let pinned = item
                .implicit_overrides
                .get(key)
                .or_else(|| item.implicit_overrides.get(&resolved))
                .copied();
            if key == "random_skill_element" || min == max || pinned == Some(0.) {
                continue;
            }
            entries.push(RollEntry {
                key: format!("implicit:{key}"),
                stat: key.clone(),
                label: stat_name(key),
                format_key: key.clone(),
                bounds: apply_stars_to_ranged_value((min, max), &resolved, stars),
                pinned,
                is_skill: false,
                is_runeword: false,
            });
        }
    }
    if let Some(runeword) = item_tooltip::runeword_for(base, Some(item)) {
        let mut keys: Vec<_> = runeword.stats.keys().collect();
        keys.sort();
        for key in keys {
            let (min, max) = runeword.stats[key].as_ranged();
            if min == max {
                continue;
            }
            entries.push(RollEntry {
                key: format!("runeword:{key}"),
                stat: key.clone(),
                label: format!("{} · {}", runeword.name, stat_name(key)),
                format_key: key.clone(),
                bounds: (min, max),
                pinned: item.runeword_overrides.get(key).copied(),
                is_skill: false,
                is_runeword: true,
            });
        }
    }
    if let Some(bonuses) = &base.skill_bonuses {
        for name in item_tooltip::skill_bonus_keys(base) {
            let (min, max) = bonuses[name].as_ranged();
            let pinned = item_skill_bonus_override(item, name);
            if min == max || pinned == Some(0.) {
                continue;
            }
            entries.push(RollEntry {
                key: format!("skill:{name}"),
                stat: name.clone(),
                label: trf("gear.skill_bonus", &[("name", (name).to_string())]),
                format_key: String::new(),
                bounds: item_skill_rank_range(name, (min, max), stars, None),
                pinned,
                is_skill: true,
                is_runeword: false,
            });
        }
    }
    entries
}

pub(crate) fn socketable_name(id: &str) -> String {
    data::get_gem(id)
        .map(|g| g.name.clone())
        .or_else(|| data::get_rune(id).map(|r| r.name.clone()))
        .unwrap_or_else(|| id.to_owned())
}

fn compatible_runeword_count(base: &ItemBase, max_sockets: u32) -> usize {
    if base.rarity != "common" {
        return 0;
    }
    data::runewords()
        .iter()
        .filter(|runeword| {
            data::runeword_fits_base(runeword, base) && runeword.runes.len() <= max_sockets as usize
        })
        .count()
}

pub(super) fn socketable_tier(id: &str) -> Option<u32> {
    data::get_rune(id).map(|r| r.tier)
}

// Compare serialized field values instead of map iteration order. The reference
// draft also compares item contents, including socket order and optional rolls.
pub(super) fn same_item(a: Option<&EquippedItem>, b: Option<&EquippedItem>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => serde_json::to_value(a)
            .ok()
            .zip(serde_json::to_value(b).ok())
            .is_some_and(|(a, b)| a == b),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn comparison_values_follow_the_number_scale() {
        let hit = diff_value((5_180_534.3, 19_693_443.2), false, "billions");
        assert_eq!(hit.matches('M').count(), 2, "{hit}");
        assert_eq!(diff_value((78., 170.), true, "billions"), "78–170%");
    }

    #[::core::prelude::v1::test]
    fn runeword_ranges_get_their_own_roll_sliders() {
        let (rw, base) = data::runewords()
            .iter()
            .filter(|rw| {
                rw.stats
                    .values()
                    .any(|v| v.as_ranged().0 != v.as_ranged().1)
            })
            .find_map(|rw| {
                data::data()
                    .items
                    .values()
                    .filter(|b| b.rarity == "common")
                    .find(|b| {
                        data::runeword_fits_base(rw, b)
                            && b.max_sockets.unwrap_or(0) as usize >= rw.runes.len()
                    })
                    .map(|b| (rw, b))
            })
            .unwrap();
        let mut item = EquippedItem {
            base_id: base.id.clone(),
            socket_count: rw.runes.len() as u32,
            socketed: rw.runes.iter().cloned().map(Some).collect(),
            ..Default::default()
        };
        let ranged: Vec<_> = rw
            .stats
            .iter()
            .filter(|(_, v)| v.as_ranged().0 != v.as_ranged().1)
            .collect();
        let entries: Vec<_> = roll_entries(&item, base)
            .into_iter()
            .filter(|entry| entry.is_runeword)
            .collect();
        assert_eq!(entries.len(), ranged.len());
        let entry = &entries[0];
        assert_eq!(entry.bounds, rw.stats[&entry.stat].as_ranged());
        item.runeword_overrides
            .insert(entry.stat.clone(), entry.bounds.0);
        let pinned = roll_entries(&item, base)
            .into_iter()
            .find(|e| e.key == entry.key)
            .unwrap();
        assert_eq!(pinned.pinned, Some(entry.bounds.0));
        pinned.clear_pin(&mut item);
        assert!(item.runeword_overrides.is_empty());
    }

    #[::core::prelude::v1::test]
    fn stars_raise_the_rolls_of_the_base_but_not_those_of_its_runeword() {
        let base = data::get_item("boots_normal_boneweave_boots").unwrap();
        let mut item = hsplanner_build::gear::make_item(&base.id).unwrap();
        hsplanner_build::gear::apply_runeword(&mut item, "rw_quickstep").unwrap();
        item.stars = Some(5);
        let bounds: Vec<_> = roll_entries(&item, base)
            .into_iter()
            .map(|entry| (entry.key, entry.bounds))
            .collect();
        assert_eq!(
            bounds,
            [
                ("implicit:movement_speed".into(), (18., 36.)),
                ("runeword:defense_vs_missiles".into(), (30., 50.)),
                ("runeword:increased_attack_speed".into(), (20., 40.)),
                ("runeword:movement_speed".into(), (50., 70.)),
            ]
        );
    }

    #[::core::prelude::v1::test]
    fn selected_class_roll_pins_follow_raw_key_precedence() {
        let id = "belt_satanic_cingulum_of_shifting_destiny";
        let base = data::get_item(id).unwrap();
        let mut item = EquippedItem {
            base_id: id.into(),
            stars: Some(5),
            all_skills_class_id: Some("viking".into()),
            ..Default::default()
        };
        item.implicit_overrides
            .insert("all_skills_viking".into(), 9.);
        let entry = roll_entries(&item, base)
            .into_iter()
            .find(|entry| entry.stat == "all_skills_class")
            .unwrap();
        assert_eq!(entry.bounds, (2., 3.));
        assert_eq!(entry.pinned, Some(9.));

        item.implicit_overrides
            .insert("all_skills_class".into(), 4.);
        assert_eq!(
            roll_entries(&item, base)
                .iter()
                .find(|entry| entry.stat == "all_skills_class")
                .unwrap()
                .pinned,
            Some(4.)
        );
        item.implicit_overrides
            .insert("all_skills_viking".into(), 0.);
        assert_eq!(
            roll_entries(&item, base)
                .iter()
                .find(|entry| entry.stat == "all_skills_class")
                .unwrap()
                .pinned,
            Some(4.)
        );
        item.implicit_overrides
            .insert("all_skills_viking".into(), 9.);
        entry.clear_pin(&mut item);
        assert!(!item.implicit_overrides.contains_key("all_skills_class"));
        assert!(!item.implicit_overrides.contains_key("all_skills_viking"));
        assert_eq!(
            roll_entries(&item, base)
                .iter()
                .find(|entry| entry.stat == "all_skills_class")
                .unwrap()
                .pinned,
            None
        );
        for key in ["all_skills_class", "all_skills_viking"] {
            item.implicit_overrides.clear();
            if key == "all_skills_class" {
                item.implicit_overrides
                    .insert("all_skills_viking".into(), 9.);
            }
            item.implicit_overrides.insert(key.into(), 0.);
            assert!(
                !roll_entries(&item, base)
                    .iter()
                    .any(|entry| entry.stat == "all_skills_class")
            );
        }
    }

    #[::core::prelude::v1::test]
    fn skill_roll_bounds_respect_star_rank_locks_without_collapsing_to_pins() {
        for (id, skill, expected) in [
            (
                "armors_heroic_gabriels_broken_wings",
                "Fallen God's Bloodlust",
                (1., 10.),
            ),
            ("gloves_satanic_thor_s_battle_gloves", "Holy Aura", (4., 6.)),
            ("boots_satanic_rocket_boots", "Zoooooom", (6., 8.)),
        ] {
            let base = data::get_item(id).unwrap();
            let mut item = EquippedItem {
                base_id: id.into(),
                stars: Some(5),
                ..Default::default()
            };
            item.skill_bonus_overrides.insert(skill.into(), 4.);
            let entry = roll_entries(&item, base)
                .into_iter()
                .find(|entry| entry.stat == skill)
                .unwrap();
            assert_eq!(entry.bounds, expected, "{id}");
            assert_eq!(entry.pinned, Some(4.), "{id}");
        }
    }

    #[::core::prelude::v1::test]
    fn runeword_section_requires_an_eligible_base_and_socket_capacity() {
        let angelic = data::get_item("axe_angelic_st_rexis_sundering_axe").unwrap();
        assert_eq!(compatible_runeword_count(angelic, 6), 0);
        let common = data::get_item("base_melee_hand_axe").unwrap();
        assert_eq!(compatible_runeword_count(common, 0), 0);
        assert!(compatible_runeword_count(common, 6) > 0);
    }

    #[::core::prelude::v1::test]
    fn item_roll_controls_follow_the_same_authored_order_as_the_tooltip() {
        let base = data::get_item("axe_angelic_st_rexis_sundering_axe").unwrap();
        let item = EquippedItem {
            base_id: base.id.clone(),
            ..Default::default()
        };
        let actual: Vec<_> = roll_entries(&item, base)
            .into_iter()
            .map(|entry| entry.stat)
            .collect();
        let expected: Vec<_> = item_tooltip::implicit_keys(base)
            .into_iter()
            .filter(|key| {
                let (min, max) = base.implicit.as_ref().unwrap()[*key].as_ranged();
                min != max
            })
            .cloned()
            .collect();
        assert!(!actual.is_empty());
        assert_eq!(actual, expected);
        assert_eq!(actual[0], "enhanced_damage");
    }

    #[::core::prelude::v1::test]
    fn deleted_authored_mod_has_no_roll_control() {
        let base = data::get_item("axe_angelic_st_rexis_sundering_axe").unwrap();
        let mut item = EquippedItem {
            base_id: base.id.clone(),
            ..Default::default()
        };
        assert!(
            roll_entries(&item, base)
                .iter()
                .any(|entry| entry.stat == "enhanced_damage")
        );
        item.implicit_overrides.insert("enhanced_damage".into(), 0.);
        assert!(
            !roll_entries(&item, base)
                .iter()
                .any(|entry| entry.stat == "enhanced_damage")
        );
    }

    #[::core::prelude::v1::test]
    fn verdict_follows_hit_dps_tolerance_even_when_other_damage_moves_oppositely() {
        use hsplanner_engine::calc::build::BuildPerformance;
        let mut before = BuildPerformance::default();
        before.hit_dps_min = Some(100.);
        before.hit_dps_max = Some(100.);
        let mut after = before.clone();
        after.hit_dps_min = Some(101.);
        after.hit_dps_max = Some(101.);
        after.combined_dps_min = Some(10000.);
        after.combined_dps_max = Some(10000.);
        assert_eq!(comparison_verdict(&before, &after), Verdict::Sidegrade);
        after.hit_dps_min = Some(97.);
        after.hit_dps_max = Some(97.);
        assert_eq!(comparison_verdict(&before, &after), Verdict::Downgrade);
    }

    #[::core::prelude::v1::test]
    fn verdict_without_hit_dps_counts_reference_stats_instead_of_damage_units() {
        use hsplanner_engine::calc::build::BuildPerformance;
        let before = BuildPerformance::default();
        let mut after = before.clone();
        after.stats.insert("life".into(), (50., 50.));
        assert_eq!(comparison_verdict(&before, &after), Verdict::Sidegrade);
        after.stats.insert("mana".into(), (10., 10.));
        assert_eq!(comparison_verdict(&before, &after), Verdict::Upgrade);
        assert_eq!(comparison_verdict(&after, &before), Verdict::Downgrade);
    }

    #[core::prelude::v1::test]
    fn draft_comparison_detects_removal_socket_order_and_restored_contents() {
        let baseline = EquippedItem {
            base_id: "test-item".into(),
            socket_count: 2,
            socketed: vec![Some("rune-one".into()), Some("rune-two".into())],
            ..Default::default()
        };
        let mut draft = baseline.clone();
        assert!(same_item(Some(&baseline), Some(&draft)));
        draft.socketed.swap(0, 1);
        assert!(!same_item(Some(&baseline), Some(&draft)));
        assert!(!same_item(Some(&baseline), None));
        draft = baseline.clone();
        assert!(same_item(Some(&baseline), Some(&draft)));
        assert!(same_item(None, None));
    }

    #[core::prelude::v1::test]
    fn draft_comparison_ignores_hash_map_insertion_order_but_detects_roll_edits() {
        let mut baseline = EquippedItem::default();
        baseline.implicit_overrides.insert("armor".into(), 10.);
        baseline.implicit_overrides.insert("life".into(), 20.);
        let mut draft = EquippedItem::default();
        draft.implicit_overrides.insert("life".into(), 20.);
        draft.implicit_overrides.insert("armor".into(), 10.);
        assert!(same_item(Some(&baseline), Some(&draft)));
        draft.implicit_overrides.insert("armor".into(), 11.);
        assert!(!same_item(Some(&baseline), Some(&draft)));
    }
}
