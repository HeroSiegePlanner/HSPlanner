//! Jotunn's Flash Freeze: TalentsJotunn case 336 (Sep 16 exe) fills the attack's projEffect slots
//! and attackClasses swings the weapon (melee::strike). Without Coldflash Volley the swing carries
//! [234] icicles, [235] bounces and [236] Eternal Cascade's chance (L0x2a3-L0x2a6): its first hit
//! runs ProjectileCollision00Skills case 234, a Jotunn_Flash_Freeze_obj on the enemy, a travelling
//! Chain_Lightning_Parent_obj child that jumps [235] times on its target, hitting it as the jumps
//! clear its hit list (skill_chain.rs), lets Icicle Bombardment's icicles out at each jump
//! (StepChainLightningTravelingNew L0xe3-L0xf4) and bursts into [234] icicles in its Destroy_0,
//! which Fractured Ice forks as they touch the enemy; Eternal Cascade may send another orb from the
//! player. With Coldflash Volley the case fans the icicles out from the player instead (L0x2b8).
use super::jotunn::{self, along, flight};
use super::{Tree, melee};
use crate::hitbox;
use crate::skill_chain::chain_end;
use crate::skill_effects::{Breakout, Dice, Orbit, Proc, Swirl};
use crate::skill_sim::{self, Grow, Spawn, replay_use};

const SKILL: &str = "flash_freeze";
const EXCESS: &str = "excess_cold";
const FRACTURED: &str = "fractured_ice";
const BOREAL: &str = "boreal_reach";
const GELID: &str = "gelid_sequence";
const CASCADE: &str = "eternal_cascade";
const BOMBARDMENT: &str = "icicle_bombardment";
const RECURVING: &str = "recurving_stalactites";
const SWIRLING: &str = "swirling_wintershard";
const COLDFLASH: &str = "coldflash_volley";
/// Casts replayed, so Fractured Ice's and Eternal Cascade's rolls show their odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x277, L0x282-L0x288).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;
const HALF_TURN: f32 = 180.;

/// Case 336 L0x265-L0x266: 3 icicles and 3 bounces before the nodes add theirs (L0x275, L0x279).
const ICICLES: u32 = 3;
const BOUNCES: u32 = 3;

/// PC00Skills case 234 (0x145152e14) L0xa0e-L0xa1f: the orb on the enemy with the swing's cold
/// damage[2]; Create_0 L7-L8: 0.5 big. Each jump sets singleHitListClear: a 1-frame tick stands
/// for it, its hits kept 3 frames apart by the collision cooldown (skill_chain.rs).
const ORB: &str = "Jotunn_Flash_Freeze_obj";
const ORB_SCALE: f32 = 0.5;
const ORB_TICK: f32 = 1.;
/// Chain_Lightning_Parent_obj Create_0 L0x28: spd 10 px a frame toward its next target.
const ORB_SPEED: f32 = 10.;
/// An orb made at the player takes its first target, and lets that jump's salvo out, at age 1.
const FIRST_JUMP: u32 = 1;
/// StepChainLightningTravelingNew L0x156-L0x158: out of targets, alarm[10] = 3 ends it.
const ORB_TAIL: u32 = 3;
/// Frames a flying orb is followed to the dummy at most.
const ORB_REACH: u32 = 120;

