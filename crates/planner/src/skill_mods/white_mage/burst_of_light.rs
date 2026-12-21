//! White Mage's Burst of Light: TalentsWhiteMage#246 (Sep 16 exe) lays 1 + Holy Beam's 3r beams,
//! and Total Illumination's r more on its 3r % (L0x3c7-L0x3c8, L0x3d5), 12° apart about the aim
//! (L0x397, L0x40f: aim + 12 (i + 0.5 - n/2)). Each White_Mage_Burst_Of_Light_obj (5731) keeps
//! 8 px out from the player and forgets whom it hit once as it fades past alpha 0.65 (Step_0);
//! Lens Flare lengthens it 15 %/r and Burning Smite widens it 100 %/r (L0x3b0, L0x3d8,
//! L0x3e6-L0x3e7). The sim aims it east, through the dummy.
//!
//! Light Within (L0x3e0-L0x3e2) lays one White_Mage_Burst_of_Light_Nova_obj on the player instead,
//! radius 32 growing 6 px a Step to 96 × (1 + Lens Flare's 0.15r + Burning Smite's r + its own
//! 0.2r) (L0x3e9, Create_0, Step_0), then fading; it hits once. Light Orb's 3r % (L0x3cb, L0x3f8)
//! sends a White_Mage_Burst_Of_Light_Orb_obj 20 px out along the aim at 3 px a Step, 0.1 big and
//! growing 0.05 a Step, singleHit, for 1.25 s and a 20-Step shrink; its Destroy_0 lays a beam that
//! the beam's Step_0 puts back on the player.
//!
//! ProjectileCollision14WhiteMage rolls on each hit of a beam, the nova or the orb, making on the
//! enemy: Manabinded Cast's 3r % a White_Mage_Smite_obj (L0x10c-L0x11b), Blinding Light's 4r % a
//! Universal_Damage_Return_obj of 0.4r × the damage (L0x192-L0x1a2) and Burning Smite's 10r % a
//! White_Mage_Heavenly_Fire_obj (L0x177-L0x182). Forking Glare rolls 3r % on the first hit only
//! (L0x154-L0x170) for a beam on instance_nth_nearest's second enemy turned to the enemy hit; on a
//! lone dummy that enemy is the dummy itself, so the beam stands on it facing east (ignoreHost).
//! The fork carries Manabinded Cast alone, the orb's last beam every roll but Burning Smite's.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const MANABINDED: &str = "manabinded_cast";
const ILLUMINATION: &str = "total_illumination";
const FORKING: &str = "forking_glare";
const LENS: &str = "lens_flare";
const LIGHT_ORB: &str = "light_orb";
const BLINDING: &str = "blinding_light";
const HOLY_BEAM: &str = "holy_beam";
const BURNING: &str = "burning_smite";
const WITHIN: &str = "light_within";
const NOVA: &str = "White_Mage_Burst_of_Light_Nova_obj";
const ORB: &str = "White_Mage_Burst_Of_Light_Orb_obj";
const SMITE: &str = "White_Mage_Smite_obj";
const RETURN: &str = "Universal_Damage_Return_obj";
const FIRE: &str = "White_Mage_Heavenly_Fire_obj";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
const AIM: f32 = 0.;
/// Degrees between two beams (L0x397).
const SPREAD: f32 = 12.;
const HALF: f32 = 0.5;
/// The nova's radius at scale 1, its growth a Step and its reach before the nodes.
const NOVA_RADIUS: f32 = 32.;
const NOVA_GROWTH: f32 = 6.;
const NOVA_REACH: f32 = 96.;
/// Steps of the nova's, the orb's and Heavenly Fire's fades.
const FADE: u32 = 20;
const ORB_OUT: f32 = 20.;
const ORB_SPEED: f32 = 3.;
/// destroyTimer 1.25 s.
const ORB_LIFE: u32 = 75;
/// The orb and Heavenly Fire start this big and grow 0.05 a Step to 1.
const SMALL: f32 = 0.1;
const GROWTH: f32 = 0.05;
/// The smite's size; it is gone once White_Mage_Smite_spr's 4 frames have played at 0.2667.
const SMITE_SCALE: [f32; 2] = [0.25, 0.4];
const SMITE_LIFE: u32 = 15;
/// Universal_Damage_Return_obj: one hit within 0.1 s.
const RETURN_LIFE: u32 = 6;
/// Heavenly Fire's Create_0: destroyTimer 3 s, a tick every 0.5 s.
const FIRE_LIFE: u32 = 180;
const FIRE_TICK: f32 = 30.;

/// What a cast rolls before its objects exist: Total Illumination's beams.
pub(super) struct Rolls {
    lit: bool,
}

/// The cast's rolls, `roll` deciding Total Illumination's from its chance.
pub(super) fn rolls(tree: &Tree, mut roll: impl FnMut(f32) -> bool) -> Rolls {
    let lit = tree
        .proc(ILLUMINATION, COUNT)
        .is_some_and(|(chance, _)| roll(chance));
    Rolls { lit }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    cast(spawns, tree, &rolls(tree, |chance| dice.roll(chance)))
}

/// The cast's beams or nova, and the orb Light Orb may send.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: &Rolls) -> Vec<Spawn> {
    let Some(beam) = spawns.first() else {
        return Vec::new();
    };
    let burst = Burst::new(beam, tree);
    let main = match tree.learned(WITHIN) {
        true => vec![burst.nova(tree)],
        false => burst.beams(tree, rolls),
    };
    main.into_iter().chain(burst.orb(tree)).collect()
}

