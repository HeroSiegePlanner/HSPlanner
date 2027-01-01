//! Marksman's Gunner Drone: TalentsMarksman case 55 (Sep 16 exe 0x1462cbe33) makes a
//! Marksman_Gunner_Drone_Orbitting_obj at orbitAngle 0, 48 px round the player's (x, y + 6),
//! turned 6° a Step (Orbit_Parent_obj Step_0 0x148e0e000). Its Step_0 (0x1488dc5e0) fires on its
//! 7th Step: 1 + Splitting Shot's r + M.E.C.H.A.'s 1 + r Marksman_Drone_Bullet_obj 8 px out, 6°
//! apart round the way to the enemy, all on the player's singleHitPackId, so one of them hits
//! (L0x1d-L0x2f); Burst Engine's 2r % fires r more volleys with them, armed 0.1 s apart (L0x1f,
//! L0x30). A bullet snaps onto the enemy it touches and leaves a Marksman_Drone_Shot_obj chain
//! (max_bounces 4), or with Nanodrones an Explosion_Item_obj 0.5 big (Step_0 0x1488b2080
//! L0xd-L0x33). Circuit Breaker fires Marksman_Drone_Chainlightning_obj in the bullets' place
//! (L0x18-L0x1c); C.Y.C.L.O.P.S. a laser at the enemy instead, hitting every 0.25 s (L0x17,
//! L0x60-L0x6b, Laser Create_0 0x1488b5f30). Explosive Toolkit's 3r % a bullet makes an
//! Explosion_Item_obj 1.75 big on its first hit (PC03 case 379); Immolating Impact's 4r % a hit
//! a Pyromancer_Firenova_obj 0.5 big on a burning enemy (case 380).
//! One drone's first volley, as the engine counts per entity action, the laser for one
//! base volley interval; the drone's turn toward its enemy, M.E.C.H.A.'s look and Circuit
//! Breaker's later volleys (on the first one's pack) are left out, and the dummy counts as
//! burning once Burning Shot is learned.
use super::fan;
use crate::skill_chain::Chain;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::{along, flight};
use crate::skill_mods::pyro::{self, toward};
use crate::skill_mods::storm_dash::placed;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "gunner_drone";
const DRONE: &str = "Marksman_Gunner_Drone_Orbitting_obj";
const BULLET: &str = "Marksman_Drone_Bullet_obj";
const SHOT: &str = "Marksman_Drone_Shot_obj";
const LIGHTNING: &str = "Marksman_Drone_Chainlightning_obj";
const BOLT: &str = "Marksman_Drone_Chainlightning_obj:Bolt";
const LASER: &str = "Marksman_Drone_Laser_obj";
const BEAM: &str = "Marksman_Drone_Laser_obj:Beam";
/// Burst Engine's roll for the volleys after the first, made in the drone's Step_0.
const ROLL: &str = "Marksman_Gunner_Drone_Orbitting_obj_Step_0";
const TOOLKIT: &str = "explosive_toolkit";
const BURNING: &str = "burning_shot";
const BURST: &str = "burst_engine";
const IMMOLATING: &str = "immolating_impact";
const SPLITTING: &str = "splitting_shot";
const CIRCUIT: &str = "circuit_breaker";
const CYCLOPS: &str = "c_y_c_l_o_p_s";
const MECHA: &str = "m_e_c_h_a";
const NANODRONES: &str = "nanodrones";
const PERCENT: f32 = 0.01;
const RADIUS: f32 = 48.;
const TURN: f32 = 6.;
const BELOW: f32 = 6.;
/// Create_0's shootTimer 0.1 s runs out on its 7th Step.
const FIRE: u32 = 7;
const SPREAD: f32 = 6.;
const OUT: f32 = 8.;
/// The bullet's Create_0: deltaSpeed 15, destroyTimer 0.75 s from its Alarm_0.
const SPEED: f32 = 15.;
const BULLET_LIFE: u32 = 45;
/// alarm[0] = 1 arms it, so it first moves two Steps on, as the turret's arrow; each later volley
/// is armed 0.1 s after the one before.
const STILL: u32 = 3;
const BURST_GAP: u32 = 6;
const SHOT_BOUNCES: u32 = 4;
const SHOT_TICK: f32 = 1.;
/// The drone stays this long after its last volley.
const LINGER: u32 = 30;
const NANO_BLAST: f32 = 0.5;
/// Alarm_2: Nanodrones' drones are 0.4 big.
const NANO_SCALE: f32 = 0.4;
const TOOLKIT_BLAST: f32 = 1.75;
const NOVA_MAX: f32 = 0.5;
/// Chain_Lightning_Parent_obj without projTravel: one hit on a lone dummy, gone at its first jump.
const LIGHTNING_LIFE: u32 = 13;
const BOLT_WIDTH: f32 = 417.;
/// tick_frequency 0.25 s, counted for one base volley interval (shootCooldown 1.35 s); Step_0
/// stretches the laser to image_xscale = its distance / 80.
const LASER_TICK: f32 = 15.;
const LASER_FOR: u32 = 81;
const LASER_WIDTH: f32 = 80.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let volley = Volley::new(tree, [fx.dummy, 0.]);
    let drone = spawns
        .iter()
        .filter(|spawn| spawn.object == DRONE)
        .map(|spawn| volley.drone(spawn));
    drone.chain(volley.fired()).collect()
}

