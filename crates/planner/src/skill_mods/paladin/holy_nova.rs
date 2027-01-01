//! Paladin's Holy Nova: TalentsPaladin case 162 (Sep 16 exe, L0x406-L0x46e) makes a
//! Paladin_Holynova_obj on the player, growing from 0.1 toward maxScale 1 + Strength Prayer's
//! 0.2r by lerp 0.075 a frame, deadly 0.25 s and gone once its dissolve runs out after 40 frames
//! (Step_0). Heaven's Chosen's 3r % roll re-arms it once as it would vanish: its hit list
//! cleared, 0.1 big again, deadly another 0.25 s (Step_0 L0xa-L0x13). Faith's Winds makes
//! 1 + 2r novas half as big instead, circling the player 16° a frame from the aim, out from 64 px
//! by 2 px a frame, deadly all along and forgetting whom they hit after each turn of their own
//! (Step_0 L0x1c-L0x25). Mark of Judgement (ProjectileCollision09Paladin 563): a hit on an
//! unmarked enemy marks it with 0.65r of its damage, the next blasts that as a Divine Explosion
//! on it and clears the mark; InheritModifiers leaves 563 off the blast.
//! Heaven's Chosen is left off Faith's Winds' novas, re-armed 144 px out and widening.
use crate::skill_effects::{Proc, Stacks};
use crate::skill_mods::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::Spawn;

const PRAYER: &str = "strength_prayer";
const CHOSEN: &str = "heavens_chosen";
const MARK: &str = "mark_of_judgement";
const WINDS: &str = "faiths_winds";
const AREA: &str = "area_of_effect";
const DAMAGE: &str = "of_total_damage";
const ARCANE: &str = "arcane_skill_damage";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
const BLAST: &str = "Paladin_Fist_of_Heavens_Divine_Explosion_obj";
/// Other_7 ends it after its 14 frames at 30 fps.
const BLAST_LIFE: u32 = 28;
const WINDS_SIZE: f32 = 0.5;
const WINDS_RADIUS: f32 = 64.;
const WINDS_SPREAD: f32 = 2.;
const WINDS_SPEED: f32 = 16.;
/// Circling (host.x, host.y + 6).
const WINDS_BELOW: f32 = 6.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, (tree.cast % 2) as u32)
}

/// A use finding `from` Mark of Judgement marks on the dummy: the nova or Faith's Winds' novas.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, from: u32) -> Vec<Spawn> {
    let [nova] = spawns else {
        return spawns.to_vec();
    };
    let area = 1. + tree.own(PRAYER, AREA) * PERCENT;
    let grown = |size: f32| Grow {
        max: Some(size * area + tree.mods.size_bonus),
        ..nova.grow.unwrap_or_default()
    };
    let nova = Spawn {
        procs: mark(tree, from).into_iter().collect(),
        ..nova.clone()
    };
    let winds = tree.own(WINDS, COUNT).round() as u32;
    if winds > 0 {
        return vec![Spawn {
            grow: Some(grown(WINDS_SIZE)),
            deadly: None,
            orbit: Some(Orbit {
                radius: WINDS_RADIUS,
                speed: WINDS_SPEED,
                count: 1 + winds,
                below: WINDS_BELOW,
                spread: WINDS_SPREAD,
                clears: true,
                ..Orbit::CIRCLE
            }),
            ..nova
        }];
    }
    let nova = Spawn {
        grow: Some(grown(1.)),
        ..nova
    };
    let again = tree.proc(CHOSEN, DAMAGE).map(|(chance, _)| Spawn {
        chance: Some(chance),
        active_from: Some(0),
        ..nova.clone()
    });
    vec![Spawn {
        on_end: again.into_iter().collect(),
        ..nova
    }]
}

/// Mark of Judgement's blast on the hit that finds the dummy marked.
fn mark(tree: &Tree, from: u32) -> Option<Proc> {
    let part = tree.own(MARK, ARCANE) * PERCENT;
    (part > 0.).then(|| Proc {
        chance: 1.,
        spawn: Spawn {
            object: BLAST.into(),
            at_enemy: true,
            life: Some(BLAST_LIFE),
            share: Some(part),
            stacks: Some(Stacks { max: 1, from }),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "holy_nova_parity_tests.rs"]
mod parity;
