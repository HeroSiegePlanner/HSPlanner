//! Marksman's Arrow Turret: TalentsMarksman case 47 (Sep 16 exe 0x1462a8c89) makes one
//! Marksman_Arrow_Turret_obj at the aim point (L0x36b). Its Step_0 (0x148884d10) fires once the
//! attack sprite reaches image 3 (L0x4): projectileAmount = 1 + Multishot's r
//! Marksman_Turret_Arrow_obj 8 px out, arrow i heading D − 4(n − 1) + 8i + 4° (L0x6a-L0x6d), and
//! Burstshot's 3r % fires the volley again 0.15 s later (L0xc, L0x78). Colossalshot fires one
//! piercing arrow 2 + 0.25r big carrying the n arrows' damage (L0x2f-L0x34); This Is My Design
//! one arrow from the turret at each enemy instead (L0x3a-L0x43). Exploding Arrowhead's head
//! sticks 0.75 s, then an Explosion_Item_obj 2 + explosionAOE big goes off (Create_0
//! 0x148874b40, Destroy_0 0x148875200). Cyclone Turret's Marksman_Arrow_Turret_Augment_obj
//! stands min(96, cursor) px along the aim (case 47 L0x388), grows 8 frames, then moves 5 px a
//! frame, firing 3 + 2r rings of 6 + Multishot's r arrows 24 px out at 360/n·i° under gravity
//! 0.625 (Step_0 0x14886dff0 L0x3b-L0x49).
//! One turret's first volley, as the engine counts per entity action; CreateInFreePos's
//! search for a free spot and the cyclone's Burstshot ring are left out, its rings taken 7 frames
//! apart from its 14th frame.
use super::{TURRET_ARROW, TURRET_FALL, TURRET_SPEED, TURRET_STILL, around};
use crate::skill_centre::Path;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::{along, flight};
use crate::skill_mods::pyro::{self, toward};
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "arrow_turret";
const TURRET: &str = "Marksman_Arrow_Turret_obj";
const HEAD: &str = "Marksman_Arrow_Turret_Explosive_Arrow_Head_obj";
const AUGMENT: &str = "Marksman_Arrow_Turret_Augment_obj";
/// Burstshot's roll for the second volley, made in the turret's Step_0.
const ROLL: &str = "Marksman_Arrow_Turret_obj_Step_0";
const MULTISHOT: &str = "multishot";
const BURST: &str = "burstshot";
const HIGH_VELOCITY: &str = "high_velocity";
const TECHNICIAN: &str = "explosive_technician";
const ARROWHEAD: &str = "exploding_arrowhead";
const COLOSSAL: &str = "colossalshot";
const CYCLONE: &str = "cyclone_turret";
const PIERCING: &str = "piercing_arrowheads";
const DESIGN: &str = "this_is_my_design";
const PERCENT: f32 = 0.01;
/// Alarm_0 starts the attack on frame 1; its frames at 10 fps reach image 3 18 frames later.
const FIRE: u32 = 19;
const SPREAD: f32 = 8.;
const OUT: f32 = 8.;
/// Burstshot's alarm[0]: 0.15 s.
const AGAIN: u32 = 9;
/// The turret stays this long after its last volley.
const LINGER: u32 = 20;
const COLOSSAL_SCALE: f32 = 2.;
/// The head's Create_0: 1.25 big, gone 0.75 s later.
const HEAD_SCALE: f32 = 1.25;
const HEAD_LIFE: u32 = 45;
const HEAD_BLAST: f32 = 2.;
const CYCLONE_OUT: f32 = 96.;
/// The augment's Step_0 grows it 0.125 a frame to full size, then moves it.
const GROW: u32 = 8;
const CYCLONE_SPEED: f32 = 5.;
const FIRST_RING: u32 = 14;
const RING_EVERY: u32 = 7;
const RING_ARROWS: u32 = 6;
const RING_OUT: f32 = 24.;
const RING_GRAVITY: f32 = 0.625;
/// The augment shrinks away after its last ring.
const SHRINK: u32 = 29;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let volley = Volley::new(tree, [fx.dummy, 0.]);
    if tree.learned(CYCLONE) {
        return volley.cyclone();
    }
    let life = FIRE + LINGER + if volley.burst.is_some() { AGAIN } else { 0 };
    let turret = spawns
        .iter()
        .filter(|spawn| spawn.object == TURRET)
        .map(|spawn| Spawn {
            life: Some(life),
            ..spawn.clone()
        });
    let first = volley.shots().into_iter().map(|shot| volley.fired(shot));
    turret.chain(first).chain(volley.again()).collect()
}

/// What the turret's Step_0 fires.
struct Volley<'a> {
    tree: &'a Tree<'a>,
    turret: [f32; 2],
    aim: f32,
    /// projectileAmount.
    arrows: u32,
    speed: f32,
    /// Colossalshot's size.
    colossal: Option<f32>,
    burst: Option<f32>,
}

