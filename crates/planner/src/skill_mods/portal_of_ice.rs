//! Jotunn's Portal of Ice: TalentsJotunn case 332 (Sep 16 exe 0x14674e3f5) rolls Spiky Approach
//! once a cast, sets playerEffect[128] = 1, [129]/[130] = tupm[6]/tupm[7] (the cursor's distance
//! and direction) and [131] = 332, and leaves the subtree's values on a Charge_Controller_obj
//! ([135], L0x18c-L0x1e2). The next Player_obj Step runs skillsBlink (0x14606a980): a
//! Teleport_Effect_obj where the player stood, a Skill_Ground_Effect_obj at the cursor, the player
//! put there (L0xb-L0x3f), then its case 332 (0x146071a4e) makes the Jotunn_Ice_Nova_obj under the
//! player, Hailstorm Orb's still orb with five icicles round the player and Spiky Approach's five
//! orbiting icicles, all carrying the controller's effects (InheritModifiers): Winter Aparition's
//! small blizzard, Permafrost Voidpull's pull and Crystallized Pinnacles' nova roll on every hit
//! (ProjectileCollision18Jotunn cases 14, 6 and 10).
use super::flash_freeze::Fate;
use super::{Tree, jotunn, pyro};
use crate::skill_effects::{Breakout, Buff, Dice, Drift, Frostbite, Orbit, Proc, Pull};
use crate::skill_hops::Hops;
use crate::skill_sim::{self, Fall, Grow, Placement, Spawn, TARGET_ABOVE};
use std::cell::RefCell;

const SKILL: &str = "portal_of_ice";
const SPIKY: &str = "spiky_approach";
const ENGULFING: &str = "engulfing_nova";
const SHREDDING: &str = "shredding_chillstep";
const CRYO: &str = "cryo_armor";
const HAILSTORM: &str = "hailstorm_orb";
const WINTER: &str = "winter_aparition";
const VOIDPULL: &str = "permafrost_voidpull";
const PINNACLES: &str = "crystallized_pinnacles";
/// Casts replayed, so Spiky Approach's roll and the procs show their odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x19b-L0x1be).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;
/// Player_obj Step_0 calls skillsBlink (0x14927cbee) before TalentUseClass (0x1492a997f): the
/// blink and what it makes come the frame after the cast.
const BLINK: u32 = 1;
/// skillsBlink case 332 L0x81: the nova at the player's (x, y + 6).
const BELOW: f32 = 6.;

/// skillsBlink L0xb: Teleport_Effect_obj where the player stood; it draws Teleport_In_spr's 7
/// frames at 15 fps until Other_7 ends it.
const TELEPORT: &str = "Teleport_Effect_obj";
const TELEPORT_LIFE: u32 = 28;
/// L0x28-L0x2c: Skill_Ground_Effect_obj at the cursor's (x, y + 6), 0.5 big, fading from
/// imageAlpha 1.5; its Step_0 takes 0.05 a frame off and destroys it at 0 (L0xb-L0xd).
const GROUND: &str = "Skill_Ground_Effect_obj";
const GROUND_SCALE: f32 = 0.5;
const GROUND_LIFE: u32 = 8;
const GROUND_FADE: u32 = 20;
/// The player, standing at the cursor from the blink on.
const PLAYER: &str = "Player_obj";
/// Case 332 L0x1aa, L0x1af: BuffAdd 150 (Shredding Chillstep) and 151 (Cryo Armor) for 5 s.
const BUFF_FRAMES: u32 = 300;

/// skillsBlink L0xa1-L0xb0: on a lucky cast five Jotunn_Icicle_obj 72° apart at the player's
/// (x, y), each dealing floor(damage × [800]). Create_0 L0xe, L0x1b-L0x1c: destroyTimer 3 s,
/// orbitRadius 24, orbit_speed 5; from its first Step (age 1) Step_0 L3-L0xd widens its circle
/// 1 px and turns it 5° a frame before placing it, so its hit check sees it a frame behind: on
/// the player at age 1, then 25 px out and 5° on at age 2.
const SPIKE: &str = "Jotunn_Icicle_obj";
const SPIKES: u32 = 5;
const SPIKE_RADIUS: f32 = 24.;
const SPIKE_TURN: f32 = 5.;
const SPIKE_SPREAD: f32 = 1.;
const SPIKE_PLACED: u32 = 2;
const SPIKE_TIMER: f64 = 3.;
/// Step_0 L10: image_angle = orbitAngle + 90.
const SPIKE_FACE: f32 = 90.;
/// projType 1 (Create_0 L5): where its centre meets the enemy it stops there unseen and
/// Alarm_10 ends it 3 frames later (StepDamageParentCheckCollisions L0x62-L0x70).
const SPIKE_STOPS: u32 = 3;

