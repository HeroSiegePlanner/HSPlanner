//! What a node adds to its skill for every 100 points of a stat (`stat × 0.01 × field %` in the
//! talent code), and the multiplier the subtree's own damage percents may carry.
use super::calculation::{number, range, scalar, CalculationStep};
use super::{r_max, r_min, rg, total_stat, AttrMap, Ranged, StatMap};

/// The percent of its own damage a node leaves to the rest of the subtree.
const MORE: &str = "subtree_damage_more";
const SUBTREE: &str = "subtree_damage";
/// The percents `MORE` scales.
const SUBTREES: [&str; 3] = [SUBTREE, "weapon_subtree_damage", "elemental_subtree_damage"];

/// Every key that reads a stat, resolved in this order: the compounding ones multiply what the
/// others leave.
pub const CONVERSIONS: &[(&str, Source, Mode)] = &[
    (
        "conversion_max_life",
        Source::Stat("life"),
        Mode::Adds(SUBTREE),
    ),
    (
        "subtree_damage_per_100_max_life",
        Source::Stat("life"),
        Mode::Adds(SUBTREE),
    ),
    // The grizzly node (`spirit_of_the_ent:12`) reads life in 500-point steps, as flat damage.
    (
        "conversion_max_life_per500",
        Source::Stat("life"),
        Mode::FlatPer500,
    ),
    (
        "conversion_energy",
        Source::Attribute("energy"),
        Mode::Adds(SUBTREE),
    ),
    (
        "skill_crit_damage_per_100_energy",
        Source::Attribute("energy"),
        Mode::Adds("skill_crit_damage"),
    ),
    (
        "conversion_strength",
        Source::Attribute("strength"),
        Mode::Adds(SUBTREE),
    ),
    (
        "weapon_subtree_damage_per_100_strength",
        Source::Attribute("strength"),
        Mode::Adds("weapon_subtree_damage"),
    ),
    (
        "conversion_vitality",
        Source::Attribute("vitality"),
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_dexterity",
        Source::Attribute("dexterity"),
        Mode::Adds(SUBTREE),
    ),
    (
        "subtree_damage_per_100_dexterity",
        Source::Attribute("dexterity"),
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_intelligence",
        Source::Attribute("intelligence"),
        Mode::Adds(SUBTREE),
    ),
    (
        "skill_crit_damage_per_100_intelligence",
        Source::Attribute("intelligence"),
        Mode::Adds("skill_crit_damage"),
    ),
    (
        "conversion_armor",
        Source::Attribute("armor"),
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_block_rating",
        Source::Stat("block_chance"),
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_explosion_aoe",
        Source::Stat("explosion_aoe"),
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_movement_speed",
        Source::Stat("movement_speed"),
        Mode::Adds(SUBTREE),
    ),
    (
        "subtree_damage_per_movement_speed",
        Source::Stat("movement_speed"),
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_summon_life",
        Source::Unresolved,
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_skill_damage",
        Source::OwnDamage,
        Mode::Adds(SUBTREE),
    ),
    (
        "conversion_max_mana",
        Source::Stat("mana"),
        Mode::Compounds(SUBTREE),
    ),
    (
        "conversion_damage_return",
        Source::Total("damage_return"),
        Mode::Compounds("elemental_subtree_damage"),
    ),
];

