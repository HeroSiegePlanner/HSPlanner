//! Plague Doctor's Surgical Blood Letting: TalentsPlagueDoctor case 272 (Sep 16 exe) throws
//! Plague_Doctor_Surgical_Bloodletting_obj 10° apart from 8 px in front at 15 px a frame, falling
//! from yy 12; it stops on the enemy, and its hit makes a chain, which on a lone dummy hits once:
//! chainType -1 lists only other enemies.
//! The nodes' effects go off in ProjectileCollision16PlagueDoctor on the scalpel's hits: Sanguine
//! Eruption (741), Blood Thaumaturgist (742) and Fracturing Knifestack (743), taken to run in
//! that order (the collision list's). What a case makes inherits every effect of its maker but
//! its own and the chain (InheritModifiers' [case, 163]); 743 then spends the scalpel's own
//! [743], so an eruption of the first hit makes shards and a shard's hit can erupt, while the
//! chain, made later by alarm[10], makes none.
//! Surgeon's Vortex (L0x7a, L0x9a-L0x9f) turns the throw into blades circling the player.
use crate::skill_chain::Chain;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_orbit::{Orbit, Slowdown};
use crate::skill_sim::Spawn;

const SANGUINE: &str = "sanguine_eruption";
const VORTEX: &str = "surgeons_vortex";
const THAUMATURGIST: &str = "blood_thaumaturgist";
const KNIFESTACK: &str = "fracturing_knifestack";
const BOLTING: &str = "bolting_scalpels";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
const BACK_TURN: f32 = 180.;
/// Its sprite's 16 frames at 60 fps.
const ERUPTION: &str = "Plague_Doctor_Surgical_Sanguine_Eruption_obj";
const ERUPTION_LIFE: u32 = 16;
const CARRIER: &str = "Draw_Player_Buff_obj";
/// Case 743: 4r shards 6 px out round the enemy at 0.8 × the scalpel's scale.
const SHARD_OFFSET: f32 = 6.;
const SHARD_SCALE: f32 = 0.8;
const SHARD_SPEED: f32 = 7.;
const SHARD_LIFE: u32 = 60;
/// Case 742: on the enemy for 1.5 s, re-hitting every 0.5 s, then backing off at 4 px a frame
/// until 18 px from the player, (160 - 18) / 4 frames from the dummy.
const STUCK_LIFE: u32 = 90;
const STUCK_TICK: f32 = 30.;
const BACK_SPEED: f32 = 4.;
const BACK_LIFE: u32 = 36;
/// Case 272: blades 8 px out turning max(15 × speed − 0.05 × radius, 4)° a frame for 3 s.
const ORBIT_RADIUS: f32 = 8.;
const ORBIT_TURN: f32 = 15.;
const ORBIT_SLOW: f32 = 0.05;
const ORBIT_FLOOR: f32 = 4.;
const ORBIT_LIFE: u32 = 180;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [scalpel] = spawns else {
        return spawns.to_vec();
    };
    let later: Vec<Proc> = eruption(tree, None).into_iter().collect();
    let first = eruption(tree, Some(scalpel)).into_iter();
    let first = first.chain(shards(tree, scalpel, 1., later.clone()));
    let stuck = tree.own(THAUMATURGIST, "projectile_count").round() as u32;
    let thrown = Spawn {
        extra: scalpel.extra + stuck,
        procs: first.collect(),
        ..scalpel.clone()
    };
    let used = match (tree.learned(VORTEX), stuck > 0) {
        (false, false) => chained(thrown, later),
        (false, true) => sticking(thrown, later),
        (true, false) => vortex(chained(thrown, later), tree),
        (true, true) => vortex(piercing(thrown), tree),
    };
    vec![used]
}

/// Sanguine Eruption's roll: a ripple on the enemy dealing 25r % of the hit; one made before
/// the `scalpel` spent its [743] makes its shards.
fn eruption(tree: &Tree, scalpel: Option<&Spawn>) -> Option<Proc> {
    let (chance, share) = tree.proc(SANGUINE, "of_total_damage")?;
    let share = share * PERCENT;
    let made = scalpel.and_then(|scalpel| shards(tree, scalpel, share, Vec::new()));
    let ripple = Spawn {
        object: ERUPTION.into(),
        at_enemy: true,
        life: Some(ERUPTION_LIFE),
        share: Some(share),
        fixed: true,
        procs: made.into_iter().collect(),
        ..Spawn::default()
    };
    Some(Proc {
        chance,
        spawn: ripple,
        pull: None,
        once: false,
    })
}