/// L0x90-L0x9e: Hailstorm Orb's Jotunn_Orb_of_Frost_obj where the player stands, deltaSpeed 0,
/// destroyTimer 2 s × (1 + [801]) (L0x91). It keeps Create_0's maxScale 0.5 (L0x27), five icicles
/// a salvo (L0x1d) and direction 0; Step_0 grows it 0.02 × maxScale a frame (L0x47-L0x49), lets a
/// salvo out every 19 frames from age 1 (L0x14-L0x43) and, once Alarm_10 sets fade, takes
/// 0.04 × maxScale a frame off it (L0x4c-L0x50).
const ORB: &str = "Jotunn_Orb_of_Frost_obj";
const ORB_TIMER: f64 = 2.;
const ORB_MAX: f64 = 0.5;
const ORB_GROW: f32 = 0.02;
const ORB_SHRINK: f64 = 0.04;
const SALVO_FIRST: u32 = 1;
const SALVO_EVERY: u32 = 19;
const SALVO: u32 = 5;
/// Jotunn_Orb_Of_Frost_Icicle_obj (orb_of_frost.rs): from orbitRadius 8 (Create_0 L7) it turns and
/// widens round its host a frame behind its hit check, then, once orbitTimer runs out, forgets whom
/// it hit and flies along its turn + 90° at its turn speed + 2; destroyTimer 0.75 s (L0xf). A salvo
/// takes the orb's icicleRadius 4, icicleSpeed 7, orbitTimer 0.35 s and maxScale.
const SHARD: &str = "Jotunn_Orb_Of_Frost_Icicle_obj";
const SHARD_START: f32 = 8.;
const SHARD_SPREAD: f32 = 4.;
const SHARD_TURN: f32 = 7.;
const SHARD_RELEASE: u32 = 21;
const SHARD_TIMER: f64 = 0.75;
const SHARD_LAUNCH: f32 = 2.;
const SHARD_FACE: f32 = 90.;
/// L0xb4-L0xc4: five more round the player from lengthdir(8, 72j) with myHost the player; they
/// keep Create_0's orbit_speed 7.5 (L6), orbit_radius_speed 4 (L9), image scale 1 and orbitTimer
/// 0.33 s (L0xd), which runs out a frame before 0.35 s.
const RING_TURN: f32 = 7.5;
const RING_RELEASE: u32 = 20;

/// ProjectileCollision18Jotunn case 14 (802, L0x10e-L0x120): a hit carrying it rolls irandom(99)
/// < [802][1] and makes a Jotunn_Blizzard_Controller_obj at the enemy, skillRadius 96, skillAmount
/// [802][0], the hit's damage, InheritModifiers without 802. The controller keeps Create_0's
/// skillFrequency 0.075 s and skillSize 1 (L5-L6): from its first Step it drops a Jotunn_Blizzard_obj
/// every 6 frames at lengthdir(irandom(96), irandom(360)), which falls 400 px under 0.45 into an
/// explosion as big (blizzard.rs).
const CONTROLLER: &str = "Jotunn_Blizzard_Controller_obj";
const FLAKE: &str = "Jotunn_Blizzard_obj";
const FLAKE_RADIUS: u32 = 96;
const FLAKE_EVERY: u32 = 6;
const FLAKE_HEIGHT: f32 = 400.;
const FLAKE_GRAVITY: f32 = 0.45;
const FULL_TURN: u32 = 360;
/// Case 10 (804, L0xb0-L0xc1): irandom(99) < [804][1] makes a Jotunn_Ice_Nova_obj at the enemy,
/// maxScale 0.5, the hit's damage and frostbite floor(damage × [804][0]) (projEffect 35),
/// InheritModifiers without 804.
const PINNACLE: &str = "Jotunn_Ice_Nova_obj:Pinnacle";
const PINNACLE_MAX: f32 = 0.5;
/// A frostbite lasts a second after the hit that leaves it, the engine's ailment uptime.
const FROSTBITE_FRAMES: u32 = 60;
/// Case 6 (803, L0x5b-L0x5c): TalentPullMonster pulls the enemy hit for 1 s toward a point 16 px
/// from the object; nothing zeroes 803, so every hit pulls.
const PULL: Pull = Pull {
    frames: 60,
    beyond: 16.,
    at: None,
};
/// What the cast's own objects carry: the controller's whole list.
const ALL: Carries = Carries {
    winter: true,
    pinnacles: true,
};

