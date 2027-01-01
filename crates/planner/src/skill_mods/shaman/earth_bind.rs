//! Shaman's Earth Bind: TalentsShaman case 221 (Sep 16 exe, L0x184-L0x1de) lays 1 + Rooting
//! Wave's r Shaman_Earth_Bind_obj, the extra rings rolled together at 3r % a cast (L0x1a0), 128 px
//! apart along the aim from the cursor, or from the player's feet with Field of Roots (L0x1ac,
//! L0x1c9), each with its AoE indicator, 4 × (1 + Lingering Oak's 15r % + Field of Roots' 40r %)
//! big (L0x19b, L0x1aa, L0x1bb) for 5 s × (1 + Lasting Roots' 15r %) (L0x185, L0x1b9).
//! ProjectileCollision13Shaman runs as the enemy hit. Expanding Roots' [660] (2r % a hit,
//! L0x8b-L0xa1) makes a Shaman_Earth_Bind_Expanding_obj 52 px past the enemy on the line from the
//! ring, 4 big for 0.1 s, whose Destroy_0 makes one more 52 px on. Wildfire Growth's [661] (15r %
//! a hit, L0xa9-L0xb4) sends an Augment_Hellfire_Controller_obj from the player toward the enemy
//! at 4 px a Step for 4 s, weaving 3° a Step one way for 15 Steps and then the other way every 30
//! (Step_0). Whenever it is over 32 px from its last Augment_Hellfire_obj it drops one where it
//! is: 0.05 big, growing 0.075 a Step to 1, ticking every 0.25 s for 1.5 s, then shrinking
//! 0.075 a Step. InheritModifiers hands each of these objects the ring's [659]-[661], none of them
//! listed in DisableFromProcs, so in the game their own hits roll Expanding Roots and Wildfire
//! Growth again; the sim rolls them on the rings' hits only.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_motion::{Accel, Trail};
use crate::skill_sim::{self, Grow, Placement, Spawn, TARGET_ABOVE};
use crate::skill_steer::{Turn, Weave};

const SKILL: &str = "earth_bind";
const ROOTS: &str = "Shaman_Earth_Bind_obj";
const GROUND: &str = "Skill_Ground_Effect_obj";
const LASTING: &str = "lasting_roots";
const ROOTING: &str = "rooting_wave";
const EXPANDING: &str = "expanding_roots";
const LINGERING: &str = "lingering_oak";
const FIELD: &str = "field_of_roots";
const WILDFIRE: &str = "wildfire_growth";
const DURATION: &str = "skill_duration";
const AREA: &str = "area_of_effect";
const COUNT: &str = "projectile_count";
const DAMAGE: &str = "poison_skill_damage";
const PERCENT: f32 = 0.01;
const RING_STEP: f32 = 128.;
const EXPAND: &str = "Shaman_Earth_Bind_Expanding_obj";
const EXPAND_STEP: f32 = 52.;
const EXPAND_SCALE: f32 = 4.;
const EXPAND_LIFE: u32 = 6;
const CONTROLLER: &str = "Augment_Hellfire_Controller_obj";
const CONTROLLER_SPEED: f32 = 4.;
const CONTROLLER_LIFE: u32 = 240;
const WEAVE: Weave = Weave {
    rate: 3.,
    first: 15,
    every: 30,
};
const FLAME: &str = "Augment_Hellfire_obj";
/// Over 32 px from the last flame comes after 9 moves of 4 px.
const FLAME_GAP: f32 = 36.;
const FLAME_START: f32 = 0.05;
const FLAME_GROW: f32 = 0.075;
const FLAME_LIFE: u32 = 90;
const FLAME_FADE: u32 = 14;
const FLAME_TICK: f32 = 15.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let roots = Roots::of(tree, fx.dummy);
    let mut laid: Vec<Spawn> = spawns.iter().map(|spawn| roots.laid(spawn)).collect();
    laid.extend(roots.wave(spawns));
    laid
}

struct Roots {
    area: f32,
    lasts: f32,
    at_feet: bool,
    /// The aim, toward the cursor, as a unit vector.
    aim: [f32; 2],
    /// Rooting Wave's chance a cast and its extra rings.
    wave: Option<(f32, u32)>,
    procs: Vec<Proc>,
}

