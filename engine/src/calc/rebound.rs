//! Rebound's hits on a lone dummy in main hits, as the planner's preview plays them
//! (skill_mods/rebound.rs): the arrow deals the hit's physical part p and every hit of its chain
//! the lightning part e, the reference split of dummyHits.base = p + 2e with p + e = 1. A hit
//! dealing (d0, d4) rolls what it holds in collision order: an Amazon_Rebound_obj's throws Multi
//! Rebound's spears, any splits off a chain of no bounces copying it and strikes an Astrope bolt
//! dealing d4 × (1 + [589]). A chain's end explodes with Rebomb dealing d0 + d4 and leaves
//! Kickback's spear dealing d4 × (1 + [592]). What a roll makes holds all its carrier held but
//! the roll itself; Orbital Rebound's orbital never reaches the dummy and makes no chain.
use super::subskill::subskill_key;
use super::types::{SkillSpec, StatMap, SubskillEffectSpec, SubskillNodeSpec};
use std::collections::HashMap;

const JUMPING: &str = "jumping_spear";
const SPLITTING: &str = "splitting_speartip";
const MULTI: &str = "multi_rebound";
const ELECTRO: &str = "electrocharged_rebound";
const REBOMB: &str = "rebomb";
const ORBITAL: &str = "orbital_rebound";
const KICKBACK: &str = "kickback_projectile";
/// hitboxCollisionRebound: max_bounces before Jumping Spear's.
const BOUNCES: f64 = 2.0;
/// A chain takes the dummy every Step, growing by Rebomb's [590] each time, and hits it every 3.
const HIT_EVERY: u32 = 3;
const PERCENT: f64 = 0.01;

/// The rolls a hit still holds.
#[derive(Clone, Copy)]
struct Held {
    split: bool,
    spears: bool,
    bolt: bool,
}

/// The learned nodes' rolls at their ranks.
struct Rolls {
    split: f64,
    /// Chance, spears and each spear's damage.
    spears: (f64, f64, f64),
    /// Chance and the bolt's damage over its carrier's d4.
    bolt: (f64, f64),
    blast: bool,
    /// The spear's damage over its chain's d4.
    kick: Option<f64>,
}

/// Hits one use lands, its rolls at their odds, for a skill with a reference split.
pub(crate) fn hits(spec: &SkillSpec, ranks: &HashMap<String, u32>) -> Option<f64> {
    let e = spec.dummy_hits.as_ref()?.base - 1.0;
    let learned = |id: &str| {
        let rank = ranks.get(&subskill_key(&spec.id, id)).copied().unwrap_or(0);
        let node = spec.subskills.iter().flatten().find(|n| n.id == id);
        node.filter(|_| rank > 0).map(|node| (node, rank))
    };
    let own = |id, key| learned(id).map_or(0.0, |(n, r)| at(n.effects.as_ref(), key, r));
    let proc = |id, key| learned(id).map_or(0.0, |(n, r)| proc_at(n, key, r));
    let chance = |id| learned(id).map_or(0.0, |(n, r)| chance(n, r));
    let rolls = Rolls {
        split: chance(SPLITTING),
        spears: (
            chance(MULTI),
            proc(MULTI, "secondary_projectile_count").round(),
            e * (1.0 + proc(MULTI, "secondary_damage_modifier") * PERCENT),
        ),
        bolt: (
            chance(ELECTRO),
            1.0 + proc(ELECTRO, "secondary_damage_increased") * PERCENT,
        ),
        blast: learned(REBOMB).is_some(),
        kick: learned(KICKBACK)
            .map(|_| 1.0 + own(KICKBACK, "secondary_damage_increased") * PERCENT),
    };
    let all = Held {
        split: true,
        spears: true,
        bolt: true,
    };
    let arrow = rolls.hit([1.0 - e, 0.0], all, false);
    if learned(ORBITAL).is_some() {
        return Some(arrow);
    }
    let n = (BOUNCES + own(JUMPING, "projectile_bounces"))
        .round()
        .max(0.0) as u32;
    let a = own(REBOMB, "secondary_damage_increase_per_bounce") * PERCENT;
    let grown = |takes: u32| e * (1.0 + a).powi(takes.min(n) as i32);
    let chain_hits = (0..1 + (n + 1) / HIT_EVERY).map(|k| HIT_EVERY * k + 1);
    let chain: f64 = chain_hits
        .map(|t| rolls.hit([0.0, grown(t)], all, true))
        .sum();
    Some(arrow + chain + rolls.ends([0.0, grown(n)], all))
}