/// The rolling effects an object carries: InheritModifiers leaves out the one that made it, so a
/// proc's objects never roll it again.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Carries {
    winter: bool,
    pinnacles: bool,
}

pub(super) fn apply(_: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let lucky = spiky_roll(tree, &mut dice);
    Blink::new(tree, lucky, dice).spawns()
}

/// The cast whose Spiky Approach roll `fate` decides; the flakes land where the cast's dice say.
#[cfg(test)]
fn cast(tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let lucky = spiky_roll(tree, fate);
    Blink::new(tree, lucky, Dice::of_cast(tree.cast)).spawns()
}

/// The weight of Spiky Approach's roll coming up (L0x19f: irandom(99) < [3, 10]): 0 unlearned.
fn spiky_roll(tree: &Tree, fate: &mut impl Fate) -> f32 {
    match tree.proc(SPIKY, "") {
        Some((chance, _)) if chance > 0. => fate.split(chance)[0],
        _ => 0.,
    }
}

/// A flake's spot round its controller: lengthdir(irandom(96), irandom(360)).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Spot {
    distance: f32,
    heading: f32,
}

impl Spot {
    fn rolled(dice: &mut Dice) -> Self {
        let heading = pyro::irandom(dice, FULL_TURN);
        Self {
            distance: pyro::irandom(dice, FLAKE_RADIUS),
            heading,
        }
    }
}

/// One cast: the learned nodes, where the player lands and what the cast rolled.
struct Blink<'a> {
    tree: &'a Tree<'a>,
    /// The cursor: playerEffect[129]/[130] put the player on it (skillsBlink L0x2f-L0x3f).
    at: [f32; 2],
    /// Spiky Approach's roll: 1 on a lucky cast, its odds when every outcome is weighed.
    lucky: f32,
    /// The cast's dice for where each blizzard's flakes land round its controller.
    dice: RefCell<Dice>,
}

impl<'a> Blink<'a> {
    fn new(tree: &'a Tree<'a>, lucky: f32, dice: Dice) -> Self {
        let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
        Self {
            tree,
            at: [dummy, -TARGET_ABOVE],
            lucky,
            dice: RefCell::new(dice),
        }
    }

    /// [802][0]: Winter Aparition's flakes a blizzard.
    fn flake_count(tree: &Tree) -> u32 {
        let count = tree.proc(WINTER, "projectile_count").map_or(0., |(_, n)| n);
        count.round().max(0.) as u32
    }

    /// The cast: what skillsBlink makes, then the player standing at the cursor until it is gone.
    fn spawns(&self) -> Vec<Spawn> {
        let made: Vec<Spawn> = [self.departure(), self.ground(), self.nova()]
            .into_iter()
            .chain(self.spikes())
            .chain(self.hailstorm())
            .collect();
        let last = made.iter().map(gone).max().unwrap_or(BLINK);
        std::iter::once(self.player(last)).chain(made).collect()
    }

    /// The build's Skill Duration as a share.
    fn stretch(&self) -> f64 {
        f64::from(self.tree.mods.duration_pct) / 100.
    }

    fn bonus(&self) -> f32 {
        self.tree.mods.size_bonus
    }

    /// Made by skillsBlink at `offset`, on the blink's frame.
    fn placed(offset: [f32; 2]) -> Vec<Placement> {
        vec![Placement {
            frame: BLINK,
            offset,
        }]
    }

    fn below(&self) -> [f32; 2] {
        [self.at[0], self.at[1] + BELOW]
    }

    fn departure(&self) -> Spawn {
        Spawn {
            object: TELEPORT.into(),
            ability: true,
            layout: Self::placed([0., 0.]),
            life: Some(TELEPORT_LIFE),
            ..Spawn::default()
        }
    }

