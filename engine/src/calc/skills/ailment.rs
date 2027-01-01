use super::calculation::{number, scalar, CalculationStep};
use std::collections::HashMap;

use super::{r_max, rg, StatMap};
use crate::calc::stats::diminished_value;
use crate::calc::types::DiminishDef;

/// How long an application lasts; the next one replaces it.
const DURATION_SECS: f64 = 5.0;
const SHORTEST_TICK_SECS: f64 = 1.0 / 60.0;

// Season 11: DoT frequency diminishes past 50% with a power of 0.75.
const DOT_FREQUENCY_DIMINISH: DiminishDef = DiminishDef {
    threshold: 50.0,
    power: 0.75,
    cap: None,
};

/// Ailments the engine models as damage over time; `state` matches the
/// `proc.appliesStates` spelling used by subskill trees. Rabies is a stacking
/// physical break in the game, not damage over time.
pub const AILMENTS: &[Ailment] = &[
    Ailment {
        state: "burning",
        element: "fire",
        damage_key: "increased_burning_damage",
        frequency_key: None,
        chance_key: Some("chance_inflict_burning"),
    },
    Ailment {
        state: "bleeding",
        element: "physical",
        damage_key: "increased_bleeding_damage",
        frequency_key: Some("increased_bleeding_frequency"),
        chance_key: Some("chance_inflict_bleeding"),
    },
    Ailment {
        state: "poisoned",
        element: "poison",
        damage_key: "increased_poisoned_damage",
        frequency_key: Some("increased_poisoned_frequency"),
        chance_key: Some("chance_inflict_poisoned"),
    },
    Ailment {
        state: "stasis",
        element: "lightning",
        damage_key: "increased_stasis_damage",
        frequency_key: None,
        chance_key: Some("chance_inflict_stasis"),
    },
    Ailment {
        state: "frostbite",
        element: "cold",
        damage_key: "increased_frost_bite_damage",
        frequency_key: None,
        chance_key: None,
    },
    Ailment {
        state: "shadow_burn",
        element: "arcane",
        damage_key: "increased_shadow_burning_damage",
        frequency_key: None,
        chance_key: None,
    },
    Ailment {
        state: "permafrost",
        element: "cold",
        damage_key: "increased_permafrost_damage",
        frequency_key: None,
        chance_key: None,
    },
];

pub struct Ailment {
    pub state: &'static str,
    pub element: &'static str,
    pub damage_key: &'static str,
    pub frequency_key: Option<&'static str>,
    pub chance_key: Option<&'static str>,
}

/// One roll a contact makes to apply an ailment, and the share of the raw hit
/// (before crit, target conditions and resistance) every tick then deals.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Application {
    pub state: String,
    pub chance: f64,
    pub share: f64,
}

fn total_pct(stats: &StatMap, scoped: &StatMap, key: &str) -> f64 {
    r_max(rg(stats, key)) + r_max(rg(scoped, key))
}

/// Part of the time a target hit evenly `rate` times a second carries the effect.
fn uptime(chance: f64, rate: f64) -> f64 {
    let hits = rate * DURATION_SECS;
    1.0 - (1.0 - chance).powf(hits.floor()) * (1.0 - chance * hits.fract())
}

