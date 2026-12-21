//! White Mage's Chain of Holy Lightning: TalentsWhiteMage#250 (Sep 16 exe) strikes the nearest
//! enemy with a White_Mage_Chain_of_Holy_Light_obj that jumps max_bounces = 4 + Celestial Light's
//! 3r times, one every 9 frames, and never forgets whom it hit, so a lone dummy takes one hit.
//! Recursive Light scales its damage by 0.6r (L0x4b8); its Destroy_0 leaves a White_Mage_Smite_obj
//! on the enemy with pulses = max_bounces - bounces, and as the jumps count `bounce`, never the
//! projectile's `bounces`, the smite plays its 15 Steps 1 + max_bounces times, clearing its hit
//! list at each end (Other_7).
//!
//! ProjectileCollision14WhiteMage on the chain's hit: Holy Discharge's 5r % makes a smite of 0.3r
//! (L0x123-L0x12f); Divine Divergence's 3r % a new chain on the enemy of 0.25r carrying Holy
//! Discharge alone (L0x137-L0x14a); Echo of Heavens a White_Mage_Chain_of_Holy_Light_Bolt_obj of
//! 0.5r, turned from the chain to the enemy (east on a lone dummy), 8 px a Step, 0.1 big growing
//! 0.05 a Step, singleHit, 2 s (L0xc1-L0xce, Create_0, Step_0); God's Grasp, once, a
//! White_Mage_Chain_of_Holy_Light_Grasp_obj 2 (1 + 0.3r) big on the enemy whose Destroy_0, 2 s on,
//! leaves an Explosion_Item_obj of 1 + 0.9r carrying Holy Discharge (L0xd6-L0xe6). Its pull is left
//! out.
//!
//! God's Altar (L0x4b0-L0x4b5) makes a White_Mage_Chain_of_Holy_Light_Altar_obj at the cursor
//! instead: for 2.5 s, from 0.25 s on and every max(1 - 0.25r, 0.2) s and one Step after, its
//! Alarm_1 sends a chain at the nearest enemy within 300 px carrying Holy Discharge alone, so
//! Divine Divergence, Echo of Heavens, God's Grasp and Recursive Light's smite stay off.
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn, TARGET_ABOVE};

const DISCHARGE: &str = "holy_discharge";
const DIVERGENCE: &str = "divine_divergence";
const CELESTIAL: &str = "celestial_light";
const ALTAR: &str = "gods_altar";
const RECURSIVE: &str = "recursive_light";
const ECHO: &str = "echo_of_heavens";
const GRASP: &str = "gods_grasp";
const ALTAR_OBJECT: &str = "White_Mage_Chain_of_Holy_Light_Altar_obj";
const SMITE: &str = "White_Mage_Smite_obj";
const BOLT: &str = "White_Mage_Chain_of_Holy_Light_Bolt_obj";
const GRASP_OBJECT: &str = "White_Mage_Chain_of_Holy_Light_Grasp_obj";
const EXPLOSION: &str = "Explosion_Item_obj";
const DAMAGE: &str = "of_total_damage";
const PERCENT: f32 = 0.01;
/// max_bounces before Celestial Light (L0x484) and the Steps from one jump to the next.
const BOUNCES: f32 = 4.;
const JUMP: u32 = 9;
const SMITE_SCALE: [f32; 2] = [0.25, 0.4];
/// One play of White_Mage_Smite_spr's 4 frames at 0.2667.
const SMITE_PLAY: u32 = 15;
const BOLT_SPEED: f32 = 8.;
/// The bolt's and the grasp's destroyTimer, 2 s.
const TWO_SECONDS: u32 = 120;
const SMALL: f32 = 0.1;
const GROWTH: f32 = 0.05;
const FADE: u32 = 20;
const GRASP_SCALE: f32 = 2.;
/// Explosion_Item_obj: deadly from its 4-frame alarm, gone with its animation.
const EXPLOSION_ACTIVE: u32 = 4;
const EXPLOSION_LIFE: u32 = 24;
/// The altar's destroyTimer 2.5 s and its first shot after attackTimer 0.25 s; then a shot every
/// shootFrequency s and one Step, shootFrequency floored at 0.2 s.
const ALTAR_LIFE: u32 = 150;
const FIRST_SHOT: u32 = 15;
const FPS: f32 = 60.;
const SHOOT: f32 = 1.;
const SHOOT_FLOOR: f32 = 0.2;
const DOWN: f32 = 270.;
/// White_Mage_Chain_of_Holy_Light_spr's width: px a unit of the chain's x scale.
const CHAIN_WIDTH: f32 = 424.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [chain, hit] = spawns else {
        return spawns.to_vec();
    };
    let holy = Holy::new(tree);
    match tree.learned(ALTAR) {
        true => holy.altar(chain, hit),
        false => holy.chain(chain, hit),
    }
}

struct Holy<'a> {
    tree: &'a Tree<'a>,
    /// Recursive Light's share of the damage, when learned.
    share: Option<f32>,
    bounces: f32,
}

impl<'a> Holy<'a> {
    fn new(tree: &'a Tree<'a>) -> Self {
        let recursive = tree.own(RECURSIVE, DAMAGE) * PERCENT;
        Self {
            tree,
            share: tree.learned(RECURSIVE).then_some(recursive),
            bounces: BOUNCES + tree.own(CELESTIAL, "projectile_bounces"),
        }
    }

    fn damage(&self) -> f32 {
        self.share.unwrap_or(1.)
    }

    /// Steps a chain lives: its jumps and the check that finds none left.
    fn life(&self) -> Option<u32> {
        Some(JUMP * (1 + self.bounces.round() as u32))
    }