    fn ground(&self) -> Spawn {
        Spawn {
            object: GROUND.into(),
            ability: true,
            layout: Self::placed(self.below()),
            scale: Some([GROUND_SCALE; 2]),
            life: Some(GROUND_LIFE),
            fade: GROUND_FADE,
            ..Spawn::default()
        }
    }

    /// The player at the cursor until frame `last`, with Shredding Chillstep's stacks, else Cryo
    /// Armor's resistances. It also comes up on the use's frostbite roll, which the sim makes once
    /// for what the cast makes: Crystallized Pinnacles' novas frostbite on every hit.
    fn player(&self, last: u32) -> Spawn {
        let frostbite = self.tree.learned(PINNACLES).then_some(Frostbite {
            chance: 1.,
            share: 0.,
            lasts: 0,
        });
        Spawn {
            object: PLAYER.into(),
            ability: true,
            layout: Self::placed(self.at),
            life: Some(last.saturating_sub(BLINK)),
            buff: self.buff(),
            frostbite,
            ..Spawn::default()
        }
    }

    /// Shredding Chillstep's 2r% cold skill damage a stack, a stack a cast up to 2r, else Cryo
    /// Armor's 3.5r% resistances (case 332 L0x1a7-L0x1af).
    fn buff(&self) -> Option<Buff> {
        if self.tree.learned(SHREDDING) {
            let most = self.tree.own(SHREDDING, "max_skill_stacks").max(1.);
            let stacks = (self.tree.cast as f32 + 1.).min(most);
            let percent = self.tree.own(SHREDDING, "conversion_skill_damage") * stacks;
            return Some(Buff {
                frames: BUFF_FRAMES,
                percent,
            });
        }
        self.tree.learned(CRYO).then(|| Buff {
            frames: BUFF_FRAMES,
            percent: self.tree.own(CRYO, "all_resistances"),
        })
    }

    /// [71] = 1 + 1 × (Engulfing Nova's 15r% + Permafrost Voidpull's 25r%) (L0x19b, L0x1ba,
    /// L0x1c2), the nova's maxScale (skillsBlink L0x84), and the build's size bonus.
    fn nova_scale(&self) -> f32 {
        let share = |node: &str| f64::from(self.tree.own(node, "area_of_effect")) * PERCENT;
        let size = 1. + (share(ENGULFING) + share(VOIDPULL));
        (size + f64::from(self.bonus())) as f32
    }

    fn pull(&self) -> Option<Pull> {
        self.tree.learned(VOIDPULL).then_some(PULL)
    }

    /// What an object dealing `share` of the hit and carrying `carries` hits with: its share, the
    /// pull and the procs its hits roll.
    fn hitting(&self, spawn: Spawn, share: f32, carries: Carries) -> Spawn {
        Spawn {
            share: (share != 1.).then_some(share),
            pull: self.pull(),
            procs: self.procs(share, carries),
            ..spawn
        }
    }

    /// The nova, growing toward [71] under the player.
    fn nova(&self) -> Spawn {
        let nova = Spawn {
            layout: Self::placed(self.below()),
            ..jotunn::ice_nova(self.nova_scale())
        };
        self.hitting(nova, 1., ALL)
    }

    /// The rolls a hit of an object dealing `share` and carrying `carries` makes.
    fn procs(&self, share: f32, carries: Carries) -> Vec<Proc> {
        let winter = (carries.winter)
            .then(|| self.tree.proc(WINTER, ""))
            .flatten()
            .map(|(chance, _)| {
                let rest = Carries {
                    winter: false,
                    ..carries
                };
                (chance, self.blizzard(share, rest))
            });
        let pinnacle = (carries.pinnacles)
            .then(|| self.tree.proc(PINNACLES, ""))
            .flatten()
            .map(|(chance, _)| {
                let rest = Carries {
                    pinnacles: false,
                    ..carries
                };
                (chance, self.pinnacle(share, rest))
            });
        let rolled = winter.into_iter().chain(pinnacle);
        rolled
            .filter(|(chance, _)| *chance > 0.)
            .map(|(chance, spawn)| Proc {
                chance,
                spawn,
                pull: None,
                once: false,
            })
            .collect()
    }

