//! Nomad's Sand Tremors: TalentsNomad case 74 (Sep 16 exe) swings the weapon (melee::strike) and
//! makes a Sand_Tremors_obj 32 px out along the aim, 1 + the subtree's area of effect big;
//! Amplified Frequency's roll gives it r more, each made by the last one's Destroy where it stood.
//! A wave's hit runs ProjectileCollision05Nomad for what it holds: Conjuring Winds' 414 sends an
//! Orbiting_Tornado_obj at the enemy. Only the first wave holds Shrouding Sand's 415 (the storm at
//! the player), Pulsating Tremors' 417 (shockwaves past the enemy) and Dune Warrior's 418, which
//! piles the player's buff 31 or, on the hit that finds five stacks, fans tornadoes out of the wave.
//! Each use makes its own storm, where the game keeps one and grows it on later hits;
//! the tornadoes fly straight, where the game turns them 3° a Step, the way flipping every 0.5 s.
use crate::hitbox;
use crate::skill_effects::{Breakout, Dice, Orbit, Proc, Stacks};
use crate::skill_mods::jotunn::damage_life;
use crate::skill_mods::pyro::sure;
use crate::skill_mods::{Tree, melee};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "sand_tremors";
const AMPLIFIED: &str = "amplified_frequency";
const WAVES: &str = "waves_of_despair";
const REACH: &str = "tremors_reach";
const WINDS: &str = "conjuring_winds";
const SHROUDING: &str = "shrouding_sand";
const PULSATING: &str = "pulsating_tremors";
const DUNE: &str = "dune_warrior";
const PERCENT: f32 = 0.01;
/// The aim, the sim's +x, which the player faces too.
const AIM: f32 = 0.;
/// PC05 418: buff 31's stacks the fan waits for.
const STACKS: u32 = 5;
/// Casts replayed: a whole turn of buff 31 for uses whose first wave hits once.
pub(super) const CASTS: u64 = STACKS as u64 + 1;
/// Case 74: the wave 32 px out along the aim; Other_7 ends it with its sprite's 15 frames at
/// 40 fps. Destroy_0 makes the next of its extraTremors where it stood, holding only 1022, 177,
/// 22, 414, 64 and 1019.
const WAVE: &str = "Sand_Tremors_obj";
const WAVE_OUT: f32 = 32.;
const WAVE_LIFE: u32 = 23;
/// PC05 414: an Orbiting_Tornado_obj at the wave, turned to the enemy, stopOrbit, dealing the
/// wave's damage × (1 + [414]). Create_0: 0.75 big, singleHit, destroyTimer 2 s; Alarm_0 a Step on
/// sets deltaSpeed = orbit_speed 5, which the parent's Begin Step moves it by from the Step after;
/// Alarm_10 fades it out 0.05 a Step.
pub(super) const TORNADO: &str = "Orbiting_Tornado_obj";
const TORNADO_SPEED: f32 = 5.;
const TORNADO_STILL: u32 = 2;
pub(super) const TORNADO_TIMER: f64 = 120.;
pub(super) const TORNADO_FADE: u32 = 20;
/// PC05 415 (L0x76-L0x80): Nomad_Sand_Tremors_Storm_obj (playerEffect[263]) at the player, dealing
/// the wave's damage × (1 + [414]); Create_0: tick_frequency 0.33 s; Step_0 keeps it at the host's
/// (x, y + 6) and takes 0.005 off its scale a Step until it is gone.
const STORM: &str = "Nomad_Sand_Tremors_Storm_obj";
const STORM_BELOW: f32 = 6.;
const STORM_TICK: f32 = 19.8;
const STORM_SHRINK: f32 = 0.005;
/// PC05 417 (L0x88-L0x8d): Nomad_Sand_Tremors_Shockwave_obj 48 px past the enemy along the way from
/// the wave, numb [417]; Alarm_1 makes it deadly a Step on and sets image_index 0, Step_0 makes the
/// next 60 px on once it reaches 3 (9 Steps), Other_7 ends it with its 12 frames at 25 fps.
const SHOCK: &str = "Nomad_Sand_Tremors_Shockwave_obj";
const SHOCK_PAST: f32 = 48.;
const SHOCK_STEP: f32 = 60.;
const SHOCK_NEXT: u32 = 9;
const SHOCK_LIFE: u32 = 30;
/// PC05 419: [419] tornadoes 8 px out of the wave along the player's direction + 8° × (i − (n − 1)
/// / 2), each dealing the wave's damage × the five stacks' [418].
const FAN: f32 = 8.;
const OUT: f32 = 8.;
/// Made by a hit in its creator's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    cast(tree, rolled(tree), stacks_before(tree))
}