/// Jotunn_Orb_Of_Frost_Icicle_obj: Create_0 L0x26-L0x27 0.9 big, L0xf destroyTimer 0.75 s. Its first
/// Step (no myHost, L8-L0xc) turns it along image_angle at orbit_speed 7.5, which the next Begin
/// Step makes its speed (Player_Damage_Parent_obj Step_1). A burst icicle, made in the orb's
/// Alarm_10, steps that frame and first moves at the end of age 1, so its hit check at age 2 sees
/// one move; one made in another object's Step (a fork, a salvo, the volley) first steps a frame
/// later and its check at age 2 still sees where it was made.
const ICICLE: &str = "Jotunn_Orb_Of_Frost_Icicle_obj";
const ICICLE_SCALE: f32 = 0.9;
const ICICLE_SPEED: f32 = 7.5;
const ICICLE_TIMER: f64 = 0.75;
const BURST_STILL: u32 = 2;
const MADE_STILL: u32 = 3;
/// An icicle laid by the dummy meets it at its first check, age 2, or never.
const ICICLE_NEAR_LIFE: u32 = 3;
/// Destroy_0 L8-L9 and StepChainLightningTravelingNew L0xe6-L0xe7: a burst or salvo lays its
/// icicles 16 px out, 360 / n degrees apart from the orb's direction (0: it never turned).
const ICICLE_OUT: f32 = 16.;
/// Case 336 L0x2b9-L0x2bb: Coldflash Volley's icicles 10 degrees apart about the aim, 8 px out.
const VOLLEY_APART: f32 = 10.;
const VOLLEY_OUT: f32 = 8.;
/// OrbOfFrostIcicleRecurvingStalactites L0x16-L0x1d: once returningTimer (0.5 s, Create_0 L0x19),
/// counted down from its first Step, runs out an icicle turns back toward where it was made, 2 px
/// a frame faster, its destroyTimer back at 0.75 s; it has hit the dummy, or its pack has, so it
/// passes without a hit. RETURN_AGE is a burst icicle's; one made in a Step turns a frame later.
const RETURN_AGE: u32 = 29;
const RETURN_SPEEDUP: f32 = 2.;
const RETURN_LIFE: u32 = 46;
/// Icicle Step_0 L0x20-L0x2e: an icicle with [807] touching an enemy (place_meeting, each Step from
/// its first) rolls OrbOfFrostIcicleFracturedIce once (L0x55 zeroes 807): a lucky roll makes 2
/// icicles 3 px on at ±20° that copy its hit list and modifiers (807 too) and ends it (alarm[10] = 1,
/// L0x52) before it turns deadly. A burst icicle rolls in the frame it is made, a fork a frame after;
/// a pack's member keeps its hit on the enemy's pack map, so the forks hit anew. Followed three
/// forks deep, as far as every fork still touches the dummy as it is made.
const FORK_TURN: f32 = 20.;
const FORK_OUT: f32 = 3.;
const FORK_DEPTH: u32 = 3;
/// Eternal Cascade's orbs followed per cast (Destroy_0 L0x29 copies 236: each may cascade).
const MAX_CASCADES: u32 = 8;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;

/// Swirling Wintershard ([237] > 0, PC00Skills case 234 L0x9f9-L0xa0c): a
/// Jotunn_Flash_Freeze_Swirling_Orb_obj instead of the orb, orbitAngle the swing's direction − 45°
/// (L0x9ff), icicleAmount [234] (L0xa00), projTimerValue 0.4 s × (1 − [237]) (L0xa01). Create_0:
/// 0 big, maxScale 0.5, orbitLength 70, orbitSpeed 12, destroyTimer 1.75 s, singleHit. Step_0
/// L7-L0xa: it turns 12° and sits 70 px from the host each Step, its hit check a placement behind;
/// L0xc-L0xe: each full turn sets singleHitListClear, read after the parent's next check (a frame
/// late); L0x49-L0x4b: it grows 0.02 × maxScale a frame;
/// Alarm_10 sets fade and L0x4e-L0x52 take 0.04 × maxScale a frame off.
const SWIRL: &str = "Jotunn_Flash_Freeze_Swirling_Orb_obj";
const SWIRL_RADIUS: f32 = 70.;
const SWIRL_TURN: f32 = 12.;
const SWIRL_START: f32 = -45.;
const SWIRL_TIMER: f64 = 1.75;
const SWIRL_MAX: f32 = 0.5;
const SWIRL_GROW: f32 = 0.02;
const SWIRL_SHRINK: f64 = 0.04;
/// Step_0 L0x13-L0x45: while not fading it lets a salvo out whenever projTimer (0 at first) is
/// out, then waits projTimerValue a frame off each Step; projDir turns 20° a salvo (L0x43).
const SWIRL_FREQUENCY: f64 = 0.4;
const SWIRL_SALVO_TURN: f32 = 20.;
/// L0x24-L0x33: its icicles circle it as Orb of Frost's circle theirs (OrbOfFrostIcicleOrbit):
/// from orbitRadius 8, icicleRadius 4 px wider and icicleSpeed 7° further a frame, maxScale big,
/// facing their turn + 90°; once orbitTimer (0.35 s) runs out they forget whom they hit and fly
/// along their facing at 7 + 2 px a frame (icicle Step_0 L0x11-L0x15), a frame behind as well.
const SWIRL_ICICLE_START: f32 = 8.;
const SWIRL_ICICLE_SPREAD: f32 = 4.;
const SWIRL_ICICLE_TURN: f32 = 7.;
const SWIRL_ICICLE_FACE: f32 = 90.;
const SWIRL_RELEASE: u32 = 21;
const SWIRL_LAUNCH: f32 = 2.;

