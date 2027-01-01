//! Samurai's Shuriken Throw, TalentsSamurai case 132 (Sep 16 exe). Its
//! Samurai_Shuriken_Creator_obj throws `shurikens` = 3 + Twin Shurikens' r Samurai_Shuriken_obj
//! along the aim every 0.1 s, one fewer each time, so n(n + 1) / 2 in all. Quickthrow speeds them
//! up 12 % a rank and cuts their shurikenDestroy, 1.25 s, by three quarters of that (L0x245-L0x246);
//! while the timer is longer, a shuriken lands first, 64 frames on.
//! Starstruck rolls 4 %/r on a shuriken's first hit for r half-size, half-speed shurikens 8 px past
//! the enemy, 8° apart round the shuriken's line, and the roll is spent
//! (ProjectileCollision08Samurai L0x51-L0x6b). The game rolls once for all of them; here each rolls
//! on its own, the same hits on average.
//! Ripping Flesh sticks a shuriken on the centre of the enemy it meets, re-hitting every 0.5 s for
//! r s, then rips it off back at 10 px a frame with its hits forgotten and no gravity (Step_0
//! L0x26-L0x50); its destroyTimer gained r s and one more (L0x2d), so it flies on past the player.
//! Cutting Field stops a shuriken 0.75 s on (Alarm_2, Step_0 L0x1d-L0x22); it sinks to the ground
//! and bursts there into 2r shrapnel shurikens 8 px out, 360 / 2r° apart from its line, two thirds
//! its size, 5 px a frame (Destroy_0 L0x10-L0x23). The stop resets a stuck shuriken's destroyTimer
//! to 1.5 s, so it bursts on the enemy 2.25 s after the throw unless it was ripped off before.
//! Shadow Shuriken replaces the Creator: one use throws a 2.5-big shadow 0.85 times as fast without
//! gravity (L0x272-L0x283), the next throws 5r shurikens round it, 360 / 5r° apart from its line,
//! and takes the player there (L0x254-L0x270). The engine's rows recast one use on at attack speed
//! 2, 37 frames, before the shadow turns back at 0.75 s.
//! Slicing Ricochet's bounce off an enemy leaves it in the shuriken's hit list (Collision event), so
//! the lone dummy takes no second hit; Shady Trickster and Empowering Shurikens grant buffs.
use crate::skill_effects::Proc;
use crate::skill_mods::{Mods, Tree};
use crate::skill_sim::{ACTIVATION, Fall, Placement, Spawn};

const SHURIKEN: &str = "Samurai_Shuriken_obj";
const TWIN: &str = "twin_shurikens";
const QUICKTHROW: &str = "quickthrow";
const STARSTRUCK: &str = "starstruck";
const RIPPING_FLESH: &str = "ripping_flesh";
const CUTTING_FIELD: &str = "cutting_field";
const SHADOW: &str = "shadow_shuriken";
const SHURIKENS: u32 = 3;
const BURST_EVERY: u32 = 6;
const PERCENT: f32 = 0.01;
const SECOND: u32 = 60;
const SCALE: f32 = 1.25;
const DESTROY: f32 = 75.;
const DESTROY_CUT: f32 = 0.75;
/// Px a shuriken flies from where it is thrown till its leading edge meets the dummy's circle.
const TO_DUMMY: f32 = 131.25;
const HALF: f32 = 0.5;
const SPLIT_SPREAD: f32 = 8.;
const OUT: f32 = 8.;
const STUCK_TICK: f32 = 30.;
const RIPPED_SPEED: f32 = 10.;
const BACK: f32 = 180.;
const FIELD_STOP: u32 = 45;
const FIELD_BURST: u32 = 135;
const SHRAPNEL_SCALE: f32 = 0.66;
const SHRAPNEL_SPEED: f32 = 5.;
const SHADOW_SPEED: f32 = 0.85;
const SHADOW_SCALE: f32 = 2.5;
/// Frames between two uses at attack speed 2, ceil(72 / 2) + 1: the recast the engine's rows take.
const RECAST: u32 = 37;
const TURN: u64 = 2;
const FULL_TURN: f32 = 360.;

