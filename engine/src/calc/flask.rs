//! What a drunk potion gives, out of its own amounts and affixes (`PotionUseFlask`).
use super::affix::rolled_affix_value;
use super::data;
use super::skills::Ranged;
use super::types::{EquippedItem, ItemBase};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlaskAmount {
    pub per_second: Ranged,
    /// Comes on top of the regeneration, which stays whole.
    pub at_once: Ranged,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlaskEffect {
    pub seconds: f64,
    pub life: Option<FlaskAmount>,
    pub mana: Option<FlaskAmount>,
}

/// `None` for a potion without an amount of Life or Mana, and for everything else.
// ponytail: leaves out the character's Increased Flask Life Regeneration, which no item page knows.
pub fn flask_effect(base: &ItemBase, item: Option<&EquippedItem>) -> Option<FlaskEffect> {
    let total = |key: &str| {
        let own = base.implicit.as_ref().and_then(|own| own.get(key));
        let pinned = item.and_then(|item| item.implicit_overrides.get(key));
        let own = match pinned {
            Some(&value) => (value, value),
            None => own.map(|value| value.as_ranged()).unwrap_or_default(),
        };
        let affixes = item.into_iter().flat_map(|item| &item.affixes);
        affixes.fold(own, |sum: Ranged, worn| {
            let affix = data::get_affix(&worn.affix_id);
            let affix = affix.filter(|affix| affix.stat_key.as_deref() == Some(key));
            let rolled = affix.map(|affix| rolled_affix_value(affix, worn.roll));
            let value = rolled.map_or(0., |rolled| worn.custom_value.unwrap_or(rolled));
            (sum.0 + value, sum.1 + value)
        })
    };
    let share = |key: &str| total(key).1 / 100.;
    let seconds = total("flask_duration").1 * (1. - share("flask_faster_regeneration"));
    let amount = |kind: &str| {
        let raised = 1. + share(&format!("flask_increased_{kind}"));
        let at_once = share(&format!("flask_instant_{kind}"));
        let given = total(&format!("flask_{kind}"));
        let given = (given.0 * raised, given.1 * raised);
        let part = |of: &dyn Fn(f64) -> f64| (of(given.0).ceil(), of(given.1).ceil());
        (given.1 > 0.).then(|| FlaskAmount {
            per_second: part(&|given| given / seconds),
            at_once: part(&|given| given * at_once),
        })
    };
    let (life, mana) = (amount("life"), amount("mana"));
    let gives = seconds > 0. && (life.is_some() || mana.is_some());
    gives.then_some(FlaskEffect {
        seconds,
        life,
        mana,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::types::EquippedAffix;

    fn potion(base_id: &str, affixes: &[&str]) -> EquippedItem {
        let rolled = |id: &&str| EquippedAffix {
            affix_id: id.to_string(),
            roll: 1.,
            ..Default::default()
        };
        EquippedItem {
            base_id: base_id.into(),
            affixes: affixes.iter().map(rolled).collect(),
            ..Default::default()
        }
    }

    fn drunk(item: &EquippedItem) -> FlaskEffect {
        flask_effect(data::get_item(&item.base_id).unwrap(), Some(item)).unwrap()
    }

    #[test]
    fn a_potion_spreads_its_amount_over_four_seconds() {
        let amount = |per_second| FlaskAmount {
            per_second,
            at_once: (0., 0.),
        };
        let life = drunk(&potion("potion_normal_lesser_life_potion", &[]));
        assert_eq!((life.seconds, life.mana), (4., None));
        assert_eq!(life.life, Some(amount((20., 47.))));
        let mana = drunk(&potion("potion_normal_lesser_mana_potion", &[]));
        assert_eq!((mana.seconds, mana.life), (4., None));
        assert_eq!(mana.mana, Some(amount((10., 17.))));
    }

    #[test]
    fn affixes_of_a_potion_change_what_it_gives() {
        let shared = [
            "17_faster_regeneration_t5_entangled",
            "potion_effect_duration_t5_ancient",
        ];
        for (kind, own) in [
            (
                "life",
                [
                    "life_regenerated_over_time_t5_flow",
                    "life_regeneration_increased_by_17_22_t5_consuming",
                    "19_of_life_regeneration_happens_instantly_t5_vital_funneled",
                ],
            ),
            (
                "mana",
                [
                    "mana_regenerated_over_time_t5_ether",
                    "mana_regeneration_increased_by_21_t5_lightburning",
                    "19_of_mana_regeneration_happens_instantly_t5_soul_funneled",
                ],
            ),
        ] {
            let mut item = potion(
                &format!("potion_normal_{kind}_potion"),
                &[&own[..], &shared[..]].concat(),
            );
            item.implicit_overrides = [(format!("flask_{kind}"), 225.)].into();
            let effect = drunk(&item);
            // (225 + 500) doubled, over (4 + 5) seconds that are 60% shorter.
            assert_eq!(effect.seconds, 3.6, "{kind}");
            let amounts = [effect.life, effect.mana];
            let given: Vec<_> = amounts.into_iter().flatten().collect();
            let expected = FlaskAmount {
                per_second: (403., 403.),
                at_once: (1450., 1450.),
            };
            assert_eq!(given, [expected], "{kind}");
        }
    }

    #[test]
    fn only_potions_with_an_amount_give_life_or_mana() {
        for id in ["potion_satanic_radbull", "belts_normal_sash"] {
            assert_eq!(
                flask_effect(data::get_item(id).unwrap(), None),
                None,
                "{id}"
            );
        }
    }

    #[test]
    fn common_potions_match_the_game() {
        for (size, grade, life, mana, charges) in [
            ("Lesser ", "D", (80., 185.), (40., 65.), (5., 8.)),
            ("Minor ", "D", (125., 425.), (60., 85.), (5., 8.)),
            ("", "C", (225., 750.), (150., 250.), (5., 8.)),
            ("Large ", "C", (375., 1000.), (185., 300.), (5., 8.)),
            ("Greater ", "B", (600., 1500.), (350., 600.), (5., 10.)),
            ("Superior ", "A", (1450., 2200.), (550., 900.), (6., 12.)),
            ("Colossal ", "S", (1800., 2550.), (850., 1350.), (6., 15.)),
            ("Eternal ", "S", (2400., 3750.), (1250., 2400.), (12., 18.)),
        ] {
            for (kind, stat, amount) in [("Life", "flask_life", life), ("Mana", "flask_mana", mana)]
            {
                let name = format!("{size}{kind} Potion");
                let base = data::data().items.values().find(|base| base.name == name);
                let base = base.unwrap_or_else(|| panic!("no {name}"));
                assert_eq!(base.grade.as_deref(), Some(grade), "{name}");
                let own = base.implicit.as_ref().unwrap();
                let own: std::collections::BTreeMap<_, _> = own
                    .iter()
                    .map(|(key, value)| (key.as_str(), value.as_ranged()))
                    .collect();
                let expected = [
                    (stat, amount),
                    ("flask_charges", charges),
                    ("flask_duration", (4., 4.)),
                ];
                assert_eq!(own, expected.into(), "{name}");
            }
        }
    }
}