/// What decides a cast's rolls: a use's dice, or every outcome at its odds.
pub(super) trait Fate {
    /// The weights of a roll of `chance` (0 to 1) coming up and not: one of them whole for a
    /// rolled cast, both at their odds for the expected one.
    fn split(&mut self, chance: f32) -> [f32; 2];

    /// Whether it lays every outcome out at its odds, as the engine averages them.
    fn weighs(&self) -> bool {
        false
    }
}

impl Fate for Dice {
    fn split(&mut self, chance: f32) -> [f32; 2] {
        if self.roll(chance) {
            [1., 0.]
        } else {
            [0., 1.]
        }
    }
}

/// Every outcome at its odds: the hits its layout lands are the mean the engine counts.
#[cfg(test)]
pub(super) struct Odds;

#[cfg(test)]
impl Fate for Odds {
    fn split(&mut self, chance: f32) -> [f32; 2] {
        [chance, 1. - chance]
    }

    fn weighs(&self) -> bool {
        true
    }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &mut Dice::of_cast(tree.cast))
}

/// The cast whose rolls `fate` decides: the slash, the swing with what its first hit makes, and
/// Coldflash Volley's icicles.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let (Some(slash), Some(fx)) = (spawns.first(), skill_sim::skill(SKILL)) else {
        return Vec::new();
    };
    let cast = Cast::new(tree, [fx.dummy, 0.], fate.weighs());
    let strike = cast.strike(fate);
    let volley = cast.volley();
    std::iter::once(slash.clone())
        .chain(std::iter::once(strike))
        .chain(volley)
        .collect()
}

/// The age at which an orb made at the player first hits the dummy at `dummy`: it takes its first
/// target at age 1 and flies spd px a frame from there, its hit check a move behind.
fn arrival(dummy: [f32; 2]) -> u32 {
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return FIRST_JUMP + 1;
    };
    let reach = (dummy[0] / ORB_SPEED).ceil() as u32 + ORB_REACH;
    let probe = Spawn {
        object: ORB.into(),
        offset: -ORB_SPEED * FIRST_JUMP as f32,
        speed: ORB_SPEED,
        scale: Some([ORB_SCALE; 2]),
        life: Some(reach),
        ..Spawn::default()
    };
    let hits = replay_use(fx, hitbox, &[probe], 1, 0).hits;
    hits.first().copied().unwrap_or(reach)
}

/// The swirling orb's salvo ages: from its first Step every `period` frames until its fade.
pub(super) fn swirl_salvos(period: u32, fade: u32) -> Vec<u32> {
    (0..)
        .map(|n| n * period.max(1))
        .take_while(|age| *age < fade)
        .collect()
}

/// What the swing's first hit makes, once.
fn sure(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: true,
    }
}

/// The build's Skill Duration as a share.
fn stretch(tree: &Tree) -> f64 {
    f64::from(tree.mods.duration_pct) / 100.
}

/// Steps of `shrink` a fading object `max` big takes to reach 0, in GameMaker's doubles.
fn shrink_steps(max: f32, shrink: f32) -> u32 {
    let (mut scale, mut steps) = (f64::from(max), 0);
    while scale > 0. && shrink > 0. {
        scale -= f64::from(shrink);
        steps += 1;
    }
    steps
}

