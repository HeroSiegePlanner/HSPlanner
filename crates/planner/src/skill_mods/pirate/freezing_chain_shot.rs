//! Pirate's Freezing Chain Shot: TalentsPirate case 66 (Sep 16 exe, L0x379-L0x3d3) throws the
//! Pirate_Freezing_Chain_Shot_obj 12 px in front at 8 px a frame × (1 + Pack a Punch's 10r %),
//! 1 + 50r % bigger with Coldsnap Vacuum (L0x3a6), falling from yy 16 and piercing; extra
//! projectiles fan 5° apart (L0x3c8). ProjectileCollision04Pirate plays the rest on its hits:
//! - Catch of the Day (projEffect[400] = 4r, L0xd4-L0xe9): the first hit throws 4r more shots from
//!   8 px off the enemy, 360/4r° apart round the shot's way; they keep its size and copy only
//!   [1022], [973], [178], [35], [396] and [397], so none of these effects carry on;
//! - Coldspot ([398] = [12r %, 15r %], L0x135-L0x141): each hit blasts the enemy with an
//!   Explosion_Item_obj at 0.5 + 0.5 · 15r % dealing floor((damage[2] + damage[0]) · 12r %);
//! - Frozen Chain Rip ([399] = 5r, L0xba-L0xcc): the first hit leaves a
//!   Pirate_Freezing_Chain_Shot_Chain_obj on the enemy, jumping 5r times with damage[2].
//!
//! Freezing Whiplash's whirl ([401]) rises where the shot lands, ~370 px out, past the dummy.
use crate::skill_chain::chain_end;
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::explosion;
use crate::skill_sim::Spawn;

const PUNCH: &str = "pack_a_punch";
const VACUUM: &str = "coldsnap_vacuum";
const CATCH: &str = "catch_of_the_day";
const COLDSPOT: &str = "coldspot";
const RIP: &str = "frozen_chain_rip";
const CHAIN: &str = "Pirate_Freezing_Chain_Shot_Chain_obj";
const PERCENT: f32 = 0.01;
const TURN: f32 = 360.;
/// px off the enemy Catch of the Day's shots start (PC04 L0xd7).
const CAUGHT_OFF: f32 = 8.;
/// The Coldspot blast's scale, 0.5 + 0.5 × its area.
const SPOT_SCALE: f32 = 0.5;
const CHAIN_TICK: f32 = 1.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [shot] = spawns else {
        return spawns.to_vec();
    };
    let size = 1. + tree.own(VACUUM, "area_of_effect") * PERCENT;
    let sized = Spawn {
        scale: (size > 1.).then_some([size; 2]).or(shot.scale),
        ..shot.clone()
    };
    let procs = [coldspot(tree), rip(tree)]
        .into_iter()
        .flatten()
        .chain(catch(tree, &sized))
        .collect();
    vec![Spawn {
        speed: shot.speed * (1. + tree.own(PUNCH, "projectile_speed_pct") * PERCENT),
        procs,
        ..sized
    }]
}

/// Catch of the Day's shots, thrown from the shot's first hit.
fn catch(tree: &Tree, shot: &Spawn) -> Vec<Proc> {
    let n = tree.own(CATCH, "projectile_count").round().max(0.) as u32;
    let thrown = |k: u32| Proc {
        chance: 1.,
        spawn: Spawn {
            at_enemy: true,
            heading: Some(TURN / n as f32 * k as f32),
            offset: CAUGHT_OFF,
            layout: Vec::new(),
            ..shot.clone()
        },
        pull: None,
        once: true,
    };
    (0..n).map(thrown).collect()
}

/// Coldspot's blast on the enemy each hit of the shot finds.
fn coldspot(tree: &Tree) -> Option<Proc> {
    let share = tree.own(COLDSPOT, "splash_of_total_damage") * PERCENT;
    let area = tree.own(COLDSPOT, "area_of_effect") * PERCENT;
    (share > 0.).then(|| Proc {
        chance: 1.,
        spawn: Spawn {
            at_enemy: true,
            share: Some(share),
            ..explosion(SPOT_SCALE + SPOT_SCALE * area)
        },
        pull: None,
        once: false,
    })
}

/// Frozen Chain Rip's chain, left on the enemy the shot first hits.
fn rip(tree: &Tree) -> Option<Proc> {
    let bounces = tree.own(RIP, "projectile_bounces").round().max(0.) as u32;
    (bounces > 0).then(|| Proc {
        chance: 1.,
        spawn: Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            tick: CHAIN_TICK,
            life: Some(chain_end(bounces, 0.)),
            ..Spawn::default()
        },
        pull: None,
        once: true,
    })
}

#[cfg(test)]
#[path = "freezing_chain_shot_parity_tests.rs"]
mod parity;
