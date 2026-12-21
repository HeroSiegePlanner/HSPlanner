//! Shaman's Chaos Totem: the totem's Alarm_1 (Sep 16 exe 0x149df0e10) makes `projectiles`
//! (1 + Arcing Destruction's 2r) Shaman_Totem_Chaos_Projectile_obj, Chaos Arc's 3r % roll adding
//! its r, 10° apart round the way to the enemy and 8 px out, at 1 + projectileSize (Colossal Chaos'
//! 25r %). Each bolt's Destroy_0 (0x149df60f0) makes an Explosion_Item_obj 24 px ahead along its
//! way, carrying the bolt's effects. On a hit ProjectileCollision13Shaman makes, where the hitter
//! is: on Split Chaos' 3r % two bolts 20° either side of its way that fly through, without its
//! split ([676]); on Chaos Pulse's 3r % a Shaman_Totem_Chaos_Pulse_obj that hits once for 0.15r
//! of the hit ([677]). Chaos Aura's totem pulses a Shaman_Totem_Chaos_Meteors_obj round itself
//! from 0.15 s on, every 0.5 s (Step_0 L0x5-L0xf); on each enemy it meets its 4r % drops a
//! Shaman_Totem_Chaos_Meteor_obj from 320 px under 0.2 gravity ([675]), whose landing blasts for
//! half the hit (Meteor Create_0, Step_0 L0x3-L0x17).
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_sim::{Fall, Placement, Spawn};

const BOLT: &str = "Shaman_Totem_Chaos_Projectile_obj";
const TOTEM: &str = "Shaman_Totem_Chaos_obj";
const PULSE: &str = "Shaman_Totem_Chaos_Pulse_obj";
const AURA: &str = "Shaman_Totem_Chaos_Meteors_obj";
const METEOR: &str = "Shaman_Totem_Chaos_Meteor_obj";
const ARCING: &str = "arcing_destruction";
const COLOSSAL: &str = "colossal_chaos";
const CHAOS_ARC: &str = "chaos_arc";
const SPLIT: &str = "split_chaos";
const CHAOS_PULSE: &str = "chaos_pulse";
const CHAOS_AURA: &str = "chaos_aura";
const PERCENT: f32 = 0.01;
const FAN: f32 = 10.;
const MUZZLE: f32 = 8.;
const SPLIT_TURN: f32 = 20.;
const PULSE_LIFE: u32 = 60;
const AURA_FIRST: u32 = 9;
const AURA_EVERY: u32 = 30;
const AURA_LIFE: u32 = 6;
const METEOR_FALL: Fall = Fall {
    height: 320.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.2,
};
const METEOR_SHARE: f32 = 0.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let chance = tree
        .proc(CHAOS_ARC, "projectile_count")
        .map_or(0., |(chance, _)| chance);
    shot(spawns, tree, Dice::of_cast(tree.cast).roll(chance))
}

/// The totem's shot, Chaos Arc's roll having come up or not.
pub(super) fn shot(spawns: &[Spawn], tree: &Tree, arcs: bool) -> Vec<Spawn> {
    let arc = arcs
        .then(|| tree.proc(CHAOS_ARC, "projectile_count"))
        .flatten();
    let count = 1
        + tree.own(ARCING, "projectile_count").round().max(0.) as u32
        + arc.map_or(0, |(_, more)| more.round().max(0.) as u32);
    let size = 1. + tree.own(COLOSSAL, "projectile_size") * PERCENT;
    let made = spawns.iter().flat_map(|spawn| match spawn.object.as_str() {
        BOLT => (0..count)
            .map(|k| {
                let aim = spawn.heading.unwrap_or(0.);
                let heading = aim + FAN * (k as f32 - (count - 1) as f32 / 2.);
                bolt(spawn, heading, size, tree)
            })
            .collect(),
        _ => vec![spawn.clone()],
    });
    made.chain(aura(spawns, tree)).collect()
}

