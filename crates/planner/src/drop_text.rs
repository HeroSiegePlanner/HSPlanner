//! Where the game drops a thing, in words: for the drop list and the item tooltips.
use hsplanner_engine::calc::drops::DropSource;
use hsplanner_ui::i18n::{tr, trf};
use hsplanner_ui::numbers::number;
use std::collections::BTreeMap;

/// Zones, side areas and boss dungeons, in every act.
const AREAS_OF_AN_ACT: usize = 7;

/// "1 in N" of what isn't tied to a chest, a boss or a quest.
pub(crate) fn general_odds(source: &DropSource) -> Option<String> {
    let base = source.base.filter(|_| source.only.is_empty());
    base.map(odds_text)
}

/// Its places with better odds, or the only chests, bosses or quests that give it.
pub(crate) fn source_lines(source: &DropSource) -> Vec<(String, String)> {
    let only: Vec<_> = source.only.iter().map(|from| name("from", from)).collect();
    let only = (!only.is_empty()).then(|| {
        let odds = source.base.map(odds_text);
        (only.join(", "), odds.unwrap_or_default())
    });
    let mut lines: Vec<_> = only.into_iter().chain(place_lines(source)).collect();
    if let Some(boss) = &source.boss {
        lines.extend(boss.odds().map(|(difficulty, odds)| {
            let boss = name("boss", &boss.id).to_owned();
            (
                trf(&format!("gear.drops.kill.{difficulty}"), &[("boss", boss)]),
                trf("gear.drops.kills", &[("count", number(odds, 1))]),
            )
        }));
    }
    lines
}

/// The names of every place it lists, also of those that `source_lines` sums up as an act.
pub(crate) fn place_names(source: &DropSource) -> impl Iterator<Item = &'static str> {
    source.places().map(|(place, _)| name("place", place))
}

/// A line for each act and one for its boss dungeons, or the act alone when all of it counts.
fn place_lines(source: &DropSource) -> Vec<(String, String)> {
    let mut lines: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for (place, odds) in source.places() {
        let act = place.split_once('.').map(|(act, area)| {
            let areas = source.places().filter(|(place, _)| place.starts_with(act));
            let label = if areas.count() == AREAS_OF_AN_ACT {
                "gear.drops.whole_act"
            } else if area == "bossdungeons" {
                "gear.drops.act_bosses"
            } else {
                "gear.drops.act"
            };
            (act.trim_start_matches("act"), label)
        });
        let names = lines.entry((act, odds)).or_default();
        names.push(name("place", place));
    }
    lines
        .into_iter()
        .map(|((act, odds), names)| {
            let places = names.join(", ");
            let text = match act {
                Some((number, label)) => {
                    trf(label, &[("number", number.to_owned()), ("places", places)])
                }
                None => places,
            };
            (text, odds_text(odds))
        })
        .collect()
}

fn name(kind: &str, id: &str) -> &'static str {
    tr(&format!("gear.drops.{kind}.{id}"))
}

fn odds_text(odds: u32) -> String {
    trf("gear.drops.odds", &[("count", number(f64::from(odds), 0))])
}

#[cfg(test)]
mod tests {
    use super::*;
    use hsplanner_engine::calc::data::{data, get_drop_source};
    use hsplanner_ui::i18n::tr_or;
    use std::collections::BTreeSet;

    fn source(id: &str) -> &'static DropSource {
        get_drop_source(id).unwrap()
    }

    fn lines(id: &str) -> Vec<(String, String)> {
        source_lines(source(id))
    }

    fn line(text: &str, odds: &str) -> (String, String) {
        (text.to_owned(), odds.to_owned())
    }

    #[test]
    fn a_whole_act_goes_by_its_number() {
        let stone = "amulet_heroic_philosopher_s_stone";
        assert_eq!(
            general_odds(source(stone)).as_deref(),
            Some("1 in 4,967,580")
        );
        assert_eq!(lines(stone), [line("Act 3", "1 in 1,130,124")]);
    }

    #[test]
    fn parts_of_an_act_are_named_with_its_boss_dungeons_apart() {
        let lines = lines("axe_heroic_wraith_forged_cleaver");
        let names: Vec<_> = lines.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(
            names,
            [
                "Act 2: Snowy Mountains, Valley of Spirits, The Glacial Trail",
                "Act 2 boss dungeons: Chilling Cavern, Freezing Steppes, Chamber of Ice, Death’s Breach",
            ]
        );
    }

    #[test]
    fn a_boss_has_odds_per_kill_for_each_difficulty() {
        let colosseum = "amulet_heroic_amulet_of_colosseum";
        assert_eq!(general_odds(source(colosseum)), None);
        assert_eq!(
            lines(colosseum),
            [
                line("King Rakhul below Inferno", "1 in 24 kills"),
                line("King Rakhul on Inferno", "1 in 17.5 kills"),
            ]
        );
    }

    #[test]
    fn what_only_chests_give_has_its_odds_beside_them() {
        let compass = "amulet_heroic_compass_of_wealth";
        assert_eq!(general_odds(source(compass)), None);
        assert_eq!(
            lines(compass),
            [line(
                "Common Chest, Golden Chest, Crystal Chest",
                "1 in 382,250"
            )]
        );
    }

    #[test]
    fn a_quest_reward_names_the_quest() {
        assert_eq!(
            lines("charm_satanic_crow_s_feather"),
            [line("Quest “Murder of Crows”", "")]
        );
    }

    #[test]
    fn every_place_chest_and_boss_has_a_name() {
        for (id, source) in &data().drops {
            let places = source.places().map(|(place, _)| format!("place.{place}"));
            let only = source.only.iter().map(|from| format!("from.{from}"));
            let boss = source.boss.iter().flat_map(|boss| {
                let kills = boss
                    .odds()
                    .map(|(difficulty, _)| format!("kill.{difficulty}"));
                kills.chain([format!("boss.{}", boss.id)])
            });
            for key in places.chain(only).chain(boss) {
                assert!(
                    !tr_or(&format!("gear.drops.{key}"), "").is_empty(),
                    "{id}: {key}"
                );
            }
        }
    }

    #[test]
    fn no_two_lines_of_an_item_start_alike() {
        for (id, source) in &data().drops {
            let lines = source_lines(source);
            let starts: BTreeSet<_> = lines
                .iter()
                .map(|(text, _)| text.split(':').next())
                .collect();
            assert_eq!(starts.len(), lines.len(), "{id}: {lines:?}");
        }
    }
}