/// The drone's place after its `step`-th Step.
fn drone_at(step: u32) -> [f32; 2] {
    along([0., BELOW], TURN * step as f32, RADIUS)
}

/// What the drone's Step_0 fires on its 7th Step.
struct Volley<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    drone: [f32; 2],
    aim: f32,
    /// splittingShot.
    bullets: u32,
    /// Burst Engine's chance and its extra volleys.
    burst: Option<(f32, u32)>,
}

impl<'a> Volley<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let drone = drone_at(FIRE);
        let mecha = tree.own(MECHA, "projectile_count");
        let burst = tree.proc(BURST, "projectile_count");
        Self {
            tree,
            dummy,
            drone,
            aim: toward(drone, dummy),
            bullets: 1 + (tree.own(SPLITTING, "projectile_count") + mecha) as u32,
            burst: burst.map(|(chance, volleys)| (chance, volleys as u32)),
        }
    }

    fn drone(&self, spawn: &Spawn) -> Spawn {
        let last = match self.burst {
            _ if self.tree.learned(CYCLOPS) => FIRE + LASER_FOR,
            Some((_, volleys)) if !self.tree.learned(CIRCUIT) => FIRE + BURST_GAP * volleys,
            _ => FIRE,
        };
        Spawn {
            life: Some(last + LINGER),
            scale: (self.tree.learned(NANODRONES)).then_some([NANO_SCALE; 2]),
            ..spawn.clone()
        }
    }

    fn fired(&self) -> Vec<Spawn> {
        if self.tree.learned(CYCLOPS) {
            return self.laser();
        }
        if self.tree.learned(CIRCUIT) {
            return self.lightning();
        }
        let first = self.volley(STILL, true).map(|(from, bullet)| Spawn {
            layout: vec![Placement {
                frame: FIRE,
                offset: from,
            }],
            ..bullet
        });
        first.chain(self.again()).collect()
    }

    /// One volley's start points and bullets armed `still` frames after they are made; in the
    /// first, the bullet nearest the aim lands the pack's hit.
    fn volley(&self, still: u32, first: bool) -> impl Iterator<Item = ([f32; 2], Spawn)> + '_ {
        let turns: Vec<f32> = fan(self.bullets, SPREAD).collect();
        let nearest = (turns.iter().enumerate())
            .min_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
            .map(|(i, _)| i);
        turns.into_iter().enumerate().map(move |(i, turn)| {
            let heading = self.aim + turn;
            let from = along(self.drone, heading, OUT);
            let hits = first && Some(i) == nearest;
            (from, self.bullet(from, heading, still, hits))
        })
    }

    /// Burst Engine's volleys, all or none on one roll, made with the first and armed later.
    fn again(&self) -> Option<Spawn> {
        let (chance, volleys) = self.burst?;
        let armed = |k: u32| self.volley(STILL + BURST_GAP * (k - 1), false);
        Some(Spawn {
            object: ROLL.into(),
            chance: Some(chance),
            layout: vec![Placement {
                frame: FIRE,
                offset: self.drone,
            }],
            ability: true,
            life: Some(BURST_GAP),
            on_end: (1..=volleys).flat_map(armed).map(|(_, b)| b).collect(),
            ..Spawn::default()
        })
    }

    fn bullet(&self, from: [f32; 2], heading: f32, still: u32, hits: bool) -> Spawn {
        let nano = self.tree.learned(NANODRONES);
        let shot = Spawn {
            object: SHOT.into(),
            at_enemy: true,
            tick: SHOT_TICK,
            procs: self.procs(true),
            ..Spawn::default()
        };
        let blast = Spawn {
            at_enemy: true,
            procs: self.procs(true),
            ..pyro::blast(NANO_BLAST)
        };
        Spawn {
            object: BULLET.into(),
            orbit: Some(flight(from, heading, SPEED, still)),
            life: Some(still + BULLET_LIFE),
            ability: !hits,
            ends_on_contact: true,
            chain: (!nano).then(|| {
                Box::new(Chain {
                    bounces: SHOT_BOUNCES,
                    spawn: shot,
                    snaps: true,
                    carrier_hits: false,
                })
            }),
            on_end: nano.then_some(blast).into_iter().collect(),
            procs: self.procs(true),
            ..Spawn::default()
        }
    }

    /// Circuit Breaker's lightning from each bullet's start to the dummy, the one nearest the
    /// aim landing the pack's hit.
    fn lightning(&self) -> Vec<Spawn> {
        let volley: Vec<_> = self.volley(STILL, true).collect();
        let zap = |(from, bullet): ([f32; 2], Spawn)| {
            let (dx, dy) = (self.dummy[0] - from[0], self.dummy[1] - from[1]);
            let bolt = Spawn {
                ability: true,
                heading: Some(toward(from, self.dummy)),
                scale: Some([dx.hypot(dy) / BOLT_WIDTH, 1.]),
                life: Some(LIGHTNING_LIFE),
                ..placed(BOLT, FIRE, [from[0] + dx / 2., from[1] + dy / 2.])
            };
            let hit = Spawn {
                ability: bullet.ability,
                life: Some(LIGHTNING_LIFE),
                procs: self.procs(true),
                ..placed(LIGHTNING, FIRE, self.dummy)
            };
            [bolt, hit]
        };
        volley.into_iter().flat_map(zap).collect()
    }

    /// C.Y.C.L.O.P.S.'s laser: a hit on the dummy every tick, drawn from the drone each frame.
    fn laser(&self) -> Vec<Spawn> {
        let hit = Spawn {
            tick: LASER_TICK,
            life: Some(LASER_FOR),
            procs: self.procs(false),
            ..placed(LASER, FIRE, self.dummy)
        };
        let beam = |frame: u32| {
            let from = drone_at(frame);
            let far = (self.dummy[0] - from[0]).hypot(self.dummy[1] - from[1]);
            Spawn {
                ability: true,
                heading: Some(toward(from, self.dummy)),
                scale: Some([far / LASER_WIDTH, 1.]),
                life: Some(1),
                ..placed(BEAM, frame, from)
            }
        };
        std::iter::once(hit)
            .chain((FIRE..FIRE + LASER_FOR).map(beam))
            .collect()
    }

    /// Explosive Toolkit's blast, on a carrier's first hit unless the laser re-arms it each tick,
    /// and Immolating Impact's nova once Burning Shot can set the dummy burning.
    fn procs(&self, once: bool) -> Vec<Proc> {
        let toolkit = self
            .tree
            .proc(TOOLKIT, "arcane_skill_damage")
            .map(|(chance, more)| {
                let spawn = Spawn {
                    at_enemy: true,
                    share: Some(1. + more * PERCENT),
                    ..pyro::blast(TOOLKIT_BLAST)
                };
                Proc {
                    chance,
                    spawn,
                    pull: None,
                    once,
                }
            });
        let burning = self.tree.learned(BURNING);
        let nova = self.tree.proc(IMMOLATING, "arcane_skill_damage");
        let nova = nova.filter(|_| burning).map(|(chance, more)| Proc {
            chance,
            spawn: Spawn {
                at_enemy: true,
                share: Some(1. + more * PERCENT),
                ..pyro::firenova(NOVA_MAX)
            },
            pull: None,
            once: false,
        });
        toolkit.into_iter().chain(nova).collect()
    }
}

#[cfg(test)]
#[path = "gunner_drone_parity_tests.rs"]
mod parity;
