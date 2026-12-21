//! Prophet's Summon Ent Colossus: the Prophet_Ent_Colossus_obj, twice as big, attacks within 62 px
//! every 1.1 s, a Hitbox_Summon_obj 8 px toward its target once its attack reaches attack_frame.
//! Each attack runs SummonAttackScript (Sep 16 exe), whose rolls make more along the attack.
//! Loaded Branch's 4r % sends a Prophet_Ent_Colossus_Shockwave_obj from the colossus, 1.25 big
//! with numb 8, at (1 + 25r %): like Viking's Shockwave its segments each make one more
//! floor(48 x 1.25) = 60 px on until their numb runs out, C(8, k) of them k steps on. Unleash the
//! Roots' r % casts Thorned Roots (talent 417) from the colossus along the attack, at the
//! engine's ratio of a root's hit to the colossus'; the cast takes the player's Thorned Roots
//! nodes, which the colossus' preview does not read. Scorched Branchsmash's 12r % leaves a
//! Prophet_Ent_Colossus_Branchsmash_obj where the hitbox struck (ProjectileCollision24Prophet
//! L0x6e), its 128 px Exo_Solar_Burst_Mask_spr hitting once a play of its ten 30 fps frames, and
//! bursts 1 plays them twice, at 25r % of the attack's damage (L0x6b). Center of the Forest's r
//! branches circle the colossus 48 + 8r px out, 0.66 big, turning 4° and spinning 12° a frame and
//! forgetting whom they hit after each full turn of 90 frames; an attack's 67 frames hold 67/90
//! of a turn. Blood Hungry Roots' impulse, every ceil(75 (1 - 12.5r %)) frames, makes three
//! Prophet_Ent_Colossus_Blood_Roots_obj on the dummy (instance_nth_nearest clamps n to the
//! enemies there are), 0.5 big with numb 15 and pointing from the colossus through it, at 40r %
//! each; their cascades double 24 px a step, so one root stands for the C(15, k) that stack k
//! steps on, their shares summed, and an attack holds 67 / period impulses.
use crate::skill_centre::Drift;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{self, cascade, lengthdir, toward};
use crate::skill_orbit::Orbit;
use crate::skill_sim::{Placement, Spawn};

const SKILL: &str = "summon_ent_colossus";
const LOADED: &str = "loaded_branch";
const UNLEASH: &str = "unleash_the_roots";
const SCORCHED: &str = "scorched_branchsmash";
const CENTER: &str = "center_of_the_forest";
const BLOOD: &str = "blood_hungry_roots";
const ROOTS_SKILL: &str = "thorned_roots";
const SHOCKWAVE: &str = "Prophet_Ent_Colossus_Shockwave_obj";
const SMASH: &str = "Prophet_Ent_Colossus_Branchsmash_obj";
const BRANCH: &str = "Prophet_Ent_Colossus_Branch_obj";
const BLOOD_ROOT: &str = "Prophet_Ent_Colossus_Blood_Roots_obj";
const PERCENT: f32 = 0.01;
/// A cascade segment's step is floor(48 x its image scale).
const STEP: f32 = 48.;
/// A segment's sprite restarts at age 1 and its image_index passes 3 at age 8, at 30 fps as at 26.
const NEXT: u32 = 8;
const WAVE_SIZE: f32 = 1.25;
const WAVE_NUMB: u32 = 8;
const WAVE_LIFE: u32 = 21;
const SMASH_PLAY: u32 = 20;
const SMASH_PLAYS: u32 = 2;
const BRANCH_SIZE: f32 = 0.66;
const RING: f32 = 48.;
const RING_STEP: f32 = 8.;
const BRANCH_TURN: f32 = 4.;
const BRANCH_SPIN: f32 = 12.;
const FULL_TURN: f32 = 360.;
const ROOTS: f32 = 3.;
const ROOT_SIZE: f32 = 0.5;
const ROOT_NUMB: u32 = 15;
const ROOT_LIFE: u32 = 57;
const IMPULSE: f32 = 75.;
/// d5 of Thorned Roots over the colossus' hit at rank 20 (12L / 30L), as the engine's row takes it.
const ROOTS_RATIO: f32 = 0.4;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [colossus, attack] = spawns else {
        return spawns.to_vec();
    };
    let (Some(stand), Some(bite)) = (colossus.layout.first(), attack.layout.first()) else {
        return spawns.to_vec();
    };
    let along = attack.heading.unwrap_or(0.);
    let attack_frames = colossus.life.unwrap_or(1) as f32;
    let wave = tree
        .proc(LOADED, "poison_skill_damage")
        .map(|(chance, damage)| Spawn {
            object: SHOCKWAVE.into(),
            chance: Some(chance),
            target: true,
            layout: (cascade(bite.frame, 0, WAVE_NUMB, NEXT).into_iter())
                .map(|(frame, k)| Placement {
                    frame,
                    offset: on(stand.offset, stepped(WAVE_SIZE, k), along),
                })
                .collect(),
            heading: Some(along),
            scale: Some([WAVE_SIZE; 2]),
            life: Some(WAVE_LIFE),
            share: Some(1. + damage * PERCENT),
            ..Spawn::default()
        });
    let roots = tree
        .proc(UNLEASH, "")
        .and_then(|(chance, _)| unleashed(stand.offset, along, bite.frame, chance));
    let smash = tree
        .proc(SCORCHED, "poison_skill_damage")
        .map(|(chance, damage)| Spawn {
            object: SMASH.into(),
            chance: Some(chance),
            target: true,
            layout: vec![*bite],
            life: Some(SMASH_PLAY * SMASH_PLAYS),
            clears_at: Some(SMASH_PLAY),
            share: Some(damage * PERCENT),
            ..Spawn::default()
        });
    let ring = branches(tree, stand, attack_frames);
    let blood = blood_roots(tree, stand, attack_frames);
    let made = wave.into_iter().chain(roots).chain(smash).chain(ring);
    spawns.iter().cloned().chain(made).chain(blood).collect()
}

