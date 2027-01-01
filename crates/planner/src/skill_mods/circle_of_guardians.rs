//! Illusionist's Circle of Guardians: TalentsIllusionist#315 (Sep 16 exe) rings the player with
//! ReturnGuardianAmount guardians, 3 + Battalion of Guardians' + Desert's Army's + Seven Nation
//! Army's amount (its L0x10-L0x13), to which the case adds Desert's Army's and Seven Nation Army's
//! once more (L0x15d, L0x16e), 64 px out at the world angles 360 / N × i (L0x1a2-L0x1b0). A
//! guardian strikes where it stands while the dummy's box is under attackRange 62 × (1 + Far
//! Reaching Spears' %) from its own (Step_0 L0x4a-L0x4b, case L0x173), else charges 12 px a frame
//! to attackRange / 2 short of it (L0x6f-L0x75, Create_0 L0x5f); the strike is a Hitbox_obj 32 px
//! above the guardian, turned to the dummy, attackRange / 75 + 0.25 long and the guardian's yscale
//! wide (Step_0 L0xc5-L0xd2). The engine counts one guardian's strike as a mean over where the
//! dummy stands on the ring, so each use turns the ring by 360° / CASTS and draws the striking
//! guardian where it strikes. Ancient Sand Goliath leaves one guardian, 1.5 × (1 + its size %)
//! big, with attackRange × 1.5 (L0x160-L0x167, L0x174), to which Seven Nation Army still adds its
//! amount (L0x16e). Desert's Army sends a wall instead
//! (L0x17b-L0x18f): its guardians 32 px apart across the aim and centred 64 px ahead of the
//! player march 0.75 px a frame (Army Create_0 L0x3, Player_Damage_Parent_obj Step_1 L0x4) for
//! 3 s × (1 + Lasting Sand Kingdom's %), hitting every 0.25 s × (1 - Well Trained Troops' %),
//! (1 + Far Reaching Spears' %) big. Their masks are the unturned charge sprite of the aim's
//! eighth (Army Alarm_0 L0x16-L0x1e, GetDirection8), so each use aims the wall another 10° round
//! and turns that mask back onto the dummy's line.
use super::Tree;
use crate::skill_sim::{DUMMY_RADIUS, Placement, Spawn};

/// Uses a turn: places of the dummy round the ring, or aims of the wall.
pub(super) const CASTS: u64 = 36;
const GUARDIAN: &str = "Illusionist_Sand_Guardian_obj";
const IDLE: &str = "Illusionist_Sand_Guardian_obj:Idle";
const STRIKE: &str = "Hitbox_obj";
const ARMY: &str = "Illusionist_Circle_of_Guardians_Army_obj";
/// The charge sprites by eighth of the aim, counter-clockwise from +x.
const EIGHTHS: [&str; 8] = [
    "Right",
    "Up_Right",
    "Up",
    "Up_Left",
    "Left",
    "Down_Left",
    "Down",
    "Down_Right",
];
const BATTALION: &str = "battalion_of_guardians";
const SPEARS: &str = "far_reaching_spears";
const DESERT: &str = "deserts_army";
const GOLIATH: &str = "ancient_sand_goliath";
const NATION: &str = "seven_nation_army";
const TROOPS: &str = "well_trained_troops";
const KINGDOM: &str = "lasting_sand_kingdom";
const AMOUNT: &str = "summon_max_amount";
const PERCENT: f32 = 0.01;
const RING: f32 = 64.;
const GUARDIANS: f32 = 3.;
const ATTACK_RANGE: f32 = 62.;
const REACH_PER_SCALE: f32 = 75.;
const REACH_PAD: f32 = 0.25;
const STRIKE_RISE: f32 = 32.;
const CHARGE_SPEED: f32 = 12.;
/// The guardian's box round its origin: left, top, right, bottom.
const BOX: [f32; 4] = [-12., -11., 12., 10.];
const GOLIATH_SCALE: f32 = 1.5;
const ARMY_AHEAD: f32 = 64.;
const ARMY_GAP: f32 = 32.;
const ARMY_SPEED: f32 = 0.75;
const ARMY_LIFE: f32 = 180.;
const ARMY_TICK: f32 = 15.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let goliath = tree.learned(GOLIATH);
    let (scale, count) = if goliath {
        let size = 1. + tree.own(GOLIATH, "projectile_size") * PERCENT;
        (
            GOLIATH_SCALE * size,
            1 + tree.own(NATION, AMOUNT).round() as u32,
        )
    } else {
        (1., amount(tree))
    };
    if tree.learned(DESERT) {
        return wall(tree, count, scale);
    }
    let larger = if goliath { GOLIATH_SCALE } else { 1. };
    let range = ATTACK_RANGE * larger * (1. + tree.own(SPEARS, "skill_range") * PERCENT);
    ring(spawns, tree.cast, count, scale, range)
}

