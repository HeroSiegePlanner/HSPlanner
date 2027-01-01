//! Marksman's Rocket Turret: TalentsMarksman case 53 (Sep 16 exe 0x1462c5ea8) makes one
//! Marksman_Rocket_Turret_obj at the aim point. Its Step_0 (0x148915ce0) locks on the dummy on
//! its first Step and fires once the attack sprite reaches image 3 (L0x4):
//! shootProjectileAmount = 1 + Mini Sarmat's r + Locked On's 10r, or 1 with Barret Shot
//! (case 53 L0x573, L0x584, L0x58c), Marksman_Homing_Missile_obj 16 px out along its aim (L0x2b),
//! missile i turned 0, 15, 30, -30, -15° off it in turn (L0x5c-L0x5f; Barret Shot's straight)
//! with alarm[0] = 1 + 0.04 s·i (L0x3c). A missile flies shootSpeed 8, Big Bertha's 100r % faster
//! (L0x5aa) and 3× with Barret Shot (missile Alarm_0 L0xd), and explodes as Homing Missile's do,
//! 1 + explosionAOE big (L0x3a: Mininuke's, Barret Shot's, Big Bertha's and The Boom Box's
//! area_of_effect). Blastwave rolls per missile (L0x1d) for a Marksman_Rocket_Turret_Blastwave_obj
//! 64 px past it (missile Collision_Enemy_Parent_obj L0x18-L0x2a). The Boom Box fires
//! Explosion_Item_obj 2.5 + explosionAOE big instead (L0x11, L0x48), each going off at its alarm.
//! One turret's first volley, as the engine counts per entity action; the blast wave's
//! further rings, Multiblast's pulses (no damage[1]) and Stun Blast are left out.
use super::super::Tree;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::pyro::{self, toward};
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "rocket_turret";
const TURRET: &str = "Marksman_Rocket_Turret_obj";
const MISSILE: &str = "Marksman_Homing_Missile_obj";
const WAVE: &str = "Marksman_Rocket_Turret_Blastwave_obj";
const SARMAT: &str = "mini_sarmat";
const LOCKED_ON: &str = "locked_on";
const BARRET: &str = "barret_shot";
const BERTHA: &str = "big_bertha";
const BOOM_BOX: &str = "the_boom_box";
const BLASTWAVE: &str = "blastwave";
const SIZED: [&str; 4] = ["mininuke", BARRET, BERTHA, BOOM_BOX];
const PERCENT: f32 = 0.01;
/// Alarm_0 starts the attack on frame 1; its 4 frames at 10 fps reach image 3 18 frames later.
const FIRE: u32 = 19;
/// 0.04 s a missile, GameMaker keeping the alarm's whole frames.
const STAGGER: f32 = 2.4;
const OUT: f32 = 16.;
const SPREAD: [f32; 5] = [0., 15., 30., -30., -15.];
const SPEED: f32 = 8.;
const BARRET_SPEED: f32 = 3.;
/// Missile Step_0 L0x1b: gone 800 px from where it was made.
const RANGE: f32 = 800.;
const EXPLOSION_OUT: f32 = 32.;
const BOOM_SCALE: f32 = 2.5;
/// An Explosion_Item_obj is gone 14 frames after its alarm sets it off.
const BLAST_AFTER: u32 = 14;
/// Blastwave Create_0: alarm[1] 1 arms it, 1.25 big; 10 frames at 30 fps.
const WAVE_OUT: f32 = 64.;
const WAVE_SCALE: f32 = 1.25;
const WAVE_LIFE: u32 = 20;
/// Big Bertha draws the turret 1.5 big (case 53 L0x593).
const BERTHA_SCALE: f32 = 1.5;
/// The turret stays this long after its last missile leaves.
const LINGER: u32 = 20;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let volley = Volley::new(tree, [fx.dummy, 0.]);
    let life = FIRE + alarm(volley.count - 1) + LINGER;
    let scale = tree.learned(BERTHA).then_some([BERTHA_SCALE; 2]);
    let turret = spawns
        .iter()
        .filter(|spawn| spawn.object == TURRET)
        .map(|spawn| Spawn {
            life: Some(life),
            scale: scale.or(spawn.scale),
            ..spawn.clone()
        });
    turret
        .chain((0..volley.count).map(|i| volley.shot(i)))
        .collect()
}

/// What case 53 hands the turret for its volley.
struct Volley<'a> {
    tree: &'a Tree<'a>,
    count: u32,
    aim: f32,
    speed: f32,
    /// explosionAOE.
    size: f32,
    barret: bool,
}

impl<'a> Volley<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let barret = tree.learned(BARRET);
        let more = tree.own(SARMAT, "projectile_count") + tree.own(LOCKED_ON, "projectile_count");
        let faster = 1. + tree.own(BERTHA, "projectile_speed_pct") * PERCENT;
        Self {
            tree,
            count: if barret { 1 } else { 1 + more as u32 },
            aim: toward(pyro::cursor(SKILL), dummy),
            speed: SPEED * faster * if barret { BARRET_SPEED } else { 1. },
            size: SIZED
                .iter()
                .map(|node| tree.own(node, "area_of_effect"))
                .sum::<f32>()
                * PERCENT,
            barret,
        }
    }

    /// Missile `i`, or The Boom Box's explosion `i`.
    fn shot(&self, i: u32) -> Spawn {
        if self.tree.learned(BOOM_BOX) {
            return self.boom(i);
        }
        let turn = if self.barret {
            0.
        } else {
            SPREAD[i as usize % SPREAD.len()]
        };
        let heading = self.aim + turn;
        let explosion = Spawn {
            aim: true,
            offset: EXPLOSION_OUT,
            ..pyro::blast(1. + self.size)
        };
        let wave = self
            .tree
            .proc(BLASTWAVE, "projectile_count")
            .map(|(chance, _)| Spawn {
                object: WAVE.into(),
                chance: Some(chance),
                aim: true,
                offset: WAVE_OUT,
                scale: Some([WAVE_SCALE; 2]),
                active_from: Some(1),
                life: Some(WAVE_LIFE),
                ..Spawn::default()
            });
        Spawn {
            object: MISSILE.into(),
            target: true,
            layout: vec![Placement {
                frame: FIRE + alarm(i) - 1,
                offset: along([0., 0.], heading, OUT),
            }],
            heading: Some(heading),
            speed: self.speed,
            active_from: Some(1),
            life: Some((RANGE / self.speed) as u32),
            ability: true,
            ends_on_contact: true,
            on_end: std::iter::once(explosion).chain(wave).collect(),
            ..Spawn::default()
        }
    }

    fn boom(&self, i: u32) -> Spawn {
        let alarm = alarm(i);
        Spawn {
            target: true,
            layout: vec![Placement {
                frame: FIRE,
                offset: along([0., 0.], self.aim, OUT),
            }],
            active_from: Some(alarm),
            life: Some(alarm + BLAST_AFTER),
            ..pyro::blast(BOOM_SCALE + self.size)
        }
    }
}

/// Shot `i`'s alarm[0]: 1 + 0.04 s·i in whole frames.
fn alarm(i: u32) -> u32 {
    (1. + STAGGER * i as f32) as u32
}

#[cfg(test)]
#[path = "rocket_turret_parity_tests.rs"]
mod parity;
