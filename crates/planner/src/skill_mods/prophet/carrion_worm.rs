//! Prophet's Carrion Worm (Sep 16 exe): the permanent Prophet_Worm_obj burrows to the nearest
//! enemy and stops once position_meeting holds; 19 frames into its 38-frame
//! Prophet_Worm_Attack_spr it bursts into an Explosion_Item_obj there (Step_0 L0x57-L0x66,
//! L0xa3-L0xc4). Its 45-frame maxCooldown then runs out underground while it makes for the point
//! 128 px from the player at playerDir, rolling a new playerDir = irandom(360) within 10 px of it
//! (L0x78-L0x81, L0x74), before it burrows back; every 30 frames underground it surfaces for its
//! 45-frame animation, standing (animationTimer, L0x86-L0x9e). A use is one such cycle, attack to
//! attack: the preview plays the cycles of one run in turn, the rolls stood in for by steps of
//! 137° from 90°.
//! Pulsating Touch's 5r % roll bursts again 15 frames on (L0xc6, Alarm_2). Every hit of the
//! worm's objects rolls Linked Nervous Systems' 4r % Prophet_Worm_Linked_obj on the enemy
//! (ProjectileCollision24Prophet L0xe3-L0xf4), a chain that hits a lone dummy once. Parasitic
//! Aura makes a 16-frame Prophet_Worm_Parasitic_Aura_obj on the worm every
//! ceil(45 × (1 − 0.225r)) frames that follows it and hits for 75r % (L0x39-L0x50); Conjured
//! Branches' 3 + r Prophet_Worm_Branch_obj circle the worm 48 + 8n px out at 4° a frame, spinning
//! 12°, at (1 + 35r) %, forgetting whom they hit each turn (Alarm_3, Branch Step_0).
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{lengthdir, toward};
use crate::skill_orbit::Orbit;
use crate::skill_sim::{DUMMY_RADIUS, Placement, Spawn};

pub(super) const CASTS: u64 = 8;

const SKILL: &str = "carrion_worm";
const LINKED: &str = "linked_nervous_systems";
const PULSATING: &str = "pulsating_touch";
const AURA: &str = "parasitic_aura";
const BRANCHES: &str = "conjured_branches";
const LINKED_HIT: &str = "Prophet_Worm_Linked_obj:Hit";
const AURA_OBJECT: &str = "Prophet_Worm_Parasitic_Aura_obj";
const BRANCH: &str = "Prophet_Worm_Branch_obj:Orbit";
const PERCENT: f32 = 0.01;
const SPEED: f32 = 6.5;
const COOLDOWN: u32 = 45;
const HOME: f32 = 128.;
const NEAR: f32 = 10.;
const FIRST_DIR: f32 = 90.;
const DIR_STEP: f32 = 137.;
const FULL_TURN: f32 = 360.;
/// Frames its attack and its surfacing show it after the Step that starts them.
const ATTACKING: u32 = 37;
const SURFACED: u32 = 44;
/// Steps underground before it surfaces: 1.5 s after its Create, then 0.5 s.
const FIRST_UNDERGROUND: u32 = 90;
const UNDERGROUND: u32 = 30;
/// Cycles of the run before the first one played.
const WARMUP: usize = 2;
const ECHO_DELAY: u32 = 15;
const LINKED_LIFE: u32 = 13;
const AURA_EVERY: f32 = 45.;
const AURA_LIFE: usize = 16;
const RING: f32 = 48.;
const RING_STEP: f32 = 8.;
const BRANCH_TURN: f32 = 4.;
const BRANCH_SPIN: f32 = 12.;
const BRANCH_SIZE: f32 = 0.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let ([worm, explosion], Some(fx)) = (spawns, crate::skill_sim::skill(SKILL)) else {
        return spawns.to_vec();
    };
    let Some(stand) = worm.layout.first() else {
        return spawns.to_vec();
    };
    let dummy = [fx.dummy, 0.];
    let (route, attacks) = run(dummy, WARMUP + CASTS as usize + 1);
    let cycle = WARMUP + (tree.cast % CASTS) as usize;
    let (start, end) = (attacks[cycle], attacks[cycle + 1]);
    let first = start - (stand.frame as usize).min(start);
    let played = &route[first..];
    let shift = [route[start][0] - dummy[0], route[start][1] - dummy[1]];
    let linked = linked(tree);
    let worm = shifted(worm, shift, Vec::new());
    let explosion = shifted(explosion, shift, linked.clone());
    let echo = echo(tree, &explosion);
    let auras = auras(tree, played, (first, start, end), &linked);
    let branches = branches(tree, &played[..end - first], first, &linked);
    let made = [worm, explosion].into_iter().chain(echo);
    made.chain(auras).chain(branches).collect()
}

