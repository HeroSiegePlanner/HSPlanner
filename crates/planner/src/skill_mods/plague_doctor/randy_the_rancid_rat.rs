//! Plague Doctor's Randy the Rancid Rat: the summoned rat attacks within 24 px every 1.25 s, a
//! Hitbox_Summon_obj 8 px toward its target 20 frames into its attack. Each attack runs
//! SummonAttackScript (Sep 16 exe), whose rolls make more where Randy stands. Rat Invoker's 3r %
//! loops r times, sending the i-th Plague_Doctor_Plague_of_Rats_obj at instance_nth_nearest's
//! (i + 1)-th enemy within 280 px (L0x238-L0x23d); the script clamps n to the enemies there are,
//! so a lone dummy draws all r: projType 0 runs them on through it, and ignoreHost keeps their
//! Alarm_0 from moving them to the player, so they start on Randy, 1.25 big from their Create_0.
//! Dragorat's 10r % leaves a
//! Plague_Doctor_Crematus_Controller_obj (L0x21e-L0x22f) breathing 6 flames 7 frames apart from
//! Randy at the target, 0.85 + Dragorat's 15r % big, 3 px a frame, at 25r % of the attack's
//! damage; skillRandy makes them ignoreHost (Controller Step_0 L0x55-L0x57, L0x8b-L0x8c), so they
//! fly loose instead of following the player (Crematus_obj Step_0).
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const INVOKER: &str = "rat_invoker";
const DRAGORAT: &str = "dragorat";
const RAT: &str = "Plague_Doctor_Plague_of_Rats_obj";
const FLAME: &str = "Plague_Doctor_Crematus_obj";
const PERCENT: f32 = 0.01;
const RAT_SPEED: f32 = 5.;
const RAT_LIFE: u32 = 180;
const FLAMES: u32 = 6;
const FLAME_EVERY: u32 = 7;
const FLAME_SIZE: f32 = 0.85;
const FLAME_SPEED: f32 = 3.;
/// Plague_Doctor_Crematus_obj's life, fade and growth, as Crematus plays it.
const FLAME_LIFE: u32 = 34;
const FLAME_FADE: u32 = 14;
const FLAME_GROWTH: f32 = 0.025;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [randy, attack] = spawns else {
        return spawns.to_vec();
    };
    let (Some(stand), Some(bite)) = (randy.layout.first(), attack.layout.first()) else {
        return spawns.to_vec();
    };
    let on_randy = |frame: u32| Placement {
        frame,
        offset: stand.offset,
    };
    let toward = attack.heading;
    let rats = tree
        .proc(INVOKER, "projectile_count")
        .map(|(chance, count)| Spawn {
            object: RAT.into(),
            chance: Some(chance),
            target: true,
            layout: vec![on_randy(bite.frame); count.round().max(0.) as usize],
            heading: toward,
            faces: Some(0.),
            speed: RAT_SPEED,
            active_from: Some(1),
            life: Some(RAT_LIFE),
            ..Spawn::default()
        });
    let wider = tree
        .proc(DRAGORAT, "area_of_effect")
        .map_or(0., |(_, area)| area * PERCENT);
    let flames = tree
        .proc(DRAGORAT, "poison_skill_damage")
        .map(|(chance, damage)| Spawn {
            object: FLAME.into(),
            chance: Some(chance),
            target: true,
            layout: (0..FLAMES)
                .map(|k| on_randy(bite.frame + FLAME_EVERY * k))
                .collect(),
            heading: toward,
            speed: FLAME_SPEED,
            scale: Some([FLAME_SIZE + wider; 2]),
            grow: Some(Grow {
                step: FLAME_GROWTH,
                ..Grow::default()
            }),
            active_from: Some(1),
            life: Some(FLAME_LIFE),
            fade: FLAME_FADE,
            share: Some(damage * PERCENT),
            ..Spawn::default()
        });
    spawns.iter().cloned().chain(rats).chain(flames).collect()
}

#[cfg(test)]
#[path = "randy_the_rancid_rat_parity_tests.rs"]
mod parity;
