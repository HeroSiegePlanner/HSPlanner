//! Demonspawn's Blood Bolts: talent case 209 (Sep 16 exe 0x14652baba) takes one branch, the
//! highest learned of Mark of the Demon (L0x317), Wave of Blood (L0x325), Demon Sentry (L0x333),
//! Bloodshed (L0x349) and, with none, Demonspawn_Blood_Bolts_Controller_obj (L0x384), whose Steps
//! throw XSP(3 + High Hemoglobin's 2r) volleys of three Demonspawn_Blood_Bolt_obj at −90/0/+90° off
//! the cursor. Advanced Metabolism homes the controller's bolts on the nearest enemy.
use super::Tree;
use super::demonspawn::unless_one;
use super::jotunn::{ability_last, along, damage_life, flight};
use crate::skill_effects::Proc;
use crate::skill_homing::point_direction;
use crate::skill_motion::Accel;
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "blood_bolts";
const HEMOGLOBIN: &str = "high_hemoglobin";
const VOLUME: &str = "volume_increase";
const ADRENALINE: &str = "adrenaline_secretion";
const FORMULA: &str = "demonic_formula";
const METABOLISM: &str = "advanced_metabolism";
const SENTRY: &str = "demon_sentry";
const BLOODSHED: &str = "bloodshed";
const MARK: &str = "mark_of_the_demon";
const WAVE: &str = "wave_of_blood";
const PERCENT: f32 = 0.01;
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// L0x2cb: three volleys before High Hemoglobin's.
const VOLLEYS: u32 = 3;
/// Controller Step_0 L0x35-L0x38: a volley from its first Step, a Step after the case makes it,
/// then every 0.05 s (3 frames counted down to the fourth).
const FIRST: u32 = 1;
const EVERY: u32 = 4;
/// L0x18: a volley's bolts, 16 px along their direction from 6 px under the player.
const SPREAD: [f32; 3] = [-90., 0., 90.];
const OUT: f32 = 16.;
const BELOW: f32 = 6.;
/// L0x2ce/L0x30d: 5 px a frame × (1 + Adrenaline Secretion's %); the parent moves it from age 2.
const SPEED: f32 = 5.;
const STILL: u32 = 2;
/// Create_0: destroyTimer 3 s; projType 1 ends it on its hit.
pub(super) const BOLT: &str = "Demonspawn_Blood_Bolt_obj";
const BOLT_TIMER: f64 = 3.;
/// Advanced Metabolism's bolt, homing on its target (skill_homing.rs HOMERS).
pub(super) const HOMING: &str = "Demonspawn_Blood_Bolt_obj:Homing";
/// Mark Create_0: destroyTimer 2 s, a hit every 0.5 s; from Alarm_10 its Step_0 takes 0.075 off
/// its scale a Step and destroys it at 0.
pub(super) const MARK_OBJ: &str = "Demonspawn_Blood_Bolt_Mark_obj";
const MARK_TIMER: f64 = 2.;
const MARK_TICK: f32 = 30.;
const MARK_SHRINK: f32 = 0.075;
/// skill_sim's frames from a run-out destroyTimer to the first fading Step.
const FADE_DELAY: u32 = 2;
/// Made by a hit in its creator's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// L0x325: Demonspawn_Blood_Bolt_Wave_obj at the player along the aim, one hit; Other_7 destroys
/// it when its 16 frames at 14 fps run out.
pub(super) const WAVE_OBJ: &str = "Demonspawn_Blood_Bolt_Wave_obj";
const WAVE_LIFE: u32 = 69;
/// L0x335: 1 + r Demonspawn_Blood_Bolt_Demon_obj round the player, 16 px out; Create_0:
/// destroyTimer 10 s, attackTimer 0.1 s, attackTimerMax 2 s, skillAdd −10.
pub(super) const DEMON: &str = "Demonspawn_Blood_Bolt_Demon_obj";
const DEMON_TIMER: f64 = 10.;
const ATTACK_FIRST: f64 = 6.;
const ATTACK_MAX: f64 = 120.;
/// Demon Step_0: a bolt every 0.05 s (3 frames counted down to the fourth), turned skillAdd off
/// its aim: −10, 0, 10 and again.
const SHOT_WAIT: u32 = 3;
const TURN_FROM: f32 = -10.;
const TURN_STEP: f32 = 10.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.])
}

