//! Shield Lancer's Battle Charge: TalentsShieldLancer case 292 (Sep 16 exe 0x146697070) charges
//! the player at the cursor from 0.75 × 18 px a frame up to 18 × (1 + Rocket Boots' %);
//! skillsCharge drops a ring where the player stands once it is 48 px from the last (L0x154,
//! L0x244-L0x245) and one where it stops (L0x420). With each trail ring come Ground Slammer's quake
//! (L0x158-L0x164) and Spear Dasher's lances (L0x17b-L0x189), 6 px under the player, and every
//! ring rolls Rampaging Assault (ProjectileCollision17 L0x14f-L0x15d).
//! Case 292 sends 4r Fallen Heroes along at the player's sides (L0x11c-L0x129), gone once the
//! charging ends. Hyper Assault (skillsCharge L0x447-L0x485) charges three more times, each from
//! 260 px out of where the last stopped, 90° on from its heading, then sets the player 260 px past
//! the target to leap back onto it (L0x449-L0x45a, skillsLeap L0x230-L0x23f).
use super::crushing_lance::{JAVELIN_SPEED, javelin};
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::charge::{self, BELOW, Stops};
use crate::skill_mods::phoenix_flight::smash;
use crate::skill_orbit::Orbit;
use crate::skill_sim::{self, Placement, Spawn};

const SKILL: &str = "battle_charge";
const PLAYER: &str = "Player_obj";
const QUAKE: &str = "Shield_Lancer_Battle_Charge_Ground_Slammer_obj";
const HERO: &str = "Shield_Lancer_Battle_Charge_Heroes_obj";
const RETURN: &str = "Universal_Damage_Return_obj";
const ROCKET: &str = "rocket_boots";
const RAMPAGING: &str = "rampaging_assault";
const SPEAR: &str = "spear_dasher";
const SLAMMER: &str = "ground_slammer";
const HEROES: &str = "call_of_the_fallen_heroes";
const HYPER: &str = "hyper_assault";
const SHARE: &str = "of_total_damage";
const ARCANE: &str = "arcane_skill_damage";
const TOP: f32 = 18.;
const START: f32 = 0.75;
const PERCENT: f32 = 0.01;
/// px of travel between trail rings (skillsCharge pe[27]).
const GAP: f32 = 48.;
/// Spear Dasher's lances, 16° apart around the heading and made 16 px out (L0x17e-L0x182).
const LANCE_SPREAD: f32 = 16.;
const LANCE_OUT: f32 = 16.;
/// Ground_Slammer_obj (Create_0, Step_0): 3 big, its hit map cleared every 0.33 s until it ends
/// after its fourth fissure, 0.2 s + 3 × 21 frames in.
const QUAKE_SCALE: f32 = 3.;
const QUAKE_TICK: f32 = 19.8;
const QUAKE_LIFE: u32 = 77;
/// Universal_Damage_Return_obj: one hit within 0.1 s.
const RETURN_LIFE: u32 = 6;
/// The heroes ride in rows 32 px apart, the first 32 px out on either side (L0x121).
const HERO_STEP: f32 = 32.;
/// playerEffect[766] = 4 charges in all (TalentsShieldLancer L0xeb).
const CHARGES: usize = 4;
const BLINK: f32 = 260.;
const BLINK_TURN: f32 = 90.;
/// skillsLeap with [144] 48, [146] 64 and gravity 0.35 + 3: v = √(2g·112) and
/// T = (v + √(v² + 2g·64))/g = 18.4, so the player lands 19 Steps after it leaves.
const LEAP_STEPS: u32 = 19;

/// One charge: its mover, the frame it starts, its heading, where the player stands before its
/// first move and after each, the trail rings it drops and the speed it ends on.
struct Leg {
    mover: Spawn,
    frame: u32,
    heading: f32,
    places: Vec<[f32; 2]>,
    drops: Vec<Placement>,
    kept: f32,
}

impl Leg {
    /// The frame the next charge starts on: the end of this one sets it up in the same Step.
    fn ends(&self) -> u32 {
        self.frame + self.places.len().saturating_sub(1) as u32
    }

    fn last(&self) -> [f32; 2] {
        self.places.last().copied().unwrap_or_default()
    }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let top = TOP * (1. + tree.own(ROCKET, "movement_speed") * PERCENT);
    spawns
        .iter()
        .flat_map(|spawn| match &spawn.trail {
            Some(trail) => charged(spawn, &trail.spawn, tree, top),
            None => vec![spawn.clone()],
        })
        .collect()
}

