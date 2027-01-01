//! White Mage's Mana Orb: TalentsWhiteMage#253 (Sep 16 exe) sets an orb on the cursor point for
//! 5 s × (1 + Energy Charges' and Compacting Power's %) (L0x510, L0x55a, L0x578) that pulses
//! every pulseFrequency, 1 s × (1 - Amplified Magic's %) and at least 0.1 s (L0x512, L0x55c,
//! L0x577). Its Step_0 (0x14b311b80) pulses once pulseTimer, 0.5 s at first, is down to 0 and
//! else counts it down, so a period takes one Step more: pulses on Steps 31, 92, 153, 214 and 275.
//! A pulse grows to 0.75 of the orb's scale, 1 + Mage's Might's, Hauling Manawell's and
//! Compacting Power's % (L0x55b, L0x573), and hits once; Compacting Power then shrinks the orb by
//! a tenth and raises its damage by 4 % a rank (Step_0 L0x4a-L0x4e).
//! Energy Orbit's 1 + r orbs (1 a point in the S11 notes) circle the player 102 px out and 6 px
//! below it, 6° a Step from the aim and 360°/n apart (L0x56c, L0x589-L0x58c, Step_0
//! L0x1c-L0x21). Chosen One holds the orb on the player (Step_0 L0x25-L0x28). Hauling Manawell
//! flies it along the aim at 2 px a Step (L0x586) and keeps its pulses on it (Pulse Step_0
//! L0x10-L0x12); the enemies it hauls are left out, as every pull. Heaven's Aid rolls 2 % a rank
//! on a pulse's hit for an orb of scale 1 64 px from the enemy, a random way that is east here as
//! the dummy is round (PC14 case 698): it carries the pulse's damage and its Create_0's 3 s and
//! copies the pulse frequency, Hauling Manawell and Compacting Power but not 698, so its pulses
//! roll nothing.
use crate::skill_effects::Proc;
use crate::skill_mods::{Tree, pyro};
use crate::skill_motion::Trail;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "mana_orb";
const ENERGY: &str = "energy_charges";
const AMPLIFIED: &str = "amplified_magic";
const MIGHT: &str = "mages_might";
const AID: &str = "heavens_aid";
const ORBIT: &str = "energy_orbit";
const CHOSEN: &str = "chosen_one";
const HAULING: &str = "hauling_manawell";
const COMPACTING: &str = "compacting_power";
const PERCENT: f32 = 0.01;
/// destroyTimer 5 s and pulseFrequency 1 s, at least 0.1 s, in frames.
const LIFE: f32 = 300.;
const FREQUENCY: f32 = 60.;
const MIN_FREQUENCY: f32 = 6.;
/// The orb's Step on which Create_0's pulseTimer of 0.5 s runs out.
const FIRST_PULSE: u32 = 31;
const PULSE_REACH: f32 = 0.75;
const COMPACTED: f32 = 0.9;
const ORBIT_RADIUS: f32 = 102.;
const ORBIT_SPEED: f32 = 6.;
/// px below the player of Energy Orbit's circle and of Chosen One's orb.
const BELOW: f32 = 6.;
const HAUL_SPEED: f32 = 2.;
const AID_DISTANCE: f32 = 64.;
/// Heaven's Aid's orb lives its Create_0's destroyTimer, 3 s.
const AID_LIFE: u32 = 180;
const ONCE: u32 = u32::MAX;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [orb, pulse] = spawns else {
        return spawns.to_vec();
    };
    Mana::new(tree, orb, pulse).orbs()
}

/// How an orb's pulses move: left where they are made, or kept on a flying or circling orb.
#[derive(Clone, Copy)]
enum Path {
    Still,
    Flies,
    /// Circling from this turn at the orb's Step 0.
    Circles(f32),
}

struct Mana<'a> {
    tree: &'a Tree<'a>,
    orb: &'a Spawn,
    pulse: &'a Spawn,
    period: usize,
    /// Compacting Power's damage a pulse, when learned.
    compacting: Option<f32>,
    aim: f32,
}

impl<'a> Mana<'a> {
    fn new(tree: &'a Tree<'a>, orb: &'a Spawn, pulse: &'a Spawn) -> Self {
        let quicker = 1. - tree.own(AMPLIFIED, "aura_pulse_speed") * PERCENT;
        let [x, y] = pyro::cursor(SKILL);
        Self {
            tree,
            orb,
            pulse,
            period: (FREQUENCY * quicker).max(MIN_FREQUENCY).round() as usize + 1,
            compacting: (tree.learned(COMPACTING))
                .then(|| 1. + tree.own(COMPACTING, "arcane_skill_damage") * PERCENT),
            aim: (-y).atan2(x).to_degrees(),
        }
    }