    /// Winter Aparition's controller at the enemy: gone on its first Step, it leaves its flakes
    /// 6 frames apart, each at a spot of its own.
    fn blizzard(&self, share: f32, carries: Carries) -> Spawn {
        let spots: Vec<Spot> = {
            let mut dice = self.dice.borrow_mut();
            let count = Self::flake_count(self.tree);
            (0..count).map(|_| Spot::rolled(&mut dice)).collect()
        };
        let flakes = (spots.into_iter().enumerate())
            .map(|(k, spot)| self.flake(spot, k as u32 * FLAKE_EVERY, share, carries));
        Spawn {
            object: CONTROLLER.into(),
            at_enemy: true,
            ability: true,
            scale: Some([0.; 2]),
            life: Some(0),
            on_end: flakes.collect(),
            ..Spawn::default()
        }
    }

    /// A flake landing at `spot` from its controller `wait` frames after the first, into an
    /// explosion skillSize 1 and the size bonus big dealing `share`.
    fn flake(&self, spot: Spot, wait: u32, share: f32, carries: Carries) -> Spawn {
        let scale = 1. + self.bonus();
        Spawn {
            object: FLAKE.into(),
            frame: wait,
            turn: Some(spot.heading),
            offset: spot.distance,
            ability: true,
            scale: Some([scale; 2]),
            fall: Some(Fall {
                height: FLAKE_HEIGHT,
                gravity: FLAKE_GRAVITY,
                ..Fall::default()
            }),
            on_end: vec![self.hitting(jotunn::impact(scale), share, carries)],
            ..Spawn::default()
        }
    }

    /// Crystallized Pinnacles' nova at the enemy, 0.5 and the size bonus big, dealing `share` and
    /// frostbiting for its share of it.
    fn pinnacle(&self, share: f32, carries: Carries) -> Spawn {
        let bite = self.tree.applies(PINNACLES, "frostbite") / 100.;
        let nova = Spawn {
            object: PINNACLE.into(),
            at_enemy: true,
            frostbite: (bite > 0.).then_some(Frostbite {
                chance: 1.,
                share: bite,
                lasts: FROSTBITE_FRAMES,
            }),
            ..jotunn::ice_nova(PINNACLE_MAX + self.bonus())
        };
        self.hitting(nova, share, carries)
    }

    /// Spiky Approach's icicles on a lucky cast, each dealing floor(damage × 25r%) at the roll's
    /// weight.
    fn spikes(&self) -> Vec<Spawn> {
        let Some((_, part)) = self.tree.proc(SPIKY, "of_total_damage") else {
            return Vec::new();
        };
        if self.lucky <= 0. {
            return Vec::new();
        }
        let share = part / 100. * self.lucky;
        let life = jotunn::damage_life(SPIKE_TIMER * SECOND, self.stretch());
        let spike = |i: u32| {
            let orbit = Orbit {
                radius: SPIKE_RADIUS - SPIKE_SPREAD,
                spread: SPIKE_SPREAD,
                speed: SPIKE_TURN,
                from: SPIKE_PLACED,
                at: 360. / SPIKES as f32 * i as f32,
                turns: true,
                face: SPIKE_FACE,
                drift: Some(Drift {
                    from: self.at,
                    step: [0., 0.],
                }),
                ..Orbit::CIRCLE
            };
            let spawn = Spawn {
                object: SPIKE.into(),
                layout: Self::placed(self.at),
                orbit: Some(orbit),
                scale: (self.bonus() != 0.).then_some([1. + self.bonus(); 2]),
                life: Some(life),
                hops: Some(Box::new(Hops {
                    recoil: Some(SPIKE_STOPS),
                    ..Hops::default()
                })),
                ..Spawn::default()
            };
            self.hitting(spawn, share, ALL)
        };
        (0..SPIKES).map(spike).collect()
    }

    /// Hailstorm Orb: the still orb, its salvos and the five icicles round the player.
    fn hailstorm(&self) -> Vec<Spawn> {
        if !self.tree.learned(HAILSTORM) {
            return Vec::new();
        }
        let orb = self.orb();
        let salvos = self.salvo_ages().into_iter().flat_map(|age| {
            (0..SALVO).map(move |i| self.shard(BLINK + age, 360. / SALVO as f32 * i as f32))
        });
        let ring = (0..SALVO).map(|j| self.ring_shard(360. / SALVO as f32 * j as f32));
        std::iter::once(orb).chain(salvos).chain(ring).collect()
    }

