//! Chain Trap: a trap lobbed onto the cursor that reels a hook out to the enemy as it lands,
//! Double Trouble's second trap past it and the C4 blast a charged trap ends in.
use super::Tree;
use super::retiarius_net::{target, thrown};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "chain_trap";
const TRAP: &str = "Marauder_Chain_Trap_obj";
const LANDED: &str = "Marauder_Chain_Trap_obj:Activate";
const HOOK: &str = "Marauder_Hook_obj";
const CHAIN: &str = "Marauder_Hook_obj:Chain";
const DOUBLE: &str = "double_trouble";
const C4: &str = "c4_charged_trap";
const BETRAYAL: &str = "betrayal";
/// The planner stat C4 Charged Trap and Betrayal carry their c4Charge in, in percent.
const CHARGE: &str = "arcane_skill_damage";
/// TalentsMarauder#265 L0x498: a volley's next trap lands this much further.
const VOLLEY_STEP: f32 = 80.;
/// Marauder_Chain_spr's width, stretched from the trap to the hook.
const CHAIN_WIDTH: f32 = 144.;
/// Destroy_0 (0x1487b1e90): an Explosion_Item_obj 2.5 big, alarm[0] 4, its 24-frame animation.
const BLAST: &str = "Explosion_Item_obj";
const BLAST_SCALE: f32 = 2.5;
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 24;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    spawns
        .iter()
        .flat_map(|spawn| {
            if spawn.object != TRAP {
                return vec![spawn.clone()];
            }
            let trap = charged(spawn, tree);
            let second = tree.proc(DOUBLE, "").map(|(chance, _)| Spawn {
                chance: Some(chance),
                ..landed(&trap, fx.dummy, VOLLEY_STEP)
            });
            std::iter::once(landed(&trap, fx.dummy, 0.))
                .chain(second)
                .collect()
        })
        .collect()
}

/// The trap thrown `beyond` px past the cursor, its hook and chain out for as long as Step_0,
/// adding hookSpeed to the chain's length a frame, takes to put the hook on the dummy.
fn landed(trap: &Spawn, dummy: f32, beyond: f32) -> Spawn {
    let at = target(dummy, beyond);
    let reach = (at[0] - dummy).hypot(at[1]);
    let speed = (trap.on_end.iter())
        .find(|end| end.object == HOOK)
        .map_or(0., |hook| hook.speed);
    let out = Some((reach / speed).ceil() as u32);
    let on_end = (trap.on_end.iter())
        .map(|end| match end.object.as_str() {
            HOOK => Spawn {
                life: out,
                ..end.clone()
            },
            CHAIN => Spawn {
                life: out,
                grow: end.grow.map(|grow| Grow {
                    max: Some(reach / CHAIN_WIDTH),
                    ..grow
                }),
                ..end.clone()
            },
            _ => end.clone(),
        })
        .collect();
    Spawn {
        on_end,
        ..thrown(trap, [0., 0.], at)
    }
}

/// Destroy_0 blows a trap up when its c4Charge is above 0, which C4 Charged Trap's LST(10, 9)
/// and Betrayal's LST(13, 9) add to (0x14663985f, 0x146644382).
/// Betrayal alone, whose c4Charge blows the trap up in game too, keeps the engine's
/// row that requires C4 Charged Trap.
fn charged(trap: &Spawn, tree: &Tree) -> Spawn {
    if !tree.learned(C4) {
        return trap.clone();
    }
    let charge = (tree.own(C4, CHARGE) + tree.own(BETRAYAL, CHARGE)) / 100.;
    let blast = Spawn {
        object: BLAST.into(),
        scale: Some([BLAST_SCALE; 2]),
        share: Some(1. + charge),
        active_from: Some(BLAST_ACTIVE),
        life: Some(BLAST_LIFE),
        ..Spawn::default()
    };
    let on_end = (trap.on_end.iter())
        .map(|end| {
            if end.object == LANDED {
                Spawn {
                    on_end: vec![blast.clone()],
                    ..end.clone()
                }
            } else {
                end.clone()
            }
        })
        .collect();
    Spawn {
        on_end,
        ..trap.clone()
    }
}

#[cfg(test)]
#[path = "chain_trap_parity_tests.rs"]
mod parity;
