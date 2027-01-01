//! Nomad's Sand Carver: TalentsNomad case 74 (Sep 16 exe) fills the player's projEffect and swings
//! the weapon (melee::strike). The swing's first hit runs PC00Skills case 270: [270] Sand_obj
//! fanned round the swing, or, on a crit with Eviscerate's [409], [270] + [409] of them evenly
//! round the player, each dealing the strike × (1 + [271]). Every hit of the swing and of a grain
//! sticks Parasitical Sand's parasite ([413]) on the enemy; a grain's hit forks with Piercing
//! Sands' chance (PC05 411). Vortex Master's cast roll (L0x39, [407]) has the swing's hit raise a
//! vortex on the enemy; Desert's Blade's (L0x4f) sends a tornado along the aim (L0x67).
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::jotunn::damage_life;
use crate::skill_mods::pyro::{blast, sure};
use crate::skill_mods::{Tree, melee};
use crate::skill_sim::{self, Fall, Grow, Spawn};

const SKILL: &str = "sand_carver";
const DESERT_MIX: &str = "desert_mix";
const CONCENTRATED: &str = "concentrated_sand";
const VORTEX_MASTER: &str = "vortex_master";
const HEADWIND: &str = "headwind";
const EVISCERATE: &str = "eviscerate";
const PARASITICAL: &str = "parasitical_sand";
const PIERCING: &str = "piercing_sands";
const DESERTS_BLADE: &str = "deserts_blade";
const PERCENT: f32 = 0.01;
/// The aim, the sim's +x.
const AIM: f32 = 0.;
/// Casts replayed, so the vortex and the blade show now and then.
pub(super) const CASTS: u64 = 8;
/// Every swing crits, as Chainslice's do; roll it once the sim has a crit chance.
const CRITS: bool = true;
/// Made by a hit in its creator's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// L0x1d: the grains before Desert's Mix.
const GRAINS: u32 = 3;
/// PC00 270: Sand_obj (4252) FAN° apart round the swing OUT px out of the player, or evenly round
/// it CIRCLE_OUT px out, flying 4.5 px a frame × (1 + [273]); Create_0 lobs it from yy 25.
const GRAIN: &str = "Sand_obj";
const FAN: f32 = 12.;
const OUT: f32 = 12.;
const CIRCLE_OUT: f32 = 6.;
const FULL_TURN: f32 = 360.;
const GRAIN_SPEED: f32 = 4.5;
const GRAIN_FALL: Fall = Fall {
    height: 25.,
    height_step: 0.,
    z_speed: 3.,
    gravity: 0.175,
};
/// PC05 411: two grains FORK_TURN° either side of the one hitting, with its hit map.
const FORK_TURN: f32 = 10.;
/// What makes the forks where the grain hits: unseen and harmless, gone at once.
const FORKER: &str = "Projectile_Player_obj";
/// PC05 413: a Nomad_Sand_Parasite_obj (3229) on the enemy hitting every tick_frequency (0.5 s)
/// until its destroyTimer (1.1 s) is out; Destroy_0 bursts an Explosion_Item_obj of its damage,
/// its 1.25 scale cut by S11's 33 %.
const PARASITE: &str = "Nomad_Sand_Parasite_obj";
const PARASITE_TICK: f32 = 30.;
const PARASITE_TIMER: f64 = 66.;
const BURST_SCALE: f32 = 0.8375;
/// A Sand_Vortex_obj (4254) on the enemy: from scale 0.1 it grows 0.05 a frame up to vortexSize
/// 0.25 and hits every 0.25 s for its 5 s destroyTimer, then shrinks 0.025 a frame as it fades.
pub(super) const VORTEX: &str = "Sand_Vortex_obj";
pub(super) const VORTEX_FROM: f32 = 0.1;
pub(super) const VORTEX_GROW: f32 = 0.05;
const VORTEX_SIZE: f32 = 0.25;
pub(super) const VORTEX_TICK: f32 = 15.;
pub(super) const VORTEX_TIMER: f64 = 300.;
pub(super) const VORTEX_FADE: u32 = 20;
pub(super) const VORTEX_SHRINK: f32 = 0.025;
/// L0x67: a Nomad_Deserts_Blade_obj (3221) 8 px out along the aim, flying deltaSpeed 1.5 and
/// hitting once (singleHit) for its 2 s destroyTimer, then fading 0.05 a frame.
const BLADE: &str = "Nomad_Deserts_Blade_obj";
const BLADE_OUT: f32 = 8.;
const BLADE_SPEED: f32 = 1.5;
const BLADE_TIMER: f64 = 120.;
const BLADE_FADE: u32 = 20;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(spawns, tree, rolled(tree))
}

/// A cast's own rolls: Vortex Master's (L0x39) and Desert's Blade's (L0x4f).
#[derive(Clone, Copy, Default)]
struct Rolls {
    vortex: bool,
    blade: bool,
}

