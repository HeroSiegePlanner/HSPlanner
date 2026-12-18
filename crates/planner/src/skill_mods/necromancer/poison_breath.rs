//! Necromancer's Poison Breath: TalentsNecromancer case 113 (Sep 16 exe, L0x120-L0x18a) makes
//! n = 1 + Plague Breath's r Necromancer_Poison_Breath_obj 14° apart round the aim (L0x150,
//! L0x15a-L0x16e); Step_0 holds each 16 px out along its direction and 6 px lower and widens it
//! 0.14 × (sizeMult + rangeMult) a Step, sizeMult 1 + Aerial Fumes' 15r % and rangeMult Necrotic
//! Tongue's 25r % (L0x132, L0x14b, L0x157). Acid Spit makes n + 5r Necromancer_Poison_Breath_Acid_obj
//! instead, at the aim − 20 + irandom(40) (L0x13c, L0x16b), 7 px a frame: one whose centre meets
//! the enemy stops on it and its Destroy leaves a Necromancer_Poison_Nova_Cloud_obj where it is.
//! ProjectileCollision07Necromancer rolls Necrotic Ward's 5r % on every hit for a totem 48 px from
//! the enemy (L0x48-L0x55) that breathes a plain breath at the nearest enemy every 25 frames.
//! Contamination's breath aims at the second nearest enemy, which a lone dummy lacks, and
//! Bio Hazard's growth after a hit changes no hit; neither is drawn. A cast's wards share one angle.
use crate::skill_effects::{Dice, Proc};
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_motion::Trail;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const PLAGUE: &str = "plague_breath";
const ACID_SPIT: &str = "acid_spit";
const AERIAL: &str = "aerial_fumes";
const TONGUE: &str = "necrotic_tongue";
const NECROTIC_WARD: &str = "necrotic_ward";
const PERCENT: f32 = 0.01;
/// Casts replayed, so the acids' and wards' random angles show.
pub(super) const CASTS: u64 = 8;
const BREATH: &str = "Necromancer_Poison_Breath_obj";
const FAN: f32 = 14.;
const IN_FRONT: f32 = 16.;
const LOWER: f32 = 6.;
const WIDEN: f32 = 0.14;
const HEIGHTEN: f32 = 0.05;
const ACID: &str = "Necromancer_Poison_Breath_Acid_obj";
const ACID_OUT: f32 = 10.;
const ACID_FROM: f32 = -20.;
const ACID_SPREAD: f32 = 40.;
const ACID_SPEED: f32 = 7.;
/// destroyTimer 1.5 s.
const ACID_LIFE: u32 = 90;
/// alarm[10] 3 once it stops on the enemy.
const ACID_STOPS: u32 = 3;
/// Its Create holds it 0.1 big and Step_0 closes 0.075 of the gap to maxScale 0.7 a frame; it
/// hits once within deadlyFrames 15 and dissolves 0.025 a frame.
const CLOUD: &str = "Necromancer_Poison_Nova_Cloud_obj";
const CLOUD_START: f32 = 0.1;
const CLOUD_LERP: f32 = 0.075;
const CLOUD_MAX: f32 = 0.7;
const CLOUD_DEADLY: u32 = 15;
const CLOUD_LIFE: u32 = 40;
/// destroyTimer 3 s; the totem's Step first shoots 16 moves in, then every 25.
const WARD: &str = "Necromancer_Necrotic_Ward_obj";
const WARD_OUT: f32 = 48.;
const WARD_LIFE: u32 = 180;
const WARD_FIRST: u32 = 16;
const WARD_EVERY: u32 = 25;
const TURN: f32 = 360.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let ward = TURN * dice.unit();
    let acids = if tree.learned(ACID_SPIT) {
        count(tree) + tree.own(ACID_SPIT, "of_total_damage").round().max(0.) as u32
    } else {
        0
    };
    let aims: Vec<f32> = (0..acids)
        .map(|_| ACID_FROM + (dice.unit() * (ACID_SPREAD + 1.)).floor())
        .collect();
    rolled(spawns, tree, &aims, ward)
}

/// Breaths, one per Plague Breath rank and one more.
fn count(tree: &Tree) -> u32 {
    1 + tree.own(PLAGUE, "projectile_count").round().max(0.) as u32
}

