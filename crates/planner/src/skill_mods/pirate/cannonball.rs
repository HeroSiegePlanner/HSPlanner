//! Pirate's Cannonball: TalentsPirate case 59 (Sep 16 exe, L0x144-L0x1c0) fires 1 + Blast the
//! Horizon's 3r Pirate_Cannonball_obj 12° apart when there are more (L0x190, L0x19d), 10 px in
//! front at 10 px a frame × (1 + Artillery Farshot's 12r %) (L0x148, L0x18c), 1 + Mayday's 0.15r +
//! Mega Shot's (35 + 15r) % + Rolling Balls' 0.45r big. projType 1 stops a ball on the enemy;
//! the chain [138] skips that enemy and leaves a Pirate_Bomb_Rain_obj on it, and with Mega Shot
//! ProjectileCollision00Skills also sends [1051] = 1 + 3r balls out of the hit, 360/n apart. Its
//! Destroy_0 throws [1048] = 3 + Shrapnel Count's 2r Player_Projectile_Shred_obj at [1050] = 3 ×
//! (1 + Empowered Blasting Powder's 15r %) px a frame (L0x149, L0x18b), each exploding where it
//! lands with [1049] = 1 + Slowmode's 0.1r of the hit. Blasting Balls takes the shards; Bomb
//! Trail ([384], PC04 case 384) and Rolling Balls pierce with no chain, Bomb Trail dropping a bomb
//! on each enemy it passes.
//! Mega balls hit once and make nothing; Rolling Balls keeps the ball's object.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_sim::{Placement, Spawn};

const SHRAPNEL: &str = "shrapnel_count";
const SLOWMODE: &str = "slowmode";
const FARSHOT: &str = "artillery_farshot";
const EMPOWERED: &str = "empowered_blasting_powder";
const SIZES: [&str; 3] = ["mayday", MEGA, ROLLING];
const BLASTING: &str = "blasting_balls";
const BOMB_TRAIL: &str = "bomb_trail";
const HORIZON: &str = "blast_the_horizon";
const MEGA: &str = "mega_shot";
const ROLLING: &str = "rolling_balls";
const SHRED: &str = "Player_Projectile_Shred_obj";
const BALL: &str = "Pirate_Cannonball_obj";
const PERCENT: f32 = 0.01;
/// L0x190: balls of a bigger volley fan 12° apart.
const FAN: f32 = 12.;
const RING: f32 = 360.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [ball] = spawns else {
        return spawns.to_vec();
    };
    let ball = loaded(ball, tree);
    let n = 1 + tree.own(HORIZON, "projectile_count").round().max(0.) as u32;
    if n == 1 {
        return vec![ball];
    }
    let placed = |k: u32| {
        let heading = FAN * (k as f32 + 0.5 - n as f32 / 2.);
        Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: lengthdir(ball.offset, heading),
            }],
            heading: Some(heading),
            ..ball.clone()
        }
    };
    (0..n).map(placed).collect()
}

/// The ball with its speed, size, shards and what its hit leaves.
fn loaded(ball: &Spawn, tree: &Tree) -> Spawn {
    let pierces = tree.learned(BOMB_TRAIL) || tree.learned(ROLLING);
    let bigger = SIZES
        .map(|node| tree.own(node, "projectile_size"))
        .iter()
        .sum::<f32>();
    let shards = shards(ball, tree);
    let mut procs = ball.procs.clone();
    if tree.learned(ROLLING) && !tree.learned(BOMB_TRAIL) {
        procs.clear();
    }
    if !pierces {
        procs.extend(mega_balls(ball, tree));
    }
    Spawn {
        speed: ball.speed * (1. + tree.own(FARSHOT, "skill_range") * PERCENT),
        scale: (bigger > 0.).then_some([1. + bigger * PERCENT; 2]),
        hops: if pierces { None } else { ball.hops.clone() },
        on_end: shards,
        procs,
        ..ball.clone()
    }
}

/// Its Destroy_0's shards, spread evenly round its direction.
fn shards(ball: &Spawn, tree: &Tree) -> Vec<Spawn> {
    let Some(shard) = ball.on_end.iter().find(|end| end.object == SHRED) else {
        return Vec::new();
    };
    if tree.learned(BLASTING) {
        return Vec::new();
    }
    let n = 3 + tree.own(SHRAPNEL, "projectile_count").round().max(0.) as u32;
    let share = 1. + tree.own(SLOWMODE, "fire_skill_damage") * PERCENT;
    let speed = shard.speed * (1. + tree.own(EMPOWERED, "projectile_speed_pct") * PERCENT);
    let blast = |end: &Spawn| Spawn {
        share: (share != 1.).then_some(share),
        ..end.clone()
    };
    let thrown = |i: u32| Spawn {
        heading: Some(RING * i as f32 / n as f32),
        speed,
        on_end: shard.on_end.iter().map(blast).collect(),
        ..shard.clone()
    };
    (0..n).map(thrown).collect()
}

/// Mega Shot's balls out of the hit, each a plain ball that stops on the enemy.
fn mega_balls(ball: &Spawn, tree: &Tree) -> Vec<Proc> {
    if !tree.learned(MEGA) {
        return Vec::new();
    }
    let n = tree.own(MEGA, "projectile_count").round().max(0.) as u32;
    let mega = |i: u32| Proc {
        chance: 1.,
        once: true,
        pull: None,
        spawn: Spawn {
            object: BALL.into(),
            at_enemy: true,
            offset: 0.,
            heading: Some(RING * i as f32 / n as f32),
            procs: Vec::new(),
            on_end: Vec::new(),
            ..ball.clone()
        },
    };
    (0..n).map(mega).collect()
}

#[cfg(test)]
#[path = "cannonball_parity_tests.rs"]
mod parity;
