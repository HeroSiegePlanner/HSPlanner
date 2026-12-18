//! Shaman's Fissures: TalentsShaman case 226 (Sep 16 exe 0x14654e1f0) makes a Shaman_Fissures_obj
//! at the cursor, 1 + Field of Landmass' 15r % + the build's size bonus big, with floor(10 × (1 +
//! Trembling Earth's 15r % + Enlargening Earthquake's 45r %)) pulses, one with Manual Quake, and
//! tick_frequency max(0.25 s × (1 − Frequent Shaking's 8r %), 6 frames) (L0x2fe-L0x345). Its
//! fissureTimer starts at 0.2 s and Step_0 (0x149dab1f0) counts it down a frame at a time,
//! pulsing on the Step after it runs out and restarting it at tick_frequency (L0x6-L0x43): the
//! first pulse comes 13 frames in and the rest ceil(tick) + 1 frames apart, each adding
//! Enlargening's 15r % to the zone's scale and taking 1.5r % off its damage, and the Step after
//! the last destroys it (L0x46). The zone hits on its ticks.
//! ProjectileCollision13Shaman runs on each of its hits: [665] (Earth Crack's 3r % and Natural
//! Disaster's 10r %) makes a Viking_Shattered_Earth_obj, [666] (Comet Fall's 3r % and Natural
//! Disaster's 10r %) a Shaman_Meteor_Storm_obj and [667] (Electrocharged Fissures' 5r %) a
//! Shaman_Fissures_Electrocharged_obj, each where the zone is and with its damage
//! (L0x170-L0x219). InheritModifiers hands each the zone's [664]-[667], none of them listed in
//! DisableFromProcs, so in the game their own hits roll the procs again; the sim rolls them on
//! the zone's hits only.
use crate::skill_effects::{Proc, Ramp};
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Spawn};

const ZONE: &str = "Shaman_Fissures_obj";
const CRACK: &str = "Viking_Shattered_Earth_obj";
const METEOR: &str = "Shaman_Meteor_Storm_obj";
const SPARK: &str = "Shaman_Fissures_Electrocharged_obj";
/// The skill whose meteor Comet Fall drops: the object falls and bursts as it does there.
const METEOR_SKILL: &str = "meteor_storm";
const TREMBLING: &str = "trembling_earth";
const ENLARGENING: &str = "enlargening_earthquake";
const SHAKING: &str = "frequent_shaking";
const MANUAL: &str = "manual_quake";
const LANDMASS: &str = "field_of_landmass";
const EARTH_CRACK: &str = "earth_crack";
const COMET_FALL: &str = "comet_fall";
const ELECTROCHARGED: &str = "electrocharged_fissures";
const NATURAL_DISASTER: &str = "natural_disaster";
const PERCENT: f64 = 0.01;
const PULSES: f64 = 10.;
/// fissureTimer's 0.2 s run out on Step 12, so the first pulse comes on Step 13.
const FIRST_PULSE: u32 = 13;
const TICK: f64 = 15.;
const MIN_TICK: f64 = 6.;
/// Viking_Shattered_Earth_obj Create_0: singleHit, destroyTimer 1.5 s, then its size shrinks
/// 0.05 a Step to nothing (Step_0).
const CRACK_LIFE: u32 = 90;
const CRACK_FADE: u32 = 20;
const CRACK_SHRINK: f32 = 0.05;
/// Shaman_Fissures_Electrocharged_obj Create_0: tick_frequency 0.25 s; Other_7 destroys it when
/// Shaman_Totem_Storm_Rod_spr's 8 frames at 17 fps end.
const SPARK_TICK: f32 = 15.;
const SPARK_LIFE: u32 = 29;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    spawns
        .iter()
        .map(|spawn| match spawn.object.as_str() {
            ZONE => zone(spawn, tree),
            _ => spawn.clone(),
        })
        .collect()
}

/// The zone: its pulses set how long it lasts, how much it grows and how its damage falls. The
/// game adds the nodes' shares in doubles, which decides where the pulse count floors.
fn zone(spawn: &Spawn, tree: &Tree) -> Spawn {
    let part = |node, key| f64::from(tree.own(node, key)) * PERCENT;
    let more = part(TREMBLING, "skill_duration") + part(ENLARGENING, "skill_duration");
    let pulses = if tree.learned(MANUAL) {
        1
    } else {
        (PULSES + PULSES * more).floor() as u32
    };
    let tick = (TICK - TICK * part(SHAKING, "faster_cast_rate")).max(MIN_TICK);
    let every = tick.ceil() as u32 + 1;
    let decay = part(ENLARGENING, "arcane_skill_damage") as f32;
    let enlarge = part(ENLARGENING, "area_of_effect") as f32;
    let size = 1. + part(LANDMASS, "area_of_effect") as f32 + tree.mods.size_bonus;
    Spawn {
        tick: tick as f32,
        life: Some(FIRST_PULSE + pulses.saturating_sub(1) * every + 1),
        scale: Some([size; 2]),
        grow: (enlarge != 0.).then_some(Grow {
            step: enlarge,
            every,
            first: Some(FIRST_PULSE),
            ..Grow::default()
        }),
        ramp: (decay != 0.).then_some(Ramp {
            every,
            rate: decay,
            from: 0,
            cap: None,
            linear: false,
            first: Some(FIRST_PULSE),
        }),
        procs: procs(tree),
        ..spawn.clone()
    }
}

/// The objects a hit of the zone may make, at their odds.
fn procs(tree: &Tree) -> Vec<Proc> {
    let chance = |node| tree.proc(node, "").map_or(0., |(chance, _)| chance);
    let disaster = chance(NATURAL_DISASTER);
    let made = [
        (chance(EARTH_CRACK) + disaster, Some(crack())),
        (chance(COMET_FALL) + disaster, meteor()),
        (chance(ELECTROCHARGED), Some(spark())),
    ];
    let proc = |(chance, spawn): (f32, Option<Spawn>)| {
        let spawn = spawn.filter(|_| chance > 0.)?;
        Some(Proc {
            chance: chance.min(1.),
            spawn,
            pull: None,
            once: false,
        })
    };
    made.into_iter().filter_map(proc).collect()
}

fn crack() -> Spawn {
    Spawn {
        object: CRACK.into(),
        life: Some(CRACK_LIFE),
        fade: CRACK_FADE,
        shrink: CRACK_SHRINK,
        ..Spawn::default()
    }
}

/// Meteor Storm's meteor, dropped where the zone is.
fn meteor() -> Option<Spawn> {
    let storm = skill_sim::skill(METEOR_SKILL)?;
    let meteor = storm.spawn.iter().find(|spawn| spawn.object == METEOR)?;
    Some(Spawn {
        target: false,
        layout: Vec::new(),
        ..meteor.clone()
    })
}

fn spark() -> Spawn {
    Spawn {
        object: SPARK.into(),
        tick: SPARK_TICK,
        life: Some(SPARK_LIFE),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "fissures_parity_tests.rs"]
mod parity;
