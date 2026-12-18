//! Bard's Visceral Growl: TalentsBard#400 (Sep 16 exe) makes one Bard_Visceral_Growl_obj on the
//! player (L0x10f-L0x124), three at the aim −20°, 0° and +20° with Unleash the Metal, sized from
//! ec8 = e58 = 0.5 (L0xa2-L0x10b): ec8 × 0.33 with Echo in the Darkness, ec8 × (1 + range %),
//! e58 × (1 + area %). Its Step_0 (L0x6-L0x34) holds a lone growl 16 px in front of the player
//! and, for its 12-Step fadeTimer, widens it 0.14 × (sizeMult + rangeMult) and heightens it
//! 0.05 × sizeMult × sizeMultScale a Step (sizeMult = e58, rangeMult = ec8 − 1 + e58,
//! sizeMultScale 0.2 with Vocal Concentration); then it fades 20 Steps. With Echo in the Darkness
//! it stays on the player and its last Step makes an echo floor(xscale × 72) px on, rank deep,
//! each with its own Create's height growth. After Growl's roll adds a growl 96 px out
//! (L0x12d-L0x13d). ProjectileCollision23Bard hangs Acoustic Piercing's chain (882) and Trembling
//! Growl's note (883, holding 882) on the enemy a growl's hit rolls them for.
//! The size bonus scales the start where PDP Alarm_11 scales the growl at age 2, and the
//! note's 6 px a frame flight is left out: it hits the dummy once and leaves.
use super::Tree;
use super::thunder_fury::{CHAIN, CHAIN_LIFE};
use crate::skill_effects::Proc;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "visceral_growl";
const ECHO_NODE: &str = "echo_in_the_darkness";
const NARROW_NODE: &str = "vocal_concentration";
const THREE_NODE: &str = "unleash_the_metal";
const AFTER_NODE: &str = "after_growl";
const CHAIN_NODE: &str = "acoustic_piercing";
const NOTE_NODE: &str = "trembling_growl";
const PERCENT: f32 = 0.01;
const HALF: f32 = 0.5;
const ECHO_RANGE: f32 = 0.33;
const NARROW: f32 = 0.2;
const WIDEN: f32 = 0.14;
const HEIGHTEN: f32 = 0.05;
pub(super) const GROWL: &str = "Bard_Visceral_Growl_obj";
const START: [f32; 2] = [0.25, 1.25];
/// fadeTimer 0.2 s of growth; the sim starts a fade two Steps past `life`.
const GROWTHS: u32 = 12;
const FADE_DELAY: u32 = 2;
/// alpha 1 dropping 0.05 a Step.
const FADE: u32 = 20;
const TICK: f32 = 15.;
const IN_FRONT: f32 = 16.;
const EXTRA_GROWLS: u32 = 2;
const ECHO_STEP: f32 = 72.;
pub(super) const AFTER: &str = "Bard_Visceral_Growl_obj:after_growl";
const AFTER_RANGE: f32 = 2.;
const AFTER_SIZE: f32 = 1.25;
const AFTER_SCALE: f32 = 0.2;
const AFTER_OUT: f32 = 96.;
const AFTER_GROWTHS: u32 = 1;
pub(super) const NOTE: &str = "Bard_Slaying_Riffs_obj";
/// Made on the dummy, the note hits it at age 2.
const NOTE_LIFE: u32 = 3;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if skill_sim::skill(SKILL).is_none() {
        return spawns.to_vec();
    }
    let size = Size::of(tree);
    let three = tree.learned(THREE_NODE);
    let start = START.map(|side| side * (1. + tree.mods.size_bonus));
    let growl = Spawn {
        object: GROWL.into(),
        offset: if three || tree.learned(ECHO_NODE) {
            0.
        } else {
            IN_FRONT
        },
        extra: if three { EXTRA_GROWLS } else { 0 },
        scale: Some(start),
        grow: Some(size.grow()),
        life: Some(life(GROWTHS)),
        fade: FADE,
        tick: TICK,
        procs: procs(tree),
        ..Spawn::default()
    };
    let echo = Spawn {
        extra: 0,
        grow: Some(Size { scale: 1., ..size }.grow()),
        ..growl.clone()
    };
    let gap = ECHO_STEP * (start[0] + (GROWTHS - 1) as f32 * size.widen());
    let deep = match three {
        true => 0,
        false => tree.own(ECHO_NODE, "projectile_count").round().max(0.) as u32,
    };
    let echoes = (1..=deep).scan(0., |at: &mut f32, k| {
        *at = (*at + gap).floor();
        Some(Spawn {
            frame: GROWTHS * k,
            offset: *at,
            ..echo.clone()
        })
    });
    let after = tree
        .proc(AFTER_NODE, "of_total_damage")
        .map(|(chance, _)| Spawn {
            object: AFTER.into(),
            chance: Some(chance),
            offset: AFTER_OUT,
            extra: 0,
            grow: Some(size.after().grow()),
            life: Some(life(AFTER_GROWTHS)),
            tick: 0.,
            ..growl.clone()
        });
    let echoes: Vec<Spawn> = echoes.collect();
    std::iter::once(growl).chain(echoes).chain(after).collect()
}

