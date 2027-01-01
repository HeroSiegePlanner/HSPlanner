//! Marksman's Vault: TalentsMarksman case 39 (Sep 16 exe 0x146286998) leaps every use. skillsLeap
//! lifts the player from 16 px with [144] = −96 + floor(64 (1 + High Leap's 10r %)) under the jump
//! gravity 0.35 and moves it d / T px a call toward the cursor. Before each move, once the player is
//! [162] = 48 px past the last salvo and an enemy is within 256 px, it fires [165] = 1 + Rapidshot's r
//! rows of [166] = 1 + Multivault's 2r Marksman_Vault_Arrow_obj from (x, y + 6) + lengthdir(8,
//! direction), 8° apart round point_direction(x, y, enemy x, y + 6), row i held by alarm[0] = 1 + 6i,
//! at [169] = 8 × (1 + Hunter's Aim's 15r %) px a frame (L0x147-L0x171, 0x1460ff948). The arrow
//! (Create_0 0x14892abc0) rises from 16 px at 2 a frame against gravity 0.15 and ends where it lands
//! or on its hit, piercing with Hunter's Aim. Leaping Cyclone (+2 + r to [166]) makes them
//! Marksman_Cycloning_Projectile_obj 360/n·j° round where they are made, 12 px out and 8° a Step,
//! one singleHitPackId a salvo; Explosive Trail leaves an Explosion_Item_obj at (x, y) each salvo,
//! 0.15r big at 8r % of the hit (L0x17b, 0x146103bb6). The landing (L0x281, 0x14610bf37) rings
//! Landing Strike's 3r arrows 360/n·k° out of (x, y + 6) and blasts Safespace's Explosion_Item_obj
//! 2.5 big at (x, y), whose hit drops projEffect[362] = [175] = Safespace's 2r
//! Marksman_Raining_Arrow_obj on the enemy (PC03 case 362, 0x14517de80), each into a 0.35 big
//! blast. iArrow's Marksman_Vault_iArrow_obj (case 39 L0xe7) rides the player's (x, y + 6)
//! hidden in it, 1 + 0.5r big, hitting every 0.4 s for 1 + 1.25r of the hit, and
//! once the leap is over pulses an Explosion_Item_obj 1 + its size big there for as much (Step_0
//! 0x14892e6d0).
//! Rapidshot's rows of cyclones circle on top of the first (alarm[0] only shows them), on
//! its pack: one row is made. The rain falls from its mean 470 px (370 + random(200)).
//! Safespace's blast takes sprite and mask asset 0x1007946, which the Aug 25 data.win
//! lacks: it is drawn and hits as Explosion_Item_obj's own.
use super::multishot::{TORNADO, TORNADO_FACE, TORNADO_ORBIT, TORNADO_TIMER, TORNADO_WIDEN};
use super::{around, fan};
use crate::skill_effects::{Breakout, Drift, Orbit};
use crate::skill_mods::Tree;
use crate::skill_mods::bullet_hell::first_touch;
use crate::skill_mods::jotunn::{damage_life, flight};
use crate::skill_mods::leap::Jump;
use crate::skill_mods::pyro::{self, lengthdir, sure, toward};
use crate::skill_mods::storm_dash::{chains, path};
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "vault";
const RAPIDSHOT: &str = "rapidshot";
const HIGH_LEAP: &str = "high_leap";
const LANDING_STRIKE: &str = "landing_strike";
const HUNTERS_AIM: &str = "hunters_aim";
const EXPLOSIVE_TRAIL: &str = "explosive_trail";
const MULTIVAULT: &str = "multivault";
const CYCLONE: &str = "leaping_cyclone";
const SAFESPACE: &str = "safespace";
const IARROW: &str = "iarrow";
const COUNT: &str = "projectile_count";
const DAMAGE: &str = "physical_skill_damage";
const AREA: &str = "area_of_effect";
const PERCENT: f32 = 0.01;
/// [146], the jump gravity pSt[42] and the rise 64 + [144] = floor(64 (1 + High Leap)) − 32.
const TAKEOFF: f64 = 16.;
const GRAVITY: f64 = 0.35;
const LIFT: f64 = 64.;
const SINK: f64 = 32.;
const SPACING: f32 = 48.;
/// Salvos and the landing ring start at the player's (x, y + 6), salvos 8 px on along its way.
const BELOW: f32 = 6.;
const OUT: f32 = 8.;
const APART: f32 = 8.;
const ROW_GAP: u32 = 6;
const ARROW: &str = "Marksman_Vault_Arrow_obj";
const SPEED: f32 = 8.;
/// Its Steps run the parent's only once Alarm_0 activates it at age 1.
const STILL: u32 = 3;
const FALL: Fall = Fall {
    height: 16.,
    height_step: 0.,
    z_speed: 2.,
    gravity: 0.15,
};
const CYCLONE_RADIUS: f32 = 12.;
const CYCLONE_TURN: f32 = 8.;
/// 1.4 × orbit_speed once its orbitTimer runs out.
const CYCLONE_SPEED: f32 = 11.2;
const SAFE_SIZE: f32 = 2.5;
const RAIN: &str = "Marksman_Raining_Arrow_obj";
const RAIN_FALL: Fall = Fall {
    height: 470.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.25,
};
const RAIN_SIZE: f32 = 0.35;
const DOWN: f32 = 270.;
const IARROW_OBJ: &str = "Marksman_Vault_iArrow_obj";
const IARROW_TICK: f32 = 24.;

