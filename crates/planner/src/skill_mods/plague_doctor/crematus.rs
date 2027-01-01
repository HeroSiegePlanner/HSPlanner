//! Plague Doctor's Crematus: TalentsPlagueDoctor case 283 (Sep 16 exe, L0x2de-L0x36d). Without
//! Toxin Container its Plague_Doctor_Crematus_Controller_obj (Step_0) makes floor(12 (1 + Gas
//! Cylinder's 25r %)) Plague_Doctor_Crematus_obj 7 frames apart, each glued to the player 16 px out
//! along the facing and 4.5 × (1 + Farflames' 30r %) px further each frame, 0.75 × (1 +
//! Toxiamplified Alveoli's 15r % + Farflames' 25r % + Unstable Contamination's 30r %) big, halved by
//! Spiraling Cremation, and growing 0.025 a frame. Trifurcate Blow's cast roll adds a flame 30° to
//! either side dealing 15r % (L0x5d, L0xa0); Spiraling Cremation turns the flames round the player
//! instead, 4.5 × (1 + Farflames) ° a frame from 8 px out, widening 1.25r px a frame for 2.85 s
//! (L0x8f-L0x98). Unstable Contamination makes a cloud on the player every 30 frames from frame 15
//! instead (L0x5-L0x2b). Toxin Container lobs Plague_Doctor_Crematus_Container_obj at the cursor
//! instead (L0x34f): landed, its Alarm_1, every 13 frames from frame 17, shoots a flame at dirChange,
//! 35° further each shot, and its Destroy_0 explodes it 1.75 × its scale. Engulfing Pyre's roll on
//! a hit leaves a pyre on the enemy (ProjectileCollision16 case 750); Bursting Pustules stacks the
//! enemy up to 15, and the hit that finds 15 bursts ten pustules (case 751).
use super::toxic_flask::flight;
use crate::hitbox;
use crate::skill_effects::{Dice, Proc, Stacks};
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "crematus";
const GAS: &str = "gas_cilynder";
const TRIFURCATE: &str = "trifurcate_blow";
const ALVEOLI: &str = "toxiamplified_alveoli";
const PYRE: &str = "engulfing_pyre";
const PUSTULES: &str = "bursting_pustules";
const SPIRALING: &str = "spiraling_cremation";
const FARFLAMES: &str = "farflames";
const CONTAMINATION: &str = "unstable_contamination";
const CONTAINER: &str = "toxin_container";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
const FLAMES: f32 = 12.;
const EVERY: u32 = 7;
const SIDES: [f32; 2] = [-30., 30.];
const SPIRAL_SIZE: f32 = 0.5;
const SPIRAL_RADIUS: f32 = 8.;
const SPIRAL_WIDENS: f32 = 1.25;
/// Frames a spiralling flame lives past a streaming one: 2.85 s against 0.55 s.
const SPIRAL_LONGER: u32 = 138;
/// Unstable Contamination's cloud: the flame object on the player, half the flames' size, growing
/// 0.01 a frame for 1 s and re-hitting every 30 frames (Step_0 L0x1b-L0x26).
const CLOUD: &str = "Plague_Doctor_Crematus_obj:Contamination";
const CLOUD_FIRST: u32 = 15;
const CLOUD_EVERY: u32 = 30;
const CLOUD_SIZE: f32 = 0.5;
const CLOUD_GROW: f32 = 0.01;
const CLOUD_LIFE: u32 = 60;
const CLOUD_TICK: f32 = 30.;
/// Frames of the channel the preview holds.
const CHANNEL_SHOWN: u32 = 240;
/// Plague_Doctor_Crematus_Pyre_obj: 2.5 s, re-hitting every 0.5 s, from 0.05 (Alarm_0) growing
/// 0.075 a frame to its scale, its alpha 0.05 a frame lower once it fades (Create_0, Step_0).
const PYRE_OBJ: &str = "Plague_Doctor_Crematus_Pyre_obj";
const PYRE_LIFE: u32 = 150;
const PYRE_FADE: u32 = 20;
const PYRE_TICK: f32 = 30.;
const PYRE_FROM: f32 = 0.05;
const PYRE_GROW: f32 = 0.075;
/// Bursting Pustules: ten Plague_Doctor_Crematus_Bursting_Pustules_obj 36° apart from the enemy,
/// 8 px a frame for 0.65 s, 1 + 0.45r big and dealing 1 + 1.875r, one singleHitPackId between them.
const PUSTULE: &str = "Plague_Doctor_Crematus_Bursting_Pustules_obj";
const STACKS: u32 = 15;
const PIECES: u32 = 10;
const PIECE_SPEED: f32 = 8.;
const PIECE_LIFE: u32 = 39;
const PIECE_SCALE: f32 = 0.45;
const PIECE_SHARE: f32 = 1.875;
/// Pyres and bursts made by the hits of what pyres and bursts make, this deep.
const CHAINED: u32 = 2;
/// Plague_Doctor_Crematus_Container_obj (Create_0): thrown from yy 14 with zSpeed 6 under gravity
/// 0.25; it lives 3 s (1 + Toxin Container's 25r %), shooting at frame 17 and every 13 frames after
/// (Shaman_Totem_Parent_obj Step_0, Player_Sentry_Parent_obj Alarm_8's 0.2 s floor), each flame
/// 6 px out (Alarm_1 L0x20).
const CONTAINER_OBJ: &str = "Plague_Doctor_Crematus_Container_obj";
const THROW: Fall = Fall {
    height: 14.,
    height_step: 0.,
    z_speed: 6.,
    gravity: 0.25,
};
const CONTAINER_LIFE: f32 = 180.;
const FIRST_SHOT: u32 = 17;
const SHOT_EVERY: u32 = 13;
const SHOT_TURN: f32 = 35.;
const SHOT_OUT: f32 = 6.;
/// The height under which the container has landed.
const LANDED: f32 = 1e-3;
const BLAST: &str = "Explosion_Item_obj";
const BLAST_SCALE: f32 = 1.75;
const BLAST_FROM: u32 = 4;
const BLAST_LIFE: u32 = 30;
/// A turn of casts: every count of Bursting Pustules stacks a cast may find.
pub(super) const CASTS: u64 = STACKS as u64 + 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, tripled(tree), stacks_before(spawns, tree))
}