impl Rolls {
    /// A hit dealing `d` with all it makes; `chain` for an Amazon_Rebound_obj's.
    fn hit(&self, d: [f64; 2], held: Held, chain: bool) -> f64 {
        let (fan, count, spear) = self.spears;
        let spears = if chain && held.spears {
            let held = Held {
                spears: false,
                ..held
            };
            fan * count * self.hit([0.0, spear], held, false)
        } else {
            0.0
        };
        let split = if held.split {
            let held = Held {
                split: false,
                ..held
            };
            self.split * (self.hit(d, held, true) + self.ends(d, held))
        } else {
            0.0
        };
        let (strikes, more) = self.bolt;
        let bolt = if held.bolt {
            let held = Held {
                bolt: false,
                ..held
            };
            strikes * self.hit([0.0, d[1] * more], held, false)
        } else {
            0.0
        };
        d[0] + d[1] + spears + split + bolt
    }

    /// What an Amazon_Rebound_obj's Destroy_0 makes when its last hit dealt `d`.
    fn ends(&self, d: [f64; 2], held: Held) -> f64 {
        let blast = if self.blast {
            self.hit([0.0, d[0] + d[1]], held, false)
        } else {
            0.0
        };
        let kick = self
            .kick
            .map_or(0.0, |k| self.hit([0.0, d[1] * k], held, false));
        blast + kick
    }
}

fn at(effects: Option<&SubskillEffectSpec>, key: &str, rank: u32) -> f64 {
    let of = |map: Option<&StatMap>| map.and_then(|m| m.get(key)).copied().unwrap_or(0.0);
    effects.map_or(0.0, |e| {
        of(e.base.as_ref()) + of(e.per_rank.as_ref()) * rank as f64
    })
}

fn proc_at(node: &SubskillNodeSpec, key: &str, rank: u32) -> f64 {
    let effects = node.proc.as_ref().and_then(|p| p.effects.as_ref());
    at(effects, key, rank)
}

fn chance(node: &SubskillNodeSpec, rank: u32) -> f64 {
    node.proc.as_ref().map_or(0.0, |p| {
        let per_rank = p.chance.per_rank.unwrap_or(0.0) * rank as f64;
        (p.chance.base.unwrap_or(0.0) + per_rank) * PERCENT
    })
}

#[cfg(test)]
mod tests {
    use super::hits;
    use crate::calc::data;
    use crate::calc::subskill::subskill_key;
    use std::collections::HashMap;

    fn rebound(ranks: &[(&str, u32)]) -> f64 {
        let skills = data::get_skills_by_class("amazon");
        let spec = skills.iter().find(|s| s.id == "rebound").expect("rebound");
        let ranks: HashMap<String, u32> = ranks
            .iter()
            .map(|(node, rank)| (subskill_key("rebound", node), *rank))
            .collect();
        hits(spec, &ranks).expect("a reference split")
    }

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn a_bare_use_is_the_arrow_and_two_chain_hits() {
        assert!(near(rebound(&[]), 1.89));
    }

    #[test]
    fn rebomb_grows_the_chain_by_its_takes_and_explodes_at_its_last() {
        let g = |takes: i32| 0.89 * 1.24_f64.powi(takes);
        let want = 0.11 + g(1) + g(4) + 2.0 * g(5);
        let got = rebound(&[("jumping_spear", 3), ("rebomb", 3)]);
        assert!(near(got, want) && near(got, 8.53606), "{got}");
    }

    #[test]
    fn chain_hits_throw_spears_and_bolts_and_the_spears_bolts_too() {
        let (e, s) = (0.89, 0.89 * 0.93);
        let chain_hit = e + 0.03 * (s + 0.1 * s * 1.65) + 0.1 * e * 1.65;
        let got = rebound(&[("multi_rebound", 1), ("electrocharged_rebound", 1)]);
        assert!(
            near(got, 0.11 + 2.0 * chain_hit) && near(got, 2.24156),
            "{got}"
        );
    }

    #[test]
    fn the_orbital_leaves_the_arrow_and_what_it_splits() {
        let got = rebound(&[("orbital_rebound", 1), ("splitting_speartip", 1)]);
        assert!(near(got, 0.11 * 1.04), "{got}");
    }
}
