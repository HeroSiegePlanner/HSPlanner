//! Prophet's Maelstrom of Frost (Sep 16 exe): one Prophet_Maelstrom_obj glued to the player for 30
//! s, growing to 3.5 and re-hitting every 0.8 s × (1 - Intense Temperature's 10r %). Meteor of Ice:
//! case 430 L0x433 arms projEffect[908] = [0.5r, 0.2r, 4r], and each hit rolls 4r % in
//! ProjectileCollision24Prophet (L0xb0-L0xc2) for a Prophet_Maelstrom_Meteor_obj at the script's
//! self, the enemy (the carrier comes in as argument 2), 1 + 0.2r big and dealing (1 + 0.5r) of the
//! hit. The meteor (an ability object, asleep until its alarm[0] of 1) falls 320 px under 1.25 px a
//! frame², and its Destroy_0 leaves an Explosion_Item_obj 3.5 times as big. InheritModifiers skips
//! the case's own 908, so the explosion makes no meteor. Storm of Frost's ice blocks fall at random
//! points of the maelstrom and the other per-tick procs change only the damage, so they keep the
//! engine's rows.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::explosion;
use crate::skill_sim::{Fall, Spawn};

const INTENSE: &str = "intense_temperature";
const METEOR: &str = "meteor_of_ice";
const DAMAGE: &str = "cold_skill_damage";
const AREA: &str = "area_of_effect";
const FALLING: &str = "Prophet_Maelstrom_Meteor_obj";
const BLAST: &str = "Explosion_Item_obj:Prophet_Explosion_spr";
const PERCENT: f32 = 0.01;
const BLAST_SCALE: f32 = 3.5;
const DROP: Fall = Fall {
    height: 320.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 1.25,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let shorter = 1. - tree.own(INTENSE, "faster_cast_rate") * PERCENT;
    let ticked = |spawn: &Spawn| Spawn {
        tick: spawn.tick * shorter,
        procs: meteor(tree).into_iter().collect(),
        ..spawn.clone()
    };
    spawns.iter().map(ticked).collect()
}

/// Meteor of Ice's roll on a hit: a meteor falling on the enemy and exploding there.
fn meteor(tree: &Tree) -> Option<Proc> {
    let (chance, damage) = tree.proc(METEOR, DAMAGE)?;
    let size = 1. + tree.proc(METEOR, AREA).map_or(0., |(_, area)| area) * PERCENT;
    let blast = Spawn {
        object: BLAST.into(),
        share: Some(1. + damage * PERCENT),
        ..explosion(BLAST_SCALE * size)
    };
    let spawn = Spawn {
        object: FALLING.into(),
        at_enemy: true,
        ability: true,
        scale: Some([size; 2]),
        fall: Some(DROP),
        on_end: vec![blast],
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "maelstrom_of_frost_parity_tests.rs"]
mod parity;
