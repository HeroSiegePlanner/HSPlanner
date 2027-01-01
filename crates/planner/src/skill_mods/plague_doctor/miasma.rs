//! Plague Doctor's Miasma: TalentsPlagueDoctor case 276 (Sep 16 exe) arms the weapon swing, whose
//! first hit (ProjectileCollision00Skills L0x905-L0x919) leaves a Plague_Doctor_Miasma_obj on the
//! enemy, drifting 1.3 px a frame along the swing, growing 0.05 a frame from 0.1 to 1 + Hasty
//! Vapors' 15r % + Tenacious Stench's 25r % and re-hitting every 31 frames × (1 - Dense Haze's
//! 10r %). Tenacious Stench keeps it on the enemy, Shoulder Fling leaves it where it was made.
//! Epidemic Dissemination (L0x111-L0x127) adds 2r such clouds that leave the player in a 12° fan.
//! Hemoglobin Nova and Meteoric Haze (ProjectileCollision16PlagueDoctor cases 745 and 746) roll on
//! the hits of the swing and of these clouds, the dummy taken as poisoned and burning as the
//! engine's rows take it. What a roll makes carries every effect of its maker but its own node
//! (InheritModifiers), so each node rolls at most once along a chain.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::{Fall, Placement, Spawn};

const HASTY: &str = "hasty_vapors";
const STENCH: &str = "tenacious_stench";
const FLING: &str = "shoulder_fling";
const HAZE: &str = "dense_haze";
const NOVA: &str = "hemoglobin_nova";
const METEORIC: &str = "meteoric_haze";
const EPIDEMIC: &str = "epidemic_dissemination";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// Plague_Doctor_Miasma_obj Create_0's deltaSpeed, which Hemoglobin Nova's clouds keep.
const NOVA_SPEED: f32 = 1.5;
const CARRIER: &str = "Draw_Player_Buff_obj";
const FAN_STEP: f32 = 12.;
const FAN_OFFSET: f32 = 12.;
/// Meteor Create_0 (0x14907a350): yy 320, gravityPower 0.25.
const METEOR: &str = "Plague_Doctor_Miasma_Meteor_obj";
const METEOR_HEIGHT: f32 = 320.;
const METEOR_GRAVITY: f32 = 0.25;
/// Meteor Destroy_0 rings them 8 px out; their Create_0 (0x149074a30) sends them 10 px a frame.
const FIREBALL: &str = "Plague_Doctor_Miasma_Meteor_Fireball_obj";
const FIREBALL_OFFSET: f32 = 8.;
const FIREBALL_SPEED: f32 = 10.;
const FIREBALL_LIFE: u32 = 60;
/// The meteor's explosion takes the atlas's 2.5 × 0.75 scale, a fire ball's its own 1.
const BLAST: &str = "Explosion_Item_obj";
const BALL_BLAST_SCALE: f32 = 1.;
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 24;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [strike] = spawns else {
        return spawns.to_vec();
    };
    let Some(base) = strike.procs.first().map(|proc| &proc.spawn) else {
        return spawns.to_vec();
    };
    let rolls = rolls(tree, base);
    let cloud = Spawn {
        procs: rolls.clone(),
        ..shaped(base, tree)
    };
    let stays = tree.learned(STENCH) || tree.learned(FLING);
    let left = Spawn {
        speed: if stays { 0. } else { cloud.speed },
        ..cloud.clone()
    };
    let made = (strike.procs.iter()).map(|proc| Proc {
        spawn: left.clone(),
        ..proc.clone()
    });
    let strike = Spawn {
        procs: made.chain(rolls).collect(),
        ..strike.clone()
    };
    let fan = epidemic(tree, &cloud, strike.frame);
    std::iter::once(strike).chain(fan).collect()
}

/// The use's clouds as the nodes shape them: bigger and ticking faster.
fn shaped(cloud: &Spawn, tree: &Tree) -> Spawn {
    let bigger: f32 = [HASTY, STENCH]
        .iter()
        .map(|node| tree.own(node, "projectile_size"))
        .sum();
    let faster_ticks = 1. - tree.own(HAZE, "faster_cast_rate") * PERCENT;
    Spawn {
        tick: (cloud.tick * faster_ticks).ceil(),
        grow: cloud.grow.map(|grow| Grow {
            max: grow.max.map(|max| max * (1. + bigger * PERCENT)),
            ..grow
        }),
        ..cloud.clone()
    }
}

