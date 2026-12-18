//! Viking's Charge: TalentsViking case 11 (Sep 16 exe 0x1461f0b90) charges the player from
//! 0.75 × 12 px a frame up to 12 × (1 + Berserking Ram's %); skillsCharge drops one
//! Viking_Charge_obj ring where it ends (L0x308). It runs straight at the dummy: aimed at the cursor
//! above it and turned at most 4° a frame toward it (playerEffect[23], L0x17b), the run still
//! meets the dummy 23.7 px off its centre.
//! Whirling Charge (L0x19c-L0x1ac) lets it run through the dummy (playerEffect[42], skillsCharge
//! L0xe9) and on unturned ([23] = 0) until it leaves the view, and every 0.2 s makes a
//! Viking_Whirlwind_obj on the player (skillsCharge L0x1a2-L0x1af), 1 + [33] = 2 + its 0.5r big
//! and dealing [32] = its 1.2r of the hit, following the player and sweeping round it as
//! Whirlwind's does.
//! Where the charge ends, Crashquake sends [195] = 3r chains of Viking_Charge_Crash_Quake_obj along
//! the run's heading + 360/n i (L0x31d-L0x32d), the first 32 px out and each next 60 px on, nine to
//! a chain (numb 8), each dealing its 0.45r of the hit. Mountain Fall drops [196] = r boulders on
//! each enemy within 80 px × the charge's area (L0x330-L0x346), 280 + 100j px up at gravity 0.25
//! (Create_0), each ending in an Explosion_Item_obj that deals its 0.35r (Destroy_0).
use crate::skill_mods::Tree;
use crate::skill_mods::charge::{self, Stops};
use crate::skill_mods::shield_lancer::seismic_node;
use crate::skill_sim::{self, DUMMY_RADIUS, Fall, Spawn};

const SKILL: &str = "charge";
const WHIRLWIND_SKILL: &str = "whirlwind";
const RAM: &str = "berserking_ram";
const WHIRLING: &str = "whirling_charge";
const CRASHQUAKE: &str = "crashquake";
const MOUNTAIN: &str = "mountain_fall";
const OVERCONFIDENCE: &str = "overconfidence";
const COUNT: &str = "projectile_count";
const AREA: &str = "area_of_effect";
const ARCANE: &str = "arcane_skill_damage";
const QUAKE: &str = "Viking_Charge_Crash_Quake_obj";
const BOULDER: &str = "Viking_Charge_Mountain_Fall_obj";
const EXPLOSION: &str = "Explosion_Item_obj";
const TOP: f32 = 12.;
const START: f32 = 0.75;
const PERCENT: f32 = 0.01;
const ON_CONTACT: Stops = Stops {
    contact: true,
    distance: None,
};
const WHIRL_EVERY: u32 = 12;
const WHIRL_SCALE: f32 = 2.;
const QUAKE_OUT: f32 = 32.;
const QUAKE_NODES: u32 = 9;
const QUAKE_SCALE: f32 = 1.25;
const QUAKE_LIFE: u32 = 20;
/// shockwaveCascadeTimer: a node shows and hits 0.135 s after it's made.
const QUAKE_SHOWS: u32 = 8;
const FALL_REACH: f32 = 80.;
const BOULDER_SCALE: f32 = 0.4;
const BOULDER_HEIGHT: f32 = 280.;
const BOULDER_STEP: f32 = 100.;
const BOULDER_GRAVITY: f32 = 0.25;
const EXPLOSION_SCALE: f32 = 0.75;
const EXPLOSION_ACTIVE: u32 = 4;
const EXPLOSION_LIFE: u32 = 24;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let top = TOP * (1. + tree.own(RAM, "movement_speed") * PERCENT);
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let mut made = Vec::new();
    for spawn in spawns {
        if spawn.accel.is_none() {
            made.push(spawn.clone());
            continue;
        }
        let mover = run(spawn, top, dummy, tree);
        let path = charge::path(&mover);
        let life = mover.life.unwrap_or(0);
        let (end, heading) = path[life.saturating_sub(1) as usize];
        let mut on_end = mover.on_end.clone();
        on_end.extend(quakes(heading, tree));
        on_end.extend(boulders([dummy - end[0], -end[1]], tree));
        made.extend(whirlwinds(&path, life, tree));
        made.push(Spawn { on_end, ..mover });
    }
    made
}

