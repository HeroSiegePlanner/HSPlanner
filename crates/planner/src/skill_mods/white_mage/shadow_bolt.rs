//! White Mage's Shadow Bolt: TalentsWhiteMage#239 (Sep 16 exe) fires a White_Mage_Shadow_Bolt_obj
//! 0.75 × (1 + Inner Corruption's %) big 20 px out along the aim at 4 × (1 + Warlock's Might's %)
//! px a frame (L0x1c1-L0x1c3); Step_0 brakes it 0.1 a Step to 2 once it meets an enemy, and it
//! forgets whom it hit every 15 frames, so it hits the dummy it crosses 3 times. With Shadows
//! Grasp an Augment_Shadows_Grasp_obj takes its place (L0x1b6): a still hand that makes the next
//! one floor(0.8 × sprite_width) on along the aim 0.135 s later, numb 9 times (its Step_0).
//! ProjectileCollision14WhiteMage, on each hit: Shadow Flame [703] bursts the bolt into a
//! White_Mage_Shadow_Bolt_Flame_obj 1 + 20r % big on its first hit and ends it (L0x26-L0x37);
//! Shadow Beams [704] lays a White_Mage_Shadow_Bolt_Beam_obj from it to the enemy (L0x201); Shadow
//! Cascade [706] rolls 5r %: three 0.75 big bolts 12 px out at -12, 0 and +12 degrees, as fast as
//! it and with its effects, and the bolt ends (L0x242-L0x262).
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_motion::Accel;
use crate::skill_sim::{Placement, Spawn};

const INNER: &str = "inner_corruption";
const MIGHT: &str = "warlocks_might";
const FLAME: &str = "shadow_flame";
const BEAMS: &str = "shadow_beams";
const GRASP: &str = "shadows_grasp";
const CASCADE: &str = "shadow_cascade";
const NOVA: &str = "White_Mage_Shadow_Bolt_Flame_obj";
const BEAM: &str = "White_Mage_Shadow_Bolt_Beam_obj";
const HAND: &str = "Augment_Shadows_Grasp_obj";
/// A cascade bolt a hand makes takes the hand's sprite, and with it the hand's mask.
const HAND_BOLT: &str = "White_Mage_Shadow_Bolt_obj:Hand";
/// The bolt's image scale (L0x17d).
const SCALE: f32 = 0.75;
const PERCENT: f32 = 0.01;
/// Hands in a grasp: the first and the numb 9 it counts down (Create_0).
const HANDS: u32 = 10;
/// Frames between two hands: shockwaveCascadeTimer 0.135 s counted down a Step.
const HAND_EVERY: u32 = 9;
/// Universal_Shadows_Grasp_spr's width and the share of it between two hands.
const HAND_WIDTH: f32 = 75.;
const HAND_GAP: f32 = 0.8;
/// A hand's 8 frames at 10 fps, then Other_7 ends it.
const HAND_LIFE: u32 = 48;
/// White_Mage_Dark_Oath_spr's 16 frames at 16 fps; deadlyFrames 0.25 s.
const NOVA_LIFE: u32 = 60;
const NOVA_DEADLY: u32 = 15;
/// The beam's 4 frames at 16 fps; Alarm_0 stretches its mask 380 px a unit and 0.75 high.
const BEAM_LIFE: u32 = 15;
const BEAM_UNIT: f32 = 380.;
const BEAM_HEIGHT: f32 = 0.75;
/// A cascade's three bolts, 12 px out from where the bolt hit.
const TURNS: [f32; 3] = [-12., 0., 12.];
const OUT: f32 = 12.;
/// Generations of cascade bolts played: those past it would start beyond the dummy.
const GENERATIONS: u32 = 5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let shadow = Shadow::new(tree);
    spawns.iter().map(|spawn| shadow.cast(spawn)).collect()
}

struct Shadow {
    scale: f32,
    faster: f32,
    nova: Option<f32>,
    beam: Option<f32>,
    grasp: bool,
    cascade: Option<f32>,
}

