//! Redneck's Chainsaw Slash (Sep 16 exe, TalentsRedneck case 101): the weapon's swing hits the
//! dummy and ProjectileCollision00Skills L0x941-L0x954 sticks 1 + [264] Redneck_Chainsaw_Slash_obj
//! to it, 360 / n° apart from the swing's angle, each spinning 14 × (1 + [269])° a frame (L0x924)
//! up to maxScale [265] = 0.5 × (1 + size) and carrying the swing's projEffects.
//! - Double The Logging: irandom(99) < 3r once an attack sets [264], a second saw 180° on.
//! - Chaining Uppercut: irandom(99) < 3r once an attack sets [139] = 8r, the throw whose landing
//!   sets buff 47 off (skill_knock.rs), on the swing, the saws and Woodcutter's Madness's rings.
//! - Bigger Saw: size + 0.15r (case 101 L0x290, L0x2e0).
//! - Malfunctioning Chainsaw: the saw's Destroy_0 leaves an Explosion_Item_obj maxScale big where
//!   it is, with floor(damage × 0.15r) ([266]).
//! - Woodcutter's Madness: every 3rd attack a Redneck_Chainsaw_Slash_Woodcutters_obj (L0x2f2) puts
//!   r Redneck_Chainsaw_Massacre_Hit_obj 6 px under the player, 10 steps apart, each 0.1 big and
//!   growing 0.1 a frame to 1.5 × (1 + 0.25r), then shrinking 0.2 a frame; each hits once.
//! - Sawing Momentum: [269] = 0.1r; the saw's Alarm_10 sends it off along its blade at 8 px a
//!   frame for 60 more frames instead of fading it.
//! - Gas To The Chainsaws acts only on a swing that meets an enemy already carrying a saw: it
//!   refreshes that saw instead of making one and blasts from its tenth refresh on, so its hits
//!   follow how many attacks land on one enemy within the saw's 2 s, not one attack's objects.
//! - Strengthened Bloodlust's size grows with Strength, which the preview doesn't carry; Wider
//!   Chain, Accelerated Chain, The Motor Goes Brrrrr, Rupturing Slash, Bloody Carnage and Giant
//!   Slash change the swing's reach, damage, bleed or rate, not its hits on the dummy.
use crate::skill_effects::{Dice, Proc};
use crate::skill_knock::Knock;
use crate::skill_mods::Tree;
use crate::skill_orbit::{Breakout, Orbit};
use crate::skill_scale::Grow;
use crate::skill_sim::{FADE_DELAY, Placement, Spawn};

const LOGGING: &str = "double_the_logging";
const UPPERCUT: &str = "chaining_uppercut";
const BIGGER: &str = "bigger_saw";
const MALFUNCTION: &str = "malfunctioning_chainsaw";
const WOODCUTTERS: &str = "woodcutters_madness";
const MOMENTUM: &str = "sawing_momentum";
const BLAST: &str = "Explosion_Item_obj";
const RING: &str = "Redneck_Chainsaw_Massacre_Hit_obj";
pub(super) const CASTS: u64 = 3;
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
const MAX_SCALE: f32 = 0.5;
const MOMENTUM_PER_RANK: f32 = 0.1;
const FLIGHT_SPEED: f32 = 8.;
const FLIGHT_FRAMES: u32 = 60;
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 18;
/// The Woodcutters object's first Step after the swing, and the steps between its rings.
const RING_FIRST: u32 = 2;
const RING_GAP: u32 = 10;
const RING_BELOW: f32 = 6.;
const RING_START: f32 = 0.1;
const RING_GROWTH: f32 = 0.1;
const RING_SHRINK: f32 = 0.2;
const RING_SCALE: f32 = 1.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut rolls = |node, effect| {
        tree.proc(node, effect)
            .is_some_and(|(chance, _)| dice.roll(chance))
    };
    let logging = rolls(LOGGING, "of_total_damage");
    let uppercut = rolls(UPPERCUT, "physical_skill_damage");
    cast(spawns, tree, logging, uppercut)
}

