//! The gear dialog's choice pickers: what each one lists, its title and its rows.
//! The item picker, whose rows are items, is in gear_picker.rs.
use super::editor::{is_unholy_slot, socketable_name};
use super::*;
use crate::choice_list::{
    Choice, OTHER, PREFIXES, SUFFIXES, UNHOLY, choice_row, list_page, no_rows, socketable_row,
};
use crate::item_tooltip::{self, SocketStats, replace_last};
use gpui_kit::component::checkbox::Checkbox;
use hsplanner_engine::calc::affix_skills::accepts_skill;
use hsplanner_engine::calc::skills::Ranged;
use hsplanner_engine::calc::stats::is_rainbow_socket;
use hsplanner_engine::calc::types::{Affix, AffixKind, AngelicAugment, SkillSpec};
use hsplanner_ui::components::{modal_eyebrow, modal_header};
use hsplanner_ui::tooltip::CursorTooltipExt;

const ELEMENTS: [&str; 5] = ["fire", "cold", "lightning", "poison", "arcane"];
/// Monster affixes say this instead of an effect.
const NO_EFFECT: &str = "N/A";

pub(super) fn stat_summary<'a>(stats: impl IntoIterator<Item = (&'a String, Ranged)>) -> String {
    let mut stats: Vec<_> = stats.into_iter().collect();
    stats.sort_by_key(|(key, _)| *key);
    let lines: Vec<_> = stats
        .into_iter()
        .map(|(key, value)| item_tooltip::stat_line(key, value))
        .collect();
    lines.join(" · ")
}

pub(crate) fn socketables(stats_in_socket: impl Fn(&str) -> SocketStats) -> Vec<Choice> {
    let choice = |id: &str, name: &str, group: &'static str, tier: u32| {
        let stats = stats_in_socket(id);
        Choice {
            // Soulgems sit outside the T1–T5 ladder.
            tier: (1..=5).contains(&tier).then_some(tier),
            rank: tier,
            detail: stat_summary(stats.iter().map(|(key, value)| (key, *value))),
            stats,
            ..Choice::new(id, name)
                .group(group)
                .icon(presentation::socketable_icon(name))
        }
    };
    let data = data::data();
    let gems = data.gems.values();
    let runes = data.runes.values();
    gems.map(|gem| choice(&gem.id, &gem.name, gem_group(&gem.name), gem.tier))
        .chain(runes.map(|rune| choice(&rune.id, &rune.name, "Runes", rune.tier)))
        .collect()
}

fn runewords(item: &EquippedItem, base: &ItemBase, cx: &App) -> Vec<Choice> {
    let tone = theme::rarity_color("rare", cx);
    data::data()
        .runewords
        .iter()
        .filter(|runeword| {
            base.rarity == "common"
                && data::runeword_fits_base(runeword, base)
                && gear::max_sockets(item) >= runeword.runes.len() as u32
        })
        .map(|runeword| {
            let runes: Vec<_> = runeword
                .runes
                .iter()
                .map(|id| socketable_name(id))
                .collect();
            let stats = runeword.stats.iter();
            Choice::new(&runeword.id, &runeword.name)
                .tone(tone)
                .note(runes.join(" · "))
                .detail(stat_summary(
                    stats.map(|(key, value)| (key, value.as_ranged())),
                ))
        })
        .collect()
}

fn affixes(item: &EquippedItem, base: &ItemBase, show_all: bool) -> Vec<Choice> {
    let runeword_group = gear::runeword_affix_group(item);
    let mut families: HashMap<&str, Vec<&'static Affix>> = HashMap::new();
    for affix in data::data().affixes.values().filter(|affix| {
        (runeword_group == Some(affix.group_id.as_str())
            || gear::affix_allowed(base, affix, show_all))
            && (show_all || gear::affix_element_fits(item, affix))
            && affix.description != NO_EFFECT
    }) {
        let has_tiers = gear::affix_tiers(&affix.id).len() > 1;
        let family = if has_tiers {
            &affix.group_id
        } else {
            &affix.id
        };
        families.entry(family).or_default().push(affix);
    }
    families.into_values().map(affix_choice).collect()
}