pub(super) fn apply(_: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    Vault::new(tree).spawns()
}

/// One use's leap and what the tree adds to it.
struct Vault {
    dummy: [f32; 2],
    cursor: [f32; 2],
    leap: Jump,
    rows: u32,
    fan: u32,
    speed: f32,
    pierce: bool,
    cyclone: bool,
    /// Explosive Trail's share of the hit and size.
    trail: Option<(f32, f32)>,
    ring: u32,
    /// Safespace's arrows rained on what its blast hits.
    rains: u32,
    /// iArrow's share of the hit and size.
    iarrow: Option<(f32, f32)>,
    stretch: f64,
}

impl Vault {
    fn new(tree: &Tree) -> Self {
        let pct = |node: &str, key: &str| tree.own(node, key) * PERCENT;
        let lift = (LIFT * (1. + f64::from(pct(HIGH_LEAP, "skill_duration")))).floor();
        let fan = tree.own(MULTIVAULT, COUNT) + tree.own(CYCLONE, COUNT);
        Self {
            dummy: [skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy), 0.],
            cursor: pyro::cursor(SKILL),
            leap: Jump {
                takeoff: TAKEOFF,
                rise: lift - SINK,
                gravity: GRAVITY,
            },
            rows: 1 + tree.own(RAPIDSHOT, COUNT).round() as u32,
            fan: 1 + fan.round() as u32,
            speed: SPEED * (1. + pct(HUNTERS_AIM, "projectile_speed_pct")),
            pierce: tree.learned(HUNTERS_AIM),
            cyclone: tree.learned(CYCLONE),
            trail: (tree.learned(EXPLOSIVE_TRAIL))
                .then(|| (pct(EXPLOSIVE_TRAIL, DAMAGE), pct(EXPLOSIVE_TRAIL, AREA))),
            ring: tree.own(LANDING_STRIKE, COUNT).round() as u32,
            rains: tree.own(SAFESPACE, COUNT).round() as u32,
            iarrow: (tree.learned(IARROW))
                .then(|| (1. + pct(IARROW, DAMAGE), 1. + pct(IARROW, AREA))),
            stretch: f64::from(tree.mods.duration_pct * PERCENT),
        }
    }

    /// The leap, the player in it or iArrow, its salvos and its landing.
    fn spawns(&self) -> Vec<Spawn> {
        let path = path(self.leap, self.cursor);
        let landed = path.len() as u32 - 1;
        let land = path[path.len() - 1];
        let heading = toward([0., BELOW], self.cursor);
        let mut spawns = match self.iarrow {
            Some(iarrow) => iarrow_ride(iarrow, landed, land, heading).to_vec(),
            None => vec![self.leap.mover(1, [0.; 2], land)],
        };
        for (call, at) in chains(&path, SPACING) {
            spawns.extend(self.salvo(call, at, heading));
        }
        spawns.extend(self.landing(landed, land));
        spawns
    }

    /// The salvo let out on `call` with the player at `at`: its arrows or cyclones and the trail.
    fn salvo(&self, call: u32, at: [f32; 2], heading: f32) -> Vec<Spawn> {
        let [x, y] = lengthdir(OUT, heading);
        let from = [at[0] + x, at[1] + BELOW + y];
        let aim = toward(at, [self.dummy[0], self.dummy[1] + BELOW]);
        let mut spawns = if self.cyclone {
            self.cyclones(call, from)
        } else {
            let row = |i: u32| fan(self.fan, APART).map(move |turn| (i, turn));
            (0..self.rows)
                .flat_map(row)
                .map(|(i, turn)| self.arrow(call + ROW_GAP * i, from, aim + turn))
                .collect()
        };
        if let Some((share, size)) = self.trail {
            spawns.push(Spawn {
                share: Some(share),
                ..blast(call, at, size)
            });
        }
        spawns
    }

    fn arrow(&self, frame: u32, from: [f32; 2], heading: f32) -> Spawn {
        Spawn {
            object: ARROW.into(),
            frame,
            orbit: Some(flight(from, heading, self.speed, STILL)),
            fall: Some(FALL),
            ends_on_contact: !self.pierce,
            ..Spawn::default()
        }
    }

    /// A salvo's cyclones round `centre` on one pack: the first to touch the dummy lands its hit.
    fn cyclones(&self, call: u32, centre: [f32; 2]) -> Vec<Spawn> {
        let made: Vec<Spawn> = around(self.fan)
            .map(|angle| self.cyclone(call, centre, angle))
            .collect();
        let hitter = first_touch(SKILL, &made);
        let pack = |(j, cyclone): (usize, Spawn)| Spawn {
            ability: Some(j) != hitter,
            ..cyclone
        };
        made.into_iter().enumerate().map(pack).collect()
    }

    fn cyclone(&self, frame: u32, centre: [f32; 2], angle: f32) -> Spawn {
        Spawn {
            object: TORNADO.into(),
            frame,
            orbit: Some(Orbit {
                radius: CYCLONE_RADIUS,
                speed: CYCLONE_TURN,
                spread: TORNADO_WIDEN,
                at: angle,
                turns: true,
                face: TORNADO_FACE,
                fly: TORNADO_FACE,
                drift: Some(Drift {
                    from: centre,
                    step: [0., 0.],
                }),
                breakout: Some(Breakout {
                    at: TORNADO_ORBIT,
                    speed: CYCLONE_SPEED,
                }),
                ..Orbit::CIRCLE
            }),
            life: Some(damage_life(TORNADO_TIMER, self.stretch)),
            ..Spawn::default()
        }
    }

    /// The landing at `land` on `frame`: Landing Strike's ring and Safespace's blast.
    fn landing(&self, frame: u32, land: [f32; 2]) -> Vec<Spawn> {
        let from = [land[0], land[1] + BELOW];
        let ring = around(self.ring).map(|heading| self.arrow(frame, from, heading));
        let safe = (self.rains > 0).then(|| Spawn {
            procs: (0..self.rains).map(|_| sure(rain())).collect(),
            ..blast(frame, land, SAFE_SIZE)
        });
        ring.chain(safe).collect()
    }
}

