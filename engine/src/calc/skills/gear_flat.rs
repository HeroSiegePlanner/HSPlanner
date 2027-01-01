//! The gear's flat elemental damage, which a weapon swing and a summon's attack carry beside their
//! own hit: no percent of the skill raises it.
use std::collections::HashMap;

use super::calculation::{number, range, stat_inputs, CalculationStep};
use super::damage::element_keys;
use super::{collect_extra_damage_with_scoped, r_max, rg, ConditionMap, Ranged, Skill, StatMap};

/// What a hit of one skill reads about its build and its target.
pub(crate) struct Target<'a> {
    pub skill: &'a Skill,
    pub stats: &'a StatMap,
    pub scoped: &'a StatMap,
    pub enemy_conditions: &'a ConditionMap,
    pub enemy_resistances: &'a HashMap<String, f64>,
    /// `elemental_break_on_strike` or `elemental_break_on_spell`.
    pub break_key: &'static str,
}

pub(crate) struct ElementTarget {
    pub resistance_mult: f64,
    pub elemental_break: f64,
    pub element_break: f64,
    pub damage_taken: f64,
}

#[derive(Default)]
pub(crate) struct FlatDamage {
    /// Before the target: what an ailment takes its share of.
    pub raw: Ranged,
    pub hit: Ranged,
    pub average: Ranged,
    pub steps: Vec<CalculationStep>,
}

impl ElementTarget {
    pub(crate) fn mult(&self) -> f64 {
        let breaks = self.elemental_break + self.element_break + self.damage_taken;
        self.resistance_mult * (1.0 + breaks / 100.0)
    }
}

impl Target<'_> {
    fn total(&self, key: &str) -> f64 {
        r_max(rg(self.stats, key)) + r_max(rg(self.scoped, key))
    }

    /// The resistance and breaks an element of a weapon hit meets.
    pub(crate) fn element(&self, element: &str) -> ElementTarget {
        let keys = element_keys(element).expect("element keys");
        let resistance = self.enemy_resistances.get(element).copied().unwrap_or(0.0);
        let ignored = (self.total(keys.ignore_res)
            + self.total(keys.legacy_ignore_res)
            + self.total("enemy_all_resist"))
        .clamp(0.0, 100.0);
        let break_key = format!("{element}_break");
        let broken = self.enemy_conditions.get(&break_key) == Some(&true);
        ElementTarget {
            resistance_mult: (1.0 - resistance * (1.0 - ignored / 100.0) / 100.0).max(0.0),
            elemental_break: (self.total("elemental_break") + self.total(self.break_key)).max(0.0),
            element_break: if broken {
                self.total(&break_key).max(0.0)
            } else {
                0.0
            },
            // As on an elemental hit, the subtree's damage taken joins the elemental break sum.
            damage_taken: r_max(rg(self.scoped, "enemy_damage_taken_increased")).max(0.0),
        }
    }

    /// Flat damage of `elements` as hits of their own. `total` is Total Damage, which raises a
    /// swing's flat damage and not a summon's; `crit` is their average critical multiplier.
    pub(crate) fn flat_damage<'t>(
        &self,
        elements: impl IntoIterator<Item = &'t str>,
        total: Ranged,
        crit: f64,
    ) -> FlatDamage {
        let mut flat = FlatDamage::default();
        for element in elements {
            let key = format!("additive_{element}_damage");
            let gear = rg(self.stats, &key);
            if gear == (0.0, 0.0) {
                continue;
            }
            let (extra, _) = collect_extra_damage_with_scoped(
                self.stats,
                self.scoped,
                self.skill,
                self.enemy_conditions,
                Some(element),
            );
            let target = self.element(element).mult();
            let raw = (gear.0 * total.0, gear.1 * total.1);
            let hit = (raw.0 * extra * target, raw.1 * extra * target);
            let add = |sum: Ranged, part: Ranged| (sum.0 + part.0, sum.1 + part.1);
            flat.raw = add(flat.raw, raw);
            flat.hit = add(flat.hit, hit);
            flat.average = add(flat.average, (hit.0 * crit, hit.1 * crit));
            stat_inputs(&mut flat.steps, self.stats, [key]);
            flat.steps.push(CalculationStep::new(
                format!("Flat {element} damage of the gear"),
                format!(
                    "{} × {} Total Damage × {} target modifiers; no skill percent raises it",
                    range(gear),
                    range(total),
                    number(extra * target)
                ),
                hit,
            ));
        }
        flat
    }
}
