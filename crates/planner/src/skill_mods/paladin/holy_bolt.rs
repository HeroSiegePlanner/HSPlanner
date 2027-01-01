//! Paladin's Holy Bolt: TalentsPaladin case 155 (Sep 16 exe, L0x27b-L0x2fa) throws XSP(1 + Bolt
//! Rampage's r) Paladin_Holy_Bolt_obj 8° apart from 8 px down the aim at 4 px a frame × (1 + Heaven's
//! Help's 15r %); Rolling Judgement halves the speed and Bolt Rampage every bolt's damage (L0x29c,
//! L0x2b2, L0x2bf). Righteous Path throws 1 + 10r volleys 3 frames apart (L0x2b8, L0x2dd), and each
//! bolt's Alarm_0 puts it irandom(64) − 32 px across the aim from the player's (x, y + 6)
//! (L0x1c-L0x1e). Rolling Judgement's Step_0 adds its 15r % to maxScale every 15 frames and makes the
//! damage baseDamage × (1 + 22.5r %) × maxScale (L0x1f-L0x26). Divine Assbeating's bolt stops on the
//! first enemy it meets and hits it every 30 frames for 2 s (L0xa-L0x17), and its Destroy_0 leaves an
//! Explosion_Item_obj. ProjectileCollision09Paladin makes on each bolt hit Lightforce's Holynova,
//! maxScale 0.66, dealing 40r % (case 551); rolls Illumination's r % for a sentry that shoots a
//! Holynova of 25r %, maxScale 0.65, every 25 frames for 4 s (case 553, Alarm_1); and marks the enemy
//! for Reveal the Sinners, whose next hit brings a thunder bolt of 40r % (case 554).
//! A stuck bolt keeps the growth it had when it stopped; Righteous Path's bolts ignore the
//! build's extra projectiles; a cast finds the marks of one bolt hit a use before it.
use crate::skill_effects::{Dice, Proc, Ramp, Stacks, Swell};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_motion::Trail;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "holy_bolt";
const RAMPAGE: &str = "bolt_rampage";
const HELP: &str = "heavens_help";
const LIGHTFORCE: &str = "lightforce";
const ILLUMINATION: &str = "illumination";
const SINNERS: &str = "reveal_the_sinners";
const ROLLING: &str = "rolling_judgement";
const PATH: &str = "righteous_path";
const BEATING: &str = "divine_assbeating";
const COUNT: &str = "projectile_count";
const DAMAGE: &str = "of_total_damage";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Righteous Path's offsets and Reveal the Sinners' marks show.
pub(super) const CASTS: u64 = 2;
const HALVED: f32 = 0.5;
const ROLLING_SPEED: f32 = 0.5;
/// rollingJudgementTimer, 0.25 s.
const ROLLING_EVERY: u32 = 15;
/// alarm[0] 1 + 0.05 s × the volley.
const PATH_GAP: u32 = 3;
const PATH_SPREAD: f32 = 65.;
const PATH_FROM: f32 = -32.;
const BELOW: f32 = 6.;
const ACROSS: f32 = 90.;
/// tick_frequency 0.5 s and destroyTimer 2 s from the stop.
const BEAT_TICK: u32 = 30;
const BEAT_LIFE: u32 = 120;
const STUCK: &str = "Paladin_Holy_Bolt_obj:Stuck";
const NOVA_SKILL: &str = "holy_nova";
const LIGHTFORCE_SIZE: f32 = 0.66;
/// Shaman_Totem_Parent_obj's Step shoots 16 moves in, then every 25, for its 4 s destroyTimer.
const SENTRY: &str = "Paladin_Holy_Bolt_Illumination_obj";
const SENTRY_LIFE: u32 = 240;
const SENTRY_FIRST: u32 = 16;
const SENTRY_EVERY: u32 = 25;
const SHOT_SIZE: f32 = 0.65;
/// Paladin_Vengeance_Thunder_Bolt_spr's 8 frames at 30 fps; Other_7 ends it.
const THUNDER: &str = "Paladin_Vengenace_Thunder_Bolt_obj";
const THUNDER_LIFE: u32 = 16;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let from = (tree.cast % 2) as u32;
    cast(spawns, tree, from, || {
        PATH_FROM + (dice.unit() * PATH_SPREAD).floor()
    })
}

/// A use finding `from` Reveal the Sinners marks, whose Righteous Path bolts each sit `across()`
/// px off the aim.
pub(super) fn cast(
    spawns: &[Spawn],
    tree: &Tree,
    from: u32,
    mut across: impl FnMut() -> f32,
) -> Vec<Spawn> {
    let [bolt] = spawns else {
        return spawns.to_vec();
    };
    let bolt = thrown(bolt, tree, from);
    let Some(fx) = skill_sim::skill(SKILL).filter(|_| tree.learned(PATH)) else {
        return vec![bolt];
    };
    let volleys = 1 + tree.own(PATH, COUNT).round().max(0.) as u32;
    let n = 1 + bolt.extra;
    let path = |j: u32| {
        let turn = fx.fanned(j, n);
        let (sin, cos) = (turn + ACROSS).to_radians().sin_cos();
        let mut place = |i: u32| {
            let off = across();
            Placement {
                frame: PATH_GAP * i,
                offset: [off * cos, BELOW - off * sin],
            }
        };
        Spawn {
            layout: (0..volleys).map(&mut place).collect(),
            heading: Some(turn),
            offset: 0.,
            extra: 0,
            ..bolt.clone()
        }
    };
    (0..n).map(path).collect()
}