/// Frames Unstable Contamination's channel is shown before the next use takes over.
pub(super) fn held_frames(tree: &Tree) -> Option<u32> {
    (tree.learned(CONTAMINATION) && !tree.learned(CONTAINER)).then_some(CHANNEL_SHOWN)
}

/// Whether the cast's Trifurcate Blow roll comes up (L0x307).
fn tripled(tree: &Tree) -> bool {
    tree.proc(TRIFURCATE, "of_total_damage")
        .is_some_and(|(chance, _)| Dice::of_cast(tree.cast).roll(chance))
}

/// The cast's spawns, its Trifurcate Blow roll `tripled`, `from` Bursting Pustules stacks left on
/// the enemy by the casts before it.
fn cast(spawns: &[Spawn], tree: &Tree, tripled: bool, from: u32) -> Vec<Spawn> {
    let [flame] = spawns else {
        return spawns.to_vec();
    };
    let Some(orbit) = flame.orbit else {
        return spawns.to_vec();
    };
    let made = Made::new(flame, orbit, tree, from);
    if tree.learned(CONTAINER) {
        made.container(tree)
    } else if tree.learned(CONTAMINATION) {
        made.clouds()
    } else {
        made.stream(tree, tripled)
    }
}

/// Bursting Pustules stacks the turn's earlier casts left on the enemy, each replayed with the
/// stacks the ones before it left.
fn stacks_before(spawns: &[Spawn], tree: &Tree) -> u32 {
    if !tree.learned(PUSTULES) {
        return 0;
    }
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return 0;
    };
    (0..tree.cast).fold(0, |from, n| {
        let earlier = Tree {
            nodes: tree.nodes,
            mods: tree.mods,
            cast: n,
        };
        let made = cast(spawns, &earlier, tripled(&earlier), from);
        let piled = skill_sim::replay_use(fx, hitbox, &made, 1, n)
            .effects
            .stacks;
        (from + piled) % (STACKS + 1)
    })
}

/// What a cast's objects share: the flame, its size and speed, and the rolls on their hits.
struct Made<'a> {
    flame: &'a Spawn,
    orbit: Orbit,
    /// Times the flame's scale (L0x31b, L0x33b).
    size: f32,
    /// skillSpeed: px or degrees a frame (L0x33c).
    speed: f32,
    /// Engulfing Pyre's chance and share.
    pyre: Option<(f32, f32)>,
    /// Bursting Pustules' rank.
    pustules: Option<f32>,
    from: u32,
}

