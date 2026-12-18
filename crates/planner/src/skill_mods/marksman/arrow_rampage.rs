//! Marksman's Arrow Rampage: TalentsMarksman case 44 (Sep 16 exe 0x14629b480) makes a
//! Marksman_Arrow_Rampage_Controller_obj on the player, on the cursor with Marked for Destruction,
//! holding skillAmount floor(40 × (1 + Marked's 15r %)), skillRadius 400 × (1 + Fiery Rain's 35r %),
//! [374] Exploding Arrowhead's 0.1r (Blast Wave's 0.2r on top, only inside that branch) and the
//! node rolls. Its Step_0 (0x148857820) ticks from its first Step every 0.04 s (2.4 frames counted
//! down: frames 1 + 4i), each tick a Marksman_Arrow_Rampage_obj skillRadius / 2 −
//! irandom(skillRadius) px across the aim and 128 px back, flying the aim and rolling Bigger is
//! Better, Spinning Shrapnel, Tricky Tactics and Arrow Mayhem; with Marked four, 260 px round the
//! cursor 90° apart with the same spread and 128 px back, each flying at the cursor and ending
//! within 16 px of it (Step_0), rolling Spinning Shrapnel only. The arrow moves 16 px a frame from
//! its parent's Begin Step, its Step checking hits first, and flies on through what it hits;
//! ProjectileCollision03 (0x14517de80) ends it as it makes, on the enemy, Exploding Arrowhead's
//! Explosion_Item_obj 1.5 × [374] big (case 374), Spinning Shrapnel's shard falling into a 1.75
//! big blast (371) or Arrow Mayhem's 2r turret arrows 360/n·i° off its flight at 45r % of the hit
//! (372); hitboxCollisionTrickShot (0x143d55350) leaves Tricky Tactics' chain, 3r jumps of 30r %.
//! XPR's extra arrows and the arrows' trail images are left out.
//! An arrow holding only Tricky Tactics' chain ends at its hit, as the sim makes a chain
//! only off an end; the game's flies on, which a lone dummy can't tell apart.
use super::{around, turret_arrow};
use crate::skill_chain::Chain;
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::flight;
use crate::skill_mods::pyro::{self, irandom, lengthdir, sure, toward};
use crate::skill_sim::{self, Fall, Spawn};

const SKILL: &str = "arrow_rampage";
const SHRAPNEL: &str = "spinning_shrapnel";
const BIGGER: &str = "bigger_is_better";
const EXPLODING: &str = "exploding_arrowhead";
const BLAST_WAVE: &str = "blast_wave";
const MARKED: &str = "marked_for_destruction";
const TRICKY: &str = "tricky_tactics";
const MAYHEM: &str = "arrow_mayhem";
const FIERY: &str = "fiery_rain_of_arrows";
const AREA: &str = "area_of_effect";
const PERCENT: f32 = 0.01;
/// Casts averaged over: each lays its arrows out and rolls them anew.
pub(super) const CASTS: u64 = 8;
const ARROWS: f32 = 40.;
const RADIUS: f32 = 400.;
const FIRST_TICK: u32 = 1;
const TICK_EVERY: u32 = 4;
const BACK: f32 = 128.;
const ARROW: &str = "Marksman_Arrow_Rampage_obj";
const SPEED: f32 = 16.;
/// Its Step checks hits before the frame's motion, which its parent's Begin Step starts a frame
/// after it is made; alarm[1] shows it at the same age.
const STILL: u32 = 2;
/// destroyTimer: 2 s.
const LIFE: u32 = 120;
const SIDES: u32 = 4;
const SIDE_TURN: f32 = 90.;
const SIDE_OUT: f32 = 260.;
const ACROSS: f32 = 90.;
const BLAST_SIZE: f32 = 1.5;
/// Marksman_Arrow_Rampage_Shrapnel_obj Create_0: yy 32, zSpeed 12, gravity 0.3, 0.75 big; its
/// Destroy_0 explodes it 1.75 big with Marksman_Explosion_spr.
const SHARD: &str = "Marksman_Arrow_Rampage_Shrapnel_obj";
const SHARD_FALL: Fall = Fall {
    height: 32.,
    height_step: 0.,
    z_speed: 12.,
    gravity: 0.3,
};
const SHARD_SCALE: f32 = 0.75;
const SHARD_BLAST: &str = "Explosion_Item_obj:Marksman_Explosion_spr";
const SHARD_BLAST_SIZE: f32 = 1.75;
const CHAIN: &str = "Marksman_Trick_Shot_obj";
/// The chain clears its single-hit list at every jump, as Trickshot's does.
const CHAIN_TICK: f32 = 1.;
const MAYHEM_ARROW: &str = "Marksman_Turret_Arrow_obj:Marksman_Rampage_spr";