/// Where a `conversion_*` subtree note takes its value from.
pub enum Source {
    Attribute(&'static str),
    Stat(&'static str),
    /// A stat after its "Total" bonus.
    Total(&'static str),
    /// "A portion of the skill's own damage" — no external source.
    OwnDamage,
    /// Keys the build model cannot read (summon life); kept in the table so they are accounted
    /// for rather than resolving to something else.
    Unresolved,
}

pub enum Mode {
    /// Raises this skill-scoped percent.
    Adds(&'static str),
    /// Multiplies the part of the hit this skill-scoped percent scales, on top of the subtree.
    Compounds(&'static str),
    /// Flat damage per full 500 points of the source.
    FlatPer500,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Conversions {
    /// Added to the same slot as `flat_skill_damage`.
    pub flat: f64,
    /// Added to the same slot as `<element>_skill_damage`.
    pub skill_damage_pct: f64,
    /// Added to the skill-scoped percents.
    pub scoped: StatMap,
}

impl Conversions {
    /// The scoped stats a hit is calculated from.
    pub(crate) fn settle(&self, scoped: &StatMap) -> StatMap {
        let mut out = scoped.clone();
        for (key, gain) in &self.scoped {
            add(&mut out, key, *gain);
        }
        let more = rg(scoped, MORE);
        for key in SUBTREES.into_iter().filter(|_| more != (0.0, 0.0)) {
            let held = rg(&out, key);
            let scale = |held: f64, more: f64| held * (1.0 + more / 100.0).max(0.0);
            out.insert(key.into(), (scale(held.0, more.0), scale(held.1, more.1)));
        }
        out
    }
}

fn add(stats: &mut StatMap, key: &str, gain: Ranged) {
    let held = rg(stats, key);
    stats.insert(key.into(), (held.0 + gain.0, held.1 + gain.1));
}

/// Turns the owning skill's `conversion_*` subtree values into its damage slots. Every such key is
/// skill-scoped, so `scoped` is the only source.
pub(crate) fn resolve_with_calculation(
    scoped: &StatMap,
    attributes: &AttrMap,
    stats: &StatMap,
) -> (Conversions, Vec<CalculationStep>) {
    let mut trace = Vec::new();
    let mut out = Conversions::default();
    for (key, source, mode) in CONVERSIONS {
        let pct = rg(scoped, key);
        if r_max(pct) == 0.0 {
            continue;
        }
        let (label, value) = match source {
            Source::Attribute(label) => (*label, rg(attributes, label)),
            Source::Stat(label) => (*label, rg(stats, label)),
            Source::Total(label) => (*label, total_stat(stats, label)),
            Source::OwnDamage => {
                trace.push(CalculationStep::new(
                    *key,
                    "Own damage conversion → increased skill damage %",
                    pct,
                ));
                out.skill_damage_pct += r_max(pct);
                continue;
            }
            Source::Unresolved => {
                trace.push(CalculationStep::new(
                    *key,
                    "Source unavailable in the calculation model; contributes 0",
                    scalar(0.0),
                ));
                continue;
            }
        };
        let gain = (
            r_min(pct) * r_min(value).max(0.0) / 100.0,
            r_max(pct) * r_max(value).max(0.0) / 100.0,
        );
        let product = format!("{}% × {} {label} / 100", range(pct), range(value));
        let (expression, contribution) = match mode {
            Mode::Adds(target) => {
                add(&mut out.scoped, target, gain);
                (format!("{product} → {target}"), gain)
            }
            Mode::Compounds(target) => {
                let parts = [SUBTREE, target];
                let parts = &parts[..if *target == SUBTREE { 1 } else { 2 }];
                let held = parts.iter().fold((0.0, 0.0), |held: Ranged, key| {
                    let (own, gained) = (rg(scoped, key), rg(&out.scoped, key));
                    (held.0 + own.0 + gained.0, held.1 + own.1 + gained.1)
                });
                let gain = (
                    gain.0 * (1.0 + held.0 / 100.0),
                    gain.1 * (1.0 + held.1 / 100.0),
                );
                add(&mut out.scoped, target, gain);
                let on_top = format!("{product} × (1 + {}% / 100) → {target}", range(held));
                (on_top, gain)
            }
            Mode::FlatPer500 => {
                let flat = r_max(pct) * (r_max(value) / 500.0).floor();
                out.flat += flat;
                let steps = format!(
                    "{} × floor({} {label} / 500) → flat damage",
                    number(r_max(pct)),
                    number(r_max(value))
                );
                (steps, scalar(flat))
            }
        };
        trace.push(CalculationStep::new(*key, expression, contribution));
    }
    (out, trace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resolve(scoped: &StatMap, attributes: &AttrMap, stats: &StatMap) -> Conversions {
        super::resolve_with_calculation(scoped, attributes, stats).0
    }

    fn map(pairs: &[(&str, f64)]) -> StatMap {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), (*v, *v)))
            .collect()
    }

    #[test]
    fn a_stat_raises_the_subtree_damage_for_every_hundred_points() {
        let out = resolve(
            &map(&[("conversion_max_life", 10.0)]),
            &AttrMap::new(),
            &map(&[("life", 1000.0)]),
        );
        assert_eq!(out.scoped, map(&[("subtree_damage", 100.0)]));
        assert_eq!((out.flat, out.skill_damage_pct), (0.0, 0.0));
    }

    #[test]
    fn armor_reads_the_attribute_not_a_stat() {
        let out = resolve(
            &map(&[("conversion_armor", 10.0)]),
            &map(&[("armor", 2000.0)]),
            &map(&[("armor", 999_999.0)]),
        );
        assert_eq!(out.scoped["subtree_damage"], (200.0, 200.0));
    }

    #[test]
    fn a_range_of_the_stat_stays_a_range() {
        let stats = StatMap::from([("movement_speed".to_string(), (50.0, 100.0))]);
        let scoped = map(&[("subtree_damage_per_movement_speed", 10.0)]);
        let out = resolve(&scoped, &AttrMap::new(), &stats);
        assert_eq!(out.scoped["subtree_damage"], (5.0, 10.0));
    }

    #[test]
    fn life_in_steps_of_500_is_flat_damage() {
        let out = resolve(
            &map(&[("conversion_max_life_per500", 3.0)]),
            &AttrMap::new(),
            &map(&[("life", 1400.0)]),
        );
        assert_eq!(out.flat, 6.0);
        assert_eq!(out.scoped, StatMap::new());
    }

    #[test]
    fn own_damage_conversion_needs_no_source() {
        let out = resolve(
            &map(&[("conversion_skill_damage", 30.0)]),
            &AttrMap::new(),
            &StatMap::new(),
        );
        assert_eq!(out.skill_damage_pct, 30.0);
    }

    #[test]
    fn unresolved_sources_contribute_nothing() {
        let out = resolve(
            &map(&[("conversion_summon_life", 50.0)]),
            &AttrMap::new(),
            &map(&[("summon_life", 900.0)]),
        );
        assert_eq!(out, Conversions::default());
    }

    #[test]
    fn conversions_accumulate() {
        let out = resolve(
            &map(&[("conversion_max_life", 10.0), ("conversion_energy", 20.0)]),
            &map(&[("energy", 500.0)]),
            &map(&[("life", 1000.0)]),
        );
        assert_eq!(out.scoped["subtree_damage"], (200.0, 200.0));
    }

    #[test]
    fn mana_multiplies_what_the_rest_of_the_subtree_leaves() {
        let scoped = map(&[
            ("subtree_damage", 50.0),
            ("conversion_energy", 10.0),
            ("conversion_max_mana", 1.0),
        ]);
        let conversions = resolve(
            &scoped,
            &map(&[("energy", 500.0)]),
            &map(&[("mana", 2000.0)]),
        );
        // (1 + 50 % + 50 %) × (1 + 20 %).
        assert_eq!(conversions.settle(&scoped)["subtree_damage"].1, 140.0);
    }

    #[test]
    fn the_subtrees_multiplier_scales_its_percents_and_its_conversions() {
        let scoped = map(&[
            ("subtree_damage", 40.0),
            ("weapon_subtree_damage", 20.0),
            ("conversion_vitality", 10.0),
            ("subtree_damage_more", -25.0),
        ]);
        let conversions = resolve(&scoped, &map(&[("vitality", 400.0)]), &StatMap::new());
        let settled = conversions.settle(&scoped);
        assert_eq!(settled["subtree_damage"].1, 60.0);
        assert_eq!(settled["weapon_subtree_damage"].1, 15.0);
    }

    #[test]
    fn table_covers_every_conversion_key_in_game_config() {
        let declared: Vec<&str> = crate::calc::data::game_config()
            .stats
            .iter()
            .map(|s| s.key.as_str())
            .filter(|k| k.starts_with("conversion_"))
            .collect();
        for key in declared {
            assert!(
                CONVERSIONS.iter().any(|(k, _, _)| *k == key),
                "conversion table is missing {key}"
            );
        }
    }
}