/// iArrow `size` big dealing `share`, riding the player's (x, y + 6) along `heading` until the
/// landing on `landed`, and its pulse there.
fn iarrow_ride((share, size): (f32, f32), landed: u32, land: [f32; 2], heading: f32) -> [Spawn; 2] {
    let step = land.map(|c| c / landed as f32);
    let ride = Spawn {
        object: IARROW_OBJ.into(),
        orbit: Some(Orbit {
            at: heading,
            turns: true,
            drift: Some(Drift {
                from: [0., BELOW],
                step,
            }),
            ..Orbit::CIRCLE
        }),
        scale: Some([size; 2]),
        share: Some(share),
        tick: IARROW_TICK,
        life: Some(landed),
        ..Spawn::default()
    };
    let pulse = Spawn {
        share: Some(share),
        ..blast(landed, [land[0], land[1] + BELOW], 1. + size)
    };
    [ride, pulse]
}

/// An Explosion_Item_obj `size` big made at `at` on `frame`.
fn blast(frame: u32, at: [f32; 2], size: f32) -> Spawn {
    Spawn {
        layout: vec![Placement { frame, offset: at }],
        ..pyro::blast(size)
    }
}

/// Safespace's arrow made on the enemy the blast hits, falling into its blast.
fn rain() -> Spawn {
    Spawn {
        object: RAIN.into(),
        at_enemy: true,
        heading: Some(DOWN),
        ability: true,
        fall: Some(RAIN_FALL),
        on_end: vec![pyro::blast(RAIN_SIZE)],
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "vault_parity_tests.rs"]
mod parity;
