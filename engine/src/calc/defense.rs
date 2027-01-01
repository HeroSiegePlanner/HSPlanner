//! Effective HP per damage type plus the "cap your resistance" hints the
//! Character view shows. Views only format what comes out of here.
use std::collections::HashMap;

use serde::Serialize;

use super::data;
use super::skills::{r_max, Ranged, ELEMENTS};

pub const DEFAULT_RES_CAP: f64 = 75.0;
pub const RES_HARD_CAP: f64 = 90.0;
/// StatPhysical/MagicDamageReduction cap the player at 75% (raised by `max_*`).
pub const DAMAGE_REDUCTION_CAP: f64 = 75.0;
const ARMOR_PCT_PER_POINT: f64 = 0.2;
const ARMOR_SLOWS_ABOVE_PCT: f64 = 25.0;
const ARMOR_REDUCTION_CAP: f64 = 99.0;

const INSIGHT_MIN_GAIN_PCT: f64 = 2.0;
const INSIGHT_MAX_COUNT: usize = 3;
pub const DAMAGE_TYPES: [&str; 6] = ["physical", "fire", "cold", "lightning", "poison", "arcane"];

fn capped_reduction(stats: &Stats, key: &str) -> f64 {
    stat_pct(stats, key).min(DAMAGE_REDUCTION_CAP + stat_pct(stats, &format!("max_{key}")))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EhpLayer {
    pub label: String,
    pub pct: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EhpEntry {
    #[serde(rename = "type")]
    pub damage_type: String,
    /// `None` once a layer reaches 100%: the build is immune to this type.
    pub ehp: Option<f64>,
    pub multiplier: f64,
    pub layers: Vec<EhpLayer>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EhpResult {
    pub entries: Vec<EhpEntry>,
    pub worst: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DefenseInsight {
    pub text: String,
    /// `None` when capping the resistance makes the build immune.
    pub gain_pct: Option<f64>,
}

type Stats = HashMap<String, Ranged>;

fn stat_pct(stats: &Stats, key: &str) -> f64 {
    stats.get(key).map(|v| r_max(*v)).unwrap_or(0.0)
}

/// Config cap raised by any `max_<stat>` the build carries.
pub fn effective_cap(key: &str, stats: &Stats) -> Option<f64> {
    let base = data::game_config()
        .stats
        .iter()
        .find(|d| d.key == key)?
        .cap?;
    let raised = base + stat_pct(stats, &format!("max_{key}"));
    if key.ends_with("_resistance") || key == "all_resistances" {
        // StatFireResist & co.: min(base + max, 90) — 90 is a hard ceiling.
        let raised = raised.min(RES_HARD_CAP);
        if let Some(cap) = stats.get("max_all_resistances_cap") {
            return Some(raised.min(cap.1));
        }
        return Some(raised);
    }
    Some(raised)
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

// JS Math.round semantics: half rounds toward +inf.
fn js_round(x: f64) -> f64 {
    (x + 0.5).floor()
}

fn or_inf(v: Option<f64>) -> f64 {
    v.unwrap_or(f64::INFINITY)
}

/// StatArmorReduction: the Armor attribute (not Defense) as it lowers a physical hit.
fn armor_reduction(armor: f64) -> f64 {
    let pct = armor.max(0.0) * ARMOR_PCT_PER_POINT;
    let over = (pct - ARMOR_SLOWS_ABOVE_PCT).max(0.0);
    (pct.min(ARMOR_SLOWS_ABOVE_PCT) + over.sqrt())
        .floor()
        .min(ARMOR_REDUCTION_CAP)
}

/// Resistance as it lowers a hit of the element, after its cap.
fn capped_resistance(element: &str, stats: &Stats) -> f64 {
    let key = format!("{element}_resistance");
    let cap = effective_cap(&key, stats).unwrap_or(DEFAULT_RES_CAP);
    stat_pct(stats, &key).min(cap)
}

/// sc_hurt turns shares of an already reduced physical hit into elements. Each share
/// then meets its element's resistance, but not Magic Damage Reduction.
fn taken_as_elements(stats: &Stats) -> Option<EhpLayer> {
    let share = |element: &str| stat_pct(stats, &format!("phys_dmg_taken_as_{element}"));
    let shares: Vec<(&str, f64)> = ELEMENTS
        .into_iter()
        .map(|element| (element, share(element)))
        .filter(|(_, pct)| *pct > 0.0)
        .collect();
    if shares.is_empty() {
        return None;
    }
    let physical = (100.0 - shares.iter().map(|(_, pct)| pct).sum::<f64>()).max(0.0);
    let elemental: f64 = shares
        .iter()
        .map(|(element, pct)| pct * (1.0 - capped_resistance(element, stats) / 100.0))
        .sum();
    let names: Vec<&str> = shares.iter().map(|(element, _)| *element).collect();
    Some(EhpLayer {
        label: format!("Taken as {}, after resistance", names.join(" and ")),
        pct: 100.0 - physical - elemental,
    })
}

fn multiplier_for(
    damage_type: &str,
    stats: &Stats,
    armor: f64,
    res_override: Option<f64>,
) -> (f64, Vec<EhpLayer>) {
    let mut layers: Vec<EhpLayer> = Vec::new();
    let mut multiplier = 1.0;
    let mut apply = |label: String, pct: f64, always_show: bool| {
        if pct != 0.0 || always_show {
            layers.push(EhpLayer { label, pct });
        }
        multiplier *= 1.0 - pct / 100.0;
    };

    if damage_type == "physical" {
        apply("Armor attribute".to_string(), armor_reduction(armor), false);
        apply(
            "Physical damage reduction".to_string(),
            capped_reduction(stats, "physical_damage_reduction"),
            false,
        );
        if let Some(layer) = taken_as_elements(stats) {
            apply(layer.label, layer.pct, true);
        }
    } else {
        apply(
            format!("{} resistance", capitalize(damage_type)),
            res_override.unwrap_or_else(|| capped_resistance(damage_type, stats)),
            true,
        );
        apply(
            "Magic damage reduction".to_string(),
            capped_reduction(stats, "magic_damage_reduction"),
            false,
        );
    }
    // Flat reductions require an incoming hit size. EHP has no such input;
    // treating e.g. 225 flat reduction as 225% would falsely report immunity.
    apply(
        "Damage mitigation".to_string(),
        stat_pct(stats, "damage_mitigation").clamp(0.0, 100.0),
        false,
    );
    apply(
        "All damage taken reduced".to_string(),
        stat_pct(stats, "all_damage_taken_reduced_pct"),
        false,
    );
    apply(
        "Damage taken increased".to_string(),
        -stat_pct(stats, "damage_taken_increased"),
        false,
    );
    // EHP starts with full resource pools. Diversion can spend only the mana
    // available before life runs out; it is not unlimited damage reduction.
    let share = (stat_pct(stats, "damage_drained_from_mana") / 100.0).clamp(0.0, 1.0);
    let life = stat_pct(stats, "life").max(0.0);
    let mana = stat_pct(stats, "mana").max(0.0);
    if share > 0.0 && life > 0.0 && mana > 0.0 {
        let usable_mana = if share == 1.0 {
            mana
        } else {
            mana.min(life * share / (1.0 - share))
        };
        apply(
            "Damage absorbed by available mana".to_string(),
            100.0 * usable_mana / (life + usable_mana),
            false,
        );
    }
    (multiplier, layers)
}

pub fn compute_ehp(stats: &Stats, armor: f64) -> EhpResult {
    let life = stat_pct(stats, "life");
    if life <= 0.0 {
        return EhpResult::default();
    }
    let entries: Vec<EhpEntry> = DAMAGE_TYPES
        .iter()
        .map(|damage_type| {
            let (multiplier, layers) = multiplier_for(damage_type, stats, armor, None);
            EhpEntry {
                damage_type: damage_type.to_string(),
                ehp: (multiplier > 0.0).then_some(life / multiplier),
                multiplier,
                layers,
            }
        })
        .collect();
    let mut worst: Option<&EhpEntry> = None;
    for entry in &entries {
        if worst.is_none_or(|w| or_inf(entry.ehp) < or_inf(w.ehp)) {
            worst = Some(entry);
        }
    }
    EhpResult {
        worst: worst.map(|e| e.damage_type.clone()),
        entries,
    }
}

pub fn derive_defense_insights(stats: &Stats) -> Vec<DefenseInsight> {
    let life = stat_pct(stats, "life");
    if life <= 0.0 {
        return Vec::new();
    }
    let mut insights: Vec<DefenseInsight> = Vec::new();
    for element in ELEMENTS {
        let key = format!("{element}_resistance");
        let cap = effective_cap(&key, stats).unwrap_or(DEFAULT_RES_CAP);
        let raw = stat_pct(stats, &key);
        if raw >= cap {
            continue;
        }
        // Armor lowers only physical hits, so none is passed.
        let (now, _) = multiplier_for(element, stats, 0.0, None);
        if now <= 0.0 {
            continue;
        }
        let (capped, _) = multiplier_for(element, stats, 0.0, Some(cap));
        let gain_pct = (capped > 0.0).then_some((now / capped - 1.0) * 100.0);
        if gain_pct.is_some_and(|g| g <= INSIGHT_MIN_GAIN_PCT) {
            continue;
        }
        let gain_label = match gain_pct {
            Some(g) => format!("+{}% EHP", js_round(g)),
            None => "immunity".to_string(),
        };
        insights.push(DefenseInsight {
            text: format!(
                "Cap {element} res ({}→{cap}): {gain_label} vs {element}",
                js_round(raw)
            ),
            gain_pct,
        });
    }
    insights.sort_by(|a, b| {
        or_inf(b.gain_pct)
            .partial_cmp(&or_inf(a.gain_pct))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    insights.truncate(INSIGHT_MAX_COUNT);
    insights
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mana_diversion_is_limited_by_both_mana_pool_and_damage_share() {
        for (mana, share, expected) in [
            (0.0, 25.0, 1000.0),
            (100.0, 25.0, 1100.0),
            (1000.0, 25.0, 1000.0 / 0.75),
            (100.0, 100.0, 1100.0),
            (1000.0, 0.0, 1000.0),
        ] {
            let result = ehp(&[
                ("life", 1000.0),
                ("mana", mana),
                ("damage_drained_from_mana", share),
                ("fire_resistance", 50.0),
            ]);
            assert!((entry(&result, "physical").ehp.unwrap() - expected).abs() < 1e-8);
            assert!((entry(&result, "fire").ehp.unwrap() - 2.0 * expected).abs() < 1e-8);
        }
    }

    fn stats(pairs: &[(&str, f64)]) -> Stats {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), (*v, *v)))
            .collect()
    }

    // Of a character without Armor.
    fn ehp(pairs: &[(&str, f64)]) -> EhpResult {
        compute_ehp(&stats(pairs), 0.0)
    }

    fn entry<'a>(result: &'a EhpResult, damage_type: &str) -> &'a EhpEntry {
        result
            .entries
            .iter()
            .find(|e| e.damage_type == damage_type)
            .expect("entry")
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-6
    }

    #[test]
    fn flat_reductions_do_not_claim_percentage_immunity() {
        let result = ehp(&[
            ("life", 1000.0),
            ("magic_damage_taken_reduced", 225.0),
            ("damage_taken_reduced", 100.0),
        ]);
        assert!(result.entries.iter().all(|entry| entry.ehp == Some(1000.0)));
    }

    #[test]
    fn empty_without_life() {
        assert!(ehp(&[]).worst.is_none());
        assert!(ehp(&[("life", 0.0)]).entries.is_empty());
    }

    #[test]
    fn per_type_ehp_and_worst() {
        let result = ehp(&[("life", 1000.0), ("cold_resistance", 50.0)]);
        assert_eq!(result.entries.len(), 6);
        assert!(close(entry(&result, "cold").ehp.unwrap(), 2000.0));
        assert!(close(entry(&result, "physical").ehp.unwrap(), 1000.0));
        assert_eq!(result.worst.as_deref(), Some("physical"));
    }

    #[test]
    fn stacked_layers_multiply() {
        let result = ehp(&[
            ("life", 1000.0),
            ("physical_damage_reduction", 30.0),
            ("damage_mitigation", 10.0),
            ("all_damage_taken_reduced_pct", 20.0),
        ]);
        let physical = entry(&result, "physical");
        assert!(close(physical.ehp.unwrap(), 1000.0 / 0.504));
        assert_eq!(physical.layers.len(), 3);
    }

    #[test]
    fn resistance_caps_apply_first() {
        let result = ehp(&[("life", 1000.0), ("fire_resistance", 90.0)]);
        let fire = entry(&result, "fire");
        assert!(close(fire.ehp.unwrap(), 4000.0));
        let res_layer = fire
            .layers
            .iter()
            .find(|l| l.label.contains("resistance"))
            .unwrap();
        assert_eq!(res_layer.pct, 75.0);
    }

    #[test]
    fn negative_resistance_lowers_ehp() {
        let result = ehp(&[("life", 1000.0), ("poison_resistance", -25.0)]);
        assert!(close(entry(&result, "poison").ehp.unwrap(), 800.0));
    }

    #[test]
    fn full_immunity_is_none() {
        let result = ehp(&[("life", 1000.0), ("all_damage_taken_reduced_pct", 100.0)]);
        assert!(result.entries.iter().all(|e| e.ehp.is_none()));
    }

    #[test]
    fn magic_reduction_skips_physical() {
        let result = ehp(&[("life", 1000.0), ("magic_damage_reduction", 20.0)]);
        assert!(close(entry(&result, "fire").ehp.unwrap(), 1250.0));
        assert!(close(entry(&result, "physical").ehp.unwrap(), 1000.0));
    }

    fn physical_multiplier(pairs: &[(&str, f64)]) -> f64 {
        let mut stats = stats(pairs);
        stats.insert("life".to_string(), (1000.0, 1000.0));
        entry(&compute_ehp(&stats, 0.0), "physical").multiplier
    }

    #[test]
    fn physical_taken_as_arcane_meets_the_arcane_resistance() {
        let result = ehp(&[
            ("life", 1000.0),
            ("phys_dmg_taken_as_arcane", 50.0),
            ("arcane_resistance", 75.0),
        ]);
        let physical = entry(&result, "physical");
        assert!(close(physical.ehp.unwrap(), 1600.0));
        assert_eq!(physical.layers.len(), 1);
        assert_eq!(
            physical.layers[0].label,
            "Taken as arcane, after resistance"
        );
        assert!(close(physical.layers[0].pct, 37.5));
    }

    #[test]
    fn converted_physical_keeps_its_own_reduction_and_skips_the_magic_one() {
        assert!(close(
            physical_multiplier(&[
                ("phys_dmg_taken_as_arcane", 50.0),
                ("arcane_resistance", 75.0),
                ("physical_damage_reduction", 30.0),
                ("magic_damage_reduction", 20.0),
            ]),
            0.7 * 0.625
        ));
    }

    #[test]
    fn converted_physical_uses_the_capped_and_the_negative_resistance() {
        for (resistance, max, expected) in [
            (200.0, 0.0, 0.625),
            (200.0, 10.0, 0.575),
            (0.0, 0.0, 1.0),
            (-20.0, 0.0, 1.1),
        ] {
            let multiplier = physical_multiplier(&[
                ("phys_dmg_taken_as_arcane", 50.0),
                ("arcane_resistance", resistance),
                ("max_arcane_resistance", max),
            ]);
            assert!(close(multiplier, expected), "{resistance}: {multiplier}");
        }
    }

    #[test]
    fn conversions_add_up_and_never_leave_less_than_no_physical() {
        for (arcane, cold, expected) in [(50.0, 25.0, 0.5), (100.0, 25.0, 0.375)] {
            let multiplier = physical_multiplier(&[
                ("phys_dmg_taken_as_arcane", arcane),
                ("phys_dmg_taken_as_cold", cold),
                ("arcane_resistance", 75.0),
                ("cold_resistance", 50.0),
            ]);
            assert!(close(multiplier, expected), "{arcane}: {multiplier}");
        }
    }

    #[test]
    fn conversion_shows_in_the_breakdown_even_without_resistance() {
        let result = ehp(&[
            ("life", 1000.0),
            ("phys_dmg_taken_as_fire", 10.0),
            ("phys_dmg_taken_as_lightning", 10.0),
        ]);
        let physical = entry(&result, "physical");
        assert_eq!(
            physical.layers,
            [EhpLayer {
                label: "Taken as fire and lightning, after resistance".to_string(),
                pct: 0.0,
            }]
        );
        assert!(entry(&ehp(&[("life", 1000.0)]), "physical")
            .layers
            .is_empty());
    }

    #[test]
    fn conversion_leaves_the_elements_alone() {
        let elements = |conversion: f64| {
            let result = ehp(&[
                ("life", 1000.0),
                ("arcane_resistance", 75.0),
                ("phys_dmg_taken_as_arcane", conversion),
            ]);
            result.entries[1..].to_vec()
        };
        assert_eq!(elements(50.0), elements(0.0));
    }

    #[test]
    fn armor_lowers_a_physical_hit_and_slows_down_above_a_quarter() {
        for (armor, pct) in [
            (-50.0, 0.0),
            (4.0, 0.0),
            (5.0, 1.0),
            (124.0, 24.0),
            (125.0, 25.0),
            (129.0, 25.0),
            (130.0, 26.0),
            (625.0, 35.0),
            (27_505.0, 99.0),
            (50_000.0, 99.0),
        ] {
            let result = compute_ehp(&stats(&[("life", 1000.0)]), armor);
            let physical = entry(&result, "physical");
            let shown: Vec<f64> = physical.layers.iter().map(|layer| layer.pct).collect();
            let expected = if pct > 0.0 { vec![pct] } else { vec![] };
            assert_eq!(shown, expected, "{armor} Armor");
            assert!(
                close(physical.multiplier, 1.0 - pct / 100.0),
                "{armor} Armor"
            );
        }
    }

    #[test]
    fn armor_is_a_step_of_its_own_before_the_capped_reduction() {
        let result = compute_ehp(
            &stats(&[
                ("life", 1000.0),
                ("physical_damage_reduction", 90.0),
                ("phys_dmg_taken_as_fire", 10.0),
            ]),
            625.0,
        );
        let physical = entry(&result, "physical");
        assert!(
            close(physical.multiplier, 0.65 * 0.25),
            "{}",
            physical.multiplier
        );
        let labels: Vec<&str> = physical
            .layers
            .iter()
            .map(|layer| layer.label.as_str())
            .collect();
        assert_eq!(
            labels,
            [
                "Armor attribute",
                "Physical damage reduction",
                "Taken as fire, after resistance"
            ]
        );
    }

    #[test]
    fn armor_leaves_the_elements_alone() {
        let entries = |armor: f64| compute_ehp(&stats(&[("life", 1000.0)]), armor).entries;
        assert_ne!(entries(625.0)[0], entries(0.0)[0]);
        assert_eq!(entries(625.0)[1..], entries(0.0)[1..]);
    }

    #[test]
    fn insights_need_life() {
        assert!(derive_defense_insights(&stats(&[("cold_resistance", 10.0)])).is_empty());
    }

    #[test]
    fn insight_suggests_capping_with_gain() {
        let insights = derive_defense_insights(&stats(&[
            ("life", 1000.0),
            ("fire_resistance", 75.0),
            ("lightning_resistance", 75.0),
            ("poison_resistance", 75.0),
            ("arcane_resistance", 75.0),
            ("cold_resistance", 12.0),
        ]));
        assert_eq!(insights.len(), 1);
        assert!(close(insights[0].gain_pct.unwrap(), 252.0));
        assert!(insights[0].text.contains("12→75"));
        assert!(insights[0].text.contains("+252% EHP"));
    }

    #[test]
    fn insight_skips_capped_and_tiny_gains() {
        let insights = derive_defense_insights(&stats(&[
            ("life", 1000.0),
            ("fire_resistance", 75.0),
            ("lightning_resistance", 75.0),
            ("poison_resistance", 75.0),
            ("arcane_resistance", 75.0),
            ("cold_resistance", 74.6),
        ]));
        assert!(insights.is_empty());
    }

    #[test]
    fn missing_resistances_are_zero_holes_capped_at_three() {
        let insights = derive_defense_insights(&stats(&[("life", 1000.0)]));
        assert_eq!(insights.len(), 3);
        assert!(close(insights[0].gain_pct.unwrap(), 300.0));
    }

    #[test]
    fn insights_sorted_by_gain_desc() {
        let insights = derive_defense_insights(&stats(&[
            ("life", 1000.0),
            ("fire_resistance", 0.0),
            ("cold_resistance", 30.0),
            ("lightning_resistance", 50.0),
            ("poison_resistance", 60.0),
            ("arcane_resistance", 70.0),
        ]));
        assert_eq!(insights.len(), 3);
        assert!(insights[0].text.contains("fire"));
        assert!(insights[0].gain_pct.unwrap() > insights[2].gain_pct.unwrap());
    }

    #[test]
    fn max_resistance_stops_at_ninety() {
        let s = stats(&[
            ("life", 1000.0),
            ("fire_resistance", 0.0),
            ("max_fire_resistance", 25.0),
            ("cold_resistance", 0.0),
            ("max_cold_resistance", 25.0),
            ("lightning_resistance", 75.0),
            ("poison_resistance", 75.0),
            ("arcane_resistance", 75.0),
        ]);
        // 75 base + 25 max would be 100; the game clamps the cap to 90.
        assert_eq!(effective_cap("fire_resistance", &s), Some(90.0));
        let insights = derive_defense_insights(&s);
        assert_eq!(insights.len(), 2);
        assert!(insights.iter().all(|i| !i.text.contains("immunity")));
        assert!(insights.iter().all(|i| i.gain_pct.is_some()));
    }

    #[test]
    fn damage_reduction_caps_at_seventy_five() {
        let s = stats(&[("physical_damage_reduction", 90.0)]);
        assert_eq!(capped_reduction(&s, "physical_damage_reduction"), 75.0);
        let raised = stats(&[
            ("physical_damage_reduction", 90.0),
            ("max_physical_damage_reduction", 5.0),
        ]);
        assert_eq!(capped_reduction(&raised, "physical_damage_reduction"), 80.0);
    }
}