impl<'a> Made<'a> {
    fn new(flame: &'a Spawn, orbit: Orbit, tree: &Tree, from: u32) -> Self {
        let own = |node, key| tree.own(node, key) * PERCENT;
        let halved = if tree.learned(SPIRALING) {
            SPIRAL_SIZE
        } else {
            1.
        };
        let grown = own(ALVEOLI, "area_of_effect")
            + own(FARFLAMES, "projectile_size")
            + own(CONTAMINATION, "projectile_size");
        let rank = tree.mods.rank(PUSTULES);
        Self {
            flame,
            orbit,
            size: halved * (1. + grown),
            speed: orbit.spread * (1. + own(FARFLAMES, "projectile_speed_pct")),
            pyre: tree
                .proc(PYRE, "of_total_damage")
                .map(|(chance, share)| (chance, share * PERCENT)),
            pustules: (rank > 0).then_some(rank as f32),
            from,
        }
    }

    fn scale(&self) -> Option<[f32; 2]> {
        (self.flame.scale).map(|scale| scale.map(|s| s * self.size))
    }

    /// The controller's flames, glued to the player and flying out, or turning round it with
    /// Spiraling Cremation, two more each time with Trifurcate Blow's roll.
    fn stream(&self, tree: &Tree, tripled: bool) -> Vec<Spawn> {
        let n = (FLAMES * (1. + tree.own(GAS, "skill_duration") * PERCENT)).floor() as u32;
        let side = tree.proc(TRIFURCATE, "of_total_damage");
        let sides = side.filter(|_| tripled).map(|(_, share)| share * PERCENT);
        let turns = std::iter::once((0., None))
            .chain(
                sides
                    .into_iter()
                    .flat_map(|share| SIDES.map(|t| (t, Some(share)))),
            )
            .collect::<Vec<_>>();
        let widens = tree.own(SPIRALING, "projectile_count") * SPIRAL_WIDENS;
        let orbit = |at: f32| match widens > 0. {
            true => Orbit {
                radius: SPIRAL_RADIUS,
                speed: self.speed,
                spread: widens,
                at,
                ..self.orbit
            },
            false => Orbit {
                spread: self.speed,
                at,
                ..self.orbit
            },
        };
        let life = (self.flame.life).map(|life| life + SPIRAL_LONGER * u32::from(widens > 0.));
        let flame = |k: u32, &(at, share): &(f32, Option<f32>)| Spawn {
            layout: vec![Placement {
                frame: EVERY * k,
                offset: [0.; 2],
            }],
            orbit: Some(orbit(at)),
            scale: self.scale(),
            life,
            share,
            procs: self.procs(CHAINED),
            ..self.flame.clone()
        };
        (0..n)
            .flat_map(|k| turns.iter().map(move |turn| (k, turn)))
            .map(|(k, turn)| flame(k, turn))
            .collect()
    }

    /// Unstable Contamination's clouds on the player through the channel the preview holds.
    fn clouds(&self) -> Vec<Spawn> {
        let cloud = |frame: u32| Spawn {
            object: CLOUD.into(),
            layout: vec![Placement {
                frame,
                offset: [0., self.orbit.below],
            }],
            orbit: None,
            scale: self.scale().map(|scale| scale.map(|s| s * CLOUD_SIZE)),
            grow: Some(Grow {
                step: CLOUD_GROW,
                ..Grow::default()
            }),
            life: Some(CLOUD_LIFE),
            tick: CLOUD_TICK,
            procs: self.procs(CHAINED),
            ..self.flame.clone()
        };
        let frames = (0..).map(|k| CLOUD_FIRST + CLOUD_EVERY * k);
        frames
            .take_while(|&at| at < CHANNEL_SHOWN)
            .map(cloud)
            .collect()
    }