/// The worm's run from its making on `dummy`: where it stands at each Step, and the Steps its
/// attacks start in, until `attacks` have started.
fn run(dummy: [f32; 2], attacks: usize) -> (Vec<[f32; 2]>, Vec<usize>) {
    let (mut at, mut dir) = (dummy, FIRST_DIR);
    let (mut cooldown, mut underground, mut shown) = (0, FIRST_UNDERGROUND, 0);
    let (mut route, mut started) = (Vec::new(), Vec::new());
    while started.len() < attacks {
        route.push(at);
        if shown > 0 {
            shown -= 1;
            continue;
        }
        let home = lengthdir(HOME, dir);
        let goal = if cooldown > 0 {
            cooldown -= 1;
            let far = gap(at, home) > NEAR;
            if !far {
                dir = (dir + DIR_STEP) % FULL_TURN;
            }
            far.then_some(home)
        } else if gap(at, dummy) <= DUMMY_RADIUS as f32 {
            started.push(route.len() - 1);
            (cooldown, shown) = (COOLDOWN, ATTACKING);
            continue;
        } else {
            Some(dummy)
        };
        underground -= 1;
        if underground == 0 {
            (underground, shown) = (UNDERGROUND, SURFACED);
            continue;
        }
        if let Some(goal) = goal {
            let [dx, dy] = lengthdir(SPEED, toward(at, goal));
            at = [at[0] + dx, at[1] + dy];
        }
    }
    (route, started)
}

fn gap(a: [f32; 2], b: [f32; 2]) -> f32 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// `spawn` moved `shift` px, rolling `procs` on its hits.
fn shifted(spawn: &Spawn, shift: [f32; 2], procs: Vec<Proc>) -> Spawn {
    let layout = spawn.layout.iter().map(|place| Placement {
        frame: place.frame,
        offset: [place.offset[0] + shift[0], place.offset[1] + shift[1]],
    });
    Spawn {
        layout: layout.collect(),
        procs,
        ..spawn.clone()
    }
}

/// Linked Nervous Systems' roll on each hit: the chain on the enemy.
fn linked(tree: &Tree) -> Vec<Proc> {
    let chain = |(chance, _)| Proc {
        chance,
        spawn: Spawn {
            object: LINKED_HIT.into(),
            at_enemy: true,
            life: Some(LINKED_LIFE),
            ..Spawn::default()
        },
        pull: None,
        once: false,
    };
    tree.proc(LINKED, "").map(chain).into_iter().collect()
}

/// Pulsating Touch's roll: the explosion again, 15 frames on.
fn echo(tree: &Tree, explosion: &Spawn) -> Option<Spawn> {
    let (chance, damage) = tree.proc(PULSATING, "of_total_damage")?;
    let layout = explosion.layout.iter().map(|place| Placement {
        frame: place.frame + ECHO_DELAY,
        offset: place.offset,
    });
    Some(Spawn {
        chance: Some(chance),
        layout: layout.collect(),
        share: Some(damage * PERCENT),
        ..explosion.clone()
    })
}

/// Parasitic Aura's impulses born in the cycle, from `start` to `end` of the run's Steps, each on
/// the worm for its life; the play's frames are the run's Steps from `first`.
fn auras(
    tree: &Tree,
    played: &[[f32; 2]],
    (first, start, end): (usize, usize, usize),
    linked: &[Proc],
) -> Vec<Spawn> {
    let share = tree.own(AURA, "splash_of_total_damage") * PERCENT;
    if share <= 0. {
        return Vec::new();
    }
    let haste = tree.own(AURA, "faster_cast_rate") * PERCENT;
    let every = (AURA_EVERY * (1. - haste)).ceil().max(1.) as usize;
    let born = (start..end).filter(|step| step % every == 0);
    let impulse = |frame: usize| Spawn {
        object: AURA_OBJECT.into(),
        frame: frame as u32,
        orbit: Some(Orbit::CIRCLE),
        route: played[frame..]
            .iter()
            .take(AURA_LIFE + 1)
            .copied()
            .collect(),
        life: Some(AURA_LIFE as u32),
        share: Some(share),
        procs: linked.to_vec(),
        ..Spawn::default()
    };
    born.map(|step| impulse(step - first)).collect()
}

/// Conjured Branches circling the worm along `played`, turned as far as the run's Steps up to
/// `first` have turned them.
fn branches(tree: &Tree, played: &[[f32; 2]], first: usize, linked: &[Proc]) -> Option<Spawn> {
    let count = tree.own(BRANCHES, "projectile_count").round() as u32;
    if count == 0 {
        return None;
    }
    let damage = tree.own(BRANCHES, "poison_skill_damage") * PERCENT;
    let steps = first as f32;
    Some(Spawn {
        object: BRANCH.into(),
        orbit: Some(Orbit {
            radius: RING + RING_STEP * count as f32,
            speed: BRANCH_TURN,
            count,
            at: (BRANCH_TURN * steps) % FULL_TURN,
            clears: true,
            late: true,
            face: (BRANCH_SPIN * steps) % FULL_TURN,
            spin: BRANCH_SPIN,
            ..Orbit::CIRCLE
        }),
        route: played.to_vec(),
        scale: Some([BRANCH_SIZE, BRANCH_SIZE]),
        life: Some(played.len() as u32),
        share: Some(1. + damage),
        procs: linked.to_vec(),
        ..Spawn::default()
    })
}

#[cfg(test)]
#[path = "carrion_worm_parity_tests.rs"]
mod parity;
