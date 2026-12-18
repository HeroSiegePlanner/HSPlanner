//! Plague Doctor's Jar of Leeches: TalentsPlagueDoctor case 287 (Sep 16 exe). Its loop
//! (L0x3ea-L0x408) lobs XSP(1 + Jug Juggler's r) jars 10° apart, at 25r % of the damage once Jug
//! Juggler is learned (L0x3bb), onto the cursor; Bloody Surprise's 3r % roll adds a second round
//! landing 80 px farther along the aim (L0x3a1-L0x3a2, L0x3fb-L0x3fc). A landed jar rings
//! 1 + Leech Swarm's r leeches 16 px out, 360°/n apart (Step_0 L0x3b-L0x3d); each crawls to the
//! dummy at 3 × (1 + Nimble Creepers' 15r %) px a frame and bursts into an Explosion_Item_obj
//! 1.5 big (Destroy_0). Lasting Hunger's leech holds on instead for 60 × (1 + 25r %) frames
//! (L0x3ce; Leech Step_0 L0x1b-L0x23), its hit list cleared as it takes hold and every 0.33 s,
//! and bursts as it lets go. Toxicophile Bloodsucker throws no jar (L0x3db-L0x40c): a
//! Plague_Doctor_Leech_Sucker_obj sits on the cursor for 4 s, lets out a
//! Plague_Doctor_Leech_Toxicophile_obj that hits once after 0.1 s and every 0.5 s (Sucker
//! Step_0 L0x5-L0x14) and bursts at its end.
use super::toxic_flask::flight;
use crate::skill_mods::Tree;
use crate::skill_sim::{Placement, Spawn};

const SWARM: &str = "leech_swarm";
const NIMBLE: &str = "nimble_creepers";
const SURPRISE: &str = "bloody_surprise";
const JUG: &str = "jug_juggler";
const TOXICOPHILE: &str = "toxicophile_bloodsucker";
const HUNGER: &str = "lasting_hunger";
const SUCKER: &str = "Plague_Doctor_Leech_Sucker_obj";
const DISC: &str = "Plague_Doctor_Leech_Toxicophile_obj";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
const SECOND: f32 = 60.;
const RING: f32 = 16.;
const FARTHER: f32 = 80.;
/// tick_frequency 0.33 s of a holding leech (Step_0 L0x22) and of the sucker (Create_0 L0xc).
const TICK: f32 = 0.33 * SECOND;
const SUCKER_LIFE: u32 = 240;
const FIRST_DISC: u32 = 6;
const DISC_EVERY: u32 = 30;
/// Plague_Doctor_Leech_Toxicophile_spr's 16 frames at 16 fps; Other_7 ends the disc.
const DISC_LIFE: u32 = 60;
/// Alarm_0, set to 1 in Create_0, shows the sucker and the disc.
const SHOWN: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [jar] = spawns else {
        return spawns.to_vec();
    };
    let [leech] = jar.on_end.as_slice() else {
        return spawns.to_vec();
    };
    let share = tree
        .learned(JUG)
        .then(|| tree.own(JUG, "of_total_damage") * PERCENT);
    if tree.learned(TOXICOPHILE) {
        return sucker(leech, share);
    }
    let n = 1 + tree.own(SWARM, "projectile_count").round().max(0.) as u32;
    let landed = Spawn {
        extra: tree.own(JUG, "projectile_count").round().max(0.) as u32,
        on_end: ring(jar, &crawler(leech, tree, share), n),
        ..jar.clone()
    };
    let farther = tree.proc(SURPRISE, "of_total_damage").zip(jar.fall);
    let farther = farther.map(|((chance, _), fall)| Spawn {
        chance: Some(chance),
        speed: jar.speed + FARTHER / flight(fall),
        ..landed.clone()
    });
    std::iter::once(landed).chain(farther).collect()
}

/// `n` leeches ringed out round the jar, each turned to the dummy from its own spot.
fn ring(jar: &Spawn, leech: &Spawn, n: u32) -> Vec<Spawn> {
    let spot = |i: u32| Spawn {
        object: jar.object.clone(),
        ability: true,
        heading: Some(FULL_TURN * i as f32 / n as f32),
        offset: RING,
        scale: Some([0.; 2]),
        life: Some(0),
        on_end: vec![leech.clone()],
        ..Spawn::default()
    };
    (0..n).map(spot).collect()
}

/// A leech crawling to the dummy; Lasting Hunger's holds on where it meets it.
fn crawler(leech: &Spawn, tree: &Tree, share: Option<f32>) -> Spawn {
    let faster = 1. + tree.own(NIMBLE, "projectile_speed_pct") * PERCENT;
    let burst = bursts(leech, share);
    let held = tree.learned(HUNGER).then(|| {
        let longer = 1. + tree.own(HUNGER, "skill_duration") * PERCENT;
        Spawn {
            object: leech.object.clone(),
            at_enemy: true,
            scale: leech.scale,
            life: Some((SECOND * longer).round() as u32),
            tick: TICK,
            share,
            on_end: burst.clone(),
            ..Spawn::default()
        }
    });
    Spawn {
        speed: leech.speed * faster,
        share,
        on_end: held.map_or(burst, |held| vec![held]),
        ..leech.clone()
    }
}

fn bursts(leech: &Spawn, share: Option<f32>) -> Vec<Spawn> {
    let burst = |end: &Spawn| Spawn {
        share,
        ..end.clone()
    };
    leech.on_end.iter().map(burst).collect()
}

/// Toxicophile Bloodsucker's sucker on the cursor and the discs it lets out.
fn sucker(leech: &Spawn, share: Option<f32>) -> Vec<Spawn> {
    let on_cursor = |frame: u32| Placement {
        frame,
        offset: [0.; 2],
    };
    let sucker = Spawn {
        object: SUCKER.into(),
        target: true,
        layout: vec![on_cursor(0)],
        scale: leech.scale,
        active_from: Some(SHOWN),
        life: Some(SUCKER_LIFE),
        tick: TICK,
        share,
        on_end: bursts(leech, share),
        ..Spawn::default()
    };
    let discs = (0..).map(|k| FIRST_DISC + DISC_EVERY * k);
    let disc = Spawn {
        object: DISC.into(),
        target: true,
        layout: discs
            .take_while(|&at| at < SUCKER_LIFE)
            .map(on_cursor)
            .collect(),
        active_from: Some(SHOWN),
        life: Some(DISC_LIFE),
        share,
        ..Spawn::default()
    };
    vec![sucker, disc]
}

#[cfg(test)]
#[path = "jar_of_leeches_parity_tests.rs"]
mod parity;