/// Epidemic Dissemination's 2r clouds, made with the swing 12 px out from the player and 12°
/// apart round the aim, drifting along their own line unless Shoulder Fling holds them; Tenacious
/// Stench's effect is not among theirs.
fn epidemic(tree: &Tree, cloud: &Spawn, frame: u32) -> Vec<Spawn> {
    let n = tree.own(EPIDEMIC, "projectile_count").round() as u32;
    let fanned = |i: u32| {
        let heading = FAN_STEP * (i as f32 - (n as f32 - 1.) / 2.);
        let (sin, cos) = heading.to_radians().sin_cos();
        Spawn {
            layout: vec![Placement {
                frame,
                offset: [FAN_OFFSET * cos, -FAN_OFFSET * sin],
            }],
            heading: Some(heading),
            at_enemy: false,
            speed: if tree.learned(FLING) { 0. } else { cloud.speed },
            ..cloud.clone()
        }
    };
    (0..n).map(fanned).collect()
}

/// Hemoglobin Nova's and Meteoric Haze's rolls on a hit of the swing or of the use's clouds.
fn rolls(tree: &Tree, cloud: &Spawn) -> Vec<Proc> {
    let share = tree
        .proc(METEORIC, "of_total_damage")
        .map_or(0., |(_, share)| share * PERCENT);
    let blasted = nova(tree, cloud, share, Vec::new());
    let haze = meteor(tree, share, blasted.into_iter().collect());
    let after_nova = meteor(tree, share, Vec::new());
    let nova = nova(tree, cloud, 1., after_nova.into_iter().collect());
    nova.into_iter().chain(haze).collect()
}

/// Hemoglobin Nova's roll: r clouds on the enemy 360/r° apart with Create_0's speed, size and
/// tick, each dealing its maker's `share` and carrying `procs`.
fn nova(tree: &Tree, cloud: &Spawn, share: f32, procs: Vec<Proc>) -> Option<Proc> {
    let (chance, count) = tree.proc(NOVA, "projectile_count")?;
    let n = count.round() as u32;
    let around = |i: u32| Spawn {
        heading: Some(FULL_TURN * i as f32 / n as f32),
        speed: NOVA_SPEED,
        share: Some(share),
        fixed: true,
        procs: procs.clone(),
        ..cloud.clone()
    };
    let carrier = Spawn {
        object: CARRIER.into(),
        at_enemy: true,
        ability: true,
        scale: Some([0.; 2]),
        life: Some(0),
        on_end: (0..n).map(around).collect(),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn: carrier,
        pull: None,
        once: false,
    })
}

/// Meteoric Haze's roll: a meteor falling on the enemy, then its explosion and r fire balls, whose
/// explosions where they touch an enemy deal `share` of the hit each and carry `procs`.
fn meteor(tree: &Tree, share: f32, procs: Vec<Proc>) -> Option<Proc> {
    let (chance, count) = tree.proc(METEORIC, "projectile_count")?;
    let n = count.round() as u32;
    let blast = |scale: Option<[f32; 2]>| Spawn {
        object: BLAST.into(),
        at_enemy: true,
        scale,
        active_from: Some(BLAST_ACTIVE),
        life: Some(BLAST_LIFE),
        share: Some(share),
        fixed: true,
        procs: procs.clone(),
        ..Spawn::default()
    };
    let ball = |i: u32| Spawn {
        object: FIREBALL.into(),
        heading: Some(FULL_TURN * i as f32 / n as f32),
        offset: FIREBALL_OFFSET,
        speed: FIREBALL_SPEED,
        life: Some(FIREBALL_LIFE),
        ability: true,
        ends_on_contact: true,
        on_end: vec![blast(Some([BALL_BLAST_SCALE; 2]))],
        ..Spawn::default()
    };
    let meteor = Spawn {
        object: METEOR.into(),
        at_enemy: true,
        ability: true,
        fall: Some(Fall {
            height: METEOR_HEIGHT,
            gravity: METEOR_GRAVITY,
            ..Fall::default()
        }),
        on_end: std::iter::once(blast(None))
            .chain((0..n).map(ball))
            .collect(),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn: meteor,
        pull: None,
        once: false,
    })
}

#[cfg(test)]
#[path = "miasma_parity_tests.rs"]
mod parity;