impl<'a> Volley<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let turret = pyro::cursor(SKILL);
        let faster = 1. + tree.own(HIGH_VELOCITY, "projectile_speed_pct") * PERCENT;
        let colossal = tree.own(COLOSSAL, "of_total_damage") * PERCENT;
        Self {
            tree,
            turret,
            aim: toward(turret, dummy),
            arrows: 1 + tree.own(MULTISHOT, "projectile_count") as u32,
            speed: TURRET_SPEED * faster,
            colossal: tree.learned(COLOSSAL).then_some(COLOSSAL_SCALE + colossal),
            burst: tree.proc(BURST, "").map(|(chance, _)| chance),
        }
    }

    /// Where each arrow starts and its heading: This Is My Design's one from the turret at the
    /// dummy, else the fan 8 px out, Colossalshot's one arrow its first.
    fn shots(&self) -> Vec<([f32; 2], f32)> {
        if self.tree.learned(DESIGN) {
            return vec![(self.turret, self.aim)];
        }
        let n = if self.colossal.is_some() {
            1
        } else {
            self.arrows
        };
        (0..n)
            .map(|i| {
                let heading = self.aim + SPREAD * (i + 1) as f32 - SPREAD / 2. * n as f32;
                (along(self.turret, heading, OUT), heading)
            })
            .collect()
    }

    /// The turret's arrow, Colossalshot's one big piercing arrow carrying the volley.
    fn shot(&self, (from, heading): ([f32; 2], f32)) -> Spawn {
        let share = self.colossal.map(|_| self.arrows as f32);
        Spawn {
            scale: self.colossal.map(|size| [size; 2]),
            share,
            ends_on_contact: self.colossal.is_none() && !self.tree.learned(PIERCING),
            ..self.arrow(from, heading, share.unwrap_or(1.))
        }
    }

    /// The first volley's arrow, made on the attack's image 3.
    fn fired(&self, shot: ([f32; 2], f32)) -> Spawn {
        let [x, y] = shot.0;
        Spawn {
            target: true,
            layout: vec![Placement {
                frame: FIRE,
                offset: [x - self.turret[0], y - self.turret[1]],
            }],
            ..self.shot(shot)
        }
    }

    /// Burstshot's second volley, all or none on one roll.
    fn again(&self) -> Option<Spawn> {
        let chance = self.burst?;
        Some(Spawn {
            object: ROLL.into(),
            chance: Some(chance),
            target: true,
            layout: vec![Placement {
                frame: FIRE,
                offset: [0., 0.],
            }],
            ability: true,
            life: Some(AGAIN),
            on_end: self.shots().into_iter().map(|s| self.shot(s)).collect(),
            ..Spawn::default()
        })
    }

    /// A Marksman_Turret_Arrow_obj made at `from` heading `heading`, its head carrying `share`.
    fn arrow(&self, from: [f32; 2], heading: f32, share: f32) -> Spawn {
        Spawn {
            object: TURRET_ARROW.into(),
            orbit: Some(flight(from, heading, self.speed, TURRET_STILL)),
            fall: Some(TURRET_FALL),
            ends_on_contact: !self.tree.learned(PIERCING),
            procs: self.head(share).into_iter().collect(),
            ..Spawn::default()
        }
    }

    /// Exploding Arrowhead's head stuck on the enemy hit, going off with `share` of the arrow's
    /// hit and 12 % more a rank.
    fn head(&self, share: f32) -> Option<Proc> {
        if !self.tree.learned(ARROWHEAD) {
            return None;
        }
        let more = 1. + self.tree.own(ARROWHEAD, "arcane_skill_damage") * PERCENT;
        let size = HEAD_BLAST + self.tree.own(TECHNICIAN, "area_of_effect") * PERCENT;
        Some(Proc {
            chance: 1.,
            spawn: Spawn {
                object: HEAD.into(),
                at_enemy: true,
                ability: true,
                scale: Some([HEAD_SCALE; 2]),
                life: Some(HEAD_LIFE),
                on_end: vec![Spawn {
                    share: Some(share * more),
                    ..pyro::blast(size)
                }],
                ..Spawn::default()
            },
            pull: None,
            once: false,
        })
    }

    /// Cyclone Turret's augment in the turret's place, with its rings.
    fn cyclone(&self) -> Vec<Spawn> {
        let cursor = pyro::cursor(SKILL);
        let aim = toward([0., 0.], cursor);
        let from = along([0., 0.], aim, CYCLONE_OUT.min(cursor[0].hypot(cursor[1])));
        let rings = self.tree.own(CYCLONE, "projectile_count") as u32;
        let life = FIRST_RING + RING_EVERY * rings.saturating_sub(1) + SHRINK;
        let path = Path {
            from,
            wait: GROW,
            spin: None,
            to: along(from, aim, CYCLONE_SPEED * life as f32),
            speed: CYCLONE_SPEED,
            moves: life,
        };
        let augment = Spawn {
            object: AUGMENT.into(),
            orbit: Some(Orbit {
                path: Some(path),
                ..Orbit::CIRCLE
            }),
            scale: Some([0.; 2]),
            grow: Some(Grow {
                step: 1. / GROW as f32,
                max: Some(1.),
                ..Grow::default()
            }),
            ability: true,
            life: Some(life),
            ..Spawn::default()
        };
        let n = RING_ARROWS + self.tree.own(MULTISHOT, "projectile_count") as u32;
        let ring = |k: u32| {
            let frame = FIRST_RING + RING_EVERY * k;
            let centre = path.at(frame);
            around(n).map(move |heading| Spawn {
                frame,
                fall: Some(Fall {
                    gravity: RING_GRAVITY,
                    ..TURRET_FALL
                }),
                ..self.arrow(along(centre, heading, RING_OUT), heading, 1.)
            })
        };
        std::iter::once(augment)
            .chain((0..rings).flat_map(ring))
            .collect()
    }
}

#[cfg(test)]
#[path = "arrow_turret_parity_tests.rs"]
mod parity;