/// Picks the strongest tier; the roll slider then reaches the values of the others.
pub(crate) fn affix_choice(mut tiers: Vec<&'static Affix>) -> Choice {
    let strength = |affix: &Affix| affix.value_max.unwrap_or(f64::NEG_INFINITY);
    tiers.sort_by(|a, b| strength(a).total_cmp(&strength(b)).then(a.id.cmp(&b.id)));
    let strongest = tiers[tiers.len() - 1];
    let group = match strongest.kind {
        _ if gear::is_unholy_group(&strongest.group_id) => UNHOLY,
        Some(AffixKind::Prefix) => PREFIXES,
        Some(AffixKind::Suffix) => SUFFIXES,
        None => OTHER,
    };
    if tiers.len() == 1 {
        return Choice::effect(&strongest.id, &strongest.description)
            .named(&strongest.name)
            .group(group);
    }
    let names: Vec<_> = tiers.iter().map(|affix| affix.name.as_str()).collect();
    let count = ("count", tiers.len().to_string());
    Choice {
        keywords: names.join(" · "),
        ..Choice::effect(&strongest.id, &widest_effect(strongest))
            .note(trf("jewelry.tiers_count", &[count]))
            .group(group)
    }
}

/// The affix's text with the range its tiers reach together.
pub(crate) fn widest_effect(affix: &Affix) -> String {
    let tiers = gear::affix_tiers(&affix.id);
    let affix = tiers
        .into_iter()
        .find(|tier| tier.value_min.is_some() && tier.value_max.is_some())
        .unwrap_or(affix);
    let (Some(min), Some(max), Some((low, high))) = (
        affix.value_min,
        affix.value_max,
        gear::affix_roll_bounds(&affix.id, None),
    ) else {
        return affix.description.clone();
    };
    let number = |a: f64, b: f64| match (a.abs(), b.abs()) {
        (a, b) if a == b => a.to_string(),
        (a, b) => format!("[{a}-{b}]"),
    };
    let widest = replace_last(&affix.description, &number(min, max), &number(low, high));
    widest.unwrap_or_else(|| affix.description.clone())
}

fn crystals(base: &ItemBase) -> Vec<Choice> {
    data::data()
        .crystals
        .values()
        .filter(|crystal| {
            crystal.id != gear::ADD_SOCKET_CRYSTAL || gear::crystal_rolls_socket(base)
        })
        .map(|crystal| {
            let on_base = data::get_crystal_mod_on(base, &crystal.id);
            let effect = on_base.as_deref().unwrap_or(crystal);
            Choice::effect(&crystal.id, &effect.description).named(&crystal.name)
        })
        .collect()
}

fn augments(cx: &App) -> Vec<Choice> {
    let tone = theme::rarity_color("angelic", cx);
    data::data()
        .augments
        .values()
        .map(|augment| {
            Choice::new(&augment.id, &augment.name)
                .icon(presentation::augment_icon(&augment.id))
                .tone(tone)
                .detail(augment_summary(augment))
        })
        .collect()
}

fn augment_summary(augment: &AngelicAugment) -> String {
    let (Some(first), Some(last)) = (augment.levels.first(), augment.levels.last()) else {
        return String::new();
    };
    let mut stats: Vec<_> = last
        .stats
        .iter()
        .filter(|(key, _)| !(key.starts_with("max_") && key.ends_with("_stacks")))
        .collect();
    stats.sort_by_key(|(key, _)| *key);
    let lines: Vec<_> = stats
        .into_iter()
        .map(|(key, max)| {
            let min = first.stats.get(key).unwrap_or(max);
            item_tooltip::augment_stat_line(key, (*min, *max))
        })
        .collect();
    lines.join(" · ")
}