/// A cast whose Double The Logging and Chaining Uppercut rolls come up as given.
#[cfg(test)]
pub(super) fn apply_rolled(
    spawns: &[Spawn],
    tree: &Tree,
    logging: bool,
    uppercut: bool,
) -> Vec<Spawn> {
    let (logging, uppercut) = (
        logging && tree.learned(LOGGING),
        uppercut && tree.learned(UPPERCUT),
    );
    cast(spawns, tree, logging, uppercut)
}

fn cast(spawns: &[Spawn], tree: &Tree, logging: bool, uppercut: bool) -> Vec<Spawn> {
    let ([swing], Some(stuck)) = (spawns, spawns.first().and_then(|s| s.procs.first())) else {
        return spawns.to_vec();
    };
    let landing = tree
        .proc(UPPERCUT, "physical_skill_damage")
        .map_or(0., |(_, v)| v);
    let knock = Knock {
        landing: if uppercut { landing * PERCENT } else { 0. },
        ..swing.knock
    };
    let saws = 1 + u32::from(logging);
    let saw = |i| Proc {
        spawn: sawed(
            &stuck.spawn,
            tree,
            FULL_TURN / saws as f32 * i as f32,
            knock,
        ),
        ..stuck.clone()
    };
    let swing = Spawn {
        procs: (0..saws).map(saw).collect(),
        knock,
        ..swing.clone()
    };
    let woodcutting = tree.learned(WOODCUTTERS) && (tree.cast + 1).is_multiple_of(CASTS);
    [Some(swing), woodcutting.then(|| rings(tree, knock))]
        .into_iter()
        .flatten()
        .collect()
}

/// A saw stuck to the dummy `at`° past the swing's angle.
fn sawed(saw: &Spawn, tree: &Tree, at: f32, knock: Knock) -> Spawn {
    let max_scale = MAX_SCALE * (1. + tree.own(BIGGER, "projectile_size") * PERCENT);
    let momentum = tree.mods.rank(MOMENTUM) as f32 * MOMENTUM_PER_RANK;
    let life = saw.life.unwrap_or(0);
    let flies = momentum > 0.;
    let blast = tree.own(MALFUNCTION, "of_total_damage") * PERCENT;
    let blast = (blast > 0.).then(|| Spawn {
        object: BLAST.into(),
        active_from: Some(BLAST_ACTIVE),
        life: Some(BLAST_LIFE),
        scale: Some([max_scale; 2]),
        share: Some(blast),
        ..Spawn::default()
    });
    Spawn {
        grow: saw.grow.map(|grow| Grow {
            max: Some(max_scale),
            ..grow
        }),
        life: Some(life + if flies { FLIGHT_FRAMES } else { 0 }),
        fade: (max_scale / saw.shrink).round() as u32,
        orbit: saw.orbit.map(|orbit| Orbit {
            speed: orbit.speed * (1. + momentum),
            at,
            breakout: flies.then_some(Breakout {
                at: life + FADE_DELAY,
                speed: FLIGHT_SPEED,
            }),
            ..orbit
        }),
        knock,
        on_end: blast.into_iter().collect(),
        ..saw.clone()
    }
}

/// Woodcutter's Madness's rings by the player, one per rank, with the swing's [139] (Step_0 L0x14).
fn rings(tree: &Tree, knock: Knock) -> Spawn {
    let max = RING_SCALE * (1. + tree.own(WOODCUTTERS, "area_of_effect") * PERCENT);
    let count = tree.own(WOODCUTTERS, "projectile_count").round() as u32;
    Spawn {
        object: RING.into(),
        layout: (0..count)
            .map(|k| Placement {
                frame: RING_FIRST + RING_GAP * k,
                offset: [0., RING_BELOW],
            })
            .collect(),
        scale: Some([RING_START; 2]),
        grow: Some(Grow {
            step: RING_GROWTH,
            max: Some(max),
            ..Grow::default()
        }),
        life: Some(((max - RING_START) / RING_GROWTH).ceil() as u32),
        fade: (max / RING_SHRINK).ceil() as u32,
        shrink: RING_SHRINK,
        knock,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "chainsaw_slash_parity_tests.rs"]
mod parity;