    fn chain(&self, chain: &Spawn, hit: &Spawn) -> Vec<Spawn> {
        let procs = [
            self.discharge(self.damage()),
            self.divergence(hit),
            self.echo(),
            self.grasp(),
        ];
        let struck = Spawn {
            life: self.life(),
            share: self.share,
            procs: procs.into_iter().flatten().collect(),
            on_end: self.recursive().into_iter().collect(),
            ..hit.clone()
        };
        let chain = Spawn {
            life: self.life(),
            ..chain.clone()
        };
        vec![chain, struck]
    }

    /// The altar on the cursor and the chains it sends down onto the dummy.
    fn altar(&self, chain: &Spawn, hit: &Spawn) -> Vec<Spawn> {
        let faster = self.tree.own(ALTAR, "faster_cast_rate") * PERCENT;
        let every = (FPS * (SHOOT - faster).max(SHOOT_FLOOR)).round() as usize + 1;
        let shots: Vec<u32> = (FIRST_SHOT..ALTAR_LIFE).step_by(every).collect();
        let at = |offset: [f32; 2]| {
            let shot = |&frame: &u32| Placement { frame, offset };
            shots.iter().map(shot).collect()
        };
        let [x, y] = hit.layout.first().map_or([0.; 2], |place| place.offset);
        let altar = Spawn {
            object: ALTAR_OBJECT.into(),
            ability: true,
            layout: vec![Placement {
                frame: 0,
                offset: [x, y - TARGET_ABOVE],
            }],
            life: Some(ALTAR_LIFE),
            ..Spawn::default()
        };
        let chains = Spawn {
            layout: at([x, y - TARGET_ABOVE / 2.]),
            heading: Some(DOWN),
            scale: Some([TARGET_ABOVE / CHAIN_WIDTH, 1.]),
            life: self.life(),
            ..chain.clone()
        };
        let struck = Spawn {
            layout: at([x, y]),
            life: self.life(),
            share: self.share,
            procs: self.discharge(self.damage()).into_iter().collect(),
            ..hit.clone()
        };
        vec![altar, chains, struck]
    }

    /// Holy Discharge's smite off a hit of `of` the skill's damage.
    fn discharge(&self, of: f32) -> Option<Proc> {
        let (chance, share) = self.tree.proc(DISCHARGE, DAMAGE)?;
        let smite = Spawn {
            object: SMITE.into(),
            scale: Some(SMITE_SCALE),
            life: Some(SMITE_PLAY),
            share: Some(share * PERCENT * of),
            ..Spawn::default()
        };
        Some(on_enemy(chance, smite))
    }

    fn divergence(&self, hit: &Spawn) -> Option<Proc> {
        let (chance, share) = self.tree.proc(DIVERGENCE, DAMAGE)?;
        let of = share * PERCENT * self.damage();
        let chain = Spawn {
            layout: Vec::new(),
            life: self.life(),
            share: Some(of),
            procs: self.discharge(of).into_iter().collect(),
            ..hit.clone()
        };
        Some(on_enemy(chance, chain))
    }

    fn echo(&self) -> Option<Proc> {
        self.tree.learned(ECHO).then(|| {
            let bolt = Spawn {
                object: BOLT.into(),
                heading: Some(0.),
                speed: BOLT_SPEED,
                scale: Some([SMALL; 2]),
                grow: Some(Grow {
                    step: GROWTH,
                    max: Some(1.),
                    ..Grow::default()
                }),
                life: Some(TWO_SECONDS),
                fade: FADE,
                shrink: GROWTH,
                share: Some(self.tree.own(ECHO, DAMAGE) * PERCENT * self.damage()),
                ..Spawn::default()
            };
            on_enemy(1., bolt)
        })
    }

    fn grasp(&self) -> Option<Proc> {
        self.tree.learned(GRASP).then(|| {
            let big = GRASP_SCALE * (1. + self.tree.own(GRASP, "area_of_effect") * PERCENT);
            let more = self.tree.own(GRASP, "arcane_skill_damage") * PERCENT;
            let of = (1. + more) * self.damage();
            let explosion = Spawn {
                object: EXPLOSION.into(),
                scale: Some([big; 2]),
                active_from: Some(EXPLOSION_ACTIVE),
                life: Some(EXPLOSION_LIFE),
                share: Some(of),
                procs: self.discharge(of).into_iter().collect(),
                ..Spawn::default()
            };
            let grasp = Spawn {
                object: GRASP_OBJECT.into(),
                ability: true,
                scale: Some([big; 2]),
                life: Some(TWO_SECONDS),
                on_end: vec![explosion],
                ..Spawn::default()
            };
            Proc {
                once: true,
                ..on_enemy(1., grasp)
            }
        })
    }

    /// Recursive Light's smite, pulsing once a play for each of the chain's jumps.
    fn recursive(&self) -> Option<Spawn> {
        let pulses = self.bounces.round() as u32;
        self.share.map(|share| Spawn {
            object: SMITE.into(),
            scale: Some([1.; 2]),
            life: Some(SMITE_PLAY * (1 + pulses)),
            tick: SMITE_PLAY as f32,
            share: Some(share),
            ..Spawn::default()
        })
    }
}

fn on_enemy(chance: f32, spawn: Spawn) -> Proc {
    Proc {
        chance,
        spawn: Spawn {
            at_enemy: true,
            ..spawn
        },
        pull: None,
        once: false,
    }
}

#[cfg(test)]
#[path = "chain_of_holy_lightning_parity_tests.rs"]
mod parity;
