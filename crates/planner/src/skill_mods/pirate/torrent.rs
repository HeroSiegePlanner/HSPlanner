//! Pirate's Torrent: TalentsPirate case 65 (Sep 16 exe, L0x440-L0x4b3) puts n = 1 + Ocean Storm's
//! 3r objects at the cursor, on a ring of floor(40 (1 + size)) px when n > 1, object i at
//! 360/(n-1)·(i-1)°. The object is a Pirate_Torrent_obj marker of scale 0.75; Pillar of Water's
//! 3r % roll makes it a Pirate_Torrent_Tornado_obj of 1.75 living 3 s × (1 + 15r %), Chaotic Wave
//! a Pirate_Torrent_Tsunami_obj and Whirlpool a Pirate_Torrent_Vortex_obj of 0.75 (the last one
//! wins); Ocean's Might, Chaotic Wave and Whirlpool add their area to the scale (L0x455). A marker
//! explodes at its scale 36 frames in, and its Step_0 makes the next marker at the same point 31
//! frames in with torrents - 1 (torrents = 1 + Torrenting Current's r) and Create's 2.5, both
//! through InheritModifiers. The tornado ticks every 30 frames and explodes at its end with [110]
//! 35; the tsunami speeds up by 0.5 a frame to 8 along the aim, hits once and leaves a marker on
//! the enemy (ProjectileCollision04Pirate L0x111); the vortex grows from 0.1 by 0.05 a frame to
//! its scale (vortexSize, L0x489), ticks every 15 frames, shrinks by 0.025 a frame for 20 frames
//! after its 3 s and leaves a marker of 2.5 on each enemy within half its 190 px sprite.
//! Watery Fissure's 4r % roll gives the cast [139] 30r and Storm Pillar [139] 175r and [110] 60
//! (L0x44c-L0x44f, L0x480-L0x491), except the vortex, which gets no [139]; the explosions take
//! [110] 20 or more. Splash Impact's 4r % roll adds a marker of the cast's scale on the nearest
//! enemy with Watery Fissure's [139] only (L0x49b-L0x4b2). Collateral Splash's 4r % roll gives
//! the cast and that marker [394]: the first hit of each object carrying it leaves a
//! Pirate_Torrent_Chain_obj on the enemy (PC04 L0xa6-L0xb3) jumping onto a lone dummy every 3
//! frames, 4 times, and zeroes it, so what the tornado, tsunami and vortex leave has none. The
//! chain's Destroy_0 drops a Pirate_Bomb_Rain_obj on the dummy that explodes and throws Bomb
//! Barrage's shreds (createShred).
use crate::skill_chain::chain_end;
use crate::skill_effects::{Dice, Proc};
use crate::skill_knock::Knock;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::explosion;
use crate::skill_motion::Accel;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, DUMMY_RADIUS, Fall, Placement, Spawn, TARGET_ABOVE};

use super::bomb_barrage;