    /// Toxin Container: lobbed at the cursor, its shots once it has landed and its blast at its
    /// end, all as big as the flames would be.
    fn container(&self, tree: &Tree) -> Vec<Spawn> {
        let Some(dummy) = skill_sim::skill(SKILL).map(|fx| fx.dummy) else {
            return Vec::new();
        };
        let longer = 1. + tree.own(CONTAINER, "skill_duration") * PERCENT;
        let life = (CONTAINER_LIFE * longer).round() as u32;
        let landed = landing(THROW);
        let shot = |(j, at): (usize, u32)| Spawn {
            frame: at - landed - 1,
            heading: Some(SHOT_TURN * j as f32),
            offset: SHOT_OUT,
            speed: self.speed,
            layout: Vec::new(),
            orbit: None,
            scale: self.scale(),
            procs: self.procs(CHAINED),
            ..self.flame.clone()
        };
        let shots = (0..).map(|k| FIRST_SHOT + SHOT_EVERY * k);
        let shots = shots.take_while(|&at| at < life).filter(|&at| at > landed);
        let blast = Spawn {
            object: BLAST.into(),
            scale: self.scale().map(|scale| scale.map(|s| s * BLAST_SCALE)),
            active_from: Some(BLAST_FROM),
            life: Some(BLAST_LIFE),
            procs: self.procs(CHAINED),
            ..Spawn::default()
        };
        vec![Spawn {
            object: CONTAINER_OBJ.into(),
            ability: true,
            layout: vec![Placement {
                frame: 0,
                offset: [0.; 2],
            }],
            heading: Some(TARGET_ABOVE.atan2(dummy).to_degrees()),
            speed: dummy.hypot(TARGET_ABOVE) / flight(THROW),
            fall: Some(THROW),
            hops: Some(Box::new(Hops {
                halts: true,
                linger: life,
                ..Hops::default()
            })),
            scale: self.scale(),
            life: Some(life),
            low: LANDED,
            on_low: shots.enumerate().map(shot).collect(),
            on_end: vec![blast],
            ..Spawn::default()
        }]
    }

    /// What a hit of the cast's objects rolls: Engulfing Pyre's pyre and Bursting Pustules' stack,
    /// pyres and bursts `depth` deep.
    fn procs(&self, depth: u32) -> Vec<Proc> {
        [self.pyre_proc(depth), self.burst_proc(depth)]
            .into_iter()
            .flatten()
            .collect()
    }

    /// Engulfing Pyre: a pyre on the enemy hit, which carries Bursting Pustules' stack
    /// (InheritModifiers leaving 750 out, case 750 L0x2e-L0x3c).
    fn pyre_proc(&self, depth: u32) -> Option<Proc> {
        let (chance, share) = self.pyre?;
        let pyre = Spawn {
            object: PYRE_OBJ.into(),
            at_enemy: true,
            share: Some(share),
            scale: Some([PYRE_FROM; 2]),
            grow: Some(Grow {
                step: PYRE_GROW,
                max: Some(1.),
                ..Grow::default()
            }),
            life: Some(PYRE_LIFE),
            fade: PYRE_FADE,
            tick: PYRE_TICK,
            procs: self.burst_proc(depth).into_iter().collect(),
            ..Spawn::default()
        };
        Some(Proc {
            chance,
            spawn: pyre,
            pull: None,
            once: false,
        })
    }

    /// Bursting Pustules: the hit that finds 15 stacks bursts the pustules from the enemy, the one
    /// of them that hits carrying Engulfing Pyre (case 751 L0x71-L0x8f).
    fn burst_proc(&self, depth: u32) -> Option<Proc> {
        let rank = self.pustules?;
        let pyre = depth.checked_sub(1).and_then(|depth| self.pyre_proc(depth));
        let piece = |i: u32| Spawn {
            object: PUSTULE.into(),
            heading: Some(FULL_TURN * i as f32 / PIECES as f32),
            speed: PIECE_SPEED,
            scale: Some([1. + PIECE_SCALE * rank; 2]),
            life: Some(PIECE_LIFE),
            share: Some(1. + PIECE_SHARE * rank),
            ability: i > 0,
            procs: pyre.iter().filter(|_| i == 0).cloned().collect(),
            ..Spawn::default()
        };
        let carrier = Spawn {
            object: PUSTULE.into(),
            at_enemy: true,
            ability: true,
            scale: Some([0.; 2]),
            life: Some(0),
            stacks: Some(Stacks {
                max: STACKS,
                from: self.from,
            }),
            on_end: (0..PIECES).map(piece).collect(),
            ..Spawn::default()
        };
        Some(Proc {
            chance: 1.,
            spawn: carrier,
            pull: None,
            once: false,
        })
    }
}

/// The age at which the thrown container's height first drops under `LANDED`, gravity acting
/// from its first step on as on any ability.
fn landing(fall: Fall) -> u32 {
    let (mut height, mut lift, mut age) = (fall.height, fall.z_speed, 0);
    while height >= LANDED {
        age += 1;
        lift -= fall.gravity;
        height += lift;
    }
    age
}

#[cfg(test)]
#[path = "crematus_parity_tests.rs"]
mod parity;