impl Shadow {
    fn new(tree: &Tree) -> Self {
        let percent = |node: &str, key: &str| tree.own(node, key) * PERCENT;
        Shadow {
            scale: SCALE * (1. + percent(INNER, "projectile_size")),
            faster: 1. + percent(MIGHT, "projectile_speed_pct"),
            nova: (tree.learned(FLAME)).then(|| 1. + percent(FLAME, "area_of_effect")),
            beam: Some(percent(BEAMS, "of_total_damage")).filter(|share| *share > 0.),
            grasp: tree.learned(GRASP),
            cascade: tree.proc(CASCADE, "").map(|(chance, _)| chance),
        }
    }

    /// The bolt, or with Shadows Grasp the line of hands in its place.
    fn cast(&self, spawn: &Spawn) -> Spawn {
        if self.grasp {
            return self.hands(spawn);
        }
        let accel = spawn.accel.map(|accel| Accel {
            from: accel.from * self.faster,
            ..accel
        });
        self.burst(Spawn {
            scale: Some([self.scale; 2]),
            accel,
            procs: self.procs(&spawn.object, spawn, GENERATIONS),
            ..spawn.clone()
        })
    }

    /// Ten still hands along the aim, each 9 frames after the one before.
    fn hands(&self, spawn: &Spawn) -> Spawn {
        let gap = (HAND_WIDTH * self.scale * HAND_GAP).floor();
        let hand = |k: u32| Placement {
            frame: spawn.frame + k * HAND_EVERY,
            offset: [spawn.offset + gap * k as f32, 0.],
        };
        let bolt = Spawn {
            object: HAND_BOLT.into(),
            accel: None,
            ..spawn.clone()
        };
        self.burst(Spawn {
            object: HAND.into(),
            layout: (0..HANDS).map(hand).collect(),
            heading: Some(0.),
            scale: Some([self.scale; 2]),
            life: Some(HAND_LIFE),
            procs: self.procs(HAND_BOLT, &bolt, GENERATIONS),
            ..Spawn::default()
        })
    }

    /// Shadow Flame: the first hit leaves the nova where the object stands and ends it.
    fn burst(&self, spawn: Spawn) -> Spawn {
        let Some(scale) = self.nova else {
            return spawn;
        };
        let nova = Spawn {
            object: NOVA.into(),
            scale: Some([scale; 2]),
            life: Some(NOVA_LIFE),
            deadly: Some(NOVA_DEADLY),
            ..Spawn::default()
        };
        Spawn {
            ends_on_contact: true,
            on_touch: vec![nova],
            ..spawn
        }
    }

    /// What each hit of a bolt rolls: a beam to the enemy, and the cascade for `generations` more
    /// generations of `object` bolts like `bolt`.
    fn procs(&self, object: &str, bolt: &Spawn, generations: u32) -> Vec<Proc> {
        let beam = self.beam.map(|share| Proc {
            chance: 1.,
            spawn: Spawn {
                object: BEAM.into(),
                aim: true,
                stretch: Some(BEAM_UNIT),
                scale: Some([1., BEAM_HEIGHT]),
                life: Some(BEAM_LIFE),
                share: Some(share),
                ..Spawn::default()
            },
            pull: None,
            once: false,
        });
        let cascade = self.cascade.filter(|_| generations > 0).map(|chance| {
            let child = |turn: f32| Spawn {
                object: object.into(),
                veer: Some(turn),
                offset: OUT,
                of_speed: true,
                scale: Some([SCALE; 2]),
                procs: self.procs(object, bolt, generations - 1),
                ..bolt.clone()
            };
            let [left, ahead, right] = TURNS.map(child);
            Proc {
                chance,
                spawn: Spawn {
                    with: vec![left, right],
                    ends_creator: true,
                    ..ahead
                },
                pull: None,
                once: false,
            }
        });
        beam.into_iter().chain(cascade).collect()
    }
}

#[cfg(test)]
#[path = "shadow_bolt_parity_tests.rs"]
mod parity;