    /// The cast's orbs: on the player, flying, circling it, or one still on the cursor point.
    fn orbs(&self) -> Vec<Spawn> {
        let tree = self.tree;
        let longer = tree.own(ENERGY, "skill_duration")
            + tree.own(COMPACTING, "skill_duration")
            + tree.mods.duration_pct;
        let life = (LIFE * (1. + longer * PERCENT)).round() as u32;
        let size = tree.own(MIGHT, "area_of_effect")
            + tree.own(HAULING, "projectile_size")
            + tree.own(COMPACTING, "projectile_size");
        let scale = 1. + size * PERCENT + tree.mods.size_bonus;
        let made = |path| Spawn {
            life: Some(life),
            scale: Some([scale; 2]),
            trail: self.pulses(life, scale, 1., path, tree.learned(AID)),
            ..self.orb.clone()
        };
        let count = 1 + tree.own(ORBIT, "projectile_count").round() as u32;
        if tree.learned(CHOSEN) {
            let held = Spawn {
                target: false,
                layout: vec![Placement {
                    frame: 0,
                    offset: [0., BELOW],
                }],
                ..made(Path::Still)
            };
            return vec![held; count as usize];
        }
        let hauls = tree.learned(HAULING);
        if !tree.learned(ORBIT) {
            return vec![match hauls {
                true => Spawn {
                    layout: vec![Placement {
                        frame: 0,
                        offset: [0.; 2],
                    }],
                    heading: Some(self.aim),
                    speed: HAUL_SPEED,
                    ..made(Path::Flies)
                },
                false => made(Path::Still),
            }];
        }
        let circling = |i| {
            let at = self.aim + 360. * i as f32 / count as f32;
            Spawn {
                orbit: Some(circle(at)),
                ..made(if hauls {
                    Path::Circles(at)
                } else {
                    Path::Still
                })
            }
        };
        (0..count).map(circling).collect()
    }

    /// An orb's pulses, each a trail of its own: the k-th compacted k times.
    fn pulses(
        &self,
        life: u32,
        scale: f32,
        share: f32,
        path: Path,
        aid: bool,
    ) -> Option<Box<Trail>> {
        let steps = (FIRST_PULSE..life).step_by(self.period).enumerate();
        steps.rev().fold(None, |next, (k, step)| {
            Some(Box::new(Trail {
                every: ONCE,
                first: step - 1,
                gap: 0.,
                spawn: self.pulse(k as i32, step, scale, share, path, aid),
                next,
            }))
        })
    }

    fn pulse(&self, k: i32, step: u32, scale: f32, share: f32, path: Path, aid: bool) -> Spawn {
        let (shrunk, more) = self
            .compacting
            .map_or((1., 1.), |more| (COMPACTED.powi(k), more.powi(k)));
        let share = share * more;
        let grow = Grow {
            max: Some(PULSE_REACH * scale * shrunk),
            ..self.pulse.grow.unwrap_or_default()
        };
        let made = Spawn {
            target: false,
            layout: Vec::new(),
            grow: Some(grow),
            share: Some(share),
            procs: aid.then(|| self.aid(share)).flatten().into_iter().collect(),
            ..self.pulse.clone()
        };
        match path {
            Path::Still => made,
            Path::Flies => Spawn {
                heading: Some(self.aim),
                speed: HAUL_SPEED,
                ..made
            },
            Path::Circles(at) => Spawn {
                orbit: Some(circle(at + ORBIT_SPEED * step as f32)),
                ..made
            },
        }
    }

    /// Heaven's Aid's roll on a pulse's hit: an orb by the enemy dealing the pulse's damage.
    fn aid(&self, share: f32) -> Option<Proc> {
        let (chance, _) = self.tree.proc(AID, "of_total_damage")?;
        let spawn = Spawn {
            target: false,
            at_enemy: true,
            offset: AID_DISTANCE,
            heading: Some(0.),
            life: Some(AID_LIFE),
            scale: Some([1.; 2]),
            trail: self.pulses(AID_LIFE, 1., share, Path::Still, false),
            ..self.orb.clone()
        };
        Some(Proc {
            chance,
            spawn,
            pull: None,
            once: false,
        })
    }
}

/// Energy Orbit's circle from `at`, turning from the orb's first Step.
fn circle(at: f32) -> Orbit {
    Orbit {
        radius: ORBIT_RADIUS,
        speed: ORBIT_SPEED,
        below: BELOW,
        from: 1,
        at,
        ..Orbit::CIRCLE
    }
}

#[cfg(test)]
#[path = "mana_orb_parity_tests.rs"]
mod parity;
