//! Marauder's Heavy Ball: TalentsMarauder#254 (Sep 16 exe 0x14660813e) arms the next attack,
//! whose weapon flies as a heavy ball (LoadProjectileHeavyBall 0x14429e080: a disc of r 32 as its
//! mask). projEffect[226] = 1 + Multi Wield's and Sharpened Spikes' projectiles balls fan out 10°
//! apart round the aim, each with its own hit map.
//! A ball flies a weapon bullet's 12 px a frame for 26 frames, as the weapon's range
//! (GetItemStat 24) is unread; RSS391's extra balls, Heavy Swing's orbiting ball and Warlord Lee's
//! Apprentice are not drawn.
use super::Tree;
use super::jotunn::flight;
use crate::skill_sim::Spawn;

const MULTI: &str = "multi_wield";
const SHARPENED: &str = "sharpened_spikes";
const BALL: &str = "Projectile_Player_obj";
const STEP: f32 = 10.;
/// Made a frame into the attack, armed after alarm[11] = 2, moving from the next Step.
const MADE: u32 = 3;
const STILL: u32 = 1;
const SPEED: f32 = 12.;
const LIFE: u32 = 26;

pub(super) fn apply(_spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let extra = tree.own(MULTI, "projectile_count") + tree.own(SHARPENED, "projectile_count");
    let n = 1 + extra as u32;
    let first = -STEP * (n - 1) as f32 / 2.;
    (0..n).map(|i| ball(first + STEP * i as f32)).collect()
}

fn ball(heading: f32) -> Spawn {
    Spawn {
        object: BALL.into(),
        frame: MADE,
        orbit: Some(flight([0., 0.], heading, SPEED, STILL)),
        active_from: Some(STILL),
        life: Some(LIFE),
        ends_on_contact: true,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "heavy_ball_parity_tests.rs"]
mod parity;
