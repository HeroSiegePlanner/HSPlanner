//! Redneck's Pipe Bombs (Sep 16 exe, TalentsRedneck case 93): n = 4 + Stacked Bag's 3r
//! Redneck_Pipe_Bomb_obj, one every 3 frames, along the aim turned by 0, +15, -15, … deg
//! (L0x102-L0x12a), each 1 + TNT Mass' 0.15r big (L0x100) and started 6 px under the player
//! (Alarm_0 L0x1d-L0x1e). A bomb blows up on the enemy it meets or at its fourth landing (Step
//! L0x17), its blast as big as the bomb (Destroy L0x5-L0xc).
//! - Splitting Explosive: the first frame a bomb's next step meets an enemy it rolls 4r % once
//!   (Step_1 L0x6-L0x7, cleared at L0x1e either way) for r bombs 12° apart round its way, flying
//!   1 px a frame, that pass enemies and blow up at their fourth landing (L0x9-L0x15).
//! - Fiery Infusion: a bomb's end leaves a Redneck_Fire_obj 0.75 (1 + 0.25r) big that burns 2 s
//!   for 1 + 0.45r of the hit (Destroy L0x1a-L0x23).
//! - Eat This throws one bomb (L0xf6) that bursts into 6r bombs 360 / 6r° apart from 0°, flying
//!   4 px a frame from 16 px up at 3 up, that pass enemies and blow up where they land (Destroy
//!   L0x2b-L0x39).
//! - Colossal Explosive throws one bomb, 1.25r bigger (L0xf9-L0xfb), that passes enemies and
//!   bounces on at 0.95 of its speed and 0.99 of its lift (Alarm_0 L0xb-L0xe, Step L0x19-L0x1a);
//!   each landing shrinks it by 0.35 and blows up with 0.9 of the last damage till it is gone
//!   (L0x1f-L0x27).
//! - Lowered Weight only changes how fast a bomb falls: Alarm_0 sets its speed from its gravity so
//!   it still lands on the cursor (L0x1a-L0x1c), and its bounces stay within 1 % as long.
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::lengthdir;
use crate::skill_scale::Grow;
use crate::skill_sim::{Fall, Placement, Spawn};

const BAG: &str = "stacked_bag";
const TNT: &str = "tnt_mass";
const SPLITTING: &str = "splitting_explosive";
const FIERY: &str = "fiery_infusion";
const EAT_THIS: &str = "eat_this";
const COLOSSAL: &str = "colossal_explosive";
const FLAME: &str = "Redneck_Fire_obj:Redneck_Oil_Flame_Small_spr";
const PERCENT: f32 = 0.01;
const BOMBS: u32 = 4;
const OFFSETS: [f32; 3] = [0., 15., -15.];
const STAGGER: u32 = 3;
const DROP: f32 = 6.;
const SPREAD: f32 = 12.;
const SPLIT_SPEED: f32 = 1.;
const MINI_SPEED: f32 = 4.;
const MINI_FALL: Fall = Fall {
    height: 16.,
    height_step: 0.,
    z_speed: 3.,
    gravity: 0.405,
};
const FLAME_SIZE: f32 = 0.75;
const FLAME_MAX: f32 = 1.;
const FLAME_STEP: f32 = 0.075;
const FLAME_FROM: u32 = 2;
const FLAME_LIFE: u32 = 120;
const FLAME_TICK: f32 = 36.;
const SHRINK: f32 = 0.35;
const WEAKER: f32 = 0.9;
const COLOSSAL_SPEED: f32 = 0.95;
const COLOSSAL_LIFT: f32 = 0.99;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [bomb] = spawns else {
        return spawns.to_vec();
    };
    let Some(bombs) = Bombs::new(bomb, tree) else {
        return spawns.to_vec();
    };
    let one = tree.learned(EAT_THIS) || tree.learned(COLOSSAL);
    let extra = tree.own(BAG, "projectile_count").round().max(0.) as u32;
    let count = if one { 1 } else { BOMBS + extra };
    (0..count).map(|i| bombs.thrown(i)).collect()
}

/// What every bomb of a use carries: its size, its blast and what its end leaves.
struct Bombs<'a> {
    bomb: &'a Spawn,
    blast: &'a Spawn,
    size: f32,
    flame: Option<Spawn>,
    split: Option<(f32, u32)>,
    minis: u32,
    colossal: bool,
}

impl<'a> Bombs<'a> {
    fn new(bomb: &'a Spawn, tree: &Tree) -> Option<Self> {
        let blast = bomb.on_end.first()?;
        let size = 1.
            + (tree.own(TNT, "projectile_size") + tree.own(COLOSSAL, "projectile_size")) * PERCENT;
        let split = (tree.proc(SPLITTING, "projectile_count"))
            .map(|(chance, count)| (chance, count.round() as u32))
            .filter(|&(chance, count)| chance > 0. && count > 0);
        Some(Self {
            bomb,
            blast,
            size,
            flame: tree.learned(FIERY).then(|| flame(tree)),
            split,
            minis: tree.own(EAT_THIS, "projectile_count").round() as u32,
            colossal: tree.learned(COLOSSAL),
        })
    }