struct Burst<'a> {
    beam: &'a Spawn,
    /// Burning Smite's widening, in percent.
    wider: f32,
    smite: Option<Proc>,
    fork: Option<Proc>,
    blind: Option<Proc>,
    fire: Option<Proc>,
}

impl<'a> Burst<'a> {
    fn new(beam: &'a Spawn, tree: &Tree) -> Self {
        let smite = tree.proc(MANABINDED, "").map(|(chance, _)| {
            let smite = Spawn {
                object: SMITE.into(),
                scale: Some(SMITE_SCALE),
                life: Some(SMITE_LIFE),
                ..Spawn::default()
            };
            on_enemy(chance, smite)
        });
        let fork = tree.proc(FORKING, "").map(|(chance, _)| {
            let fork = Spawn {
                heading: Some(AIM),
                offset: 0.,
                procs: smite.iter().cloned().collect(),
                ..beam.clone()
            };
            Proc {
                once: true,
                ..on_enemy(chance, fork)
            }
        });
        let blind = tree
            .proc(BLINDING, "arcane_skill_damage")
            .map(|(chance, share)| {
                let back = Spawn {
                    object: RETURN.into(),
                    faces: Some(0.),
                    life: Some(RETURN_LIFE),
                    share: Some(share * PERCENT),
                    ..Spawn::default()
                };
                on_enemy(chance, back)
            });
        let burning = tree.proc(BURNING, "projectile_size");
        let fire = burning.map(|(chance, _)| on_enemy(chance, fire()));
        Self {
            beam,
            wider: burning.map_or(0., |(_, wider)| wider),
            smite,
            fork,
            blind,
            fire,
        }
    }

    /// The rolls of a hit of a beam, the nova or the orb, or without Burning Smite's.
    fn procs(&self, burning: bool) -> Vec<Proc> {
        let fire = self.fire.iter().filter(|_| burning);
        let rolls = [&self.smite, &self.fork, &self.blind].into_iter().flatten();
        rolls.chain(fire).cloned().collect()
    }

    fn beams(&self, tree: &Tree, rolls: &Rolls) -> Vec<Spawn> {
        let lit = tree.proc(ILLUMINATION, COUNT).filter(|_| rolls.lit);
        let more = tree.own(HOLY_BEAM, COUNT) + lit.map_or(0., |(_, count)| count);
        let count = 1 + more.round() as u32;
        let long = 1. + tree.own(LENS, "skill_range") * PERCENT;
        let wide = 1. + self.wider * PERCENT;
        let beam = |i: u32| {
            let heading = AIM + SPREAD * (i as f32 + HALF - count as f32 * HALF);
            Spawn {
                heading: Some(heading),
                layout: vec![Placement {
                    frame: self.beam.frame,
                    offset: lengthdir(self.beam.offset, heading),
                }],
                scale: Some([long, wide]),
                procs: self.procs(true),
                ..self.beam.clone()
            }
        };
        (0..count).map(beam).collect()
    }

    fn nova(&self, tree: &Tree) -> Spawn {
        let size = tree.own(LENS, "skill_range") + self.wider + tree.own(WITHIN, "area_of_effect");
        let reach = NOVA_REACH * (1. + size * PERCENT);
        Spawn {
            object: NOVA.into(),
            layout: vec![Placement {
                frame: self.beam.frame,
                offset: [0.; 2],
            }],
            scale: Some([1.; 2]),
            grow: Some(Grow {
                step: NOVA_GROWTH / NOVA_RADIUS,
                max: Some(reach / NOVA_RADIUS),
                ..Grow::default()
            }),
            life: Some(((reach - NOVA_RADIUS) / NOVA_GROWTH).ceil() as u32),
            fade: FADE,
            procs: self.procs(true),
            ..Spawn::default()
        }
    }

    fn orb(&self, tree: &Tree) -> Option<Spawn> {
        let (chance, _) = tree.proc(LIGHT_ORB, "")?;
        let last = Spawn {
            at_player: true,
            along: true,
            procs: self.procs(false),
            ..self.beam.clone()
        };
        Some(Spawn {
            object: ORB.into(),
            chance: Some(chance),
            layout: vec![Placement {
                frame: self.beam.frame,
                offset: lengthdir(ORB_OUT, AIM),
            }],
            heading: Some(AIM),
            speed: ORB_SPEED,
            scale: Some([SMALL; 2]),
            grow: Some(Grow {
                step: GROWTH,
                max: Some(1.),
                ..Grow::default()
            }),
            life: Some(ORB_LIFE),
            fade: FADE,
            shrink: GROWTH,
            procs: self.procs(true),
            on_end: vec![last],
            ..Spawn::default()
        })
    }
}

fn on_enemy(chance: f32, spawn: Spawn) -> Proc {
    Proc {
        chance,
        spawn: Spawn {
            at_enemy: true,
            ..spawn
        },
        pull: None,
        once: false,
    }
}

/// Burning Smite's Heavenly Fire, as its Create_0 leaves it.
fn fire() -> Spawn {
    Spawn {
        object: FIRE.into(),
        scale: Some([SMALL; 2]),
        grow: Some(Grow {
            step: GROWTH,
            max: Some(1.),
            ..Grow::default()
        }),
        life: Some(FIRE_LIFE),
        fade: FADE,
        tick: FIRE_TICK,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "burst_of_light_parity_tests.rs"]
mod parity;
