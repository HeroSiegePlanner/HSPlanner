//! Affixes that roll a skill: ranks of one, or a chance to cast it.
use super::affix::rolled_affix_value_with_stars;
use super::data;
use super::rank::RANDOM_SKILL_NAME;
use super::types::{Affix, AffixProc, EquippedAffix, ItemProcSpec};
use std::borrow::Cow;

const RANKS: &str = "item_granted_skill_rank";

fn proc_of(affix: &Affix) -> Option<&'static AffixProc> {
    data::data().affix_procs.get(&affix.group_id)
}

fn raises_a_skill(affix: &Affix) -> bool {
    affix.stat_key.as_deref() == Some(RANKS)
}

pub fn rolls_a_skill(affix: &Affix) -> bool {
    raises_a_skill(affix) || proc_of(affix).is_some()
}

/// Whether the affix can roll this skill.
pub fn accepts_skill(affix: &Affix, skill_id: &str) -> bool {
    match proc_of(affix) {
        Some(proc) => proc.skills.iter().any(|id| id == skill_id),
        None => raises_a_skill(affix) && data::skill_name_by_id(skill_id).is_some(),
    }
}

/// Lowest and highest chance of an affix that casts a skill.
pub fn chance_range(affix: &Affix) -> Option<(f64, f64)> {
    Some(proc_of(affix)?.chance)
}

/// The chance as a worn affix keeps it: one the game rolls, or nothing for the highest.
pub fn kept_chance(affix: &Affix, chance: f64) -> Option<f64> {
    let (lowest, highest) = chance_range(affix)?;
    let chance = chance.round().clamp(lowest, highest);
    (chance != highest).then_some(chance)
}

/// The chance the worn affix rolled, out of 100.
pub fn rolled_chance(affix: &Affix, worn: &EquippedAffix) -> Option<f64> {
    let (_, highest) = chance_range(affix)?;
    Some(worn.chance.unwrap_or(highest))
}

/// The affix with its skill and chance in the text; `unrolled` stands for a skill not picked yet.
pub fn as_rolled<'a>(affix: &'a Affix, worn: &EquippedAffix, unrolled: &str) -> Cow<'a, Affix> {
    if !rolls_a_skill(affix) {
        return Cow::Borrowed(affix);
    }
    let picked = worn.skill_id.as_deref().and_then(data::skill_name_by_id);
    let mut rolled = affix.clone();
    if let (Some(chance), Some((_, text))) = (
        rolled_chance(affix, worn),
        affix.description.split_once('%'),
    ) {
        rolled.description = format!("{chance}%{text}");
    }
    rolled.description = rolled
        .description
        .replace(RANDOM_SKILL_NAME, picked.unwrap_or(unrolled));
    Cow::Owned(rolled)
}

fn rolled_level(affix: &Affix, worn: &EquippedAffix, stars: Option<f64>) -> f64 {
    let rolled = rolled_affix_value_with_stars(affix, worn.roll, stars);
    worn.custom_value.unwrap_or(rolled).round()
}

/// The skill the worn affix raises, with its ranks.
pub fn raised(worn: &EquippedAffix, stars: Option<f64>) -> Option<(&'static str, f64)> {
    let affix = data::get_affix(&worn.affix_id).filter(|affix| raises_a_skill(affix))?;
    let skill = data::skill_name_by_id(worn.skill_id.as_deref()?)?;
    Some((skill, rolled_level(affix, worn, stars)))
}