/// The cast's rolls on its own dice.
fn rolled(tree: &Tree) -> Rolls {
    let mut dice = Dice::of_cast(tree.cast);
    let mut comes_up =
        |node: &str| (tree.proc(node, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let vortex = comes_up(VORTEX_MASTER);
    Rolls {
        vortex,
        blade: comes_up(DESERTS_BLADE),
    }
}

/// The cast with `rolls`: the slash of `spawns`, the swing and Desert's Blade's tornado.
fn cast(spawns: &[Spawn], tree: &Tree, rolls: Rolls) -> Vec<Spawn> {
    let attack = Attack::new(tree);
    let slash = spawns.iter().filter(|spawn| spawn.ability).cloned();
    let blade = rolls.blade.then(|| attack.blade());
    slash
        .chain([attack.swing(rolls.vortex)])
        .chain(blade)
        .collect()
}

/// What every object of a cast holds.
struct Attack {
    scale: f32,
    grains: u32,
    /// Eviscerate's [409]: grains a crit adds, thrown round the player.
    eviscerating: u32,
    grain_speed: f32,
    grain_share: f32,
    pierces: bool,
    fork: f32,
    /// Parasitical Sand's [413]: what a parasite deals of its carrier's hit.
    parasite: f32,
    blade: f32,
    stretch: f64,
}

impl Attack {
    fn new(tree: &Tree) -> Self {
        let blade = tree.proc(DESERTS_BLADE, "physical_skill_damage");
        let faster = tree.own(HEADWIND, "projectile_speed_pct") * PERCENT;
        Self {
            scale: 1. + tree.mods.size_bonus,
            grains: GRAINS + tree.own(DESERT_MIX, "projectile_count").round() as u32,
            eviscerating: tree.own(EVISCERATE, "projectile_count").round() as u32,
            grain_speed: GRAIN_SPEED * (1. + faster),
            grain_share: 1. + tree.own(CONCENTRATED, "physical_skill_damage") * PERCENT,
            pierces: tree.learned(PIERCING),
            fork: tree.proc(PIERCING, "").map_or(0., |(chance, _)| chance),
            parasite: tree.own(PARASITICAL, "physical_skill_damage") * PERCENT,
            blade: blade.map_or(0., |(_, value)| value * PERCENT),
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The swing: its hit throws the grains, sticks a parasite and raises the vortex if it came up.
    fn swing(&self, vortex: bool) -> Spawn {
        let strike = melee::strike(self.scale);
        let vortex = vortex.then(|| sure(self.vortex()));
        let grains = self.thrown().map(sure);
        Spawn {
            procs: grains.chain(vortex).chain(self.parasite(1.)).collect(),
            ..strike
        }
    }

    /// PC00 270's grains: fanned round the swing, or evenly round the player on Eviscerate's crit.
    fn thrown(&self) -> impl Iterator<Item = Spawn> + '_ {
        let circle = CRITS && self.eviscerating > 0;
        let n = self.grains + if circle { self.eviscerating } else { 0 };
        (0..n).map(move |i| {
            let (heading, offset) = if circle {
                (FULL_TURN * i as f32 / n as f32, CIRCLE_OUT)
            } else {
                (AIM + FAN * (i as f32 - (n as f32 - 1.) / 2.), OUT)
            };
            let forks = (self.fork > 0.).then(|| Proc {
                chance: self.fork,
                spawn: self.forker(),
                pull: None,
                once: true,
            });
            Spawn {
                at_player: true,
                heading: Some(heading),
                offset,
                ends_on_contact: !self.pierces,
                procs: self
                    .parasite(self.grain_share)
                    .into_iter()
                    .chain(forks)
                    .collect(),
                ..self.flying()
            }
        })
    }

    /// What every grain is, forks included.
    fn flying(&self) -> Spawn {
        Spawn {
            object: GRAIN.into(),
            speed: self.grain_speed,
            fall: Some(GRAIN_FALL),
            active_from: Some(STEP_MADE),
            share: Some(self.grain_share),
            ..Spawn::default()
        }
    }

    /// Piercing Sands' forks: a carrier where the grain hits, ending at once into two grains off
    /// the line from the player through it, all three keeping the grain's hit map.
    fn forker(&self) -> Spawn {
        let fork = |turn: f32| Spawn {
            turn: Some(turn),
            keeps_hits: true,
            ..self.flying()
        };
        Spawn {
            object: FORKER.into(),
            ability: true,
            life: Some(0),
            keeps_hits: true,
            on_end: vec![fork(-FORK_TURN), fork(FORK_TURN)],
            ..Spawn::default()
        }
    }

    /// Parasitical Sand's parasite on the enemy a carrier dealing `share` hits, and its burst.
    fn parasite(&self, share: f32) -> Option<Proc> {
        (self.parasite > 0.).then(|| {
            let share = share * self.parasite;
            let burst = Spawn {
                share: Some(share),
                ..blast(BURST_SCALE)
            };
            sure(Spawn {
                object: PARASITE.into(),
                at_enemy: true,
                active_from: Some(STEP_MADE),
                tick: PARASITE_TICK,
                life: Some(damage_life(PARASITE_TIMER, self.stretch) - STEP_MADE),
                share: Some(share),
                on_end: vec![burst],
                ..Spawn::default()
            })
        })
    }

    /// Vortex Master's vortex on the enemy, dealing the swing's hit.
    fn vortex(&self) -> Spawn {
        Spawn {
            object: VORTEX.into(),
            at_enemy: true,
            scale: Some([VORTEX_FROM; 2]),
            grow: Some(Grow {
                step: VORTEX_GROW,
                max: Some(VORTEX_SIZE),
                ..Grow::default()
            }),
            active_from: Some(STEP_MADE),
            tick: VORTEX_TICK,
            life: Some(damage_life(VORTEX_TIMER, self.stretch) - STEP_MADE),
            fade: VORTEX_FADE,
            shrink: VORTEX_SHRINK,
            ..Spawn::default()
        }
    }

    /// Desert's Blade's tornado along the aim, dealing its share of the hit once.
    fn blade(&self) -> Spawn {
        Spawn {
            object: BLADE.into(),
            offset: BLADE_OUT,
            speed: BLADE_SPEED,
            life: Some(damage_life(BLADE_TIMER, self.stretch)),
            fade: BLADE_FADE,
            share: Some(self.blade),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "sand_carver_parity_tests.rs"]
mod parity;
