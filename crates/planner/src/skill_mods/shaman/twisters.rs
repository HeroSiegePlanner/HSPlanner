//! Shaman's Twisters: TalentsShaman case 219 (Sep 16 exe 0x14654e1f0) makes 3 + Twistering
//! Multitude's r Shaman_Twister_obj, the i-th turned 0, +10, +20, -20, -10, … from the aim and
//! swaying the other way once the turn wraps (L0xfb-L0xff), each Twisted Winds' 25r % faster
//! (L0xe2). Each twister's hit runs ProjectileCollision13Shaman (0x14521a8f0) over its
//! projEffects: Explosive Gust's [653] sets off an Explosion_Item_obj (L0x75), Windstruck's [650]
//! and Upward Spiral's [651] roll a storm bolt on the enemy hit (L0x4f, L0x61), and Splitting
//! Twister's [654] (L0xf4) splits its single twister, 25r % bigger (L0xc0-L0xc3, L0xcb), into
//! the 3 + Twistering Multitude's r it replaced: made 8 px out from the enemy hit, piercing,
//! half as fast, evenly round from its direction and carrying none of the other procs. The
//! script runs as the enemy (enemyCollisionDamageParent calls it), so `x`, `y` are the enemy's.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_motion::Accel;
use crate::skill_sim::{Placement, Spawn};
use crate::skill_steer::{Turn, Weave};

const SPEED: &str = "twisted_winds";
const MULTITUDE: &str = "twistering_multitude";
const EXPLOSIVE: &str = "explosive_gust";
const WINDSTRUCK: &str = "windstruck";
const UPWARD: &str = "upward_spiral";
const SPLITTING: &str = "splitting_twister";
const PERCENT: f32 = 0.01;
const TWISTERS: u32 = 3;
const TURN_STEP: f32 = 10.;
const TURN_TOP: f32 = 10.;
const TURN_WRAP: f32 = -20.;
/// alarm[1] = 1 + 0.05 s × i shows it and lets it hit on its first Step; Step_0 L0x1e holds it
/// 16 px out along its direction and 6 px down until then.
const STAGGER: u32 = 3;
const PROJ_ACTIVE: u32 = 1;
const HELD: f32 = 16.;
const HELD_DOWN: f32 = 6.;
const EXPLOSION: &str = "Explosion_Item_obj";
const EXPLOSION_FROM: u32 = 4;
const EXPLOSION_LIFE: u32 = 24;
/// The bolts' Alarm_0 shows them a frame on; their 5 frames at 21 fps end them (Other_7).
const STRIKE: &str = "Shaman_Twisters_Windstruck_obj";
const SPIRAL: &str = "Shaman_Twisters_Upward_Spiral_obj";
const STRIKE_FROM: u32 = 1;
const STRIKE_LIFE: u32 = 15;
const SPLIT_SPEED: f32 = 0.5;
const SPLIT_OUT: f32 = 8.;
const FULL_TURN: f32 = 360.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(twister) = spawns.first() else {
        return Vec::new();
    };
    let speed = 1. + tree.own(SPEED, "projectile_speed_pct") * PERCENT;
    let mut count = TWISTERS + tree.own(MULTITUDE, "projectile_count").round().max(0.) as u32;
    let mut procs: Vec<Proc> = [(WINDSTRUCK, STRIKE), (UPWARD, SPIRAL)]
        .into_iter()
        .filter_map(|(node, object)| {
            let (chance, damage) = tree.proc(node, "arcane_skill_damage")?;
            tree.learned(node)
                .then(|| bolt(object, chance, 1. + damage * PERCENT))
        })
        .chain(tree.learned(EXPLOSIVE).then(explosion))
        .collect();
    let mut scale = twister.scale;
    if tree.learned(SPLITTING) {
        let size = 1. + tree.own(SPLITTING, "projectile_size") * PERCENT;
        scale = Some(twister.scale.unwrap_or([1.; 2]).map(|axis| axis * size));
        procs.extend(split(twister, speed, count));
        count = 1;
    }
    let (mut turn, mut sways) = (0_f32, true);
    let mut made = Vec::new();
    for i in 0..count {
        let (sin, cos) = turn.to_radians().sin_cos();
        made.push(Spawn {
            layout: vec![Placement {
                frame: STAGGER * i,
                offset: [cos * HELD, -sin * HELD + HELD_DOWN],
            }],
            heading: Some(turn),
            speed: twister.speed * speed,
            accel: sped(twister.accel, speed, sways),
            active_from: (i > 0).then_some(PROJ_ACTIVE).or(twister.active_from),
            scale,
            procs: procs.clone(),
            ..twister.clone()
        });
        if turn > TURN_TOP {
            (turn, sways) = (TURN_WRAP, !sways);
        } else {
            turn += TURN_STEP;
        }
    }
    made
}

/// The twister's sway at `speed` times its pace, turned the other way unless it `sways`.
fn sped(accel: Option<Accel>, speed: f32, sways: bool) -> Option<Accel> {
    accel.map(|accel| Accel {
        from: accel.from * speed,
        steer: accel.steer.map(|steer| match steer {
            Turn::Weave(weave) if !sways => Turn::Weave(Weave {
                rate: -weave.rate,
                ..weave
            }),
            steer => steer,
        }),
        ..accel
    })
}

/// Explosive Gust's explosion at the enemy a twister hits.
fn explosion() -> Proc {
    Proc {
        chance: 1.,
        spawn: Spawn {
            object: EXPLOSION.into(),
            at_enemy: true,
            active_from: Some(EXPLOSION_FROM),
            life: Some(EXPLOSION_LIFE),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    }
}

/// Windstruck's or Upward Spiral's storm bolt on the enemy hit, at `chance` a hit and
/// `share` of its damage (L0x57, L0x69).
fn bolt(object: &str, chance: f32, share: f32) -> Proc {
    Proc {
        chance,
        spawn: Spawn {
            object: object.into(),
            at_enemy: true,
            active_from: Some(STRIKE_FROM),
            life: Some(STRIKE_LIFE),
            share: Some(share),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    }
}

/// Splitting Twister's `count` piercing children, made 8 px out from the enemy its twister hits.
fn split(twister: &Spawn, speed: f32, count: u32) -> impl Iterator<Item = Proc> {
    let pace = speed * SPLIT_SPEED;
    let child = Spawn {
        layout: Vec::new(),
        heading: None,
        speed: twister.speed * pace,
        accel: sped(twister.accel, pace, true),
        active_from: Some(PROJ_ACTIVE),
        hops: None,
        ..twister.clone()
    };
    (0..count).map(move |i| Proc {
        chance: 1.,
        spawn: Spawn {
            turn: Some(FULL_TURN * i as f32 / count as f32),
            at_enemy: true,
            offset: SPLIT_OUT,
            ..child.clone()
        },
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "twisters_parity_tests.rs"]
mod parity;
