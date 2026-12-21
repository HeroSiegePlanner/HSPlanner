//! Blender's per-node calculation notes. Its hits on the dummy, the microblades' included, come
//! from `dummyHits` and the nodes' dummy rows, generated from the game's case 379 and object events
//! (crates/planner/src/skill_mods/blender.rs). engine/src/calc/blender-model.md still holds the
//! damage formula; its contact model is superseded.
use super::skills::calculation::{number, scalar, CalculationStep};
use super::skills::Ranged;
use super::subskill::subskill_key;
use super::types::SkillSpec;
use std::collections::HashMap;

pub(crate) fn rank(spec: &SkillSpec, ranks: &HashMap<String, u32>, id: &str) -> u32 {
    let cap = spec
        .subskills
        .as_ref()
        .and_then(|s| s.iter().find(|s| s.id == id))
        .map(|s| s.max_rank)
        .unwrap_or(0);
    ranks
        .get(&subskill_key(&spec.id, id))
        .copied()
        .unwrap_or(0)
        .min(cap)
}

/// One calculation step per learned node, saying what it changes. `hits_per_second` is the blades'
/// own contacts a second, which the on-hit rolls are counted on.
pub(crate) fn notes(
    spec: &SkillSpec,
    ranks: &HashMap<String, u32>,
    hits_per_second: Ranged,
    kills_per_second: f64,
    trace: &mut Vec<CalculationStep>,
) {
    for node in spec.subskills.as_deref().unwrap_or(&[]) {
        let level = rank(spec, ranks, &node.id);
        if level == 0 {
            continue;
        }
        let chance = node
            .proc
            .as_ref()
            .map(|p| {
                (p.chance.base.unwrap_or(0.0) + p.chance.per_rank.unwrap_or(0.0) * level as f64)
                    .clamp(0.0, 100.0)
                    / 100.0
            })
            .unwrap_or(0.0);
        let procs = (hits_per_second.0 * chance, hits_per_second.1 * chance);
        let (description, value) = match node.id.as_str() {
            "attachable_microblades" => (format!("{}% on-hit chance of a small blender on the target (3 blades, 2 s, damage × (1 + {}%)); its hits are in the dummy hits, and it never makes another", number(chance * 100.0), number(25.0 * level as f64)), procs),
            "attachment_malfunction" => (format!("{}% on-hit chance; the blade flies off and back, which its dummy rows count", number(chance * 100.0)), procs),
            "blood_thirsting_killing_machine" => (format!("{}% on-hit chance; estimated stack grants/s shown. +{}% movement speed per stack; no direct DPS multiplier or assumed permanent maximum stacks", number(chance * 100.0), number(4.0 * level as f64)), procs),
            "blending_blood_pact" => ("Damage bonus included in physical skill damage. Estimated maximum-life % drain/s shown (4% per rank per kill); nonlethal, Blender ends if life cannot be paid. DPS assumes sufficient life".into(), scalar(4.0 * level as f64 * kills_per_second.max(0.0))),
            "industrial_sized" => ("Bigger blades; their reach is in the dummy hits".into(), scalar(level as f64)),
            "no_bits_nor_pieces" => ("Attack-rating bonus included in the attack breakdown. No fabricated accuracy-to-DPS conversion without enemy evasion".into(), scalar(10.0 * level as f64)),
            "blenderang" => ("Damage and haste included; the thrown blades' hits are in the dummy hits. Nanoblenders take movement precedence when both transformations are selected".into(), scalar(level as f64)),
            "will_it_blend" => ("Physical damage bonus included. Knockback/slow change positioning; no additional damage multiplier for control".into(), scalar(level as f64)),
            "it_will_blend" => ("Conditional damage included only when the target is marked bleeding; this node does not itself inflict bleed".into(), scalar(level as f64)),
            _ => ("Included through the skill's damage, critical, duration or blade count".into(), scalar(level as f64)),
        };
        trace.push(CalculationStep::new(
            format!("Blender · {}", node.name),
            description,
            value,
        ));
    }
}
