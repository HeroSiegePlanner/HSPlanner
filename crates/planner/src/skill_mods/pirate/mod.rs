//! Pirate's skills.
use super::Modelled;
use crate::skill_sim::Spawn;

mod anchor_swing;
mod bomb_barrage;
mod buckshot;
mod cannonball;
mod explosive_bullets;
mod freezing_chain_shot;
mod land_ahoy;
mod powder_trail;
mod torrent;

const BLAZE: &str = "Pirate_Barrel_Blaze_obj";
/// destroyTimer 2.5 s, tick_frequency 0.5 s, then blendAlpha losing 0.05 a frame.
const BLAZE_LIFE: u32 = 150;
const BLAZE_TICK: f32 = 30.;
const BLAZE_FADE: u32 = 20;

/// The Pirate_Barrel_Blaze_obj Flaming Barrels and Molten Heat Bombs leave, dealing `share`.
fn blaze(share: f32) -> Spawn {
    Spawn {
        object: BLAZE.into(),
        life: Some(BLAZE_LIFE),
        fade: BLAZE_FADE,
        tick: BLAZE_TICK,
        share: Some(share),
        ..Spawn::default()
    }
}

/// Uses to replay of a Pirate skill whose casts roll before their objects exist.
pub(super) fn casts(skill_id: &str) -> Option<u64> {
    match skill_id {
        "anchor_swing" => Some(anchor_swing::CASTS),
        "powder_trail" => Some(powder_trail::CASTS),
        "torrent" => Some(torrent::CASTS),
        _ => None,
    }
}

pub(super) const MODELLED: &[Modelled] = &[
    ("anchor_swing", "pirate", anchor_swing::apply, &[]),
    ("bomb_barrage", "pirate", bomb_barrage::apply, &[]),
    ("buckshot", "pirate", buckshot::apply, &[]),
    ("cannonball", "pirate", cannonball::apply, &[]),
    ("explosive_bullets", "pirate", explosive_bullets::apply, &[]),
    (
        "freezing_chain_shot",
        "pirate",
        freezing_chain_shot::apply,
        &[],
    ),
    ("land_ahoy", "pirate", land_ahoy::apply, &[]),
    ("powder_trail", "pirate", powder_trail::apply, &[]),
    ("torrent", "pirate", torrent::apply, &[]),
];