const SKILL: &str = "torrent";
const SPLASH: &str = "splash_impact";
const FISSURE: &str = "watery_fissure";
const CURRENT: &str = "torrenting_current";
const COLLATERAL: &str = "collateral_splash";
const PILLAR: &str = "pillar_of_water";
const MIGHT: &str = "oceans_might";
const STORM: &str = "ocean_storm";
const CHAOTIC: &str = "chaotic_wave";
const WHIRLPOOL: &str = "whirlpool";
const STORM_PILLAR: &str = "storm_pillar";
const AREA: &str = "area_of_effect";
const COUNT: &str = "projectile_count";
const FISSURE_DAMAGE: &str = "of_total_damage";
const STORM_DAMAGE: &str = "cold_skill_damage";
const DURATION: &str = "skill_duration";
const TORNADO: &str = "Pirate_Torrent_Tornado_obj";
const TSUNAMI: &str = "Pirate_Torrent_Tsunami_obj";
const VORTEX: &str = "Pirate_Torrent_Vortex_obj";
const CHAIN: &str = "Pirate_Torrent_Chain_obj";
const BOMB: &str = "Pirate_Bomb_Rain_obj";
const PERCENT: f32 = 0.01;
const SIZE: f32 = 0.75;
const PILLAR_SIZE: f32 = 1.75;
const RING: f32 = 40.;
const REPEAT_EVERY: u32 = 31;
/// The [110] of Torrent's explosions, of the tornado's and of Storm Pillar's cast.
const LIFT: f32 = 20.;
const TORNADO_LIFT: f32 = 35.;
const STORM_LIFT: f32 = 60.;
/// destroyTimer, 3 s.
const LIFE: f32 = 180.;
const TORNADO_TICK: f32 = 30.;
const VORTEX_TICK: f32 = 15.;
const VORTEX_START: f32 = 0.1;
const VORTEX_GROWTH: f32 = 0.05;
const VORTEX_FADE: u32 = 20;
const VORTEX_SHRINK: f32 = 0.025;
/// Half Pirate_Torrent_Whirlpool_spr's width at scale 1.
const VORTEX_REACH: f32 = 95.;
const WAVE_STEP: f32 = 0.5;
const WAVE_SPEED: f32 = 8.;
/// Unread: the tsunami hits on its first frame and ends off the dummy.
const WAVE_LIFE: u32 = 60;
/// The chain's max_bounces; it clears its hit map every frame and touches every 3.
const CHAIN_BOUNCES: u32 = 8;
const CHAIN_TICK: f32 = 1.;
/// Pirate_Torrent_Chain_obj Destroy_0 drops a Pirate_Bomb_Rain_obj with zSpeed 12 on the dummy;
/// its Create_0 puts it at yy 32 with gravity 0.4 and createShred makes it throw shreds.
const BOMB_FALL: Fall = Fall {
    height: 32.,
    height_step: 0.,
    z_speed: 12.,
    gravity: 0.4,
};
/// Explosion_Item_obj reaches 32.1 px at scale 1: a shred's 0.65 blast reaches the dummy's 12 px
/// from 34 px at most.
const SHRED_REACH: f32 = 34.;
/// Casts replayed, so the four rolls of a cast show.
pub(super) const CASTS: u64 = 8;

/// What a cast rolled.
#[derive(Clone, Copy, Default)]
pub(super) struct Rolls {
    pub splash: bool,
    pub fissure: bool,
    pub collateral: bool,
    pub pillar: bool,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut roll = |node| {
        tree.proc(node, "")
            .is_some_and(|(chance, _)| dice.roll(chance))
    };
    let rolls = Rolls {
        splash: roll(SPLASH),
        fissure: roll(FISSURE),
        collateral: roll(COLLATERAL),
        pillar: roll(PILLAR),
    };
    cast(spawns, tree, rolls)
}

/// A cast whose rolls came up as `rolls` says.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: Rolls) -> Vec<Spawn> {
    let [marker, repeat] = spawns else {
        return spawns.to_vec();
    };
    let torrent = Torrent::of(tree, rolls);
    let ring = (0..torrent.n).flat_map(|i| torrent.object(marker, repeat, torrent.at(i)));
    let splash = Knock {
        lift: LIFT,
        landing: torrent.fissure,
    };
    let splashed = rolls
        .splash
        .then(|| torrent.markers(marker, repeat, torrent.dummy, splash));
    ring.chain(splashed.into_iter().flatten()).collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Marker,
    Tornado,
    Tsunami,
    Vortex,
}

struct Torrent {
    kind: Kind,
    size: f32,
    n: u32,
    torrents: u32,
    radius: f32,
    /// Watery Fissure's [139] / 100 when it came up.
    fissure: f32,
    /// What the cast's objects do to the dummy's height: [110] and [139] / 100.
    knock: Knock,
    life: u32,
    collateral: bool,
    /// The dummy from the cursor.
    dummy: [f32; 2],
}