/// Fracturing Knifestack's shards on the first hit, each dealing `share` and piercing the enemy
/// once, rolling `rolls`.
fn shards(tree: &Tree, scalpel: &Spawn, share: f32, rolls: Vec<Proc>) -> Option<Proc> {
    let n = tree.own(KNIFESTACK, "projectile_count").round() as u32;
    let scale = scalpel.scale.map(|scale| scale.map(|s| s * SHARD_SCALE));
    let shard = |i: u32| Spawn {
        object: scalpel.object.clone(),
        turn: Some(FULL_TURN * i as f32 / n as f32),
        offset: SHARD_OFFSET,
        speed: SHARD_SPEED,
        scale,
        life: Some(SHARD_LIFE),
        share: Some(share),
        fixed: true,
        procs: rolls.clone(),
        ..Spawn::default()
    };
    let carrier = Spawn {
        object: CARRIER.into(),
        at_enemy: true,
        ability: true,
        scale: Some([0.; 2]),
        life: Some(0),
        on_end: (0..n).map(shard).collect(),
        ..Spawn::default()
    };
    (n > 0).then_some(Proc {
        chance: 1.,
        spawn: carrier,
        pull: None,
        once: true,
    })
}

/// The scalpel's chain, rolling `rolls` on its hit; the scalpel's collision event makes it, so a
/// circling blade hits too.
fn chained(thrown: Spawn, rolls: Vec<Proc>) -> Spawn {
    let chain = thrown.chain.as_deref().map(|chain| Chain {
        spawn: Spawn {
            procs: rolls,
            ..chain.spawn.clone()
        },
        carrier_hits: true,
        ..chain.clone()
    });
    Spawn {
        chain: chain.map(Box::new),
        ..thrown
    }
}

/// Blood Thaumaturgist's scalpels: no chain and piercing (projType 0); stuck on the enemy, then
/// backing off through it, the hit list cleared as bloodTimer runs out (Step_0 L0x10).
fn sticking(thrown: Spawn, rolls: Vec<Proc>) -> Spawn {
    let back = Spawn {
        object: thrown.object.clone(),
        turn: Some(BACK_TURN),
        speed: BACK_SPEED,
        scale: thrown.scale,
        life: Some(BACK_LIFE),
        procs: rolls.clone(),
        ..Spawn::default()
    };
    let stuck = Spawn {
        object: thrown.object.clone(),
        at_enemy: true,
        scale: thrown.scale,
        keeps_hits: true,
        tick: STUCK_TICK,
        life: Some(STUCK_LIFE),
        procs: rolls,
        on_end: vec![back],
        ..Spawn::default()
    };
    Spawn {
        chain: None,
        on_end: vec![stuck],
        ..thrown
    }
}

/// Blood Thaumaturgist's blades of Surgeon's Vortex: Step_0 places a blade on its circle while
/// its orbitRadius is above 0 (L0x35), stuck or not, so it pierces on, its hit list cleared
/// every 0.5 s.
fn piercing(thrown: Spawn) -> Spawn {
    Spawn {
        chain: None,
        ends_on_contact: false,
        tick: STUCK_TICK,
        ..thrown
    }
}

/// Surgeon's Vortex: the scalpels circle the player from 360/n° apart, widening (1 + its 25r %
/// area) px a frame and turning slower as they widen; Bolting Scalpels and Fracturing
/// Knifestack speed the turn up.
fn vortex(thrown: Spawn, tree: &Tree) -> Spawn {
    let widen = 1. + tree.own(VORTEX, "area_of_effect") * PERCENT;
    let faster: f32 = [BOLTING, KNIFESTACK]
        .iter()
        .map(|node| tree.own(node, "projectile_speed_pct"))
        .sum();
    let rate = ORBIT_SLOW * widen;
    let count = 1 + tree.own(VORTEX, "projectile_count").round() as u32 + thrown.extra;
    let orbit = Orbit {
        radius: ORBIT_RADIUS,
        speed: ORBIT_TURN * (1. + faster * PERCENT) - ORBIT_SLOW * ORBIT_RADIUS + rate,
        count,
        spread: widen,
        slowdown: Some(Slowdown {
            rate,
            floor: ORBIT_FLOOR,
        }),
        ..Orbit::CIRCLE
    };
    Spawn {
        orbit: Some(orbit),
        offset: 0.,
        speed: 0.,
        fall: None,
        extra: 0,
        life: Some(ORBIT_LIFE),
        ..thrown
    }
}

#[cfg(test)]
#[path = "surgical_blood_letting_parity_tests.rs"]
mod parity;
