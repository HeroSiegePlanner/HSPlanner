//! Samurai's Omnislash, TalentsSamurai case 139 (Sep 16 exe). One Samurai_Omnislash_obj, a
//! non-travelling Chain_Lightning_Parent_obj (chainType 139), lands on the nearest enemy within
//! 320 px and jumps onto the lone dummy again every 12 frames, clearing its hit map, 1 +
//! max_bounces times: 3 + Extra Cut's 2 + r, plus Thirst for Death's r when a roll against the
//! crit chance comes up (L0x470-L0x473; the preview takes it as coming up), all halved by Lucky
//! Strikes (L0x478-L0x47b). Each strike runs ProjectileCollision08Samurai's effects on the dummy,
//! where StepChainLightningNonTravelingNew has moved the slash: Emperor's Orders [508] casts a
//! Samurai_Empire_Slash_obj there on 4 %/r of the strikes; Rain of Chaos [518] drops a
//! Samurai_Omnislash_Shadow_Meteor_obj within 8 px from 280 + random(128) px up, whose landing
//! makes an Explosion_Item_obj with the strike's damage (Step_0); Poison Coated Daggers [519] lob
//! 5 Samurai_Omnislash_Poison_Dagger_obj 72° apart from 8 px out; Thunder Slashes [520] lets a
//! Chain_Lightning_Parent_obj out on the dummy with 0.5r of the strike, which with no other enemy
//! hits it once. Nail in the Coffin [507] throws a Samurai_Explosive_Kunai_obj at random(360)
//! carrying the strike's hit map, so neither it nor its shrapnel can hit the dummy; only the
//! explosion of a shrapnel that falls back within about 4° of the dummy could, about one throw in
//! six, and the preview leaves the throw out.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::thunder_fury::{CHAIN, CHAIN_LIFE};
use crate::skill_sim::{Fall, Spawn};

const EXTRA_CUT: &str = "extra_cut";
const LUCKY: &str = "lucky_strikes";
const THIRST: &str = "thirst_for_death";
const EMPERORS_ORDERS: &str = "emperors_orders";
const RAIN: &str = "rain_of_chaos";
const DAGGERS: &str = "poison_coated_daggers";
const THUNDER: &str = "thunder_slashes";
const PERCENT: f32 = 0.01;
const BOUNCES: u32 = 3;
/// Frames between two jumps: ceil(0.175 s × 60) + 1.
const JUMP: u32 = 12;
/// Samurai_Empire_Slash_obj: 16 frames, deadly from the second.
const SLASH: &str = "Samurai_Empire_Slash_obj";
const SLASH_LIFE: u32 = 16;
const SLASH_FROM: u32 = 2;
/// The meteor falls from 280 + random(128) px, 344 on average, under gravity 0.225 (Create_0).
const METEOR: &str = "Samurai_Omnislash_Shadow_Meteor_obj";
const METEOR_FALL: Fall = Fall {
    height: 344.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.225,
};
pub(super) const BLAST: &str = "Explosion_Item_obj";
pub(super) const BLAST_FROM: u32 = 4;
const BLAST_LIFE: u32 = 24;
/// The daggers fly 14 px a frame, thrown from 22 px up at 1.5 px a frame under gravity 0.085
/// (Create_0), and end where they land (Step_0).
const DAGGER: &str = "Samurai_Omnislash_Poison_Dagger_obj";
const DAGGER_COUNT: u32 = 5;
const DAGGER_OUT: f32 = 8.;
const DAGGER_SPEED: f32 = 14.;
const DAGGER_FALL: Fall = Fall {
    height: 22.,
    height_step: 0.,
    z_speed: 1.5,
    gravity: 0.085,
};
/// Made in the slash's Step, a dagger first steps the frame after; Alarm_11 turns it deadly on its
/// second Step, which PDP Step_0 checks before the built-in move: one move out, 22 px from the
/// dummy's centre, its 40 px blade still across it.
const DAGGER_FROM: u32 = 1;
const FULL_TURN: f32 = 360.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let strikes = 1 + bounces(tree);
    let effects = effects(tree);
    let chain = |spawn: &Spawn| Spawn {
        life: Some(strikes * JUMP),
        procs: spawn.procs.iter().chain(&effects).cloned().collect(),
        ..spawn.clone()
    };
    spawns.iter().map(chain).collect()
}

fn bounces(tree: &Tree) -> u32 {
    let count = |node| tree.own(node, "projectile_count").round().max(0.) as u32;
    let bounces = BOUNCES + count(EXTRA_CUT) + count(THIRST);
    match tree.learned(LUCKY) {
        true => bounces / 2,
        false => bounces,
    }
}

/// What each strike's ProjectileCollision08Samurai cases make.
fn effects(tree: &Tree) -> Vec<Proc> {
    let mut procs = Vec::new();
    if let Some((chance, _)) = tree.proc(EMPERORS_ORDERS, "") {
        procs.push(Proc {
            chance,
            ..every(slash())
        });
    }
    if tree.learned(RAIN) {
        procs.push(every(meteor()));
    }
    if tree.learned(DAGGERS) {
        procs.extend((0..DAGGER_COUNT).map(|i| every(dagger(i))));
    }
    if tree.learned(THUNDER) {
        let share = tree.own(THUNDER, "of_total_damage") * PERCENT;
        procs.push(every(chain(share)));
    }
    procs
}

/// A proc every strike makes: the game clears the slash's hit map at each jump.
fn every(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: false,
    }
}

fn slash() -> Spawn {
    Spawn {
        object: SLASH.into(),
        at_enemy: true,
        life: Some(SLASH_LIFE),
        active_from: Some(SLASH_FROM),
        ..Spawn::default()
    }
}

fn meteor() -> Spawn {
    let blast = Spawn {
        object: BLAST.into(),
        active_from: Some(BLAST_FROM),
        life: Some(BLAST_LIFE),
        ..Spawn::default()
    };
    Spawn {
        object: METEOR.into(),
        at_enemy: true,
        ability: true,
        fall: Some(METEOR_FALL),
        on_end: vec![blast],
        ..Spawn::default()
    }
}

fn dagger(i: u32) -> Spawn {
    Spawn {
        object: DAGGER.into(),
        heading: Some(FULL_TURN * i as f32 / DAGGER_COUNT as f32),
        offset: DAGGER_OUT,
        speed: DAGGER_SPEED,
        fall: Some(DAGGER_FALL),
        active_from: Some(DAGGER_FROM),
        ..Spawn::default()
    }
}

fn chain(share: f32) -> Spawn {
    Spawn {
        object: CHAIN.into(),
        at_enemy: true,
        life: Some(CHAIN_LIFE),
        share: Some(share),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "omnislash_parity_tests.rs"]
mod parity;