/// The charges of one use and all they leave: the end ring of each, the standing player after the
/// last, or after the leap.
fn charged(base: &Spawn, ring: &Spawn, tree: &Tree, top: f32) -> Vec<Spawn> {
    let hyper = tree.learned(HYPER);
    let legs = legs(base, top, if hyper { CHARGES } else { 1 });
    let (ends, stands): (Vec<Spawn>, Vec<Spawn>) = base
        .on_end
        .iter()
        .cloned()
        .partition(|end| end.object != PLAYER);
    let ends: Vec<Spawn> = ends.iter().map(|end| rampaging(end, tree)).collect();
    let mut made: Vec<Spawn> = legs
        .iter()
        .enumerate()
        .map(|(k, leg)| moved(leg, k, &ends, if hyper { &[] } else { &stands }))
        .collect();
    let drops: Vec<Placement> = legs.iter().flat_map(|leg| leg.drops.clone()).collect();
    made.push(Spawn {
        layout: drops.clone(),
        ..rampaging(ring, tree)
    });
    made.extend(quakes(&drops, tree));
    made.extend(legs.iter().flat_map(|leg| lances(leg, tree)));
    made.extend(heroes(&legs, tree));
    if let Some(last) = legs.last().filter(|_| hyper) {
        made.push(leap(base, last, &stands, tree));
    }
    made
}

/// The charge at the cursor on the dummy and, with Hyper Assault, the re-charges, each turned 90°
/// on from the last and going on at the speed it reached.
fn legs(base: &Spawn, top: f32, charges: usize) -> Vec<Leg> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let mut legs: Vec<Leg> = Vec::with_capacity(charges);
    for _ in 0..charges {
        let (frame, start, speed) = match legs.last() {
            Some(last) => (
                last.ends(),
                out(last.last(), last.heading + BLINK_TURN, BLINK),
                last.kept,
            ),
            None => (0, [0., 0.], START * top),
        };
        let (heading, distance) = toward(start, [dummy, 0.]);
        legs.push(leg(
            mover(base, speed, top, distance),
            frame,
            start,
            heading,
        ));
    }
    legs
}

/// The player charging `distance` px from `start` px a frame, gone after the move past them.
fn mover(base: &Spawn, start: f32, top: f32, distance: f32) -> Spawn {
    let (speed, accel) = charge::ramp(start, top);
    let mut mover = Spawn {
        object: PLAYER.into(),
        speed,
        accel: Some(accel),
        trail: None,
        ..base.clone()
    };
    let stops = Stops {
        contact: false,
        distance: Some(distance),
    };
    mover.life = Some(charge::frames(&mover, distance, stops));
    mover
}

/// The player's places and the trail rings: each Step looks for a ring where the player stands
/// before it moves (L0x154, L0x277), so none comes after the last move.
fn leg(mover: Spawn, frame: u32, start: [f32; 2], heading: f32) -> Leg {
    let life = mover.life.unwrap_or(0) as usize;
    let path = charge::path(&mover);
    let mut last = 0_f32;
    let mut places = vec![start];
    let mut drops = Vec::new();
    for (m, &([gone, _], _)) in path.iter().enumerate().take(life).skip(1) {
        let at = out(start, heading, gone);
        places.push(at);
        if m + 1 < life && gone - last >= GAP {
            drops.push(Placement {
                frame: frame + m as u32 + 1,
                offset: at,
            });
            last = gone;
        }
    }
    Leg {
        kept: charge::kept(&mover, life as u32),
        mover,
        frame,
        heading,
        places,
        drops,
    }
}

/// The mover of the `k`-th charge, leaving `ends` where it stops.
fn moved(leg: &Leg, k: usize, ends: &[Spawn], stands: &[Spawn]) -> Spawn {
    let on_end = ends.iter().chain(stands).cloned().collect();
    if k == 0 {
        return Spawn {
            on_end,
            ..leg.mover.clone()
        };
    }
    Spawn {
        heading: Some(leg.heading),
        layout: vec![Placement {
            frame: leg.frame,
            offset: leg.places[0],
        }],
        on_end,
        ..leg.mover.clone()
    }
}