/// The player charging: gone after the move that touches the dummy, or with Whirling Charge after
/// the one that leaves the view.
fn run(base: &Spawn, top: f32, dummy: f32, tree: &Tree) -> Spawn {
    let (speed, accel) = charge::ramp(START * top, top);
    let mover = Spawn {
        speed,
        accel: Some(accel),
        ..base.clone()
    };
    let stops = if tree.own(WHIRLING, ARCANE) > 0. {
        Stops::default()
    } else {
        ON_CONTACT
    };
    Spawn {
        life: Some(charge::frames(&mover, dummy, stops)),
        ..mover
    }
}

/// Whirling Charge's whirlwinds, one each 0.2 s of the run, riding with the player.
fn whirlwinds(path: &[([f32; 2], f32)], life: u32, tree: &Tree) -> Vec<Spawn> {
    let share = tree.own(WHIRLING, ARCANE) * PERCENT;
    let base = skill_sim::skill(WHIRLWIND_SKILL).and_then(|fx| fx.spawn.first());
    let (Some(base), true) = (base, share > 0.) else {
        return Vec::new();
    };
    let span = base.life.unwrap_or(0) as usize + 1;
    let scale = WHIRL_SCALE + tree.own(WHIRLING, AREA) * PERCENT;
    (WHIRL_EVERY..life)
        .step_by(WHIRL_EVERY as usize)
        .map(|frame| {
            let from = frame as usize;
            let ridden = &path[from..(from + span).min(path.len())];
            Spawn {
                frame,
                scale: Some([scale; 2]),
                share: Some(share),
                route: ridden.iter().map(|&(at, _)| at).collect(),
                ..base.clone()
            }
        })
        .collect()
}

/// Crashquake's chains from where the charge ends.
fn quakes(heading: f32, tree: &Tree) -> Vec<Spawn> {
    let chains = tree.own(CRASHQUAKE, COUNT).round() as u32;
    let quake = Spawn {
        object: QUAKE.into(),
        scale: Some([QUAKE_SCALE; 2]),
        life: Some(QUAKE_LIFE),
        share: Some(tree.own(CRASHQUAKE, ARCANE) * PERCENT),
        ..Spawn::default()
    };
    (0..chains)
        .map(|i| {
            let along = heading + 360. * i as f32 / chains as f32;
            Spawn {
                frame: QUAKE_SHOWS,
                offset: QUAKE_OUT,
                ..seismic_node(&quake, along, QUAKE_NODES)
            }
        })
        .collect()
}

/// Mountain Fall's boulders on the dummy `to` away from where the charge ends, if it is in reach.
fn boulders(to: [f32; 2], tree: &Tree) -> Vec<Spawn> {
    let reach = FALL_REACH * (1. + tree.own(OVERCONFIDENCE, AREA) * PERCENT);
    if to[0].hypot(to[1]) > reach + DUMMY_RADIUS as f32 {
        return Vec::new();
    }
    let blast = Spawn {
        object: EXPLOSION.into(),
        scale: Some([EXPLOSION_SCALE; 2]),
        active_from: Some(EXPLOSION_ACTIVE),
        life: Some(EXPLOSION_LIFE),
        share: Some(tree.own(MOUNTAIN, ARCANE) * PERCENT),
        ..Spawn::default()
    };
    let count = tree.own(MOUNTAIN, COUNT).round() as u32;
    (0..count)
        .map(|j| Spawn {
            object: BOULDER.into(),
            ability: true,
            scale: Some([BOULDER_SCALE; 2]),
            heading: Some((-to[1]).atan2(to[0]).to_degrees()),
            offset: to[0].hypot(to[1]),
            fall: Some(Fall {
                height: BOULDER_HEIGHT + BOULDER_STEP * j as f32,
                gravity: BOULDER_GRAVITY,
                ..Fall::default()
            }),
            on_end: vec![blast.clone()],
            ..Spawn::default()
        })
        .collect()
}

#[cfg(test)]
#[path = "charge_parity_tests.rs"]
mod parity;
