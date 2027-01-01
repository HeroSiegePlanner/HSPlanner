//! Shield Lancer's Lance Thrust: TalentsShieldLancer case 293 (Sep 16 exe 0x146697070) thrusts a
//! lance thrustRange = 4.5 × (1 + Pole Reach's, Head Collector's and Legion Exterminator's %, and
//! Stab Sequence's on every third use) long (LST(2, 9), LST(11, 10), LST(12, 10), LST(9, 10);
//! L0x155-L0x18e): its Step_0 grows it 0.85 a frame from 1 to thrustRange, then takes 1.15 a frame
//! off. The retract takes the height off as fast as the length (the game takes 0.2 a frame): the
//! lance hits once and has stopped hitting by then.
use crate::skill_effects::{Orbit, Proc};
use crate::skill_mods::Tree;
use crate::skill_sim::{FADE_DELAY, Grow, Spawn};

const THRUST: &str = "Shield_Lancer_Lance_Thrust_obj";
const REACH: [(&str, &str); 3] = [
    ("pole_reach", "skill_range"),
    ("head_collector", "skill_range"),
    ("legion_exterminator", "area_of_effect"),
];
const STAB: &str = "stab_sequence";
const LEGION: &str = "legion_exterminator";
const TRUST: &str = "trust_in_the_thrust";
/// playerEffect[276] counts the uses and gives every third Stab Sequence's range (L0x171-L0x177).
pub(in crate::skill_mods) const CASTS: u64 = 3;
const RANGE: f32 = 4.5;
const START: f32 = 1.;
const GROWTH: f32 = 0.85;
const RETRACT: f32 = 1.15;
const PERCENT: f32 = 0.01;
/// Sprite px in a unit of thrustRange: Trust in the Thrust's ring stands floor(66 × it) out.
const SPRITE_PX: f32 = 66.;
/// Legion Exterminator (projEffect[773]): Alarm_0 turns the lance 90° clockwise and sets
/// orbitRadius 12 and orbitSpeed 12; Step_0 circles it 6 px under the player (L0x7-L0xf).
const WHIRL: Orbit = Orbit {
    radius: 12.,
    speed: 12.,
    below: 6.,
    from: 1,
    turns: true,
    face: -90.,
    ..Orbit::CIRCLE
};
/// The whirl stays active, whatever its length, until orbitEnd reaches 430°.
const WHIRL_END: f32 = 430.;
const FULL_TURN: f32 = 360.;
const BACK: f32 = 180.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let range = range(tree);
    spawns
        .iter()
        .map(|spawn| {
            if spawn.object == THRUST {
                thrust(spawn, tree, range)
            } else {
                spawn.clone()
            }
        })
        .collect()
}

fn range(tree: &Tree) -> f32 {
    let reach: f32 = REACH.iter().map(|&(node, key)| tree.own(node, key)).sum();
    let stab = if stabs(tree) {
        tree.own(STAB, "skill_range")
    } else {
        0.
    };
    RANGE * (1. + (reach + stab) * PERCENT)
}

/// Whether this use is Stab Sequence's third.
fn stabs(tree: &Tree) -> bool {
    tree.learned(STAB) && (tree.cast + 1).is_multiple_of(CASTS)
}

fn thrust(spawn: &Spawn, tree: &Tree, range: f32) -> Spawn {
    let grows = ((range - START) / GROWTH).ceil().max(0.) as u32;
    let lance = Spawn {
        grow: spawn.grow.map(|grow| Grow {
            max: Some(range),
            ..grow
        }),
        life: Some((grows + 1).saturating_sub(FADE_DELAY)),
        fade: (range / RETRACT).ceil() as u32,
        ..spawn.clone()
    };
    let procs = ring(&lance, tree, range);
    let lance = if tree.learned(LEGION) {
        whirl(lance)
    } else {
        lance
    };
    Spawn { procs, ..lance }
}

fn whirl(lance: Spawn) -> Spawn {
    let ends = (WHIRL_END / WHIRL.speed).ceil() as u32;
    Spawn {
        layout: Vec::new(),
        orbit: Some(WHIRL),
        life: Some(ends.saturating_sub(FADE_DELAY)),
        ..lance
    }
}

/// Trust in the Thrust (projEffect[774], ProjectileCollision17 L0xc2-L0xdf): the lance's first
/// hit rings the enemy with 3r lances floor(66 × thrustRange) out, each thrusting at it for 0.5r
/// of the damage. They carry Legion Exterminator's projEffect[773] but not the host, so its
/// Alarm_0 turns them 90° off the enemy and nothing circles them back.
fn ring(lance: &Spawn, tree: &Tree, range: f32) -> Vec<Proc> {
    let count = tree.own(TRUST, "projectile_count").round() as u32;
    let share = tree.own(TRUST, "of_total_damage") * PERCENT;
    let out = (range * SPRITE_PX).floor();
    let turned = if tree.learned(LEGION) { WHIRL.face } else { 0. };
    let lance = |i: u32| {
        let toward = FULL_TURN * i as f32 / count as f32 + BACK;
        Spawn {
            layout: Vec::new(),
            at_enemy: true,
            heading: Some(toward),
            offset: -out,
            faces: Some(toward + turned),
            share: Some(share),
            procs: Vec::new(),
            ..lance.clone()
        }
    };
    (0..count)
        .map(|i| Proc {
            chance: 1.,
            spawn: lance(i),
            pull: None,
            once: true,
        })
        .collect()
}

#[cfg(test)]
#[path = "lance_thrust_parity_tests.rs"]
mod parity;