/// A use whose acids fly `aims` degrees off the aim, if Acid Spit is learned, and whose wards
/// stand `ward` degrees round the enemy.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, aims: &[f32], ward: f32) -> Vec<Spawn> {
    let [breath] = spawns else {
        return spawns.to_vec();
    };
    let procs: Vec<Proc> = (tree.proc(NECROTIC_WARD, ""))
        .map(|(chance, _)| Proc {
            chance,
            spawn: totem(breath, tree, ward),
            pull: None,
            once: false,
        })
        .into_iter()
        .collect();
    if tree.learned(ACID_SPIT) {
        let acid = |&aim: &f32| Spawn {
            procs: procs.clone(),
            ..acid(tree, aim)
        };
        return aims.iter().map(acid).collect();
    }
    let n = count(tree);
    let size = 1. + tree.own(AERIAL, "projectile_size") * PERCENT;
    let range = tree.own(TONGUE, "skill_range") * PERCENT;
    let grow = Grow {
        step: WIDEN * (size + range),
        y_step: Some(HEIGHTEN * size),
        ..Grow::default()
    };
    let breath = |i: u32| {
        let turn = FAN * (i as f32 - (n - 1) as f32 / 2.);
        Spawn {
            layout: vec![placed(IN_FRONT, turn)],
            heading: Some(turn),
            scale: breath
                .scale
                .map(|scale| scale.map(|side| side * bigger(tree))),
            grow: Some(grow),
            procs: procs.clone(),
            ..breath.clone()
        }
    };
    (0..n).map(breath).collect()
}

/// The build's size bonus as a factor.
fn bigger(tree: &Tree) -> f32 {
    1. + tree.mods.size_bonus
}

/// Made `out` px along `turn` from the player and 6 px lower.
fn placed(out: f32, turn: f32) -> Placement {
    let (sin, cos) = turn.to_radians().sin_cos();
    Placement {
        frame: 0,
        offset: [out * cos, LOWER - out * sin],
    }
}

/// An acid `aim` degrees off the aim, image scale sizeMult, and the cloud its Destroy leaves.
fn acid(tree: &Tree, aim: f32) -> Spawn {
    let size = 1. + tree.own(AERIAL, "projectile_size") * PERCENT;
    Spawn {
        object: ACID.into(),
        layout: vec![placed(ACID_OUT, aim)],
        heading: Some(aim),
        speed: ACID_SPEED,
        scale: Some([size + tree.mods.size_bonus; 2]),
        life: Some(ACID_LIFE),
        hops: Some(Box::new(Hops {
            recoil: Some(ACID_STOPS),
            ..Hops::default()
        })),
        on_end: vec![cloud(CLOUD_MAX + tree.mods.size_bonus)],
        ..Spawn::default()
    }
}

/// A Necromancer_Poison_Nova_Cloud_obj, as an acid's Destroy or Poison Nova's Poison Cloud
/// leaves it, growing toward `max`.
pub(super) fn cloud(max: f32) -> Spawn {
    Spawn {
        object: CLOUD.into(),
        scale: Some([CLOUD_START; 2]),
        grow: Some(Grow {
            lerp: CLOUD_LERP,
            max: Some(max),
            ..Grow::default()
        }),
        deadly: Some(CLOUD_DEADLY),
        life: Some(CLOUD_LIFE),
        ..Spawn::default()
    }
}

/// Necrotic Ward's totem `ward` degrees round the enemy: its Alarm_1 breathes a breath of its own
/// size and none of the cast's nodes but the damage at the nearest enemy.
fn totem(breath: &Spawn, tree: &Tree, ward: f32) -> Spawn {
    let shot = Spawn {
        object: BREATH.into(),
        aim: true,
        scale: breath
            .scale
            .map(|scale| scale.map(|side| side * bigger(tree))),
        grow: Some(Grow {
            step: WIDEN,
            y_step: Some(HEIGHTEN),
            ..Grow::default()
        }),
        life: breath.life,
        fade: breath.fade,
        tick: breath.tick,
        ..Spawn::default()
    };
    Spawn {
        object: WARD.into(),
        at_enemy: true,
        offset: WARD_OUT,
        heading: Some(ward),
        ability: true,
        life: Some(WARD_LIFE),
        trail: Some(Box::new(Trail {
            every: WARD_EVERY,
            first: WARD_FIRST,
            gap: 0.,
            spawn: shot,
            next: None,
        })),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "poison_breath_parity_tests.rs"]
mod parity;