/// `ring` rolling Rampaging Assault on each hit for a Universal_Damage_Return_obj at the enemy.
fn rampaging(ring: &Spawn, tree: &Tree) -> Spawn {
    let proc = tree.proc(RAMPAGING, ARCANE).map(|(chance, _)| Proc {
        chance,
        spawn: Spawn {
            object: RETURN.into(),
            at_enemy: true,
            faces: Some(0.),
            life: Some(RETURN_LIFE),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    });
    Spawn {
        procs: ring.procs.iter().cloned().chain(proc).collect(),
        ..ring.clone()
    }
}

fn quakes(drops: &[Placement], tree: &Tree) -> Option<Spawn> {
    let layout = drops
        .iter()
        .map(|drop| Placement {
            frame: drop.frame,
            offset: [drop.offset[0], drop.offset[1] + BELOW],
        })
        .collect();
    tree.learned(SLAMMER).then(|| Spawn {
        object: QUAKE.into(),
        layout,
        faces: Some(0.),
        scale: Some([QUAKE_SCALE; 2]),
        tick: QUAKE_TICK,
        life: Some(QUAKE_LIFE),
        share: Some(tree.own(SLAMMER, SHARE) * PERCENT),
        ..Spawn::default()
    })
}

/// Spear Dasher's lances at each of the charge's trail rings, fanned around its heading.
fn lances(leg: &Leg, tree: &Tree) -> Vec<Spawn> {
    let count = tree.own(SPEAR, "projectile_count").round() as u32;
    let centre = (count as f32 - 1.) / 2.;
    (0..count)
        .map(|i| {
            let heading = leg.heading + LANCE_SPREAD * (i as f32 - centre);
            let layout = leg
                .drops
                .iter()
                .map(|drop| {
                    let [x, y] = out(drop.offset, heading, LANCE_OUT);
                    Placement {
                        frame: drop.frame,
                        offset: [x, y + BELOW],
                    }
                })
                .collect();
            Spawn {
                aim: false,
                heading: Some(heading),
                layout,
                share: Some(tree.own(SPEAR, SHARE) * PERCENT),
                ..javelin(JAVELIN_SPEED)
            }
        })
        .collect()
}

/// The Fallen Heroes, keeping their place beside the player from the first charge on, through
/// each blink, until the last charge ends.
fn heroes(legs: &[Leg], tree: &Tree) -> Vec<Spawn> {
    let rows = (tree.own(HEROES, "summon_max_amount") / 2.).round() as u32;
    let share = 1. + tree.own(HEROES, ARCANE) * PERCENT;
    let mut ridden: Vec<[f32; 2]> = Vec::new();
    for leg in legs {
        ridden.truncate(ridden.len().saturating_sub(1));
        ridden.extend(&leg.places);
    }
    (1..=rows)
        .flat_map(|row| [-1., 1.].map(|side| side * HERO_STEP * row as f32))
        .map(|beside| Spawn {
            object: HERO.into(),
            orbit: Some(Orbit::CIRCLE),
            route: ridden.iter().map(|&[x, y]| [x, y + beside]).collect(),
            life: Some(ridden.len() as u32),
            share: Some(share),
            ..Spawn::default()
        })
        .collect()
}

/// Hyper Assault's leap from 260 px past where the last charge stopped back onto the target, its
/// landing's Explosion_Item_obj dealing 1 + its 125r % arcane.
fn leap(base: &Spawn, last: &Leg, stands: &[Spawn], tree: &Tree) -> Spawn {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let from = out(last.last(), last.heading, BLINK);
    let (heading, distance) = toward(from, [dummy, 0.]);
    let landing = Spawn {
        share: Some(1. + tree.own(HYPER, ARCANE) * PERCENT),
        ..smash()
    };
    Spawn {
        object: PLAYER.into(),
        speed: distance / LEAP_STEPS as f32,
        accel: None,
        trail: None,
        heading: Some(heading),
        layout: vec![Placement {
            frame: last.ends(),
            offset: from,
        }],
        life: Some(LEAP_STEPS + 1),
        on_end: std::iter::once(landing).chain(stands.to_vec()).collect(),
        ..base.clone()
    }
}

/// `at` moved `distance` px along `heading`, y down.
fn out(at: [f32; 2], heading: f32, distance: f32) -> [f32; 2] {
    let (sin, cos) = heading.to_radians().sin_cos();
    [at[0] + cos * distance, at[1] - sin * distance]
}

/// point_direction and point_distance from `at` to `to`.
fn toward(at: [f32; 2], to: [f32; 2]) -> (f32, f32) {
    let (dx, dy) = (to[0] - at[0], to[1] - at[1]);
    ((-dy).atan2(dx).to_degrees(), dx.hypot(dy))
}

#[cfg(test)]
#[path = "battle_charge_parity_tests.rs"]
mod parity;