pub(super) fn apply(_: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let cast = Cast::new(tree);
    let mut dice = Dice::of_cast(tree.cast);
    (0..cast.ticks)
        .flat_map(|tick| cast.tick(FIRST_TICK + TICK_EVERY * tick, &mut dice))
        .collect()
}

/// A node's roll on each arrow: its chance, how many it makes and their share of the hit.
#[derive(Clone, Copy)]
struct Odds {
    chance: f32,
    count: u32,
    share: f32,
}

/// What one arrow's rolls came up with.
#[derive(Clone, Copy, Default)]
struct Rolls {
    big: bool,
    shrapnel: bool,
    tricky: bool,
    mayhem: bool,
}

/// One cast's controller: its arrows, their spread and what each rolls.
struct Cast {
    ticks: u32,
    radius: f32,
    marked: bool,
    aim: f32,
    cursor: [f32; 2],
    dummy: [f32; 2],
    /// [374]: Exploding Arrowhead's blast size, 0 unlearned.
    blast: f32,
    /// Bigger is Better's chance and size.
    big: Option<(f32, f32)>,
    shrapnel: f32,
    tricky: Option<Odds>,
    mayhem: Option<Odds>,
}

impl Cast {
    fn new(tree: &Tree) -> Self {
        let more = tree.own(MARKED, "skill_duration");
        let wider = tree.own(FIERY, AREA);
        let blast = if tree.learned(EXPLODING) {
            (tree.own(EXPLODING, AREA) + tree.own(BLAST_WAVE, AREA)) * PERCENT
        } else {
            0.
        };
        let cursor = pyro::cursor(SKILL);
        let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
        Self {
            ticks: (ARROWS * (100. + more) / 100.).floor() as u32,
            radius: RADIUS * (100. + wider) / 100.,
            marked: tree.learned(MARKED),
            aim: toward([0., 0.], cursor),
            cursor,
            dummy: [dummy, 0.],
            blast,
            big: (tree.proc(BIGGER, "projectile_size"))
                .map(|(chance, size)| (chance, 1. + size * PERCENT)),
            shrapnel: tree
                .proc(SHRAPNEL, "of_total_damage")
                .map_or(0., |(c, _)| c),
            tricky: odds(tree, TRICKY, "of_total_damage", "projectile_bounces"),
            mayhem: odds(tree, MAYHEM, "arcane_skill_damage", "projectile_count"),
        }
    }

    /// One tick's arrows made on `frame`.
    fn tick(&self, frame: u32, dice: &mut Dice) -> Vec<Spawn> {
        if !self.marked {
            let off = self.off(dice);
            return vec![self.arrow(frame, off, self.roll(dice))];
        }
        (0..SIDES)
            .map(|side| {
                let off = self.off(dice);
                let rolls = Rolls {
                    shrapnel: dice.roll(self.shrapnel),
                    ..Rolls::default()
                };
                self.marked_arrow(frame, side, off, rolls)
            })
            .collect()
    }

    /// skillRadius / 2 − irandom(skillRadius) px across the aim.
    fn off(&self, dice: &mut Dice) -> f32 {
        self.radius * 0.5 - irandom(dice, self.radius as u32)
    }

    fn roll(&self, dice: &mut Dice) -> Rolls {
        Rolls {
            big: self.big.is_some_and(|(chance, _)| dice.roll(chance)),
            shrapnel: dice.roll(self.shrapnel),
            tricky: self.tricky.is_some_and(|odds| dice.roll(odds.chance)),
            mayhem: self.mayhem.is_some_and(|odds| dice.roll(odds.chance)),
        }
    }