fn skills(accepts: impl Fn(&SkillSpec) -> bool) -> Vec<Choice> {
    let skills: Vec<_> = data::data()
        .skills_by_class
        .values()
        .flatten()
        .filter(|skill| accepts(skill))
        .collect();
    let has_classes = skills
        .windows(2)
        .any(|pair| pair[0].class_id != pair[1].class_id);
    let class = |id: &str| {
        let class = data::get_class(id).filter(|_| has_classes);
        class.map_or("", |class| class.name.as_str())
    };
    skills
        .iter()
        .map(|skill| Choice {
            keywords: class(&skill.class_id).to_owned(),
            ..Choice::new(&skill.id, &skill.name)
                .icon(crate::skills::skill_icon(&skill.class_id, &skill.id))
                .group(class(&skill.class_id))
        })
        .chain([Choice::none(tr("gear.no_skill"))])
        .collect()
}

fn elements() -> Vec<Choice> {
    let element = |element: &&str| {
        let name = ("element", element_label(element));
        Choice::new(*element, trf("gear.element_skills", &[name]))
    };
    ELEMENTS
        .iter()
        .map(element)
        .chain([Choice::none(tr("gear.no_element"))])
        .collect()
}

fn classes() -> Vec<Choice> {
    data::data()
        .classes
        .values()
        .map(|class| Choice::new(&class.id, &class.name))
        .chain([Choice::none(tr("gear.no_class"))])
        .collect()
}

impl GearView {
    pub(super) fn refresh_rows(&mut self, cx: &Context<Self>) {
        if matches!(self.picker, Picker::Items | Picker::Stash) {
            self.refresh_item_results(cx);
            return;
        }
        let rows = self.picker_choices(cx);
        self.choices.show(rows, &self.search.read(cx).value());
    }

    fn picker_choices(&self, cx: &App) -> Vec<Choice> {
        let Some(item) = &self.candidate else {
            return vec![];
        };
        let Some(base) = data::get_item(&item.base_id) else {
            return vec![];
        };
        match self.picker {
            Picker::Items | Picker::Stash => vec![],
            Picker::Socket(index) => {
                socketables(|id| item_tooltip::socket_stats(item, base, index, id))
            }
            Picker::Runeword => runewords(item, base, cx),
            Picker::Affix => affixes(item, base, self.show_all_affixes),
            Picker::Forge => crystals(base),
            Picker::Augment => augments(cx),
            Picker::RandomSkill | Picker::Subskill => {
                let class = self.session.read(cx).snapshot().class_id.as_deref();
                skills(|skill| selector_accepts_skill(self.picker, Some(base), class, skill))
            }
            Picker::AffixSkill(index) => {
                let worn = item.affixes.get(index);
                let affix = worn.and_then(|worn| data::get_affix(&worn.affix_id));
                skills(|skill| affix.is_some_and(|affix| accepts_skill(affix, &skill.id)))
            }
            Picker::RandomElement => elements(),
            Picker::Class => classes(),
        }
    }

    pub(super) fn editor_header(&self, cx: &Context<Self>) -> Div {
        let picking = self.can_leave_picker(cx);
        let slot = crate::gear_stash::slot_label(&self.slot);
        let title = match self.picker_title().filter(|_| picking) {
            Some(title) => format!("{slot} · {title}"),
            None => slot,
        };
        let target = self.picker_target().filter(|_| picking);
        modal_header(
            modal_eyebrow("gear-slot-eyebrow", tr("gear.slot")),
            title,
            target.map(SharedString::from),
            cx,
        )
    }

