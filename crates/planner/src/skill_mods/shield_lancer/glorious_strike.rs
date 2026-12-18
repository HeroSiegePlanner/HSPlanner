//! Shield Lancer's Glorious Strike: TalentsShieldLancer case 290 (Sep 16 exe 0x146697070) arms the
//! attack and attackClasses swings the spear 1 + [117] times [120] = 0.15 s apart, Valiant Combo
//! setting [117] to 3; its last swing sends a Shield_Lancer_Glorious_Strike_Valiant_obj along the
//! aim, which carries only projEffects 1022, 103 and 104 (attackClasses L0x1f5-L0x1f7).
//! projEffect[130] sizes the swings by its %: Jousting Master's area, Unstoppable Piker's 200 and,
//! when Punisher's per-use roll irandom(99) < 5r comes up, Punisher's 33r (L0x2a, L0x3c-L0x43).
//! Piker's projEffect[122] swings Hitbox_Lance_spr instead (L0x6f-L0x71; the exe's 0x2a5e is 3
//! ahead of the Aug 25 data.win's index). Each swing hit runs ProjectileCollision17ShieldLancer:
//! Punisher's [762] leaves an impale on the enemy (L0x18-L0x27) and Javelin Harbinger's [764]
//! throws a javelin from the swing at the enemy at its 12r % (L0x2e-L0x42).
//! Piker's tip hit needs the enemy within floor(16 × yscale) px of the swing's end, floor(128 ×
//! xscale) px out, and pulls it there otherwise (L0x10e-L0x123); range ([73]) only lengthens a
//! swing that reaches the dummy already.
use super::crushing_lance::{JAVELIN_SPEED, javelin};
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_sim::{Grow, Spawn};

const STRIKE: &str = "Projectile_Player_obj";
const PIKED: &str = "Projectile_Player_obj:Hitbox_Lance_spr";
const WAVE: &str = "Shield_Lancer_Glorious_Strike_Valiant_obj";
const IMPALE: &str = "Shield_Lancer_Glorious_Strike_Impale_obj";
const VALIANT: &str = "valiant_combo";
const PIKER: &str = "unstoppable_piker";
const JOUSTING: &str = "jousting_master";
const PUNISHER: &str = "punisher";
const HARBINGER: &str = "javelin_harbinger";
const AREA: &str = "area_of_effect";
const VALIANT_SWINGS: u32 = 3;
/// [120] = 0.15 s at 60 frames a second.
const STAGGER: u32 = 9;
const PIKER_AREA: f32 = 200.;
const PERCENT: f32 = 0.01;
/// Shield_Lancer_Glorious_Strike_Impale_obj (Create_0, Step_0, Alarm_0): 0.1 wide, growing 0.075
/// a frame to 1 in 12 frames, then hitting on for its 2.85 s destroyTimer every 0.4 s
/// tick_frequency, stood up at image_angle 90; its height grows the 8 frames after.
const IMPALE_WIDTH: f32 = 0.1;
const IMPALE_GROWTH: f32 = 0.075;
const IMPALE_LIFE: u32 = 12 + 171;
const IMPALE_TICK: f32 = 24.;
const UP: f32 = 90.;
/// S11 doubles Javelin Harbinger's projectile speed.
const HARBINGER_SPEED: f32 = 2. * JAVELIN_SPEED;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let chance = tree.proc(PUNISHER, AREA).map_or(0., |(chance, _)| chance);
    swing(spawns, tree, Dice::of_cast(tree.cast).roll(chance))
}

/// The use, Punisher's roll having come up or not.
pub(super) fn swing(spawns: &[Spawn], tree: &Tree, punishes: bool) -> Vec<Spawn> {
    let valiant = tree.learned(VALIANT);
    let extra = if valiant { VALIANT_SWINGS } else { 0 };
    let piker = tree.learned(PIKER);
    let punished = (tree.proc(PUNISHER, AREA))
        .filter(|_| punishes)
        .map_or(0., |(_, area)| area);
    let piked = if piker { PIKER_AREA } else { 0. };
    let scale = 1. + (tree.own(JOUSTING, AREA) + piked + punished) * PERCENT;
    let procs = procs(tree, punishes);
    spawns
        .iter()
        .flat_map(|spawn| match spawn.object.as_str() {
            STRIKE => (0..=extra)
                .map(|k| Spawn {
                    object: if piker { PIKED.into() } else { STRIKE.into() },
                    frame: spawn.frame + STAGGER * k,
                    scale: (scale != 1.).then_some([scale; 2]),
                    procs: procs.clone(),
                    ..spawn.clone()
                })
                .collect(),
            WAVE if valiant => vec![Spawn {
                frame: 1 + STAGGER * extra,
                ..spawn.clone()
            }],
            WAVE => vec![],
            _ => vec![spawn.clone()],
        })
        .collect()
}

fn procs(tree: &Tree, punishes: bool) -> Vec<Proc> {
    let proc = |chance: f32, spawn: Spawn| Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    };
    let impale = punishes.then(|| proc(1., impale()));
    let thrown =
        (tree.proc(HARBINGER, AREA)).map(|(chance, _)| proc(chance, javelin(HARBINGER_SPEED)));
    impale.into_iter().chain(thrown).collect()
}

fn impale() -> Spawn {
    Spawn {
        object: IMPALE.into(),
        at_enemy: true,
        faces: Some(UP),
        scale: Some([IMPALE_WIDTH, 1.]),
        grow: Some(Grow {
            step: IMPALE_GROWTH,
            max: Some(1.),
            x_only: true,
            ..Grow::default()
        }),
        life: Some(IMPALE_LIFE),
        tick: IMPALE_TICK,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "glorious_strike_parity_tests.rs"]
mod parity;
