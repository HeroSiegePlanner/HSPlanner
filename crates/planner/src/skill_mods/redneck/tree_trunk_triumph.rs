//! Redneck's Tree Trunk Triumph (Sep 16 exe, TalentsRedneck case 109): each
//! Redneck_Tree_Trunk_Triumph_obj falls along its way, and its Step_0 makes a Hitbox_obj with
//! Redneck_Tree_Fall_Mask_spr (a 290 × 82 box, sepMasks 0, colliding turned)
//! 45 frames after it lands (L0x10-L0x18), with the tree's scale.
//! - Stack of Trunks: r more trees 10° apart round the aim, each 32 px out (L0x4b6-L0x4c9).
//! - Sequoia: scale × (1 + 0.2r) (L0x47a, L0x4b4). Giant Red Tree: every third cast scale × 2.5
//!   (playerEffect[266], L0x499-L0x4a4).
//! - Heavy Fall: 4r % a cast, for every tree of it (L0x48c, L0x4d1). As the hitbox is made, a
//!   Heavy_Fall_obj 96 px on with numb 5 and the tree's scale (Step_0 L0x46-L0x57); when its
//!   image_index is 3 each makes one more 48 × its scale px on with numb one fewer and then stops
//!   (fuckThis, Heavy_Fall Step_0 L0x6-L0x1c), keeping Create's 1.25: six pieces.
//! - Splitting Fall: 8 discs 40 px apart along the tree (L0x73-L0x88), each 2 px a frame for 1.5 s
//!   along the tree's way − 25 + irandom(50)°, ended by the first enemy it touches, where it leaves
//!   a Redneck_Tree_Trunk_Triumph_Chain_obj of 4r jumps (projEffect[460]).
//! - Falling Forest: 8r more trees round the cursor, the i-th at floor((12 − 0.3i)·i) px along
//!   the aim + 30i°, falling that way from 250 + 40i px up (L0x4ab-L0x4af, L0x4c6-L0x4c7,
//!   L0x4e0-L0x4e1) at gravityPower 1 (Player_Ability_Parent_obj Create_0 L0x59).
//! - Sudden Treefall's tree falls on the second nearest enemy (instance_nth_nearest(…, 2),
//!   L0x5b-L0x5d), which a lone dummy does not have.
//! - Splinters' bleed, Sticking Splinters' damage over time on them, Treefall's stun, Heavy
//!   Trunk's and Skillfull Fall's damage, Maiming Collision's break and Clear the Way's movement
//!   leave the trees' hits as they are.
use crate::skill_chain::Chain;
use crate::skill_effects::Dice;
use crate::skill_mods::Tree;
use crate::skill_mods::pyro::{irandom, lengthdir, toward};
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "tree_trunk_triumph";
const SEQUOIA: &str = "sequoia";
const HEAVY_FALL: &str = "heavy_fall";
const STACK: &str = "stack_of_trunks";
const GIANT: &str = "giant_red_tree";
const SPLITTING: &str = "splitting_fall";
const FOREST: &str = "falling_forest";
const PERCENT: f32 = 0.01;
pub(super) const CASTS: u64 = 6;
const HITBOX: &str = "Hitbox_obj:Redneck_Tree_Fall_Mask_spr";
const HEAVY: &str = "Redneck_Tree_Trunk_Triumph_Heavy_Fall_obj";
const DISC: &str = "Redneck_Tree_Trunk_Triumph_Splitting_Fall_obj";
const CHAIN: &str = "Redneck_Tree_Trunk_Triumph_Chain_obj";
const FAN_STEP: f32 = 10.;
const GIANT_EVERY: u64 = 3;
const GIANT_SCALE: f32 = 2.5;
const FOREST_TURN: f32 = 30.;
const FOREST_SPREAD: f32 = 12.;
const FOREST_TIGHTEN: f32 = 0.3;
const FOREST_HEIGHT: f32 = 250.;
const FOREST_HEIGHT_STEP: f32 = 40.;
const GRAVITY: f32 = 1.;
const HEAVY_REACH: f32 = 96.;
const HEAVY_NUMB: u32 = 5;
const HEAVY_STEP: f32 = 48.;
const HEAVY_SCALE: f32 = 1.25;
/// Redneck_Explosion_spr at 30 fps from age 1: image_index is 3 at age 8, its 9 frames end at 19.
const HEAVY_NEXT: u32 = 8;
const HEAVY_LIFE: u32 = 19;
const DISCS: u32 = 8;
const DISC_STEP: f32 = 40.;
const DISC_SPREAD: u32 = 25;
const DISC_SPEED: f32 = 2.;
const DISC_LIFE: u32 = 90;
const CHAIN_TICK: f32 = 1.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, None)
}

/// A cast whose Heavy Fall roll comes up `lucky`.
#[cfg(test)]
pub(super) fn apply_rolled(spawns: &[Spawn], tree: &Tree, lucky: bool) -> Vec<Spawn> {
    cast(spawns, tree, Some(lucky))
}

fn cast(spawns: &[Spawn], tree: &Tree, lucky: Option<bool>) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let roll = dice.unit();
    let chance = tree
        .proc(HEAVY_FALL, "of_total_damage")
        .map(|(chance, _)| chance);
    let heavy = chance.is_some_and(|chance| lucky.unwrap_or(roll < chance));
    let (Some(fx), [trunk, hitbox]) = (skill_sim::skill(SKILL), spawns) else {
        return spawns.to_vec();
    };
    let (Some(planted), Some(hit)) = (trunk.layout.first(), hitbox.layout.first()) else {
        return spawns.to_vec();
    };
    let aim = toward([0., 0.], planted.offset);
    let out = planted.offset[0].hypot(planted.offset[1]);
    let felling = Felling::new(tree, heavy, [aim, out, fx.dummy], hit.frame);
    (0..felling.count)
        .flat_map(|i| felling.felled(trunk, hitbox, i, &mut dice))
        .collect()
}