/// One cast: what case 336 reads from the subtree (L0x275-L0x28e) and where the dummy stands.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    /// Every outcome laid out at its odds, each object only while it can hit.
    expected: bool,
    /// [234]: icicles a burst or salvo holds, 3 + Excess Cold.
    icicles: u32,
    /// [235]: the orb's max_bounces, 3 + Gelid Sequence.
    bounces: u32,
    /// Share of the hit the orb and its icicles deal: the swing's cold damage[2].
    cold: f32,
    /// [809]: Icicle Bombardment's share of the orb's hit per salvo icicle (L0x281-L0x282).
    bombard: f32,
    /// [807] and [236]: Fractured Ice's and Eternal Cascade's chances (L0x276, L0x27a).
    fracture: f32,
    cascade: f32,
    /// [810]: Recurving Stalactites' turn back (L0x284-L0x285).
    recurves: bool,
    dummy: [f32; 2],
    icicle_life: u32,
    /// The age at which an orb from the player first hits the dummy.
    arrival: u32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], expected: bool) -> Self {
        let count = |node: &str, key: &str| tree.own(node, key).round().max(0.) as u32;
        let chance = |node: &str| tree.proc(node, "").map_or(0., |(chance, _)| chance);
        Self {
            tree,
            expected,
            icicles: ICICLES + count(EXCESS, "projectile_count"),
            bounces: BOUNCES + count(GELID, "projectile_bounces"),
            cold: tree.mods.elemental,
            bombard: (f64::from(tree.own(BOMBARDMENT, "of_total_damage")) * PERCENT) as f32,
            fracture: chance(FRACTURED),
            cascade: chance(CASCADE),
            recurves: tree.learned(RECURVING),
            dummy,
            icicle_life: jotunn::damage_life(ICICLE_TIMER * SECOND, stretch(tree)),
            arrival: arrival(dummy),
        }
    }

    /// The swing (melee::strike), Boreal Reach's [130] / 100 and the build's size added to its
    /// scale (LoadProjectileMeleeSettings); without Coldflash Volley its first hit makes the orb.
    fn strike(&self, fate: &mut impl Fate) -> Spawn {
        let reach = (f64::from(self.tree.own(BOREAL, "area_of_effect")) * PERCENT) as f32;
        let strike = melee::strike(1. + reach + self.tree.mods.size_bonus);
        let procs = if self.tree.learned(COLDFLASH) {
            Vec::new()
        } else if self.tree.learned(SWIRLING) {
            self.swirl()
        } else {
            self.first_orb(fate)
        };
        Spawn { procs, ..strike }
    }

    /// Swirling Wintershard's orb on the swing's first hit, circling the player, and its salvos.
    fn swirl(&self) -> Vec<Proc> {
        let bonus = self.tree.mods.size_bonus;
        let max = SWIRL_MAX + bonus;
        let fade = jotunn::damage_life(SWIRL_TIMER * SECOND, stretch(self.tree));
        let shrink = (SWIRL_SHRINK * f64::from(max)) as f32;
        let orb = Spawn {
            object: SWIRL.into(),
            scale: Some([0.; 2]),
            grow: Some(Grow {
                step: SWIRL_GROW,
                max: Some(max),
                per_max: true,
                ..Grow::default()
            }),
            orbit: Some(Orbit {
                radius: SWIRL_RADIUS,
                speed: SWIRL_TURN,
                at: SWIRL_START - SWIRL_TURN,
                clears: true,
                late: true,
                ..Orbit::CIRCLE
            }),
            life: Some(fade - FADE_DELAY),
            fade: shrink_steps(max, shrink) + 1,
            shrink,
            share: self.dealing(1.),
            ..Spawn::default()
        };
        let salvos = swirl_salvos(self.swirl_period(), fade)
            .into_iter()
            .enumerate();
        let icicles = salvos.flat_map(|(n, age)| self.swirl_salvo(n as u32, age));
        std::iter::once(orb).chain(icicles).map(sure).collect()
    }

    /// Frames between the swirling orb's salvos: projTimerValue 0.4 s × (1 − [237]) counted down a
    /// frame a Step, the salvo coming the Step it is out.
    fn swirl_period(&self) -> u32 {
        let share = f64::from(self.tree.own(SWIRLING, "faster_cast_rate")) * PERCENT;
        let timer = SWIRL_FREQUENCY * SECOND * (1. - share);
        timer.max(0.).ceil() as u32 + 1
    }

    /// The `n`-th salvo, let out at the swirling orb's `age`: [234] icicles from projDir 20° × n,
    /// circling it from where it then stands.
    pub(super) fn swirl_salvo(&self, n: u32, age: u32) -> Vec<Spawn> {
        let count = self.icicles.max(1);
        let turn = SWIRL_ICICLE_TURN;
        let centre = Swirl {
            radius: SWIRL_RADIUS,
            speed: SWIRL_TURN,
            at: SWIRL_START + SWIRL_TURN * age as f32,
            ..Swirl::default()
        };
        let icicle = |i: u32| {
            let at = SWIRL_SALVO_TURN * n as f32 + FULL_TURN / count as f32 * i as f32;
            let orbit = Orbit {
                radius: SWIRL_ICICLE_START - SWIRL_ICICLE_SPREAD,
                spread: SWIRL_ICICLE_SPREAD,
                speed: turn,
                at: at - 2. * turn,
                turns: true,
                face: SWIRL_ICICLE_FACE,
                fly: SWIRL_ICICLE_FACE,
                swirl: Some(centre),
                breakout: Some(Breakout {
                    at: SWIRL_RELEASE + 3,
                    speed: turn + SWIRL_LAUNCH,
                }),
                ..Orbit::CIRCLE
            };
            Spawn {
                object: ICICLE.into(),
                frame: age,
                scale: Some([SWIRL_MAX + self.tree.mods.size_bonus; 2]),
                orbit: Some(orbit),
                clears_at: Some(SWIRL_RELEASE + 2),
                life: Some(self.icicle_life),
                share: self.dealing(1.),
                ..Spawn::default()
            }
        };
        (0..count).map(icicle).collect()
    }

    /// The share of the hit an object dealing `of` of the cold part deals, unset when whole.
    fn dealing(&self, of: f32) -> Option<f32> {
        let share = self.cold * of;
        (share != 1.).then_some(share)
    }

    /// PC00Skills case 234 on the swing's first hit (it zeroes [234], L0xa22): the orb on the enemy
    /// taking its [235] targets at ages 1 to [235], each jump letting a Bombardment salvo out.
    fn first_orb(&self, fate: &mut impl Fate) -> Vec<Proc> {
        let orb = Spawn {
            object: ORB.into(),
            at_enemy: true,
            scale: Some([ORB_SCALE; 2]),
            tick: ORB_TICK,
            life: Some(chain_end(self.bounces, 0.)),
            share: self.dealing(1.),
            on_end: self.ending(0, 1., fate),
            ..Spawn::default()
        };
        let jumps = FIRST_JUMP..FIRST_JUMP + self.bounces;
        let salvos = jumps.flat_map(|age| self.salvo(self.dummy, age, 1., true));
        std::iter::once(orb).chain(salvos).map(sure).collect()
    }

    /// What an orb leaves as its list runs out, `cascades` orbs after the first, at odds `weight`:
    /// its burst, and Eternal Cascade's next orb when its roll comes up (Destroy_0 L0x1c).
    fn ending(&self, cascades: u32, weight: f32, fate: &mut impl Fate) -> Vec<Spawn> {
        let mut made = self.burst(weight, fate);
        if self.cascade > 0. && cascades < MAX_CASCADES {
            let [up, _] = fate.split(self.cascade);
            if up > 0. {
                made.extend(self.cascaded(cascades + 1, weight * up, fate));
            }
        }
        made
    }

    /// Eternal Cascade's orb (Destroy_0 L0x1d-L0x29): made at the player with the orb's projAmount,
    /// max_bounces and modifiers, it takes its first target and lets a salvo out at age 1, flies
    /// 10 px a frame to the dummy, hits it as it arrives and jumps its other targets there. Its
    /// flight is drawn apart from the orb that hits, which comes in on arrival.
    fn cascaded(&self, cascades: u32, weight: f32, fate: &mut impl Fate) -> Vec<Spawn> {
        let (arrival, bounces) = (self.arrival, self.bounces);
        let flying = (!self.expected).then(|| Spawn {
            object: ORB.into(),
            at_player: true,
            aim: true,
            speed: ORB_SPEED,
            ability: true,
            scale: Some([ORB_SCALE; 2]),
            life: Some(arrival),
            ..Spawn::default()
        });
        let orb = Spawn {
            object: ORB.into(),
            frame: arrival,
            active_from: Some(0),
            scale: Some([ORB_SCALE; 2]),
            tick: ORB_TICK,
            life: Some(bounces + ORB_TAIL),
            share: self.dealing(weight),
            on_end: self.ending(cascades, weight, fate),
            ..Spawn::default()
        };
        let first = self.salvo([0., 0.], FIRST_JUMP, weight, false);
        let jumps = 1..bounces;
        let salvos = jumps.flat_map(|k| self.salvo(self.dummy, arrival + k, weight, true));
        flying
            .into_iter()
            .chain(std::iter::once(orb))
            .chain(first)
            .chain(salvos)
            .collect()
    }

    /// Destroy_0 L5-L0x1a: [234] icicles 16 px out round the orb, sharing the host's
    /// singleHitPackId, so the first of them to touch the dummy lands the burst's only hit;
    /// Fractured Ice rolls each as it is made, touching the dummy.
    fn burst(&self, weight: f32, fate: &mut impl Fate) -> Vec<Spawn> {
        let n = self.icicles.max(1);
        let mut made = Vec::new();
        let mut members = Vec::new();
        let mut all_fork = 1.;
        for i in 0..n {
            let angle = FULL_TURN / n as f32 * i as f32;
            let from = along(self.dummy, angle, ICICLE_OUT);
            let [fork, whole] = self.fracture_roll(0, fate);
            if fork > 0. {
                made.extend(self.forks(from, angle, 1, weight * fork, fate));
            }
            all_fork *= fork;
            members.push((from, angle, whole));
        }
        let hitter = members.iter().position(|&(_, _, whole)| whole > 0.);
        for (i, (from, angle, whole)) in members.into_iter().enumerate() {
            let hits = Some(i) == hitter;
            if whole > 0. && (hits || !self.expected) {
                let share = hits.then_some(weight * (1. - all_fork));
                made.push(self.icicle(from, angle, BURST_STILL, share, true));
            }
        }
        made
    }

    /// Fractured Ice's roll of an icicle `depth` forks deep: forked, then whole.
    fn fracture_roll(&self, depth: u32, fate: &mut impl Fate) -> [f32; 2] {
        if self.fracture > 0. && depth < FORK_DEPTH {
            fate.split(self.fracture)
        } else {
            [0., 1.]
        }
    }

    /// The two forks of an icicle made at `from` flying along `angle`, `depth` forks deep at odds
    /// `weight`, made `depth` − 1 frames after the burst: each forks in turn or flies on and hits
    /// the dummy on its own.
    fn forks(
        &self,
        from: [f32; 2],
        angle: f32,
        depth: u32,
        weight: f32,
        fate: &mut impl Fate,
    ) -> Vec<Spawn> {
        let mut made = Vec::new();
        for side in [-1., 1.] {
            let turned = angle + FORK_TURN * side;
            let at = along(from, turned, FORK_OUT);
            let [fork, whole] = self.fracture_roll(depth, fate);
            if fork > 0. {
                made.extend(self.forks(at, turned, depth + 1, weight * fork, fate));
            }
            if whole > 0. {
                made.push(Spawn {
                    frame: depth - 1,
                    ..self.icicle(at, turned, MADE_STILL, Some(weight * whole), true)
                });
            }
        }
        made
    }

    /// An icicle made at `from` flying along `angle` from age `still`, dealing `share` of the cold
    /// part when it can hit; one laid `near` the dummy is followed only while it can hit in an
    /// expected cast.
    fn icicle(
        &self,
        from: [f32; 2],
        angle: f32,
        still: u32,
        share: Option<f32>,
        near: bool,
    ) -> Spawn {
        let turn = RETURN_AGE + 1 + still - BURST_STILL;
        let returns = self.recurves && !self.expected && self.icicle_life > turn;
        let life = match (returns, self.expected && near) {
            (true, _) => turn,
            (false, true) => ICICLE_NEAR_LIFE,
            (false, false) => self.icicle_life,
        };
        let on_end = returns.then(|| self.returning(from, angle));
        Spawn {
            life: Some(life),
            on_end: on_end.into_iter().collect(),
            ..self.plain_icicle(from, angle, still, share)
        }
    }

    /// An icicle without modifiers (a Bombardment salvo's: no fork, no return).
    fn plain_icicle(&self, from: [f32; 2], angle: f32, still: u32, share: Option<f32>) -> Spawn {
        Spawn {
            object: ICICLE.into(),
            scale: Some([ICICLE_SCALE + self.tree.mods.size_bonus; 2]),
            orbit: Some(flight(from, angle, ICICLE_SPEED, still)),
            life: Some(self.icicle_life),
            ability: share.is_none(),
            share: share.and_then(|share| self.dealing(share)),
            ..Spawn::default()
        }
    }

    /// Recurving Stalactites: the icicle made at `from` flying along `angle` turns back toward
    /// `from` after 28 moves, 2 px a frame faster, for a fresh 0.75 s. Its first frame shows its
    /// first move back, so it faces back from there.
    fn returning(&self, from: [f32; 2], angle: f32) -> Spawn {
        let speed = ICICLE_SPEED + RETURN_SPEEDUP;
        let flown = ICICLE_SPEED * (RETURN_AGE + 1 - BURST_STILL) as f32 - speed;
        let turned = along(from, angle, flown);
        let back = angle + HALF_TURN;
        Spawn {
            orbit: Some(flight(turned, back, speed, 1)),
            life: Some(RETURN_LIFE),
            ..self.plain_icicle(turned, back, 1, None)
        }
    }

    /// StepChainLightningTravelingNew L0xe3-L0xf4: at each jump, Icicle Bombardment lets [234]
    /// icicles out 16 px round the orb at `at`, dealing [809] of its hit, one pack a salvo and no
    /// modifiers. By the dummy the first of them lands the pack's hit; away from it each flies on.
    fn salvo(&self, at: [f32; 2], frame: u32, weight: f32, near: bool) -> Vec<Spawn> {
        if self.bombard <= 0. {
            return Vec::new();
        }
        let n = self.icicles.max(1);
        let icicle = |i: u32| {
            let hits = !near || i == 0;
            if self.expected && !hits {
                return None;
            }
            let angle = FULL_TURN / n as f32 * i as f32;
            let share = hits.then_some(weight * self.bombard);
            let life = if self.expected && near {
                ICICLE_NEAR_LIFE
            } else {
                self.icicle_life
            };
            Some(Spawn {
                frame,
                life: Some(life),
                ..self.plain_icicle(along(at, angle, ICICLE_OUT), angle, MADE_STILL, share)
            })
        };
        (0..n).filter_map(icicle).collect()
    }

    /// Coldflash Volley (L0x2b8-L0x2cc): 3 + Excess Cold + its own icicles from the player, 10°
    /// apart about the aim, 8 px out, each hitting on its own.
    fn volley(&self) -> Vec<Spawn> {
        if !self.tree.learned(COLDFLASH) {
            return Vec::new();
        }
        let n = self.icicles + self.tree.own(COLDFLASH, "projectile_count").round().max(0.) as u32;
        let middle = (n as f32 - 1.) / 2.;
        let icicle = |i: u32| {
            let angle = VOLLEY_APART * (i as f32 - middle);
            let from = along([0., 0.], angle, VOLLEY_OUT);
            self.icicle(from, angle, MADE_STILL, Some(1.), false)
        };
        (0..n).map(icicle).collect()
    }
}

#[cfg(test)]
#[path = "flash_freeze_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "flash_freeze_tests.rs"]
mod tests;