impl Torrent {
    fn of(tree: &Tree, rolls: Rolls) -> Self {
        let count = |node| tree.own(node, COUNT).round().max(0.) as u32;
        let kind = if tree.learned(WHIRLPOOL) {
            Kind::Vortex
        } else if tree.learned(CHAOTIC) {
            Kind::Tsunami
        } else if rolls.pillar {
            Kind::Tornado
        } else {
            Kind::Marker
        };
        let base = if rolls.pillar && kind != Kind::Vortex {
            PILLAR_SIZE
        } else {
            SIZE
        };
        let area: f32 = [MIGHT, CHAOTIC, WHIRLPOOL]
            .iter()
            .map(|node| tree.own(node, AREA))
            .sum();
        let size = base * (1. + area * PERCENT);
        let n = 1 + count(STORM);
        let rolled = |came_up: bool, node, key| match tree.proc(node, key) {
            Some((_, effect)) if came_up => effect * PERCENT,
            _ => 0.,
        };
        let fissure = rolled(rolls.fissure, FISSURE, FISSURE_DAMAGE);
        let landing = fissure + tree.own(STORM_PILLAR, STORM_DAMAGE) * PERCENT;
        let lift = if tree.learned(STORM_PILLAR) {
            STORM_LIFT
        } else {
            0.
        };
        Self {
            kind,
            size,
            n,
            torrents: 1 + count(CURRENT),
            radius: if n > 1 {
                (RING * (1. + size)).floor()
            } else {
                0.
            },
            fissure,
            knock: Knock {
                lift,
                landing: if kind == Kind::Vortex { 0. } else { landing },
            },
            life: (LIFE * (1. + rolled(rolls.pillar, PILLAR, DURATION))).round() as u32,
            collateral: rolls.collateral,
            dummy: [0., TARGET_ABOVE],
        }
    }

    /// Where object `i` of the ring stands from the cursor.
    fn at(&self, i: u32) -> [f32; 2] {
        let angle = (360. / (self.n - 1).max(1) as f32 * (i as f32 - 1.)).to_radians();
        [self.radius * angle.cos(), -self.radius * angle.sin()]
    }

    /// The cast's object at `offset` from the cursor, with what it leaves.
    fn object(&self, marker: &Spawn, repeat: &Spawn, offset: [f32; 2]) -> Vec<Spawn> {
        let placed = Spawn {
            target: true,
            layout: vec![Placement { frame: 0, offset }],
            scale: Some([self.size; 2]),
            knock: self.knock,
            procs: self.chain(true),
            ..Spawn::default()
        };
        let exploded = Knock {
            lift: self.knock.lift.max(LIFT),
            ..self.knock
        };
        match self.kind {
            Kind::Marker => self.markers(marker, repeat, offset, exploded),
            Kind::Tornado => vec![Spawn {
                object: TORNADO.into(),
                life: Some(self.life),
                tick: TORNADO_TICK,
                on_end: vec![Spawn {
                    knock: Knock {
                        lift: TORNADO_LIFT,
                        ..self.knock
                    },
                    ..explosion(self.size)
                }],
                ..placed
            }],
            Kind::Tsunami => vec![Spawn {
                object: TSUNAMI.into(),
                heading: Some(TARGET_ABOVE.atan2(self.cursor()).to_degrees()),
                speed: WAVE_SPEED,
                accel: Some(Accel {
                    from: 0.,
                    step: WAVE_STEP,
                    rate: 0.,
                    steer: None,
                }),
                life: Some(WAVE_LIFE),
                procs: (placed.procs.iter().cloned())
                    .chain(self.left(marker, repeat, exploded))
                    .collect(),
                ..placed
            }],
            Kind::Vortex => vec![Spawn {
                object: VORTEX.into(),
                scale: Some([VORTEX_START; 2]),
                grow: Some(Grow {
                    step: VORTEX_GROWTH,
                    max: Some(self.size),
                    ..Grow::default()
                }),
                life: Some(self.life),
                fade: VORTEX_FADE,
                shrink: VORTEX_SHRINK,
                tick: VORTEX_TICK,
                on_end: self.drawn_in(repeat, offset).into_iter().collect(),
                ..placed
            }],
        }
    }