/// The cast's trees as case 109 sets them up.
struct Felling {
    aim: f32,
    cursor: [f32; 2],
    /// px from the player each tree stands, along its way.
    out: f32,
    count: u32,
    forest: bool,
    scale: f32,
    heavy: bool,
    bounces: u32,
    /// Frames from a tree's landing to its hitbox.
    hit: u32,
}

impl Felling {
    /// Takes the aim, how far out the base tree stands and how far off the cursor is.
    fn new(tree: &Tree, heavy: bool, [aim, out, cursor]: [f32; 3], hit: u32) -> Self {
        let count = |node| tree.own(node, "projectile_count").round().max(0.) as u32;
        let giant = tree.learned(GIANT) && (tree.cast + 1).is_multiple_of(GIANT_EVERY);
        let giant = if giant { GIANT_SCALE } else { 1. };
        let sequoia = 1. + tree.own(SEQUOIA, "projectile_size") * PERCENT;
        Self {
            aim,
            cursor: lengthdir(cursor, aim),
            out,
            count: 1 + count(STACK) + count(FOREST),
            forest: tree.learned(FOREST),
            scale: giant * sequoia,
            heavy,
            bounces: tree.own(SPLITTING, "projectile_bounces").round().max(0.) as u32,
            hit,
        }
    }

    /// Where the `i`-th tree stands, the way it falls and how high it starts.
    fn place(&self, i: u32) -> ([f32; 2], f32, f32) {
        let k = i as f32;
        if self.forest {
            let way = self.aim + FOREST_TURN * k;
            let reach = ((FOREST_SPREAD - FOREST_TIGHTEN * k) * k).floor();
            let height = FOREST_HEIGHT + FOREST_HEIGHT_STEP * k;
            return (add(self.cursor, lengthdir(reach, way)), way, height);
        }
        let n = self.count as f32;
        let way = if self.count > 1 {
            self.aim - FAN_STEP * n / 2. + FAN_STEP * k + FAN_STEP / 2.
        } else {
            self.aim
        };
        (lengthdir(self.out, way), way, 0.)
    }

    /// The `i`-th tree, its hitbox and what its fall makes.
    fn felled(&self, trunk: &Spawn, hitbox: &Spawn, i: u32, spread: &mut Dice) -> Vec<Spawn> {
        let (at, way, height) = self.place(i);
        let landed = landing(height);
        let hit = self.hit + landed;
        let fall = (height > 0.).then_some(Fall {
            height,
            gravity: GRAVITY,
            ..Fall::default()
        });
        let standing = Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: at,
            }],
            heading: Some(way),
            scale: Some([self.scale; 2]),
            life: trunk.life.map(|life| life + landed),
            fall,
            ..trunk.clone()
        };
        let strike = Spawn {
            object: HITBOX.into(),
            layout: vec![Placement {
                frame: hit,
                offset: at,
            }],
            heading: Some(way),
            scale: Some([self.scale; 2]),
            ..hitbox.clone()
        };
        let pieces = self.heavy.then(|| self.heavy_fall(at, way, hit));
        let discs = (self.bounces > 0).then(|| self.discs(at, way, hit, spread));
        [standing, strike]
            .into_iter()
            .chain(pieces.into_iter().flatten())
            .chain(discs.into_iter().flatten())
            .collect()
    }

    /// Heavy Fall's six pieces along the tree's way.
    fn heavy_fall(&self, at: [f32; 2], way: f32, hit: u32) -> Vec<Spawn> {
        let reach = |k: u32| match k {
            0 => HEAVY_REACH,
            _ => HEAVY_REACH + HEAVY_STEP * (self.scale + HEAVY_SCALE * (k - 1) as f32),
        };
        (0..=HEAVY_NUMB)
            .map(|k| Spawn {
                object: HEAVY.into(),
                layout: vec![Placement {
                    frame: hit + HEAVY_NEXT * k,
                    offset: add(at, lengthdir(reach(k), way)),
                }],
                scale: Some([if k == 0 { self.scale } else { HEAVY_SCALE }; 2]),
                life: Some(HEAVY_LIFE),
                ..Spawn::default()
            })
            .collect()
    }

    /// Splitting Fall's discs, each leaving its chain on the enemy it touches.
    fn discs(&self, at: [f32; 2], way: f32, hit: u32, spread: &mut Dice) -> Vec<Spawn> {
        let chain = Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            tick: CHAIN_TICK,
            ..Spawn::default()
        };
        (0..DISCS)
            .map(|j| Spawn {
                object: DISC.into(),
                layout: vec![Placement {
                    frame: hit,
                    offset: add(at, lengthdir(DISC_STEP * j as f32, way)),
                }],
                heading: Some(way - DISC_SPREAD as f32 + irandom(spread, 2 * DISC_SPREAD)),
                faces: Some(0.),
                speed: DISC_SPEED,
                life: Some(DISC_LIFE),
                scale: Some([self.scale; 2]),
                ends_on_contact: true,
                chain: Some(Box::new(Chain {
                    bounces: self.bounces,
                    spawn: chain.clone(),
                    snaps: false,
                    carrier_hits: false,
                })),
                ..Spawn::default()
            })
            .collect()
    }
}

/// Frames a tree `height` px up takes to land, gravity pulling it from its first Step.
fn landing(height: f32) -> u32 {
    let fallen = |n: u32| GRAVITY * (n * (n + 1)) as f32 / 2.;
    (0..).find(|&n| fallen(n) >= height).unwrap_or(0)
}

fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

#[cfg(test)]
#[path = "tree_trunk_triumph_parity_tests.rs"]
mod parity;