/// The cast with the dummy at `dummy` and the volleys aimed along +x.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2]) -> Vec<Spawn> {
    aimed(tree, dummy, AIM)
}

/// The cast with the volleys aimed `aim` degrees.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy);
    if tree.learned(MARK) {
        vec![cast.mark()]
    } else if tree.learned(WAVE) {
        vec![cast.wave()]
    } else if tree.learned(SENTRY) {
        cast.demons()
    } else if tree.learned(BLOODSHED) {
        vec![cast.bloodshed()]
    } else {
        cast.volleys(aim)
    }
}

/// One cast: the tree, where the dummy stands and how its bolts fly.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    speed: f32,
    scale: f32,
    /// XSP(3 + 2r): the controller's volleys, a demon's bolts an attack.
    count: u32,
    homes: bool,
    life: u32,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let size = tree.own(VOLUME, "projectile_size") + tree.own(MARK, "area_of_effect");
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        Self {
            tree,
            dummy,
            speed: SPEED * (1. + tree.own(ADRENALINE, "projectile_speed_pct") * PERCENT),
            scale: 1. + size * PERCENT + tree.mods.size_bonus,
            count: VOLLEYS + tree.own(HEMOGLOBIN, "projectile_count") as u32,
            homes: tree.learned(METABOLISM),
            life: damage_life(BOLT_TIMER * SECOND, stretch),
            stretch,
        }
    }

    /// The controller's volleys, one every 4 frames.
    fn volleys(&self, aim: f32) -> Vec<Spawn> {
        let volley = |i: u32| SPREAD.map(|turn| self.bolt(FIRST + EVERY * i, aim + turn));
        (0..self.count).flat_map(volley).collect()
    }

    /// A controller bolt made `frame` frames into the cast heading `heading`: straight, or homing
    /// on the dummy.
    fn bolt(&self, frame: u32, heading: f32) -> Spawn {
        let from = along([0., BELOW], heading, OUT);
        if self.homes {
            return Spawn {
                object: HOMING.into(),
                layout: vec![Placement {
                    frame,
                    offset: from,
                }],
                heading: Some(heading),
                speed: self.speed,
                accel: Some(Accel {
                    from: 0.,
                    step: self.speed,
                    rate: 0.,
                    steer: None,
                }),
                ..self.carrier()
            };
        }
        Spawn {
            frame,
            orbit: Some(flight(from, heading, self.speed, STILL)),
            ..self.carrier()
        }
    }

    /// What every bolt is: its size and life, ending on its hit.
    fn carrier(&self) -> Spawn {
        Spawn {
            object: BOLT.into(),
            life: Some(self.life),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            ends_on_contact: true,
            ..Spawn::default()
        }
    }

    /// Bloodshed (L0x352-L0x371): one bolt toward each enemy in 320 px, 16 px out from the player,
    /// flying through it ([56] true). Homing changes nothing on a bolt aimed at its target.
    fn bloodshed(&self) -> Spawn {
        let heading = point_direction([0., 0.], self.dummy);
        Spawn {
            orbit: Some(flight(
                along([0., 0.], heading, OUT),
                heading,
                self.speed,
                STILL,
            )),
            ends_on_contact: false,
            ..self.carrier()
        }
    }

    /// Mark of the Demon: a mark at the cursor, the case's size, hitting every 0.5 s; each hit
    /// makes a bolt (PC12 case 636).
    fn mark(&self) -> Spawn {
        let fades = damage_life(MARK_TIMER * SECOND, self.stretch);
        Spawn {
            object: MARK_OBJ.into(),
            layout: vec![Placement {
                frame: 0,
                offset: [self.dummy[0], self.dummy[1] - TARGET_ABOVE],
            }],
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            tick: MARK_TICK,
            life: Some(fades - FADE_DELAY),
            fade: (self.scale / MARK_SHRINK).ceil() as u32 + 1,
            shrink: MARK_SHRINK,
            procs: vec![Proc {
                chance: 1.,
                spawn: self.marked(),
                pull: None,
                once: false,
            }],
            ..Spawn::default()
        }
    }

    /// PC12 636's bolt: 16 px out from the player toward the enemy the mark hit, the mark's size
    /// and speed, never homing; Demonic Formula's [56] (4r, true) has it fly through.
    fn marked(&self) -> Spawn {
        Spawn {
            at_player: true,
            aim: true,
            offset: OUT,
            speed: self.speed,
            active_from: Some(STEP_MADE),
            life: Some(self.life - STEP_MADE),
            ends_on_contact: !self.tree.learned(FORMULA),
            ..self.carrier()
        }
    }

    /// Wave of Blood: one wave from the player along the aim at the bolts' speed (above its
    /// maxSpeed 4, so it never speeds up), hitting each enemy once.
    fn wave(&self) -> Spawn {
        Spawn {
            object: WAVE_OBJ.into(),
            orbit: Some(flight([0., 0.], AIM, self.speed, STILL)),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            life: Some(WAVE_LIFE),
            ..Spawn::default()
        }
    }

    /// Demon Sentry: 1 + r demons, each firing its attacks at the dummy until it goes.
    fn demons(&self) -> Vec<Spawn> {
        let count = self.tree.own(SENTRY, "summon_max_amount").max(1.) as u32;
        let speed = f64::from(self.tree.own(SENTRY, "summon_attack_speed")) / 100.;
        let last = ability_last(DEMON_TIMER * SECOND, self.stretch);
        let shots = shots(self.count, speed, last);
        let demon = |i: u32| {
            let at = along([0., 0.], FULL_TURN / count as f32 * i as f32, OUT);
            let toward = point_direction(at, self.dummy);
            let bolts = shots
                .iter()
                .map(move |&(age, turn)| self.shot(age, at, toward, turn));
            std::iter::once(self.demon(at, last)).chain(bolts)
        };
        (0..count).flat_map(demon).collect()
    }

    fn demon(&self, at: [f32; 2], last: u32) -> Spawn {
        Spawn {
            object: DEMON.into(),
            layout: vec![Placement {
                frame: 0,
                offset: at,
            }],
            ability: true,
            life: Some(last),
            ..Spawn::default()
        }
    }

    /// A demon's bolt at `age`, `turn` off its aim `toward` the dummy, 16 px out from it. Homing
    /// without a target (the demon sets none) straightens it to its defaultDir at its first
    /// homing Step, within 10° (StepDamageParentHoming L0x19-L0x24).
    fn shot(&self, age: u32, at: [f32; 2], toward: f32, turn: f32) -> Spawn {
        let heading = toward + turn;
        // The straightening is taken at its making, 0.9 px off the game's line.
        let flies = if self.homes { toward } else { heading };
        Spawn {
            frame: age,
            orbit: Some(flight(along(at, heading, OUT), flies, self.speed, STILL)),
            ..self.carrier()
        }
    }
}