/// Uses replayed: Shadow Shuriken's throw and recast alternate.
pub(crate) fn casts(mods: &Mods) -> u64 {
    if mods.rank(SHADOW) > 0 { TURN } else { 1 }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let throw = Throw::of(tree);
    let ring = tree.own(SHADOW, "projectile_count").round() as u32;
    if ring > 0 {
        let cast = |shuriken: &Spawn| throw.shadow(shuriken, ring, tree.cast);
        return spawns.iter().flat_map(cast).collect();
    }
    let n = SHURIKENS + tree.own(TWIN, "projectile_count").round() as u32;
    spawns
        .iter()
        .map(|shuriken| throw.thrown(shuriken, n))
        .collect()
}

/// What the learned nodes do to each shuriken: Quickthrow's speed-up, Starstruck's chance and
/// split, Cutting Field's shrapnel and Ripping Flesh's frames on the enemy.
struct Throw {
    quick: f32,
    split: Option<(f32, u32)>,
    shrapnel: u32,
    stuck: u32,
}

impl Throw {
    fn of(tree: &Tree) -> Self {
        let split = tree.proc(STARSTRUCK, "projectile_count");
        let stuck = tree.own(RIPPING_FLESH, "skill_duration") * SECOND as f32;
        Self {
            quick: tree.own(QUICKTHROW, "projectile_speed_pct") * PERCENT,
            split: split.map(|(chance, count)| (chance, count.round() as u32)),
            shrapnel: tree.own(CUTTING_FIELD, "projectile_count").round() as u32,
            stuck: stuck.round() as u32,
        }
    }

    /// The Creator's bursts of `n`, `n - 1`, … shurikens, each landing, ended by its timer, stuck
    /// on the dummy or burst into shrapnel.
    fn thrown(&self, shuriken: &Spawn, n: u32) -> Spawn {
        let speed = shuriken.speed * (1. + self.quick);
        let destroy = (DESTROY * (1. - DESTROY_CUT * self.quick)).ceil() as u32;
        let landing = shuriken.life.unwrap_or(destroy);
        let flying = Spawn {
            layout: bursts(&shuriken.layout, n),
            speed,
            life: Some(landing.min(destroy)),
            procs: self.splits(shuriken, 0., speed),
            ..shuriken.clone()
        };
        if self.stuck > 0 {
            let contact = (TO_DUMMY / speed).ceil() as u32;
            let stuck = self.stuck_on(shuriken, destroy, contact);
            return Spawn {
                ends_on_contact: true,
                on_touch: vec![stuck],
                ..flying
            };
        }
        if self.shrapnel == 0 {
            return flying;
        }
        if destroy <= FIELD_STOP {
            return Spawn {
                on_end: self.burst(shuriken),
                ..flying
            };
        }
        let sinking = Spawn {
            fall: shuriken.fall.map(|fall| fallen(fall, FIELD_STOP)),
            life: Some(landing - FIELD_STOP),
            on_end: self.burst(shuriken),
            ..made(shuriken)
        };
        Spawn {
            life: Some(FIELD_STOP),
            on_end: vec![sinking],
            ..flying
        }
    }

    /// Ripping Flesh's shuriken on the enemy `contact` frames after the throw: re-hitting, then
    /// ripped off past the player, or burst on the enemy by Cutting Field's reset timer first.
    fn stuck_on(&self, shuriken: &Spawn, destroy: u32, contact: u32) -> Spawn {
        let ripped = |life: u32, on_end: Vec<Spawn>| Spawn {
            turn: Some(BACK),
            speed: RIPPED_SPEED,
            fall: None,
            life: Some(life),
            on_end,
            ..made(shuriken)
        };
        let on = |life: u32, on_end: Vec<Spawn>| Spawn {
            at_enemy: true,
            keeps_hits: true,
            tick: STUCK_TICK,
            fall: None,
            life: Some(life),
            on_end,
            ..made(shuriken)
        };
        if self.shrapnel == 0 {
            let left = (destroy + SECOND).saturating_sub(contact);
            return on(self.stuck, vec![ripped(left, Vec::new())]);
        }
        let burst = FIELD_BURST.saturating_sub(contact);
        if self.stuck < burst {
            on(
                self.stuck,
                vec![ripped(burst - self.stuck, self.burst(shuriken))],
            )
        } else {
            on(burst, self.burst(shuriken))
        }
    }