/// `offset` moved `length` px along `degrees`.
fn on(offset: [f32; 2], length: f32, degrees: f32) -> [f32; 2] {
    let step = lengthdir(length, degrees);
    [offset[0] + step[0], offset[1] + step[1]]
}

/// How far a cascade `size` big is `k` steps on.
fn stepped(size: f32, k: u32) -> f32 {
    (STEP * size).floor() * k as f32
}

/// Ways to choose `k` of `n`.
fn binomial(n: u32, k: u32) -> f32 {
    (0..k).fold(1., |ways, i| ways * (n - i) as f32 / (i + 1) as f32)
}

/// Thorned Roots' own path, cast from `stand` along `along` at `frame`.
fn unleashed(stand: [f32; 2], along: f32, frame: u32, chance: f32) -> Option<Spawn> {
    let base = crate::skill_sim::skill(ROOTS_SKILL)?.spawn.first()?;
    let layout = (base.layout.iter())
        .map(|root| Placement {
            frame: frame + root.frame,
            offset: on(stand, root.offset[0], along),
        })
        .collect();
    Some(Spawn {
        chance: Some(chance),
        target: true,
        layout,
        heading: Some(along),
        share: Some(ROOTS_RATIO),
        ..base.clone()
    })
}

/// Center of the Forest's branches for one full turn from a clear, its hits counted at an attack's
/// share of it.
fn branches(tree: &Tree, stand: &Placement, attack_frames: f32) -> Option<Spawn> {
    let count = tree.own(CENTER, "projectile_count").round() as u32;
    let turn = FULL_TURN / BRANCH_TURN;
    let cursor = pyro::cursor(SKILL);
    (count > 0).then(|| Spawn {
        object: BRANCH.into(),
        frame: stand.frame,
        scale: Some([BRANCH_SIZE; 2]),
        life: Some(turn as u32),
        share: Some(attack_frames / turn),
        orbit: Some(Orbit {
            radius: RING + RING_STEP * count as f32,
            speed: BRANCH_TURN,
            count,
            spin: BRANCH_SPIN,
            drift: Some(Drift {
                from: [cursor[0] + stand.offset[0], cursor[1] + stand.offset[1]],
                step: [0., 0.],
            }),
            ..Orbit::CIRCLE
        }),
        ..Spawn::default()
    })
}

/// Blood Hungry Roots' impulse on the dummy, one root for each step of the three cascades.
fn blood_roots(tree: &Tree, stand: &Placement, attack_frames: f32) -> Vec<Spawn> {
    let damage = tree.own(BLOOD, "poison_skill_damage") * PERCENT;
    if damage <= 0. {
        return Vec::new();
    }
    let cut = tree.own(BLOOD, "summon_attack_speed") * PERCENT;
    let period = (IMPULSE * (1. - cut)).ceil().max(1.);
    let cursor = pyro::cursor(SKILL);
    let dummy = [0., -cursor[1]];
    let home = [cursor[0] + stand.offset[0], cursor[1] + stand.offset[1]];
    let away = toward(home, [cursor[0], 0.]);
    let impulses = ROOTS * damage * attack_frames / period;
    (0..=ROOT_NUMB)
        .map(|k| Spawn {
            object: BLOOD_ROOT.into(),
            target: true,
            layout: vec![Placement {
                frame: stand.frame + NEXT * k,
                offset: on(dummy, stepped(ROOT_SIZE, k), away),
            }],
            heading: Some(away),
            scale: Some([ROOT_SIZE; 2]),
            life: Some(ROOT_LIFE),
            share: Some(impulses * binomial(ROOT_NUMB, k)),
            ..Spawn::default()
        })
        .collect()
}

#[cfg(test)]
#[path = "summon_ent_colossus_parity_tests.rs"]
mod parity;