    /// A marker at `offset` of the cast's scale and its repeats, their explosions doing `knock`.
    fn markers(
        &self,
        marker: &Spawn,
        repeat: &Spawn,
        offset: [f32; 2],
        knock: Knock,
    ) -> Vec<Spawn> {
        let placed = |spawn: &Spawn, frame: u32| Spawn {
            layout: vec![Placement { frame, offset }],
            frame: 0,
            on_end: self.blasts(spawn, knock, true),
            ..spawn.clone()
        };
        let first = self.first(marker);
        let repeats = (1..=self.torrents).map(|k| placed(repeat, REPEAT_EVERY * k));
        std::iter::once(placed(&first, 0)).chain(repeats).collect()
    }

    /// The marker the tsunami's hit leaves on the enemy and its repeats.
    fn left(&self, marker: &Spawn, repeat: &Spawn, knock: Knock) -> Vec<Proc> {
        let made = |spawn: &Spawn, frame: u32| Proc {
            chance: 1.,
            spawn: Spawn {
                target: false,
                at_enemy: true,
                frame,
                on_end: self.blasts(spawn, knock, false),
                ..spawn.clone()
            },
            pull: None,
            once: true,
        };
        let first = self.first(marker);
        let repeats = (1..=self.torrents).map(|k| made(repeat, REPEAT_EVERY * k));
        std::iter::once(made(&first, 0)).chain(repeats).collect()
    }

    /// The first marker, exploding at the cast's scale.
    fn first(&self, marker: &Spawn) -> Spawn {
        let scaled = |end: &Spawn| Spawn {
            scale: Some([self.size; 2]),
            ..end.clone()
        };
        Spawn {
            scale: Some([self.size; 2]),
            on_end: marker.on_end.iter().map(scaled).collect(),
            ..marker.clone()
        }
    }

    /// The vortex's Destroy_0 marker on the dummy, when it is within half the vortex's sprite
    /// as the fade leaves it.
    fn drawn_in(&self, repeat: &Spawn, offset: [f32; 2]) -> Option<Spawn> {
        let end = self.size - VORTEX_SHRINK * VORTEX_FADE as f32;
        let [dx, dy] = [self.dummy[0] - offset[0], self.dummy[1] - offset[1]];
        let far = dx.hypot(dy);
        let reach = VORTEX_REACH * end.max(0.) + DUMMY_RADIUS as f32;
        let knock = Knock {
            lift: LIFT,
            landing: 0.,
        };
        (far <= reach).then(|| Spawn {
            target: false,
            layout: Vec::new(),
            frame: 0,
            aim: true,
            offset: far,
            on_end: self.blasts(repeat, knock, false),
            ..repeat.clone()
        })
    }

    /// The explosions `marker` leaves, doing `knock`, with Collateral Splash's chain if `chained`.
    fn blasts(&self, marker: &Spawn, knock: Knock, chained: bool) -> Vec<Spawn> {
        let blast = |end: &Spawn| Spawn {
            knock,
            procs: self.chain(chained),
            ..end.clone()
        };
        marker.on_end.iter().map(blast).collect()
    }

    /// Collateral Splash's chain on the enemy the first hit of an object carrying [394] finds,
    /// and the bomb it drops there as it ends.
    fn chain(&self, carries: bool) -> Vec<Proc> {
        let shreds = bomb_barrage::shreds([0.; 2], SHRED_REACH, 1., 1., None);
        let bomb = Spawn {
            object: BOMB.into(),
            ability: true,
            fall: Some(BOMB_FALL),
            on_end: std::iter::once(explosion(1.)).chain(shreds).collect(),
            ..Spawn::default()
        };
        let chain = Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            tick: CHAIN_TICK,
            life: Some(chain_end(CHAIN_BOUNCES, 0.)),
            on_end: vec![bomb],
            ..Spawn::default()
        };
        let proc = Proc {
            chance: 1.,
            spawn: chain,
            pull: None,
            once: true,
        };
        (self.collateral && carries)
            .then_some(proc)
            .into_iter()
            .collect()
    }

    /// The dummy's distance from the player, where the cursor is.
    fn cursor(&self) -> f32 {
        skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy)
    }
}

#[cfg(test)]
#[path = "torrent_parity_tests.rs"]
mod parity;