/// The cast the worn affix adds to its item.
pub fn cast(worn: &EquippedAffix, stars: Option<f64>) -> Option<ItemProcSpec> {
    let affix = data::get_affix(&worn.affix_id)?;
    let skill = data::skill_name_by_id(worn.skill_id.as_deref()?)?;
    Some(ItemProcSpec {
        trigger: proc_of(affix)?.trigger.clone(),
        chance: rolled_chance(affix, worn)?,
        target: Some(skill.to_owned()),
        cast_level: Some(rolled_level(affix, worn, stars) as u32),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::affix::rolled_affix_value_with_stars;
    use crate::calc::build::item_cast_toggle_key;
    use crate::calc::commands::BuildPerformanceInput;
    use crate::calc::data;
    use crate::calc::planner::{evaluate, PlannerInput};
    use crate::calc::rank::aggregate_item_skill_bonuses;
    use crate::calc::types::EquippedItem;
    use std::collections::HashMap;

    const SWORD: &str = "base_sword_scimitar";
    const BRUTE: &str = "chance_when_striking_to_cast_x_level_x_t5_brute_s";
    const WEAK_BRUTE: &str = "chance_when_striking_to_cast_x_level_x_t1_brute_s";
    const JUGGERNAUT: &str = "chance_when_struck_to_cast_x_level_x_t1_juggernaut_s";
    const ATLANTIS: &str = "to_x_t4_atlantis";

    fn rolled(affix_id: &str, skill_id: Option<&str>, chance: Option<f64>) -> EquippedAffix {
        EquippedAffix {
            affix_id: affix_id.into(),
            roll: 1.,
            skill_id: skill_id.map(Into::into),
            chance,
            ..Default::default()
        }
    }

    #[test]
    fn a_picked_skill_gains_the_ranks_of_its_affix() {
        let ranks = |skill_id: Option<&str>, stars: u32| {
            let belt = EquippedItem {
                base_id: "belts_normal_sash".into(),
                stars: Some(stars),
                affixes: vec![rolled(ATLANTIS, skill_id, None)],
                ..Default::default()
            };
            let inventory = HashMap::from([("belt".to_string(), belt)]);
            aggregate_item_skill_bonuses(&inventory, &data::data().items)
        };
        assert_eq!(ranks(Some("meteor"), 0).get("meteor"), Some(&(6., 6.)));
        // A star counts 1.75 times on grade C: 6 + 0.6 × 8.75.
        assert_eq!(ranks(Some("meteor"), 5).get("meteor"), Some(&(11., 11.)));
        assert!(ranks(None, 5).is_empty());
        assert!(ranks(Some("no_such_skill"), 5).is_empty());
    }

    /// Proc DPS of a Jotunn whose sword casts Meteor, while he strikes with Frost Sunder.
    fn proc_dps(affix: EquippedAffix, is_on: bool) -> f64 {
        let sword = EquippedItem {
            base_id: SWORD.into(),
            affixes: vec![affix],
            ..Default::default()
        };
        let build = BuildPerformanceInput {
            class_id: Some("jotunn".into()),
            level: 50,
            inventory: HashMap::from([("weapon".to_string(), sword)]),
            skill_ranks: HashMap::from([("frost_sunder".to_string(), 10)]),
            main_skill_id: Some("frost_sunder".into()),
            proc_toggles: HashMap::from([(item_cast_toggle_key(SWORD, "meteor"), is_on)]),
            ..Default::default()
        };
        let input = PlannerInput {
            active_skill_ids: vec!["frost_sunder".into()],
            build,
            ..Default::default()
        };
        evaluate(&input).current.proc_dps_max
    }

    #[test]
    fn a_weapon_casts_the_picked_skill_at_the_level_and_chance_it_rolled() {
        let highest = proc_dps(rolled(BRUTE, Some("meteor"), None), true);
        assert!(highest > 0.);
        assert_eq!(proc_dps(rolled(BRUTE, Some("meteor"), None), false), 0.);
        assert_eq!(proc_dps(rolled(BRUTE, None, None), true), 0.);

        // Half of the highest chance, 8 %.
        let half = proc_dps(rolled(BRUTE, Some("meteor"), Some(4.)), true);
        assert!((highest / half - 2.).abs() < 1e-9, "{highest} and {half}");
        let weak = proc_dps(rolled(WEAK_BRUTE, Some("meteor"), None), true);
        assert!(0. < weak && weak < highest, "{weak} and {highest}");
    }

    #[test]
    fn casts_roll_the_chances_levels_and_skills_of_the_game() {
        for (family, trigger, chance, event, skills) in [
            ("casting", "on_cast", (5., 20.), "Casting", 45),
            ("attacking", "on_attack", (5., 20.), "Attacking", 45),
            ("striking", "on_hit", (3., 8.), "Striking", 46),
            ("struck", "when_struck", (3., 6.), "Struck", 51),
        ] {
            let family = format!("chance_when_{family}_to_cast_x_level_x");
            let proc = &data::data().affix_procs[&family];
            assert_eq!((proc.trigger.as_str(), proc.chance), (trigger, chance));
            assert_eq!(proc.skills.len(), skills, "{family}");
            for skill in &proc.skills {
                assert!(data::skill_name_by_id(skill).is_some(), "{skill}");
            }

            let affixes = data::data().affixes.values();
            let mut tiers: Vec<_> = affixes.filter(|row| row.group_id == family).collect();
            tiers.sort_by_key(|row| row.tier);
            let texts: Vec<_> = tiers.iter().map(|row| row.description.clone()).collect();
            let levels = ["[3-6]", "[5-10]", "10", "[15-30]", "[20-50]"].map(|level| {
                let (low, high) = chance;
                format!("[{low}-{high}]% Chance when {event} to cast Random Skill Level {level}")
            });
            assert_eq!(texts, levels);
            // Five stars raise the level by 15 %: 57.5, rounded down.
            assert_eq!(rolled_affix_value_with_stars(tiers[4], 1., Some(5.)), 57.);
        }
    }

    #[test]
    fn the_text_names_the_skill_and_the_chance_it_rolled() {
        let text = |id: &str, skill_id, chance| {
            let affix = data::get_affix(id).unwrap();
            let rolled = as_rolled(affix, &rolled(id, skill_id, chance), "a skill");
            rolled.description.clone()
        };
        assert_eq!(text(ATLANTIS, Some("meteor"), None), "+[2-6] to Meteor");
        assert_eq!(text(ATLANTIS, None, None), "+[2-6] to a skill");
        assert_eq!(
            text(JUGGERNAUT, Some("comet"), Some(4.)),
            "4% Chance when Struck to cast Comet Level [3-6]"
        );
        assert_eq!(
            text(JUGGERNAUT, None, None),
            "6% Chance when Struck to cast a skill Level [3-6]"
        );
        assert_eq!(
            text("1_5_to_strength_t3_force", None, None),
            "+[5-15] to Strength"
        );
    }
}