/// The bolt with its speed, share and growth, and what its hits make.
fn thrown(bolt: &Spawn, tree: &Tree, from: u32) -> Spawn {
    let rolling = tree.learned(ROLLING);
    let slow = if rolling { ROLLING_SPEED } else { 1. };
    let speed = bolt.speed * slow * (1. + tree.own(HELP, "projectile_speed_pct") * PERCENT);
    let share = halved(tree) * (1. + tree.own(ROLLING, "arcane_skill_damage") * PERCENT);
    let step = tree.own(ROLLING, "projectile_size") * PERCENT;
    let procs = procs(tree, share, from);
    let beating = tree.learned(BEATING);
    let made = beating.then(|| stuck(bolt, share, procs.clone()));
    Spawn {
        extra: tree.own(RAMPAGE, COUNT).round().max(0.) as u32,
        speed,
        share: unless_one(share),
        swell: rolling.then_some(Swell {
            every: ROLLING_EVERY,
            chance: 1.,
            step,
            damage: 0.,
            on_hit: false,
        }),
        ramp: rolling.then_some(Ramp {
            every: ROLLING_EVERY,
            rate: step,
            from: 1,
            cap: None,
            linear: true,
            first: None,
        }),
        ends_on_contact: beating,
        fade: if beating { 0 } else { bolt.fade },
        procs: procs.into_iter().chain(made).collect(),
        ..bolt.clone()
    }
}

/// Bolt Rampage's half damage.
fn halved(tree: &Tree) -> f32 {
    if tree.learned(RAMPAGE) { HALVED } else { 1. }
}

/// What each bolt hit makes, `share` its damage.
fn procs(tree: &Tree, share: f32, from: u32) -> Vec<Proc> {
    let lightforce = tree.own(LIGHTFORCE, DAMAGE) * PERCENT;
    let nova = (lightforce > 0.)
        .then(|| nova(LIGHTFORCE_SIZE, share * lightforce))
        .flatten()
        .map(|spawn| {
            every_hit(Spawn {
                at_enemy: true,
                ..spawn
            })
        });
    let sinners = tree.own(SINNERS, DAMAGE) * PERCENT;
    let thunder = (sinners > 0.).then(|| {
        every_hit(Spawn {
            object: THUNDER.into(),
            at_enemy: true,
            life: Some(THUNDER_LIFE),
            share: unless_one(share * sinners),
            stacks: Some(Stacks { max: 1, from }),
            ..Spawn::default()
        })
    });
    nova.into_iter()
        .chain(sentry(tree, share))
        .chain(thunder)
        .collect()
}

pub(super) fn every_hit(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: false,
    }
}

/// A Paladin_Holynova_obj that stays where it is made, growing toward `size`.
pub(super) fn nova(size: f32, share: f32) -> Option<Spawn> {
    let nova = skill_sim::skill(NOVA_SKILL)?.spawn.first()?;
    Some(Spawn {
        grow: nova.grow.map(|grow| Grow {
            max: Some(size),
            ..grow
        }),
        share: unless_one(share),
        ..nova.clone()
    })
}

/// Illumination's sentry at the enemy, shooting its novas where it stands.
fn sentry(tree: &Tree, share: f32) -> Option<Proc> {
    let (chance, part) = tree.proc(ILLUMINATION, DAMAGE)?;
    let shot = nova(SHOT_SIZE, share * part * PERCENT)?;
    let spawn = Spawn {
        object: SENTRY.into(),
        at_enemy: true,
        ability: true,
        life: Some(SENTRY_LIFE),
        trail: Some(Box::new(Trail {
            every: SENTRY_EVERY,
            first: SENTRY_FIRST,
            gap: 0.,
            spawn: shot,
            next: None,
        })),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        ..every_hit(spawn)
    })
}

/// Divine Assbeating's bolt on the enemy it met: hitting every 30 frames until its Destroy_0
/// leaves the explosion.
fn stuck(bolt: &Spawn, share: f32, procs: Vec<Proc>) -> Proc {
    let size = bolt.grow.and_then(|grow| grow.max).unwrap_or(1.);
    let spawn = Spawn {
        object: STUCK.into(),
        at_enemy: true,
        scale: Some([size; 2]),
        life: Some(BEAT_LIFE),
        active_from: Some(BEAT_TICK),
        tick: BEAT_TICK as f32,
        share: unless_one(share),
        procs,
        on_end: vec![Spawn {
            share: unless_one(share),
            ..explosion(1.)
        }],
        ..Spawn::default()
    };
    Proc {
        once: true,
        ..every_hit(spawn)
    }
}

#[cfg(test)]
#[path = "holy_bolt_parity_tests.rs"]
mod parity;