/// The guardians a cast makes: ReturnGuardianAmount's, Desert's Army's and Seven Nation Army's
/// amount counted twice.
fn amount(tree: &Tree) -> u32 {
    let twice = tree.own(DESERT, AMOUNT) + tree.own(NATION, AMOUNT);
    (GUARDIANS + tree.own(BATTALION, AMOUNT) + 2. * twice).round() as u32
}

/// The ring turned for the `cast`-th use: the first guardian strikes, the others stand by.
fn ring(spawns: &[Spawn], cast: u64, count: u32, scale: f32, range: f32) -> Vec<Spawn> {
    let turn = 360. * cast as f32 / CASTS as f32;
    let dummy = [RING, 0.];
    let (stand, charge) = stand(on_ring(turn), dummy, scale, range);
    let late = (charge / CHARGE_SPEED).ceil() as u32;
    let others = |count: u32| (1..count).map(move |i| turn + 360. * i as f32 / count as f32);
    let made = |spawn: &Spawn| match spawn.object.as_str() {
        GUARDIAN => Some(Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: stand,
            }],
            scale: Some([scale; 2]),
            ..spawn.clone()
        }),
        IDLE => (count > 1).then(|| Spawn {
            layout: (others(count).map(|angle| Placement {
                frame: 0,
                offset: on_ring(angle),
            }))
            .collect(),
            ..spawn.clone()
        }),
        STRIKE => Some(Spawn {
            layout: (spawn.layout.iter())
                .map(|place| Placement {
                    frame: place.frame + late,
                    offset: [stand[0], stand[1] - STRIKE_RISE],
                })
                .collect(),
            heading: Some(direction(stand, dummy)),
            scale: Some([range / REACH_PER_SCALE + REACH_PAD, scale]),
            ..spawn.clone()
        }),
        _ => Some(spawn.clone()),
    };
    spawns.iter().filter_map(made).collect()
}

fn on_ring(angle: f32) -> [f32; 2] {
    let (sin, cos) = angle.to_radians().sin_cos();
    [RING * cos, -RING * sin]
}

/// Where a guardian at `at` strikes from and how far it charged to get there.
fn stand(at: [f32; 2], dummy: [f32; 2], scale: f32, range: f32) -> ([f32; 2], f32) {
    let gap = box_gap(at, dummy, scale);
    if gap < range {
        return (at, 0.);
    }
    let charge = gap - range / 2.;
    let (dx, dy) = (dummy[0] - at[0], dummy[1] - at[1]);
    let length = dx.hypot(dy);
    (
        [at[0] + dx / length * charge, at[1] + dy / length * charge],
        charge,
    )
}

/// distance_to_object between the guardian's box and the dummy's.
fn box_gap(at: [f32; 2], dummy: [f32; 2], scale: f32) -> f32 {
    let [left, top, right, bottom] = BOX.map(|side| side * scale);
    let half = DUMMY_RADIUS as f32;
    let dx = (dummy[0] - half - (at[0] + right)).max(at[0] + left - (dummy[0] + half));
    let dy = (dummy[1] - half - (at[1] + bottom)).max(at[1] + top - (dummy[1] + half));
    dx.max(0.).hypot(dy.max(0.))
}

/// point_direction in the game's degrees, y up.
fn direction(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

/// Desert's Army's wall, `count` guardians `scale` big marching through the dummy, aimed
/// 360° / CASTS × cast round from +x.
fn wall(tree: &Tree, count: u32, scale: f32) -> Vec<Spawn> {
    let aim = 360. * tree.cast as f32 / CASTS as f32;
    let eighth = EIGHTHS[(aim / 45.).round() as usize % EIGHTHS.len()];
    let bigger = scale * (1. + tree.own(SPEARS, "skill_range") * PERCENT);
    let lasting = 1. + tree.own(KINGDOM, "skill_duration") * PERCENT;
    let quicker = 1. - tree.own(TROOPS, "summon_attack_speed") * PERCENT;
    let across = |i: u32| ARMY_GAP * (i as f32 - (count as f32 - 1.) / 2.);
    vec![Spawn {
        object: format!("{ARMY}:{eighth}"),
        layout: (0..count)
            .map(|i| Placement {
                frame: 0,
                offset: [ARMY_AHEAD, across(i)],
            })
            .collect(),
        faces: Some(-aim),
        speed: ARMY_SPEED,
        scale: Some([bigger; 2]),
        life: Some((ARMY_LIFE * lasting).round() as u32),
        tick: ARMY_TICK * quicker,
        ..Spawn::default()
    }]
}

#[cfg(test)]
#[path = "circle_of_guardians_parity_tests.rs"]
mod parity;