/// A bolt the totem shoots `heading`, 8 px out along it, and its blast.
fn bolt(spawn: &Spawn, heading: f32, size: f32, tree: &Tree) -> Spawn {
    let (sin, cos) = heading.to_radians().sin_cos();
    let layout = (spawn.layout.iter())
        .map(|place| Placement {
            frame: place.frame,
            offset: [MUZZLE * cos, -MUZZLE * sin],
        })
        .collect();
    Spawn {
        layout,
        heading: Some(heading),
        scale: Some([size; 2]),
        procs: procs(spawn, heading, size, tree, true),
        on_end: blasts(spawn, heading, size, tree, true),
        ..spawn.clone()
    }
}

/// The blast a bolt's Destroy_0 leaves ahead of it, with the bolt's effects.
fn blasts(bolt: &Spawn, heading: f32, size: f32, tree: &Tree, splits: bool) -> Vec<Spawn> {
    (bolt.on_end.iter())
        .map(|blast| Spawn {
            heading: Some(heading),
            procs: procs(bolt, heading, size, tree, splits),
            ..blast.clone()
        })
        .collect()
}

/// What a hit of a bolt shot `heading`, or of its blast, makes where the hitter is.
fn procs(bolt: &Spawn, heading: f32, size: f32, tree: &Tree, splits: bool) -> Vec<Proc> {
    let pulse = tree
        .proc(CHAOS_PULSE, "arcane_skill_damage")
        .map(|(chance, more)| Proc {
            chance,
            spawn: Spawn {
                object: PULSE.into(),
                faces: Some(0.),
                life: Some(PULSE_LIFE),
                share: Some(more * PERCENT),
                ..Spawn::default()
            },
            pull: None,
            once: false,
        });
    let split = |turn: f32| {
        let way = heading + turn;
        odds(tree, SPLIT).filter(|_| splits).map(|chance| Proc {
            chance,
            spawn: Spawn {
                layout: Vec::new(),
                target: false,
                heading: Some(way),
                ends_on_contact: false,
                procs: procs(bolt, way, size, tree, false),
                on_end: blasts(bolt, way, size, tree, false),
                ..bolt.clone()
            },
            pull: None,
            once: false,
        })
    };
    let splits = [-SPLIT_TURN, SPLIT_TURN].map(split);
    pulse
        .into_iter()
        .chain(splits.into_iter().flatten())
        .collect()
}

/// The chance of a learned node's proc that makes an object and adds nothing else.
fn odds(tree: &Tree, node: &str) -> Option<f32> {
    tree.proc(node, "").map(|(chance, _)| chance)
}

/// Chaos Aura's pulses round the totem while it stands, each rolling a meteor on the enemy.
fn aura(spawns: &[Spawn], tree: &Tree) -> Option<Spawn> {
    let chance = odds(tree, CHAOS_AURA)?;
    let totem = spawns.iter().find(|spawn| spawn.object == TOTEM)?;
    let blast = spawns
        .iter()
        .find(|spawn| spawn.object == BOLT)?
        .on_end
        .first()?;
    let stands = totem.life.map_or(0, |life| life + totem.fade);
    let layout = (AURA_FIRST..stands)
        .step_by(AURA_EVERY as usize)
        .map(|age| Placement {
            frame: totem.frame + age,
            offset: [0., 0.],
        })
        .collect();
    let meteor = Spawn {
        object: METEOR.into(),
        at_enemy: true,
        ability: true,
        fall: Some(METEOR_FALL),
        on_end: vec![Spawn {
            offset: 0.,
            share: Some(METEOR_SHARE),
            ..blast.clone()
        }],
        ..Spawn::default()
    };
    Some(Spawn {
        object: AURA.into(),
        target: true,
        layout,
        life: Some(AURA_LIFE),
        share: Some(0.),
        procs: vec![Proc {
            chance,
            spawn: meteor,
            pull: None,
            once: false,
        }],
        ..Spawn::default()
    })
}

#[cfg(test)]
#[path = "chaos_totem_parity_tests.rs"]
mod parity;
