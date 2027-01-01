//! How a suggested change reads in the Suggest upgrades window.
use super::*;
use crate::item_tooltip::describe_affix_value;
use hsplanner_build::gear_suggest::{Choice, GearChange};
use hsplanner_engine::calc::{
    affix::rolled_affix_value,
    affix_skills::as_rolled,
    rank::RANDOM_SKILL_NAME,
    types::{Affix, EquippedAffix},
};

pub(super) fn item_title(item: &EquippedItem, cx: &App) -> (String, Hsla) {
    let text = cx.global::<TooltipTheme>().text;
    data::get_item(&item.base_id).map_or_else(
        || (item.base_id.clone(), text),
        |base| (base.name.clone(), theme::rarity_color(&base.rarity, cx)),
    )
}

pub(super) fn item_name(id: &str) -> String {
    data::get_item(id).map_or_else(|| id.to_owned(), |base| base.name.clone())
}

fn socketable(id: Option<&str>) -> String {
    id.map_or_else(
        || tr("gear.suggest.empty").to_owned(),
        editor::socketable_name,
    )
}

pub(super) fn affix_text(worn: &EquippedAffix) -> String {
    data::get_affix(&worn.affix_id).map_or_else(
        || worn.affix_id.clone(),
        |affix| top_roll_text(&as_rolled(affix, worn, RANDOM_SKILL_NAME)),
    )
}

fn top_roll_text(affix: &Affix) -> String {
    describe_affix_value(affix, rolled_affix_value(affix, 1.).abs())
        .or_else(|| (!affix.description.is_empty()).then(|| affix.description.clone()))
        .unwrap_or_else(|| affix.name.clone())
}

fn replacement(from: Option<String>, to: Option<String>) -> String {
    match (from, to) {
        (Some(from), Some(to)) => trf("gear.suggest.replacing", &[("to", to), ("from", from)]),
        (None, Some(to)) => to,
        (Some(from), None) => trf("gear.suggest.removes", &[("name", from)]),
        (None, None) => String::new(),
    }
}

fn augment_text(from: Option<(String, u32)>, to: Option<(String, u32)>) -> String {
    let name = |id: &str| data::get_augment(id).map_or_else(|| id.to_owned(), |a| a.name.clone());
    let level = |level: u32| trf("gear.suggest.level", &[("level", level.to_string())]);
    match (from, to) {
        (Some((old, before)), Some((id, after))) if old == id => {
            format!("{} · {} → {after}", name(&id), level(before))
        }
        (from, to) => replacement(
            from.map(|(id, lv)| format!("{} · {}", name(&id), level(lv))),
            to.map(|(id, lv)| format!("{} · {}", name(&id), level(lv))),
        ),
    }
}

fn choice_row(choice: Choice, value: &str) -> (&'static str, String) {
    let skill = || data::skill_name_by_id(value).unwrap_or(value).to_owned();
    match choice {
        Choice::Element => ("gear.suggest.kind_element", element_label(value)),
        Choice::RandomSkill => ("gear.suggest.kind_random_skill", skill()),
        Choice::Subskill => ("gear.suggest.kind_subskill", skill()),
        Choice::Class => (
            "gear.suggest.kind_class",
            data::get_class(value).map_or_else(|| value.to_owned(), |class| class.name.clone()),
        ),
    }
}

/// One line for each change: its kind and what it does.
pub(super) fn change_lines(
    item: &EquippedItem,
    changes: Vec<GearChange>,
    p: &TooltipTheme,
) -> impl Iterator<Item = Div> {
    let (faint, text_color) = (p.faint, p.text);
    change_rows(item, changes)
        .into_iter()
        .map(move |(kind, text)| {
            div()
                .flex()
                .gap_3()
                .text_size(rems(11. / 13.))
                .child(
                    div()
                        .w(rems(7.))
                        .flex_none()
                        .font_family(theme::MONO_FONT_FAMILY)
                        .text_size(rems(10. / 13.))
                        .text_color(faint)
                        .child(tr(kind).to_uppercase()),
                )
                .child(div().flex_1().min_w_0().text_color(text_color).child(text))
        })
}

/// Readable rows for an item's changes; identical socket edits fold into one counted row.
fn change_rows(item: &EquippedItem, changes: Vec<GearChange>) -> Vec<(&'static str, String)> {
    fn flush(
        rows: &mut Vec<(&'static str, String)>,
        sockets: &mut Vec<(Option<String>, Option<String>, usize)>,
    ) {
        for (from, to, count) in sockets.drain(..) {
            let text = replacement(
                from.as_deref().map(|id| socketable(Some(id))),
                Some(socketable(to.as_deref())),
            );
            let text = if count > 1 {
                format!("{text} ×{count}")
            } else {
                text
            };
            rows.push(("gear.suggest.kind_sockets", text));
        }
    }
    let mut rows = Vec::new();
    let mut sockets: Vec<(Option<String>, Option<String>, usize)> = Vec::new();
    for change in changes {
        if let GearChange::Socket { from, to, .. } = change {
            match sockets.iter_mut().find(|(f, t, _)| *f == from && *t == to) {
                Some(entry) => entry.2 += 1,
                None => sockets.push((from, to, 1)),
            }
            continue;
        }
        flush(&mut rows, &mut sockets);
        let row = match change {
            GearChange::Item { .. } | GearChange::Socket { .. } => continue,
            GearChange::Stars { from, to } => {
                ("gear.suggest.kind_stars", format!("{from} → {to} ★"))
            }
            GearChange::Choice(choice, value) => choice_row(choice, &value),
            GearChange::Affix { from, to } => (
                "gear.suggest.kind_affix",
                replacement(from.as_ref().map(affix_text), to.as_ref().map(affix_text)),
            ),
            GearChange::Crystal { from, to } => {
                let base = data::get_item(&item.base_id);
                let text = |id: &str| {
                    base.and_then(|base| data::get_crystal_mod_on(base, id))
                        .map_or_else(|| id.to_owned(), |m| top_roll_text(&m))
                };
                (
                    "gear.suggest.kind_crystal",
                    replacement(from.as_deref().map(text), to.as_deref().map(text)),
                )
            }
            GearChange::Runeword(id) => {
                let word = data::data().runewords.iter().find(|rw| rw.id == id);
                let text = word.map_or(id, |rw| {
                    let runes: Vec<String> = rw
                        .runes
                        .iter()
                        .map(|r| editor::socketable_name(r))
                        .collect();
                    format!("{} · {}", rw.name, runes.join(" "))
                });
                ("gear.suggest.kind_runeword", text)
            }
            GearChange::Augment { from, to } => {
                ("gear.suggest.kind_augment", augment_text(from, to))
            }
        };
        rows.push(row);
    }
    flush(&mut rows, &mut sockets);
    rows
}