    /// A plain tick's arrow `off` px across the aim from the player, flying the aim.
    fn arrow(&self, frame: u32, off: f32, rolls: Rolls) -> Spawn {
        let start = self.spread([0., 0.], off);
        self.flying(frame, start, self.aim, LIFE, rolls)
    }

    /// Marked's arrow from `side` round the cursor, flying at it until within 16 px of it.
    fn marked_arrow(&self, frame: u32, side: u32, off: f32, rolls: Rolls) -> Spawn {
        let [x, y] = lengthdir(SIDE_OUT, SIDE_TURN * side as f32);
        let start = self.spread([self.cursor[0] + x, self.cursor[1] + y], off);
        let gap = (self.cursor[0] - start[0]).hypot(self.cursor[1] - start[1]);
        let life = (gap / SPEED).floor() as u32 + STILL;
        self.flying(frame, start, toward(start, self.cursor), life, rolls)
    }

    /// `off` px across the aim from `centre` and 128 px back along it.
    fn spread(&self, centre: [f32; 2], off: f32) -> [f32; 2] {
        let [x, y] = lengthdir(off, self.aim + ACROSS);
        let [bx, by] = lengthdir(BACK, self.aim);
        [centre[0] + x - bx, centre[1] + y - by]
    }

    /// An arrow from `start` flying `heading`, its hit making what [374] and its rolls hold.
    fn flying(&self, frame: u32, start: [f32; 2], heading: f32, life: u32, rolls: Rolls) -> Spawn {
        let procs: Vec<_> = self.made(rolls, heading).into_iter().map(sure).collect();
        let chain = self.tricky.filter(|_| rolls.tricky).map(chain);
        Spawn {
            object: ARROW.into(),
            frame,
            orbit: Some(flight(start, heading, SPEED, STILL)),
            active_from: Some(STILL),
            life: Some(life),
            scale: (self.big).filter(|_| rolls.big).map(|(_, size)| [size; 2]),
            ends_on_contact: !procs.is_empty() || chain.is_some(),
            procs,
            chain,
            ..Spawn::default()
        }
    }

    /// PC03's objects on the enemy an arrow flying `heading` hits: blast, shard and Mayhem's arrows.
    fn made(&self, rolls: Rolls, heading: f32) -> Vec<Spawn> {
        let blast = (self.blast > 0.).then(|| Spawn {
            at_enemy: true,
            ..pyro::blast(BLAST_SIZE * self.blast)
        });
        let mayhem = self.mayhem.filter(|_| rolls.mayhem).map(|odds| {
            around(odds.count).map(move |turn| Spawn {
                object: MAYHEM_ARROW.into(),
                share: Some(odds.share),
                ..turret_arrow(self.dummy, heading + turn)
            })
        });
        let shard = rolls.shrapnel.then(shard);
        blast
            .into_iter()
            .chain(shard)
            .chain(mayhem.into_iter().flatten())
            .collect()
    }
}

/// A node's chance and share off `share`, and its count off `count`.
fn odds(tree: &Tree, node: &str, share: &str, count: &str) -> Option<Odds> {
    let (chance, share) = tree.proc(node, share)?;
    let (_, count) = tree.proc(node, count)?;
    Some(Odds {
        chance,
        count: count.round() as u32,
        share: share * PERCENT,
    })
}

/// Spinning Shrapnel's shard on the enemy, falling where it is made into its blast.
fn shard() -> Spawn {
    let blast = Spawn {
        object: SHARD_BLAST.into(),
        ..pyro::blast(SHARD_BLAST_SIZE)
    };
    Spawn {
        object: SHARD.into(),
        at_enemy: true,
        ability: true,
        scale: Some([SHARD_SCALE; 2]),
        fall: Some(SHARD_FALL),
        on_end: vec![blast],
        ..Spawn::default()
    }
}

/// Tricky Tactics' chain off the enemy the arrow hits.
fn chain(odds: Odds) -> Box<Chain> {
    Box::new(Chain {
        bounces: odds.count,
        spawn: Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            tick: CHAIN_TICK,
            share: Some(odds.share),
            ..Spawn::default()
        },
        snaps: false,
        carrier_hits: false,
    })
}

#[cfg(test)]
#[path = "arrow_rampage_parity_tests.rs"]
mod parity;