impl Roots {
    fn of(tree: &Tree, dummy: f32) -> Self {
        let cursor = [dummy, -TARGET_ABOVE];
        let length = cursor[0].hypot(cursor[1]);
        let area = tree.own(LINGERING, AREA) + tree.own(FIELD, AREA);
        let wave = tree.proc(ROOTING, COUNT);
        Self {
            area: 1. + area * PERCENT,
            lasts: 1. + tree.own(LASTING, DURATION) * PERCENT,
            at_feet: tree.learned(FIELD),
            aim: cursor.map(|side| side / length),
            wave: wave.map(|(chance, rings)| (chance, rings.round() as u32)),
            procs: [expanding(tree), wildfire(tree)]
                .into_iter()
                .flatten()
                .collect(),
        }
    }

    /// `spawn` of the first ring: at the cursor, or at the player's feet.
    fn laid(&self, spawn: &Spawn) -> Spawn {
        let ring = spawn.object == ROOTS;
        let life = match spawn.life {
            Some(life) if ring => Some((life as f32 * self.lasts).round() as u32),
            life => life,
        };
        Spawn {
            target: !self.at_feet,
            scale: spawn.scale.map(|scale| scale.map(|side| side * self.area)),
            life,
            procs: if ring {
                self.procs.clone()
            } else {
                spawn.procs.clone()
            },
            ..spawn.clone()
        }
    }

    /// Rooting Wave's rings past the first, each bringing its indicator a Step later.
    fn wave(&self, spawns: &[Spawn]) -> Option<Spawn> {
        let (chance, rings) = self.wave?;
        let ring = spawns.iter().find(|spawn| spawn.object == ROOTS)?;
        let ground = spawns.iter().find(|spawn| spawn.object == GROUND);
        let out = |i: u32| self.aim.map(|side| side * RING_STEP * i as f32);
        Some(Spawn {
            chance: Some(chance),
            layout: (1..=rings)
                .map(|i| Placement {
                    frame: 0,
                    offset: out(i),
                })
                .collect(),
            trail: ground.map(|ground| {
                Box::new(Trail {
                    every: u32::MAX,
                    first: 1,
                    gap: 0.,
                    spawn: self.laid(ground),
                    next: None,
                })
            }),
            ..self.laid(ring)
        })
    }
}

/// Expanding Roots' two roots past the enemy a ring hits, on the line from the ring.
fn expanding(tree: &Tree) -> Option<Proc> {
    let (chance, _) = tree.proc(EXPANDING, COUNT)?;
    let root = |at_enemy| Spawn {
        object: EXPAND.into(),
        at_enemy,
        along: true,
        offset: EXPAND_STEP,
        scale: Some([EXPAND_SCALE; 2]),
        life: Some(EXPAND_LIFE),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn: Spawn {
            on_end: vec![root(false)],
            ..root(true)
        },
        pull: None,
        once: false,
    })
}

/// Wildfire Growth's hellfire weaving from the player toward the enemy a ring hits.
fn wildfire(tree: &Tree) -> Option<Proc> {
    let (chance, _) = tree.proc(WILDFIRE, DAMAGE)?;
    let first = Trail {
        every: u32::MAX,
        first: 1,
        gap: 0.,
        spawn: flame(),
        next: None,
    };
    let flames = Trail {
        every: 0,
        first: 0,
        gap: FLAME_GAP,
        spawn: flame(),
        next: Some(Box::new(first)),
    };
    Some(Proc {
        chance,
        spawn: Spawn {
            object: CONTROLLER.into(),
            at_player: true,
            aim: true,
            ability: true,
            speed: CONTROLLER_SPEED,
            accel: Some(Accel {
                from: CONTROLLER_SPEED,
                step: 0.,
                rate: 0.,
                steer: Some(Turn::Weave(WEAVE)),
            }),
            life: Some(CONTROLLER_LIFE),
            trail: Some(Box::new(flames)),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    })
}

fn flame() -> Spawn {
    Spawn {
        object: FLAME.into(),
        scale: Some([FLAME_START; 2]),
        grow: Some(Grow {
            step: FLAME_GROW,
            max: Some(1.),
            ..Grow::default()
        }),
        life: Some(FLAME_LIFE),
        fade: FLAME_FADE,
        shrink: FLAME_GROW,
        tick: FLAME_TICK,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "earth_bind_parity_tests.rs"]
mod parity;
