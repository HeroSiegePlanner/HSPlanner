//! Necromancer's Summon Vengeful Spirit: TalentsNecromancer case 127 summons a
//! Summon_Vengeful_Spirit_obj near the cursor. SummonAttackScript makes it attack every 1.25 s: a
//! Summon_Chain_Lightning_obj 8 px toward its target once its attack reaches attack_frame 5, which
//! moves onto the dummy and hits it. ProjectileCollision07Necromancer on that hit forks a new chain
//! there on Forking Bolts' 3r %, makes an invisible Universal_Damage_Return_obj dealing damage ×
//! (1 + 0.75r) with Critical Wrath (the dummy is always at full life) and, on Vacuuming
//! Apparation's 2r % rolled once by the spirit and again on the hit, a vortex dealing a quarter of
//! the damage every 0.5 s. Contaminated Spirit fires the green chain instead, which never forks,
//! and on 10r % sends twelve Necromancer_Poison_Nova_obj out from the dummy 30° apart. Vengeful
//! Poltergeist adds a homing Necromancer_Bone_Spirit_obj with three shreds and a
//! Necromancer_Poltergeist_Tornado_obj from the spirit, each hit dealing damage × 0.45r.
//! One spirit attacks once; the tornado flies straight as one ring (its ±3° a frame
//! sway, its stacked rings and its slowing on the dummy are left out), and Retaliatory
//! Transfusion's aura and Hatred Reinforcements' spirits are left out.
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_sim::Spawn;

const FORKING: &str = "forking_bolts";
const WRATH: &str = "critical_wrath";
const VACUUM: &str = "vacuuming_apparation";
const CONTAMINATED: &str = "contaminated_spirit";
const POLTERGEIST: &str = "vengeful_poltergeist";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// Casts replayed, so a fork, a vortex and a nova ring show now and then.
pub(super) const CASTS: u64 = 8;
/// The chain on the dummy with the Mask_Circle_44x_spr its Alarm_0 sets; the atlas keeps the
/// sprite box the hit-area diagram draws.
pub(super) const CHAIN: &str = "Summon_Chain_Lightning_obj:Hit";
const LINK: &str = "Summon_Chain_Lightning_obj:Necromancer_Chain_Lightning_spr";
pub(super) const GREEN: &str = "Summon_Chain_Lightning_Green_obj:Hit";
const GREEN_LINK: &str = "Summon_Chain_Lightning_Green_obj:Chainlightning_Poison_spr";
pub(super) const FORK: &str = "Summon_Chain_Lightning_obj:Fork";
pub(super) const RETURN: &str = "Universal_Damage_Return_obj";
pub(super) const VORTEX: &str = "Necromancer_Vacuuming_Apparation_obj";
pub(super) const NOVA: &str = "Necromancer_Poison_Nova_obj";
pub(super) const BONE: &str = "Necromancer_Bone_Spirit_obj";
const SHRED: &str = "Necromancer_Bone_Spirit_Shred_obj";
pub(super) const TORNADO: &str = "Necromancer_Poltergeist_Tornado_obj";
const NOVAS: u32 = 12;
const NOVA_STEP: f32 = 30.;
/// SummonAttackScript L0x1d8 gives the poltergeist's bone spirit spirits = 3.
const SHREDS: u32 = 3;

/// What one attack's rolls came up with.
#[derive(Clone, Copy, Default)]
pub(super) struct Rolls {
    pub fork: bool,
    /// Both of Vacuuming Apparation's rolls.
    pub vortex: bool,
    pub novas: bool,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut roll = |chance: f32| chance > 0. && dice.roll(chance);
    let vacuum = chance(tree, VACUUM);
    let rolls = Rolls {
        fork: roll(chance(tree, FORKING)),
        vortex: roll(vacuum) && roll(vacuum),
        novas: roll(chance(tree, CONTAMINATED)),
    };
    rolled(spawns, tree, rolls)
}

pub(super) fn chance(tree: &Tree, node: &str) -> f32 {
    tree.proc(node, "").map_or(0., |(chance, _)| chance)
}

/// One attack, its rolls as `rolls` say.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, rolls: Rolls) -> Vec<Spawn> {
    let green = tree.learned(CONTAMINATED);
    let wrath = 1. + tree.own(WRATH, "spell_crit_damage") * PERCENT;
    let poltergeist = tree.own(POLTERGEIST, "of_total_damage") * PERCENT;
    let made = spawns.iter().flat_map(|spawn| match spawn.object.as_str() {
        CHAIN | LINK if green => vec![],
        GREEN | GREEN_LINK if !green => vec![],
        FORK if rolls.fork && !green => vec![spawn.clone()],
        RETURN if tree.learned(WRATH) => vec![shared(spawn, wrath)],
        VORTEX if rolls.vortex => vec![spawn.clone()],
        NOVA if rolls.novas => novas(spawn),
        BONE | TORNADO if poltergeist > 0. => vec![haunting(spawn, poltergeist)],
        FORK | RETURN | VORTEX | NOVA | BONE | TORNADO => vec![],
        _ => vec![spawn.clone()],
    });
    made.collect()
}

fn shared(spawn: &Spawn, share: f32) -> Spawn {
    Spawn {
        share: Some(share),
        ..spawn.clone()
    }
}

fn novas(nova: &Spawn) -> Vec<Spawn> {
    let ring = (0..NOVAS).map(|i| Spawn {
        heading: Some(NOVA_STEP * i as f32),
        ..nova.clone()
    });
    ring.collect()
}

/// The poltergeist's tornado, or its bone spirit with the blast and three shreds it ends in, all
/// dealing `share`.
fn haunting(spawn: &Spawn, share: f32) -> Spawn {
    let heading = spawn.heading.unwrap_or(0.);
    let ends = spawn
        .on_end
        .iter()
        .flat_map(|end| match end.object.as_str() {
            SHRED => (0..SHREDS)
                .map(|i| Spawn {
                    heading: Some(heading + FULL_TURN / SHREDS as f32 * i as f32),
                    ..shared(end, share)
                })
                .collect(),
            _ => vec![shared(end, share)],
        });
    Spawn {
        on_end: ends.collect(),
        ..shared(spawn, share)
    }
}

#[cfg(test)]
#[path = "summon_vengeful_spirit_parity_tests.rs"]
mod parity;