    /// The `i`-th bomb of the use.
    fn thrown(&self, i: u32) -> Spawn {
        let heading = OFFSETS[i as usize % OFFSETS.len()];
        let [x, y] = lengthdir(self.bomb.offset, heading);
        let thrown = Spawn {
            layout: vec![Placement {
                frame: STAGGER * i,
                offset: [x, y + DROP],
            }],
            heading: Some(heading),
            scale: Some([self.size; 2]),
            ..self.bomb.clone()
        };
        if self.colossal {
            return self.colossal(thrown, heading);
        }
        Spawn {
            on_end: self.ends(Some(self.size)),
            on_touch: self.touch(heading),
            ..thrown
        }
    }

    /// What a bomb leaves where it ends: its blast `size` big, when it has one, Fiery Infusion's
    /// flame and Eat This' bombs.
    fn ends(&self, size: Option<f32>) -> Vec<Spawn> {
        let blast = size.map(|size| self.blast(size, 1.));
        let minis = (0..self.minis).map(|i| Spawn {
            heading: Some(360. * i as f32 / self.minis as f32),
            speed: MINI_SPEED,
            fall: Some(MINI_FALL),
            hops: None,
            ends_on_contact: false,
            layout: Vec::new(),
            scale: None,
            on_end: vec![self.blast(1., 1.)],
            ..self.bomb.clone()
        });
        (blast.into_iter())
            .chain(self.flame.clone())
            .chain(minis)
            .collect()
    }

    /// Splitting Explosive's roll when a bomb heading `heading` first meets an enemy.
    fn touch(&self, heading: f32) -> Vec<Spawn> {
        let split = self
            .split
            .map(|(chance, count)| self.split(heading, chance, count));
        split.into_iter().collect()
    }

    /// The roll a bomb heading `heading` makes a step before it meets an enemy, for `count`
    /// bombs fanned round its way from where it was.
    fn split(&self, heading: f32, chance: f32, count: u32) -> Spawn {
        let middle = (count - 1) as f32 / 2.;
        let bombs = (0..count).map(|i| Spawn {
            heading: Some(heading + (i as f32 - middle) * SPREAD),
            speed: SPLIT_SPEED,
            ends_on_contact: false,
            layout: Vec::new(),
            scale: None,
            on_end: vec![self.blast(1., 1.)],
            ..self.bomb.clone()
        });
        Spawn {
            object: self.bomb.object.clone(),
            ability: true,
            chance: Some(chance),
            heading: Some(heading),
            offset: -self.bomb.speed,
            scale: Some([0.; 2]),
            life: Some(0),
            on_end: bombs.collect(),
            ..Spawn::default()
        }
    }

    /// The colossal bomb: it bounces on, blowing up at each landing, smaller and weaker, until
    /// it is gone.
    fn colossal(&self, thrown: Spawn, heading: f32) -> Spawn {
        let Some((hops, lift)) = self.bomb.hops.as_deref().zip(self.bomb.fall) else {
            return thrown;
        };
        let sizes: Vec<f32> = (1..)
            .map(|k| self.size - SHRINK * k as f32)
            .take_while(|size| *size > 0.)
            .collect();
        let hops = Hops {
            count: sizes.len() as u32,
            lifts: (1..=sizes.len())
                .map(|k| lift.z_speed * COLOSSAL_LIFT.powi(k as i32))
                .collect(),
            keeps: Some(COLOSSAL_SPEED),
            lands: (sizes.iter().zip(1..))
                .map(|(&size, k)| vec![self.blast(size, WEAKER.powi(k))])
                .collect(),
            ..hops.clone()
        };
        Spawn {
            ends_on_contact: false,
            hops: Some(Box::new(hops)),
            on_end: self.ends(None),
            on_touch: self.touch(heading),
            ..thrown
        }
    }

    fn blast(&self, size: f32, share: f32) -> Spawn {
        Spawn {
            scale: Some([size; 2]),
            share: (share < 1.).then_some(share),
            ..self.blast.clone()
        }
    }
}

/// Fiery Infusion's flame: 0.75 (1 + AOE) big, growing to 1 if smaller, burning 2 s for
/// 1 + 0.45r of the hit and then shrinking away.
fn flame(tree: &Tree) -> Spawn {
    let size = FLAME_SIZE * (1. + tree.own(FIERY, "area_of_effect") * PERCENT);
    let max = size.max(FLAME_MAX);
    Spawn {
        object: FLAME.into(),
        scale: Some([size; 2]),
        grow: Some(Grow {
            step: FLAME_STEP,
            max: Some(max),
            ..Grow::default()
        }),
        active_from: Some(FLAME_FROM),
        life: Some(FLAME_LIFE),
        fade: (max / FLAME_STEP).ceil() as u32,
        shrink: FLAME_STEP,
        tick: FLAME_TICK,
        share: Some(1. + tree.own(FIERY, "fire_skill_damage") * PERCENT),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "pipe_bombs_parity_tests.rs"]
mod parity;