/// A cast's own rolls: Amplified Frequency's waves and Conjuring Winds' tornadoes.
#[derive(Clone, Copy, Default)]
struct Rolls {
    more: bool,
    winds: bool,
}

/// The cast's rolls on its own dice.
fn rolled(tree: &Tree) -> Rolls {
    let mut dice = Dice::of_cast(tree.cast);
    let mut comes_up =
        |node: &str| (tree.proc(node, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let more = comes_up(AMPLIFIED);
    Rolls {
        more,
        winds: comes_up(WINDS),
    }
}

/// The cast with `rolls`, finding `from` stacks of buff 31 on the player.
fn cast(tree: &Tree, rolls: Rolls, from: u32) -> Vec<Spawn> {
    let tremor = Tremor::new(tree, rolls, from);
    vec![melee::strike(1. + tree.mods.size_bonus), tremor.first()]
}

/// Buff 31's stacks the turn's earlier casts left, in cycles of five and the fan.
fn stacks_before(tree: &Tree) -> u32 {
    if !tree.learned(DUNE) {
        return 0;
    }
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return 0;
    };
    let piled = (0..tree.cast).map(|n| {
        let earlier = Tree {
            nodes: tree.nodes,
            mods: tree.mods,
            cast: n,
        };
        let spawns = cast(&earlier, rolled(&earlier), 0);
        skill_sim::replay_use(fx, hitbox, &spawns, 1, n)
            .effects
            .stacks
    });
    piled.sum::<u32>() % (STACKS + 1)
}

/// Flying `speed` px a frame along its heading from where it is made, from Alarm_0's Step on.
fn flying(speed: f32) -> Orbit {
    Orbit {
        from: TORNADO_STILL,
        breakout: Some(Breakout {
            at: TORNADO_STILL,
            speed,
        }),
        ..Orbit::CIRCLE
    }
}

/// An Orbiting_Tornado_obj a hit makes (PC05), dealing `share` of the hit.
pub(super) fn tornado(share: f32, stretch: f64) -> Spawn {
    Spawn {
        object: TORNADO.into(),
        orbit: Some(flying(TORNADO_SPEED)),
        active_from: Some(STEP_MADE),
        life: Some(damage_life(TORNADO_TIMER, stretch) - STEP_MADE),
        fade: TORNADO_FADE,
        share: Some(share),
        ..Spawn::default()
    }
}

/// What the waves of a cast hold.
struct Tremor {
    scale: f32,
    /// Amplified Frequency's waves after the first.
    more: u32,
    /// What Conjuring Winds' tornado deals of the hit, once its roll came up.
    winds: Option<f32>,
    storms: bool,
    /// Pulsating Tremors' shockwaves after the first, none unlearned.
    shocks: Option<u32>,
    /// Dune Warrior's tornadoes, what each deals of the hit, and the stacks before.
    fan: u32,
    fan_share: f32,
    from: u32,
    stretch: f64,
}

impl Tremor {
    fn new(tree: &Tree, rolls: Rolls, from: u32) -> Self {
        let wider =
            (tree.own(WAVES, "area_of_effect") + tree.own(REACH, "area_of_effect")) * PERCENT;
        let value = |node: &str, key: &str| tree.proc(node, key).map_or(0., |(_, value)| value);
        let more = value(AMPLIFIED, "projectile_count").round() as u32;
        let winds = 1. + value(WINDS, "physical_skill_damage") * PERCENT;
        Self {
            scale: 1. + tree.mods.size_bonus + wider,
            more: if rolls.more { more } else { 0 },
            winds: rolls.winds.then_some(winds),
            storms: tree.learned(SHROUDING),
            shocks: (tree.learned(PULSATING))
                .then(|| tree.own(PULSATING, "projectile_count").round() as u32),
            fan: tree.own(DUNE, "projectile_count").round() as u32,
            fan_share: tree.own(DUNE, "physical_skill_damage") * PERCENT * STACKS as f32,
            from,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The first wave, whose hit also makes the storm and the shockwaves and piles buff 31.
    fn first(&self) -> Spawn {
        let wave = self.wave(self.more);
        let storm = self.storms.then(|| sure(self.storm()));
        let shocks = self
            .shocks
            .into_iter()
            .flat_map(|numb| self.shockwaves(numb));
        let procs = wave.procs.into_iter().chain(storm).chain(shocks);
        Spawn {
            offset: WAVE_OUT,
            procs: procs.chain(self.fan()).collect(),
            ..wave
        }
    }

    /// A wave with `left` more after it, each made where the last stood once it ends.
    fn wave(&self, left: u32) -> Spawn {
        let tornado = self.winds.map(|share| {
            sure(Spawn {
                aim: true,
                ..tornado(share, self.stretch)
            })
        });
        Spawn {
            object: WAVE.into(),
            scale: (self.scale != 1.).then_some([self.scale; 2]),
            life: Some(WAVE_LIFE),
            procs: tornado.into_iter().collect(),
            on_end: (left > 0)
                .then(|| self.wave(left - 1))
                .into_iter()
                .collect(),
            ..Spawn::default()
        }
    }

    /// Shrouding Sand's storm at the player, dealing what Conjuring Winds' tornado deals.
    fn storm(&self) -> Spawn {
        Spawn {
            object: STORM.into(),
            at_player: true,
            orbit: Some(Orbit {
                below: STORM_BELOW,
                ..Orbit::CIRCLE
            }),
            grow: Some(Grow {
                step: -STORM_SHRINK,
                ..Grow::default()
            }),
            active_from: Some(STEP_MADE),
            life: Some((1. / STORM_SHRINK).round() as u32),
            tick: STORM_TICK,
            share: self.winds,
            ..Spawn::default()
        }
    }

    /// The shockwave past the enemy and the `numb` after it, each 8 frames after the last.
    fn shockwaves(&self, numb: u32) -> impl Iterator<Item = Proc> {
        (0..=numb).map(|k| {
            sure(Spawn {
                object: SHOCK.into(),
                frame: SHOCK_NEXT * k,
                at_enemy: true,
                heading: Some(AIM),
                offset: SHOCK_PAST + SHOCK_STEP * k as f32,
                active_from: Some(STEP_MADE),
                life: Some(SHOCK_LIFE),
                ..Spawn::default()
            })
        })
    }

    /// Dune Warrior's tornadoes, made by the hit that finds buff 31 full; every other first-wave
    /// hit piles a stack.
    fn fan(&self) -> Vec<Proc> {
        let n = self.fan;
        let tornado = |i: u32| {
            sure(Spawn {
                heading: Some(AIM + FAN * (i as f32 - (n as f32 - 1.) / 2.)),
                offset: OUT,
                stacks: Some(Stacks {
                    max: STACKS,
                    from: self.from,
                }),
                ..tornado(self.fan_share, self.stretch)
            })
        };
        (0..n).map(tornado).collect()
    }
}

#[cfg(test)]
#[path = "sand_tremors_parity_tests.rs"]
mod parity;