/// The ages at which a demon living to `last` fires and how far each bolt turns off its aim
/// (Step_0 L0x12-L0x16, L0x22-L0x59): an attack counts down from 0.1 s and, reaching 0 in a
/// Step, restarts at 2 s × (1 − `speed`) and loads `count` bolts; a timer that restarts at 0 or
/// below never counts again. A loaded demon fires when its shot timer is out, else counts it
/// down; between attacks the timer waits.
fn shots(count: u32, speed: f64, last: u32) -> Vec<(u32, f32)> {
    let reload = ATTACK_MAX - ATTACK_MAX * speed;
    let (mut attack, mut loaded, mut wait, mut turn) = (ATTACK_FIRST, 0, 0, TURN_FROM);
    let mut fired = Vec::new();
    for age in 1..last {
        if attack > 0. {
            attack -= 1.;
            if attack <= 0. {
                attack = reload;
                loaded = count;
            }
        }
        if loaded == 0 {
            continue;
        }
        if wait > 0 {
            wait -= 1;
            continue;
        }
        fired.push((age, turn));
        loaded -= 1;
        wait = SHOT_WAIT;
        turn = if turn + TURN_STEP > -TURN_FROM {
            TURN_FROM
        } else {
            turn + TURN_STEP
        };
    }
    fired
}

#[cfg(test)]
#[path = "blood_bolts_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "blood_bolts_tests.rs"]
mod tests;
