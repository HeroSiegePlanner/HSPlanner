//! White Mage's Heavenly Fire: TalentsWhiteMage#245 (Sep 16 exe) lights a White_Mage_Heavenly_Fire_obj
//! on the cursor point, growing from 0.1 by 0.05 a Step to maxScale 1 + Word of God's and Essence of
//! the Heavens' % (L0x32f, L0x344, L0x355), whose mask stops 14 px × its scale below that point:
//! the dummy 30 px below needs maxScale 1.29. Flame of the Heavens shortens its 0.5 s tick by its %
//! (R3 245#0). Essence of the Heavens makes a White_Mage_Heavenly_Fire_Orb_obj instead (L0x345)
//! that flies the aim at 2 px a Step for its Create_0's 2 s, growing from 0.25 by 0.05 a Step to
//! maxScale, and leaves a flame of that scale each time it is over 42 px from the last, every 22
//! Steps (Orb Step_0 L0xd-L0x21). Righteous Path's controller (L0x365) lights a flame only each
//! time the player walks floor(42 × scale) px (Controller Step_0 L0x7), never for one standing.
//! Chain of Fire rolls 5 % a rank on a flame's hit for a White_Mage_Heavenly_Fire_Chains_obj from
//! the enemy dealing 1 + 25 % a rank of the hit (PC14 case 686, L0x1aa-L0x1be), one hit on a lone
//! dummy. Ascendant Flame's [687] (L0x352) takes the flame's scale up 5 % a rank and its tick down
//! 2 % a rank every 0.5 s from its Create_0's 0.25 s, past maxScale.
use crate::skill_effects::Proc;
use crate::skill_mods::{Tree, pyro};
use crate::skill_motion::Trail;
use crate::skill_scale::{Ascend, Grow};
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "heavenly_fire";
const WORD: &str = "word_of_god";
const FLAME: &str = "flame_of_the_heavens";
const ESSENCE: &str = "essence_of_heavens";
const PATH: &str = "righteous_path";
const CHAIN: &str = "chain_of_fire";
const ASCENDANT: &str = "ascendant_flame";
const ORB: &str = "White_Mage_Heavenly_Fire_Orb_obj";
const CHAINS: &str = "White_Mage_Heavenly_Fire_Chains_obj:Hit";
const PERCENT: f32 = 0.01;
const ORB_SPEED: f32 = 2.;
const ORB_LIFE: u32 = 120;
const ORB_SCALE: f32 = 0.25;
const ORB_GROWTH: f32 = 0.05;
/// The orb's Steps between flames, its 2 px Steps taking it over 42 px.
const FLAME_EVERY: u32 = 22;
const FIRST_RISE: u32 = 15;
const RISE_EVERY: u32 = 30;
/// A chain that finds no other enemy ends after its first jump.
const CHAIN_LIFE: u32 = 9;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if tree.learned(PATH) {
        return Vec::new();
    }
    let wider = (tree.own(WORD, "area_of_effect") + tree.own(ESSENCE, "area_of_effect")) * PERCENT;
    let quicker = 1. - tree.own(FLAME, "faster_cast_rate") * PERCENT;
    let ascend = tree.learned(ASCENDANT).then(|| Ascend {
        first: FIRST_RISE,
        every: RISE_EVERY,
        scale: tree.own(ASCENDANT, "projectile_size") * PERCENT,
        tick: tree.own(ASCENDANT, "faster_cast_rate") * PERCENT,
    });
    let flame = |spawn: &Spawn| Spawn {
        grow: spawn.grow.map(|grow| Grow {
            max: grow.max.map(|max| max + wider),
            ..grow
        }),
        tick: spawn.tick * quicker,
        procs: chain(tree).into_iter().collect(),
        ascend,
        ..spawn.clone()
    };
    let flames = spawns.iter().map(flame);
    match tree.learned(ESSENCE) {
        true => flames.map(|flame| orb(flame, 1. + wider)).collect(),
        false => flames.collect(),
    }
}

/// Essence of the Heavens' orb flying the aim from the cursor point, leaving `flame` behind it.
fn orb(flame: Spawn, max: f32) -> Spawn {
    let [x, y] = pyro::cursor(SKILL);
    let left = Spawn {
        target: false,
        layout: Vec::new(),
        ..flame
    };
    Spawn {
        object: ORB.into(),
        target: true,
        ability: true,
        layout: vec![Placement {
            frame: 0,
            offset: [0.; 2],
        }],
        heading: Some((-y).atan2(x).to_degrees()),
        speed: ORB_SPEED,
        scale: Some([ORB_SCALE; 2]),
        grow: Some(Grow {
            step: ORB_GROWTH,
            max: Some(max),
            ..Grow::default()
        }),
        life: Some(ORB_LIFE),
        trail: Some(Box::new(Trail {
            every: FLAME_EVERY,
            first: FLAME_EVERY - 1,
            gap: 0.,
            spawn: left,
            next: None,
        })),
        ..Spawn::default()
    }
}

/// Chain of Fire's roll on a flame's hit: a chain from the enemy dealing 1 + its % of the hit.
fn chain(tree: &Tree) -> Option<Proc> {
    let (chance, more) = tree.proc(CHAIN, "arcane_skill_damage")?;
    let spawn = Spawn {
        object: CHAINS.into(),
        at_enemy: true,
        life: Some(CHAIN_LIFE),
        share: Some(1. + more * PERCENT),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "heavenly_fire_parity_tests.rs"]
mod parity;