    fn candidate_base(&self) -> Option<&'static ItemBase> {
        data::get_item(&self.candidate.as_ref()?.base_id)
    }

    fn picker_target(&self) -> Option<String> {
        let item = self.candidate.as_ref()?;
        let base = self.candidate_base()?;
        Some(match self.picker {
            Picker::Socket(index) => {
                let kind = if is_rainbow_socket(item, base, index) {
                    tr("gear.rainbow_socket")
                } else {
                    tr("gear.normal_socket")
                };
                format!("{} · {kind}", base.name)
            }
            _ => base.name.clone(),
        })
    }

    fn picker_title(&self) -> Option<String> {
        let title = match self.picker {
            Picker::Items | Picker::Stash => return None,
            Picker::Socket(index) => {
                return Some(trf("gear.socket_number", &[("n", (index + 1).to_string())]));
            }
            Picker::Runeword => tr("gear.runeword_presets"),
            Picker::RandomElement => tr("gear.random_skill_element"),
            Picker::RandomSkill | Picker::AffixSkill(_) => tr("gear.random_skill"),
            Picker::Subskill => tr("gear.subskill_bonus"),
            Picker::Class => tr("gear.class_bonus"),
            Picker::Forge => tr("gear.satanic_crystal"),
            Picker::Augment => tr("gear.angelic_augment"),
            Picker::Affix if self.candidate_base().is_some_and(is_unholy_slot) => {
                tr("gear.unholy_affix")
            }
            Picker::Affix => tr("gear.suggest.kind_affix"),
        };
        Some(title.to_owned())
    }

    pub(super) fn choice_picker(&self, cx: &Context<Self>) -> Div {
        let choose_group = cx.listener(|this, group: &Option<&'static str>, window, cx| {
            this.choices.group = *group;
            this.refresh_rows(cx);
            this.focus_search(window, cx);
            cx.notify();
        });
        let filters = (!self.picker.is_short())
            .then(|| self.choices.filters(choose_group, cx))
            .flatten();
        let rows = if self.choices.rows().is_empty() {
            no_rows(tr("gear.no_matches"), cx).into_any_element()
        } else {
            let row = cx.processor(Self::render_choice);
            list(self.choices.list.clone(), row)
                .size_full()
                .into_any_element()
        };
        list_page(
            [self.search_row(cx).into_any_element()]
                .into_iter()
                .chain(filters.map(IntoElement::into_any_element))
                .chain(self.pool_toggle(cx).map(IntoElement::into_any_element)),
            rows,
            cx,
        )
    }

    fn pool_toggle(&self, cx: &Context<Self>) -> Option<Checkbox> {
        if self.picker != Picker::Affix {
            return None;
        }
        let base = self.candidate_base()?;
        if base.random_affix_group_id.is_some() {
            return None;
        }
        let pool = gear::affix_pool_type(base)?;
        let label = pool.split_once(':').map_or_else(
            || pool.to_owned(),
            |(head, style)| format!("{style} {head}"),
        );
        Some(
            Checkbox::new("affixes-outside-pool")
                .label(trf("gear.all_affixes", &[("label", label)]))
                .checked(self.show_all_affixes)
                .on_click(cx.listener(|this, checked: &bool, _, cx| {
                    this.show_all_affixes = *checked;
                    this.refresh_rows(cx);
                    cx.notify();
                })),
        )
    }

    fn render_choice(
        &mut self,
        index: usize,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(choice) = self.choices.rows().get(index) else {
            return div().into_any_element();
        };
        let id = choice.id.clone();
        let selected = self.current_pick().as_ref() == Some(&choice.id);
        let highlighted = self.choices.cursor == Some(index);
        let row = if matches!(self.picker, Picker::Socket(_)) {
            socketable_row(choice, selected, highlighted, cx)
        } else {
            choice_row(choice, self.choices.has_icons, selected, highlighted, cx)
        };
        let row = self
            .choice_card(choice, row, cx)
            .on_click(cx.listener(move |this, _, window, cx| this.pick(&id, window, cx)));
        self.choices.with_header(index, row, cx)
    }

    fn choice_card(&self, choice: &Choice, row: Stateful<Div>, cx: &App) -> Stateful<Div> {
        match self.picker {
            Picker::Augment => match data::get_augment(&choice.id) {
                Some(augment) => row.cursor_tooltip_view(item_tooltip::augment_tooltip(augment)),
                None => row,
            },
            Picker::Runeword => match self.with_runeword(&choice.id) {
                Some(item) => {
                    let inventory = &self.session.read(cx).snapshot().inventory;
                    row.cursor_tooltip_view(item_tooltip::item_tooltip(
                        item,
                        item_tooltip::equipped_ids(inventory),
                    ))
                }
                None => row,
            },
            Picker::Affix if !choice.keywords.is_empty() => {
                row.cursor_tooltip(choice.keywords.clone())
            }
            _ => row,
        }
    }

    fn with_runeword(&self, id: &str) -> Option<EquippedItem> {
        let mut item = self.candidate.clone()?;
        gear::apply_runeword(&mut item, id).ok()?;
        Some(item)
    }
}