    /// Cutting Field's shrapnel, fanned out evenly from the line of the shuriken that bursts.
    fn burst(&self, shuriken: &Spawn) -> Vec<Spawn> {
        let n = self.shrapnel;
        let piece = |i: u32| Spawn {
            turn: Some(FULL_TURN * i as f32 / n as f32),
            offset: OUT,
            speed: SHRAPNEL_SPEED,
            scale: Some([SCALE * SHRAPNEL_SCALE; 2]),
            ..made(shuriken)
        };
        (0..n).map(piece).collect()
    }

    /// Starstruck's split off a shuriken flying `heading` at `speed`.
    fn splits(&self, shuriken: &Spawn, heading: f32, speed: f32) -> Vec<Proc> {
        let Some((chance, n)) = self.split else {
            return Vec::new();
        };
        let spread = |i: u32| SPLIT_SPREAD * (i as f32 - (n - 1) as f32 * HALF);
        let split = |i: u32| Proc {
            chance,
            once: true,
            pull: None,
            spawn: Spawn {
                at_enemy: true,
                offset: OUT,
                heading: Some(heading + spread(i)),
                speed: speed * HALF,
                scale: Some([SCALE * HALF; 2]),
                ..made(shuriken)
            },
        };
        (0..n).map(split).collect()
    }

    /// Shadow Shuriken's `cast`-th use: the shadow out along the aim, or the ring the recast
    /// throws round where the shadow has flown by then.
    fn shadow(&self, shuriken: &Spawn, ring: u32, cast: u64) -> Vec<Spawn> {
        let speed = shuriken.speed * SHADOW_SPEED * (1. + self.quick);
        if cast.is_multiple_of(TURN) {
            let shadow = Spawn {
                layout: vec![Placement {
                    frame: 0,
                    offset: [OUT, 0.],
                }],
                speed,
                scale: Some([SHADOW_SCALE; 2]),
                fall: None,
                life: Some(RECAST),
                ..made(shuriken)
            };
            return vec![shadow];
        }
        let at = OUT + speed * RECAST as f32;
        let thrown = |i: u32| {
            let heading = FULL_TURN * i as f32 / ring as f32;
            let (sin, cos) = heading.to_radians().sin_cos();
            Spawn {
                layout: vec![Placement {
                    frame: 0,
                    offset: [at + cos * OUT, -sin * OUT],
                }],
                heading: Some(heading),
                speed,
                procs: self.splits(shuriken, heading, speed),
                ..made(shuriken)
            }
        };
        (0..ring).map(thrown).collect()
    }
}

/// Every placement of `layout` thrown in bursts of `n`, `n - 1`, … shurikens.
fn bursts(layout: &[Placement], n: u32) -> Vec<Placement> {
    let burst = |at: &Placement| {
        let at = *at;
        (0..n).flat_map(move |k| {
            (k..n).map(move |_| Placement {
                frame: at.frame + BURST_EVERY * k,
                ..at
            })
        })
    };
    layout.iter().flat_map(burst).collect()
}

/// A Samurai_Shuriken_obj as its Create leaves it, falling from 18 px till it lands.
fn made(shuriken: &Spawn) -> Spawn {
    Spawn {
        object: SHURIKEN.into(),
        fall: shuriken.fall,
        life: shuriken.life,
        ..Spawn::default()
    }
}

/// `fall` once an object made with it has lived `frames` frames, gravity pulling from its
/// ACTIVATION-th.
fn fallen(fall: Fall, frames: u32) -> Fall {
    let pull = |fall: Fall, _| Fall {
        z_speed: fall.z_speed - fall.gravity,
        height: fall.height + fall.z_speed - fall.gravity,
        ..fall
    };
    (0..frames.saturating_sub(ACTIVATION)).fold(fall, pull)
}

#[cfg(test)]
#[path = "shuriken_throw_parity_tests.rs"]
mod parity;