/// The sim's `life` of a growl that grows `growths` Steps before it fades.
fn life(growths: u32) -> u32 {
    growths + 1 - FADE_DELAY
}

/// The growl's ec8 and e58 and its height's sizeMultScale.
#[derive(Clone, Copy)]
struct Size {
    range: f32,
    size: f32,
    scale: f32,
}

impl Size {
    fn of(tree: &Tree) -> Self {
        let echoed = if tree.learned(ECHO_NODE) {
            ECHO_RANGE
        } else {
            1.
        };
        Self {
            range: HALF * echoed * (1. + tree.stat("skill_range") * PERCENT),
            size: HALF * (1. + tree.stat("area_of_effect") * PERCENT),
            scale: if tree.learned(NARROW_NODE) {
                NARROW
            } else {
                1.
            },
        }
    }

    fn after(self) -> Self {
        Self {
            range: self.range * AFTER_RANGE,
            size: self.size * AFTER_SIZE,
            scale: self.scale + AFTER_SCALE,
        }
    }

    /// 0.14 × (sizeMult + rangeMult).
    fn widen(self) -> f32 {
        WIDEN * (self.size + self.range - 1. + self.size)
    }

    fn grow(self) -> Grow {
        Grow {
            step: self.widen(),
            y_step: Some(HEIGHTEN * self.size * self.scale),
            ..Grow::default()
        }
    }
}

/// Acoustic Piercing's chain and Trembling Growl's note, each (1 + its %) of the hit; the note
/// carries the chain.
fn procs(tree: &Tree) -> Vec<Proc> {
    let rolled = |node| {
        let proc = tree.proc(node, "of_total_damage");
        proc.map(|(chance, more)| (chance, 1. + more * PERCENT))
    };
    let on_hit = |chance, spawn| Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    };
    let on_enemy = |object: &str, life, share| Spawn {
        object: object.into(),
        at_enemy: true,
        life: Some(life),
        share: Some(share),
        ..Spawn::default()
    };
    let chain = rolled(CHAIN_NODE);
    let note = rolled(NOTE_NODE).map(|(chance, share)| {
        let carried =
            chain.map(|(odds, more)| on_hit(odds, on_enemy(CHAIN, CHAIN_LIFE, share * more)));
        let note = Spawn {
            procs: carried.into_iter().collect(),
            ..on_enemy(NOTE, NOTE_LIFE, share)
        };
        on_hit(chance, note)
    });
    let chain = chain.map(|(chance, more)| on_hit(chance, on_enemy(CHAIN, CHAIN_LIFE, more)));
    chain.into_iter().chain(note).collect()
}

#[cfg(test)]
#[path = "visceral_growl_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "visceral_growl_tests.rs"]
mod tests;
