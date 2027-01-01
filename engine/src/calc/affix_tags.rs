//! One table (`data/affix-tags.json`) says which skill tags each tag-scoped
//! affix works with rank, damage and entity code all read it instead of
//! keeping their own tag lists.

use super::data;
use super::skills::{total_stat, Ranged, StatMap};
use super::types::AffixEffect;

/// Whether the skill counts as `need`; Season 11 [Hybrid] skills also count as Spell.
pub fn has_tag(tags: &[String], need: &str) -> bool {
    tags.iter()
        .any(|t| t == need || (need == "Spell" && t == "Hybrid"))
}

/// Stat keys of `effect` whose required tags the skill all carries, and none of the barred ones.
pub fn keys_for(effect: AffixEffect, tags: &[String]) -> Vec<&'static str> {
    data::affix_tags()
        .iter()
        .filter(|(_, def)| {
            def.effect == effect
                && def.tags.iter().all(|need| has_tag(tags, need))
                && !def.not.iter().any(|bar| has_tag(tags, bar))
        })
        .map(|(key, _)| key.as_str())
        .collect()
}

pub fn sum_for(effect: AffixEffect, tags: &[String], stats: &StatMap) -> Ranged {
    keys_for(effect, tags).iter().fold((0.0, 0.0), |acc, key| {
        let v = total_stat(stats, key);
        (acc.0 + v.0, acc.1 + v.1)
    })
}

/// The entity kind this skill fields: "Sentry", "Summon" or "Guardian" - three
/// separate things, never interchangeable.
pub fn entity_tag_for(tags: &[String]) -> Option<&'static str> {
    data::affix_tags()
        .values()
        .find(|def| {
            def.effect == AffixEffect::AttackSpeed
                && def.tags.iter().all(|need| has_tag(tags, need))
        })
        .and_then(|def| def.tags.first())
        .map(|t| t.as_str())
}

pub fn is_entity(tags: &[String]) -> bool {
    entity_tag_for(tags).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    fn stats(pairs: &[(&str, f64)]) -> StatMap {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), (*v, *v)))
            .collect::<HashMap<_, _>>()
    }

    #[test]
    fn rank_keys_need_the_tag() {
        assert_eq!(
            keys_for(AffixEffect::Rank, &tags(&["Spell", "Sentry"])),
            vec!["sentry_skills"]
        );
        assert!(keys_for(AffixEffect::Rank, &tags(&["Spell"])).is_empty());
    }

    #[test]
    fn compound_keys_need_every_tag() {
        let both = tags(&["Spell", "Area of Effect"]);
        assert!(keys_for(AffixEffect::Damage, &both).contains(&"spell_aoe_damage"));
        assert!(
            !keys_for(AffixEffect::Damage, &tags(&["Spell"])).contains(&"spell_aoe_damage"),
            "Spell alone must not pick up the Spell+AoE affix"
        );
    }

    #[test]
    fn hybrid_attacks_take_spell_keys() {
        let hybrid = tags(&["Attack", "Melee", "Hybrid"]);
        assert!(keys_for(AffixEffect::TotalDamage, &hybrid).contains(&"spell_damage_more"));
        assert_eq!(
            keys_for(AffixEffect::TotalDamage, &tags(&["Attack", "Melee"])),
            ["damage"]
        );
        assert!(!has_tag(&hybrid, "Ranged"));
    }

    #[test]
    fn sum_adds_every_matching_key() {
        let s = stats(&[("sentry_damage", 30.0), ("explosion_damage", 20.0)]);
        assert_eq!(
            sum_for(AffixEffect::Damage, &tags(&["Sentry", "Explosion"]), &s),
            (50.0, 50.0)
        );
        assert_eq!(
            sum_for(AffixEffect::Damage, &tags(&["Sentry"]), &s),
            (30.0, 30.0)
        );
    }

    #[test]
    fn a_total_bonus_multiplies_its_own_key_and_not_the_sum() {
        let s = stats(&[
            ("ranged_projectile_damage", 100.0),
            ("ranged_projectile_damage_more", 50.0),
            ("explosion_damage", 40.0),
        ]);
        let skill = tags(&["Ranged", "Projectile", "Explosion"]);
        assert_eq!(sum_for(AffixEffect::Damage, &skill, &s), (190.0, 190.0));
    }

    #[test]
    fn entity_tags_are_the_ones_with_an_attack_speed_key() {
        assert_eq!(entity_tag_for(&tags(&["Spell", "Sentry"])), Some("Sentry"));
        assert_eq!(entity_tag_for(&tags(&["Summon"])), Some("Summon"));
        assert_eq!(entity_tag_for(&tags(&["Guardian"])), Some("Guardian"));
        assert_eq!(entity_tag_for(&tags(&["Spell", "Projectile"])), None);
        assert!(is_entity(&tags(&["Sentry"])));
    }
}