    /// The orb's maxScale: Create_0's 0.5 and the size bonus its Alarm_11 adds.
    fn orb_max(&self) -> f64 {
        ORB_MAX + f64::from(self.bonus())
    }

    /// The age at which the orb's Alarm_10 sets fade: 2 s × (1 + [801]) stretched at Alarm_11.
    fn orb_fade_age(&self) -> u32 {
        let duration = f64::from(self.tree.own(HAILSTORM, "skill_duration")) * PERCENT;
        jotunn::damage_life(ORB_TIMER * SECOND * (1. + duration), self.stretch())
    }

    /// The salvos' ages: from age 1 every 19 frames until the orb starts fading.
    fn salvo_ages(&self) -> Vec<u32> {
        let fade = self.orb_fade_age();
        (0..)
            .map(|n| SALVO_FIRST + SALVO_EVERY * n)
            .take_while(|age| *age < fade)
            .collect()
    }

    fn orb(&self) -> Spawn {
        let max = self.orb_max();
        let orb = Spawn {
            object: ORB.into(),
            layout: Self::placed(self.at),
            scale: Some([0.; 2]),
            grow: Some(Grow {
                step: ORB_GROW,
                max: Some(max as f32),
                per_max: true,
                ..Grow::default()
            }),
            life: Some(self.orb_fade_age() - FADE_DELAY),
            fade: shrink_steps(max) + 1,
            shrink: (ORB_SHRINK * max) as f32,
            ..Spawn::default()
        };
        self.hitting(orb, 1., ALL)
    }

    /// A salvo icicle made at `frame` heading `angle` round the orb, as big as the orb's maxScale.
    fn shard(&self, frame: u32, angle: f32) -> Spawn {
        let scale = self.orb_max() as f32;
        self.circling(frame, angle, SHARD_TURN, SHARD_RELEASE, scale)
    }

    /// One of the five icicles skillsBlink lays round the player, image scale 1 and the size bonus.
    fn ring_shard(&self, angle: f32) -> Spawn {
        let scale = 1. + self.bonus();
        self.circling(BLINK, angle, RING_TURN, RING_RELEASE, scale)
    }

    /// An icicle circling the cursor from `frame`: `turn` degrees and 4 px wider a frame, released
    /// once its orbitTimer runs out after `release` frames.
    fn circling(&self, frame: u32, angle: f32, turn: f32, release: u32, scale: f32) -> Spawn {
        let orbit = Orbit {
            radius: SHARD_START - SHARD_SPREAD,
            spread: SHARD_SPREAD,
            speed: turn,
            at: angle - 2. * turn,
            turns: true,
            face: SHARD_FACE,
            fly: SHARD_FACE,
            drift: Some(Drift {
                from: self.at,
                step: [0., 0.],
            }),
            breakout: Some(Breakout {
                at: release + 3,
                speed: turn + SHARD_LAUNCH,
            }),
            ..Orbit::CIRCLE
        };
        let shard = Spawn {
            object: SHARD.into(),
            layout: vec![Placement {
                frame,
                offset: self.at,
            }],
            orbit: Some(orbit),
            scale: Some([scale; 2]),
            clears_at: Some(release + 2),
            life: Some(jotunn::damage_life(SHARD_TIMER * SECOND, self.stretch())),
            ..Spawn::default()
        };
        self.hitting(shard, 1., ALL)
    }
}

/// Steps of 0.04 × `max` a fading orb `max` big takes to reach 0, in GameMaker's doubles.
fn shrink_steps(max: f64) -> u32 {
    let (mut scale, mut steps) = (max, 0);
    while scale > 0. {
        scale -= ORB_SHRINK * max;
        steps += 1;
    }
    steps
}

/// The frame after which a spawn of the cast is gone.
fn gone(spawn: &Spawn) -> u32 {
    let made = spawn.layout.first().map_or(spawn.frame, |p| p.frame);
    let delay = if spawn.fade > 0 { FADE_DELAY } else { 0 };
    made + spawn.life.unwrap_or(0) + delay + spawn.fade
}

#[cfg(test)]
#[path = "portal_of_ice_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "portal_of_ice_tests.rs"]
mod tests;