/// DPS from every ailment this build inflicts on the target it already hits.
/// `sources` are raw contacts with their rate a second: they share the target's one
/// stack, so the latest application replaces the previous one and their damage is
/// weighted by rate. `chance_inflict_*` applies the whole hit, a node its own share.
pub(crate) fn ailment_calculation(
    sources: &[(f64, f64)],
    stats: &StatMap,
    scoped: &StatMap,
    applications: &[Application],
    enemy_resistances: &HashMap<String, f64>,
    target_dot_immune: bool,
) -> (f64, Vec<CalculationStep>) {
    let mut trace = Vec::new();
    let landing = || (sources.iter()).filter(|(hit, rate)| *hit > 0.0 && *rate > 0.0);
    let rate: f64 = landing().map(|(_, rate)| rate).sum();
    if rate <= 0.0 {
        return (0.0, trace);
    }
    let hit = landing().map(|(hit, rate)| hit * rate).sum::<f64>() / rate;
    if landing().count() > 1 {
        trace.push(CalculationStep::new(
            "Replacing ailment source estimate",
            format!("Latest application replaces the previous one; shared uptime uses {} total contacts/s. Source damage is weighted by contact rate; exact arrival order is not simulated", number(rate)),
            scalar(hit),
        ));
    }
    let all_damage = total_pct(stats, scoped, "ailment_damage_all");
    let all_frequency = total_pct(stats, scoped, "increased_ailment_frequency");
    let added_share = total_pct(stats, scoped, "skill_damage_to_ailments") / 100.0;
    let crit_chance = total_pct(stats, scoped, "ailment_crit_chance").clamp(0.0, 100.0) / 100.0;
    let crit = 1.0 + crit_chance * total_pct(stats, scoped, "ailment_crit_damage") / 100.0;

    let total: f64 = AILMENTS
        .iter()
        .map(|a| {
            let from_stat = a.chance_key.map_or(0.0, |k| total_pct(stats, scoped, k));
            let rolls = (applications.iter())
                .filter(|roll| roll.state == a.state)
                .map(|roll| (roll.chance, roll.share))
                .chain([(from_stat / 100.0, 1.0)])
                .map(|(chance, share)| (chance.clamp(0.0, 1.0), share));
            let (missed, expected) = rolls.fold((1.0, 0.0), |(missed, sum), (chance, share)| {
                (missed * (1.0 - chance), sum + chance * share)
            });
            let chance = 1.0 - missed;
            if chance <= 0.0 {
                return 0.0;
            }
            let share = expected / chance + added_share;
            let carried = uptime(chance, rate);
            let damage_pct = total_pct(stats, scoped, a.damage_key) + all_damage;
            let frequency_pct = diminished_value(
                a.frequency_key.map_or(0.0, |k| total_pct(stats, scoped, k)) + all_frequency,
                &DOT_FREQUENCY_DIMINISH,
            );
            let period = (1.0 - frequency_pct / 100.0).max(SHORTEST_TICK_SECS);
            let ignored = super::damage::element_keys(a.element)
                .map_or(0.0, |keys| r_max(rg(stats, keys.ignore_res)).min(100.0));
            let resisted = enemy_resistances.get(a.element).copied().unwrap_or(0.0) / 100.0
                * (1.0 - ignored / 100.0);
            let landing = (1.0 - resisted).max(0.0);
            let contribution =
                hit * share * (1.0 + damage_pct / 100.0) * landing * crit / period * carried;
            trace.push(CalculationStep::new(
                format!("{} uptime", a.state),
                format!(
                    "{}% chance a contact, {} contacts/s, {DURATION_SECS} s",
                    number(chance * 100.0),
                    number(rate)
                ),
                scalar(carried),
            ));
            trace.push(CalculationStep::new(
                format!("{} DPS", a.state),
                format!(
                    "{} raw hit × {} share × (1 + {}% damage / 100) × {} resistance × {} ailment crit / {} s tick × {} uptime",
                    number(hit), number(share), number(damage_pct), number(landing),
                    number(crit), number(period), number(carried)
                ),
                scalar(contribution),
            ));
            contribution
        })
        .sum();
    // ProjectileCollision00Skills subtracts shatter from full DoT immunity
    // before multiplying by (1 - immunity). See dot-shatter-evidence.md.
    // The note's half-value bonus belongs only to non-immune targets.
    let shatter = total_pct(stats, scoped, "monster_dot_immunity_shattered").max(0.0);
    let target_multiplier = if target_dot_immune {
        shatter / 100.0
    } else {
        1.0 + shatter / 200.0
    };
    if target_dot_immune {
        trace.push(CalculationStep::new(
            "DoT against an immune target",
            format!(
                "{} ailment DPS × max(0, 1 − (100% immunity − {}% immunity shatter) / 100)",
                number(total),
                number(shatter)
            ),
            scalar(total * target_multiplier),
        ));
    } else if shatter > 0.0 {
        trace.push(CalculationStep::new(
            "DoT against a non-immune target",
            format!(
                "{} ailment DPS × (1 + {}% immunity shatter / 2 / 100)",
                number(total),
                number(shatter)
            ),
            scalar(total * target_multiplier),
        ));
    }
    (total * target_multiplier, trace)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(pairs: &[(&str, f64)]) -> StatMap {
        let pairs = pairs.iter();
        pairs.map(|(k, v)| (k.to_string(), (*v, *v))).collect()
    }

    fn roll(state: &str, chance: f64, share: f64) -> Application {
        let state = state.to_string();
        Application {
            state,
            chance,
            share,
        }
    }

    fn dps(rate: f64, build: &[(&str, f64)], applications: &[Application]) -> f64 {
        let (build, none) = (stats(build), StatMap::new());
        ailment_calculation(
            &[(1000.0, rate)],
            &build,
            &none,
            applications,
            &HashMap::new(),
            false,
        )
        .0
    }

    fn close(actual: f64, expected: f64) {
        assert!((actual - expected).abs() < 1e-6, "{actual} for {expected}");
    }

    #[test]
    fn the_global_chance_ticks_for_the_whole_hit_every_second() {
        for key in AILMENTS.iter().filter_map(|a| a.chance_key) {
            close(dps(1.0, &[(key, 100.0)], &[]), 1000.0);
        }
    }

    #[test]
    fn a_node_ticks_for_its_share_and_nothing_without_one() {
        for a in AILMENTS {
            close(dps(1.0, &[], &[roll(a.state, 1.0, 0.75)]), 750.0);
        }
        close(dps(1.0, &[("increased_burning_damage", 500.0)], &[]), 0.0);
        let both = [roll("burning", 1.0, 0.75)];
        close(
            dps(1.0, &[("chance_inflict_burning", 100.0)], &both),
            1750.0,
        );
    }

    #[test]
    fn an_application_lasts_five_seconds() {
        let bleed = |chance| [roll("bleeding", chance, 1.0)];
        close(dps(1.0, &[], &bleed(0.2)), 1000.0 * (1.0 - 0.8f64.powi(5)));
        close(dps(0.1, &[], &bleed(1.0)), 500.0);
        close(dps(0.1, &[], &bleed(0.5)), 250.0);
        for rate in [0.0, -1.0] {
            close(dps(rate, &[], &bleed(1.0)), 0.0);
        }
    }

    #[test]
    fn damage_adds_up_and_the_skills_added_share_joins_the_share() {
        let burn = [roll("burning", 1.0, 0.2)];
        let build = [
            ("increased_burning_damage", 50.0),
            ("ailment_damage_all", 25.0),
            ("skill_damage_to_ailments", 140.0),
        ];
        close(dps(1.0, &build, &burn), 1000.0 * 1.6 * 1.75);
        let scoped = stats(&build);
        let none = StatMap::new();
        let enemy = HashMap::new();
        let from_tree = ailment_calculation(&[(1000.0, 1.0)], &none, &scoped, &burn, &enemy, false);
        close(from_tree.0, 1000.0 * 1.6 * 1.75);
    }

    // Season 11: 150% frequency counts as 50 + 100^0.75 = 81.62%.
    #[test]
    fn frequency_shortens_the_tick_and_diminishes_past_fifty_percent() {
        let bleed = [roll("bleeding", 1.0, 1.0)];
        let with = |pct| dps(1.0, &[("increased_bleeding_frequency", pct)], &bleed);
        close(with(30.0), 1000.0 / 0.7);
        close(with(150.0), 1000.0 / (0.5 - 100f64.powf(0.75) / 100.0));
        assert!(with(500.0).is_finite());
    }

    #[test]
    fn a_tick_has_its_own_crit_and_meets_the_ailments_resistance() {
        let burn = [roll("burning", 1.0, 1.0)];
        let build = [("ailment_crit_chance", 20.0), ("ailment_crit_damage", 50.0)];
        close(dps(1.0, &build, &burn), 1100.0);
        let enemy = HashMap::from([("fire".to_string(), 50.0), ("cold".to_string(), 90.0)]);
        let pierced = stats(&[("ignore_fire_res", 40.0)]);
        let none = StatMap::new();
        let resisted = ailment_calculation(&[(1000.0, 1.0)], &pierced, &none, &burn, &enemy, false);
        close(resisted.0, 700.0);
    }

    #[test]
    fn replacing_sources_share_uptime_and_never_sum_two_active_ailments() {
        let (none, enemy) = (StatMap::new(), HashMap::new());
        for a in AILMENTS {
            for chance in [0.25, 1.0] {
                let applied = [roll(a.state, chance, 1.0)];
                let run = |sources: &[(f64, f64)]| {
                    ailment_calculation(sources, &none, &none, &applied, &enemy, false).0
                };
                close(run(&[(100.0, 6.0), (240.0, 1.0)]), run(&[(120.0, 7.0)]));
                close(run(&[(100.0, 6.0), (240.0, 0.0)]), run(&[(100.0, 6.0)]));
            }
        }
    }

    #[test]
    fn full_dot_immunity_uses_shatter_without_the_nonimmune_bonus() {
        let (none, enemy) = (StatMap::new(), HashMap::new());
        for a in AILMENTS {
            let applied = [roll(a.state, 1.0, 1.0)];
            for (shatter, expected) in [(0.0, 0.0), (25.0, 250.0), (100.0, 1000.0), (150.0, 1500.0)]
            {
                let scoped = stats(&[("monster_dot_immunity_shattered", shatter)]);
                let (dps, trace) =
                    ailment_calculation(&[(1000.0, 1.0)], &none, &scoped, &applied, &enemy, true);
                close(dps, expected);
                assert!(trace
                    .iter()
                    .any(|step| step.label() == "DoT against an immune target"));
            }
        }
    }
}
