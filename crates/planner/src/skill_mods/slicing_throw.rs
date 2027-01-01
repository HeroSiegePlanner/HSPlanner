//! Butcher's Slicing Throw: TalentsButcher case 362 (Sep 16 exe 0x1467c86ba) throws a
//! Butcher_Slicing_Throw_obj from the player along the aim (L0x88-L0xa1). It flies out until its
//! returnTimer runs out, forgets whom it hit and flies back to the player from a standstill: one
//! hit out and one back on the dummy, each dealing damage[0] only (L0x96), the physical part.
//! Slicing Vortex circles it round the player instead (isOrbit); Bladesaw Massacre throws a row of
//! saws along the aim instead (L0x71-L0x85). Each hit runs ProjectileCollision21Butcher
//! (0x145275f50) for the effects its carrier holds, in collision order (L0x67-L0x6f): Splitting
//! Chain's chain (case 824), Bloody Combustion's ripple on a burning enemy (825), Daisy's Regards'
//! pentagram (827) and Splitting Blade's copies (826), which end the carrier. What a case makes
//! holds the carrier's effects but its own (InheritModifiers), so a chain, ripple or pentagram made
//! while the carrier still holds [826] splits on its own first hit. Cuts and Wounds and Burn the
//! Corpses roll once a cast (L0x36, L0x43) and leave no object.
use super::Tree;
use super::butcher;
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_timer_out, flight};
use super::pyro::toward;
use crate::skill_chain::chain_end;
use crate::skill_effects::{Dice, Drift, Orbit, Proc};
use crate::skill_motion::Accel;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "slicing_throw";
const SWIFT: &str = "one_swift_strike";
const CHAINING: &str = "splitting_chain";
const BURN: &str = "burn_the_corpses";
const STORM: &str = "bladestorm";
const COMBUSTION: &str = "bloody_combustion";
const SPLITTING: &str = "splitting_blade";
const VORTEX: &str = "slicing_vortex";
const SAWS: &str = "bladesaw_massacre";
const REGARDS: &str = "daisys_regards";
/// Casts replayed: a cast carries nothing to the next; Burn the Corpses' once-a-cast roll matters
/// only to Bloody Combustion's procs, which make a use chancy (8 replays, each its own roll).
pub(super) const CASTS: u64 = 1;
/// zpm1: the case turns a node's percent into a share (L0x31-L0x5a).
const PERCENT: f32 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
/// Season 11 notes: "Changed AOE effectiveness to 50%" (the hit area atlas's bonus 0.5).
pub(super) const AOE_EFFECTIVENESS: f32 = 0.5;

/// Butcher_Slicing_Throw_obj (726): case L0x1a 1.1 big, L0x1d deltaSpeed 10 × roomSpd, L0x1c
/// returnTimer 0.915 s; One Swift Strike adds its speed (L0x64) and takes 0.65 of it off the
/// returnTimer (L0x5e). Made in the player's Step, its age-2 hit check sees one move.
pub(super) const THROW: &str = "Butcher_Slicing_Throw_obj";
const THROW_SCALE: f32 = 1.1;
const THROW_SPEED: f32 = 10.;
const THROW_TIMER: f64 = 0.915;
const SWIFT_TIMER_SHARE: f64 = 0.65;
const THROW_STILL: u32 = 2;
/// Step_0 L0x30-L0x34: the Step its returnTimer is out it sets destroyTimer 2 s, retrn and
/// singleHitListClear and drops deltaSpeed to 0; from then on (L0x39-L0x43) it heads for
/// (host.x, host.y + 6) (L0x1b-L0x1c), 0.175 px a frame faster each Step up to 10, and ends where
/// it is within 1.5 × deltaSpeed of it. The parent's Begin Step makes deltaSpeed its speed.
const HOME: [f32; 2] = [0., 6.];
const RETURN_STEP: f32 = 0.175;
const RETURN_SPEED: f32 = 10.;
const RETURN_NEAR: f32 = 1.5;
const RETURN_TIMER: f64 = 2.;
/// Slicing Vortex (L0x4b-L0x52, L0x8a, Alarm_1 L9-L0xf): orbitSpeed 10 × (1 + 35r %) degrees a
/// Step, never One Swift Strike's; orbitAngle the aim - 90, orbitRadius 8 (Create_0 L0x18), 1.25
/// px wider a Step (L0x17); returnTimer 3 s. Step_0 L0x20-L0x2c places it round (host.x, host.y +
/// 6) after the parent's hit check and sets singleHitListClear each time orbitReset passes 360°
/// (L0x2b), which the parent reads only after its next check: the clear lands a frame late.
const VORTEX_TURN: f32 = 10.;
const VORTEX_START: f32 = -90.;
const VORTEX_RADIUS: f32 = 8.;
const VORTEX_WIDEN: f32 = 1.25;
const VORTEX_TIMER: f64 = 3.;
const VORTEX_PLACED: u32 = 2;
/// Bladesaw Massacre (L0x57, L0x73-L0x85): 4 + r Butcher_Slicing_Throw_Bladesaw_obj, 0.75 of the
/// throw's size, maxLength 50 × (i + 1), returnTimer 4 s. Its Step_0 (L0x12-L0x1f) reaches out from
/// the player along the aim deltaSpeed 10 a Step (Create_0 L8) and sets tick_frequency 0.33 s on
/// arrival; its built-in speed (deltaSpeed, direction 0) shifts it 10 px right after each placing.
const SAW: &str = "Butcher_Slicing_Throw_Bladesaw_obj";
const SAW_SIZE: f32 = 0.75;
const SAW_STEP: f32 = 50.;
const SAW_SPEED: f32 = 10.;
const SAW_TIMER: f64 = 4.;
const SAW_TICK: f64 = 0.33;

/// Splitting Blade (PC21 case 826 L0x11b-L0x137): 2 + r Butcher_Slicing_Throw_obj made 8 px from
/// the enemy along the carrier's direction + 24 × i - 12 × (n - 1), deltaSpeed 7.5, Create's
/// returnTimer and 1 big; then [826] = 0 and alarm[10] = 1 end the carrier. Made in its Step, a
/// copy's sim age runs a Step behind the game's (drawn as its own variant, shown from that Step).
pub(super) const COPY: &str = "Butcher_Slicing_Throw_obj:Copy";
const SPLIT_FAN: f32 = 24.;
const SPLIT_OUT: f32 = 8.;
const SPLIT_SPEED: f32 = 7.5;
const SPLIT_SCALE: f32 = 1.;
const SPLIT_STILL: u32 = 1;
const SPLIT_ACTIVE: u32 = 1;
/// A chain, ripple or pentagram never turns: GameMaker's direction 0.
const REST_DIRECTION: f32 = 0.;
/// Splitting Chain (PC21 case 824 L0xe-L0x1e): a Butcher_Slicing_Throw_Chain_obj on the enemy, its
/// carrier's size, max_bounces 5, damage[0] copied: a traveling chain (Create_0 L0xc) that hits a
/// lone dummy every 3 frames until its jumps run out (skill_chain.rs), a Step behind in the sim.
const CHAIN: &str = "Butcher_Slicing_Throw_Chain_obj";
const CHAIN_BOUNCES: u32 = 5;
const CHAIN_ACTIVE: u32 = 1;
const CHAIN_TICK: f32 = 1.;
/// Daisy's Regards (PC21 case 827 L0x3e-L0x4b): a Butcher_Slicing_Throw_Daisys_Regard_obj on the
/// enemy dealing damage[0] × (1 + 30r %), on every hit. Create_0: singleHit, 0.65 big, deadlyFrames
/// and destroyTimer 0.25 s; Alarm_10 sets fade and Step_0 L6-L7 takes 0.05 × maxScale 0.5 a frame.
const REGARD: &str = "Butcher_Slicing_Throw_Daisys_Regard_obj";
const REGARD_SCALE: f32 = 0.65;
const REGARD_TIMER: f64 = 0.25;
const REGARD_ACTIVE: u32 = 1;
const REGARD_SHRINK: f32 = 0.025;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy`, aimed along +x, its rolls decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    aimed(tree, dummy, AIM, fate)
}

/// The cast aimed `aim` degrees: Bladesaw Massacre's saws, or the throw.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim, fate);
    if cast.saws() > 0 {
        return cast.bladesaws();
    }
    vec![cast.throw()]
}

/// The Step whose returnTimer, `timer` frames at age 1 and a frame less each Step, is out.
pub(super) fn switch_age(timer: f64) -> u32 {
    timer.max(0.).ceil() as u32 + 1
}

/// Steps the way back from `from` takes: its hit check at age r sees r moves of 0.175 × m px
/// (up to 10), and the Step whose deltaSpeed, 0.175 × (r + 2), finds it within 1.5 times of home
/// ends it, the switch's 2 s destroyTimer at the latest.
pub(super) fn return_life(from: [f32; 2]) -> u32 {
    let cap = (RETURN_TIMER * SECOND) as u32 - 1;
    let heading = toward(from, HOME);
    let step = |m: u32| (RETURN_STEP * m as f32).min(RETURN_SPEED);
    let mut pos = from;
    for r in 0..cap {
        let left = (HOME[0] - pos[0]).hypot(HOME[1] - pos[1]);
        if left <= RETURN_NEAR * step(r + 2) {
            return r + 1;
        }
        pos = along(pos, heading, step(r + 1));
    }
    cap
}

/// The way back of a blade that turned at `from`, from the second Step after its switch: a fresh
/// instance stands for the switch's singleHitListClear (the Step between keeps the old list, which
/// matters only for a dummy where it turns), heading home, its first move 0.175 px.
fn homeward(from: [f32; 2], blade: Spawn) -> Spawn {
    Spawn {
        turn: Some(toward(from, HOME) - toward([0.; 2], from)),
        speed: RETURN_SPEED,
        accel: Some(Accel {
            from: RETURN_STEP,
            step: RETURN_STEP,
            rate: 0.,
            steer: None,
        }),
        active_from: Some(0),
        life: Some(return_life(from)),
        on_end: Vec::new(),
        ..blade
    }
}

/// The effects a carrier holds that make objects, in its collision order.
#[derive(Clone, Copy, Debug)]
struct Held {
    chain: bool,
    ripple: bool,
    regard: bool,
    split: bool,
}

/// One cast: the tree, where the dummy stands, the aim and what the case set for it.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    aim: f32,
    /// Share of the skill's hit the throw deals: damage[0], the physical part.
    share: f32,
    /// Odds the dummy burns: always with Daisy's Regards, whose pentagrams burn it cast after
    /// cast; else Burn the Corpses' cast roll, its burn on the carrier ([18] comes before 825).
    burning: f32,
    /// Whether each hit's procs are laid out at their odds, as the engine averages them.
    weighs: bool,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Self {
        let burning = if tree.learned(REGARDS) {
            1.
        } else {
            tree.proc(BURN, "")
                .map_or(0., |(chance, _)| fate.split(chance)[0])
        };
        Self {
            tree,
            dummy,
            aim,
            share: 1. - tree.mods.elemental,
            burning,
            weighs: fate.weighs(),
        }
    }

    fn rank_count(&self, node: &str) -> u32 {
        self.tree.own(node, "projectile_count").round().max(0.) as u32
    }

    fn saws(&self) -> u32 {
        self.rank_count(SAWS)
    }

    /// What the case's own objects hold: the saws never [826] (L0x7c-L0x83).
    fn held(&self, saws: bool) -> Held {
        Held {
            chain: self.tree.learned(CHAINING),
            ripple: self.tree.learned(COMBUSTION) && self.burning > 0.,
            regard: self.tree.learned(REGARDS),
            split: self.tree.learned(SPLITTING) && !saws,
        }
    }

    /// The size the case's objects take: Bladestorm's share (L0x31, L0x62) and half the build's
    /// size bonus.
    fn sized(&self, base: f32) -> f32 {
        let storm = self.tree.own(STORM, "projectile_size") * PERCENT;
        base * (1. + storm) + AOE_EFFECTIVENESS * self.tree.mods.size_bonus
    }

    fn swift(&self) -> f32 {
        self.tree.own(SWIFT, "projectile_speed_pct") * PERCENT
    }

    /// The returnTimer frames after One Swift Strike's cut (L0x5d-L0x5e).
    fn timer(&self, seconds: f64) -> f64 {
        seconds * SECOND * (1. - SWIFT_TIMER_SHARE * f64::from(self.swift()))
    }

    /// The throw, or Slicing Vortex's orbit, and its way back unless Splitting Blade ends it on
    /// its first hit.
    fn throw(&self) -> Spawn {
        let held = self.held(false);
        let scale = self.sized(THROW_SCALE);
        let blade = Spawn {
            object: THROW.into(),
            scale: (scale != THROW_SCALE).then_some([scale; 2]),
            share: share(self.share),
            procs: self.carried(held, scale, self.share, self.aim),
            ..Spawn::default()
        };
        let (out, switch) = if self.tree.learned(VORTEX) {
            self.vortex()
        } else {
            let speed = THROW_SPEED * (1. + self.swift());
            let switch = switch_age(self.timer(THROW_TIMER));
            let turned = along([0.; 2], self.aim, speed * switch as f32);
            let orbit = flight([0.; 2], self.aim, speed, THROW_STILL);
            ((orbit, turned), switch)
        };
        let (orbit, turned) = out;
        if held.split {
            return Spawn {
                orbit: Some(orbit),
                ends_on_contact: true,
                life: Some(switch + 2),
                ..blade
            };
        }
        Spawn {
            orbit: Some(orbit),
            life: Some(switch + 2),
            on_end: vec![homeward(turned, blade.clone())],
            ..blade
        }
    }

    /// Slicing Vortex's circle, where it stands when it turns home, and the Step it does.
    fn vortex(&self) -> ((Orbit, [f32; 2]), u32) {
        let pace = self.tree.own(VORTEX, "projectile_speed_pct") * PERCENT;
        let turn = VORTEX_TURN * (1. + pace);
        let switch = switch_age(self.timer(VORTEX_TIMER));
        let start = self.aim + VORTEX_START;
        let orbit = Orbit {
            radius: VORTEX_RADIUS - VORTEX_WIDEN,
            spread: VORTEX_WIDEN,
            speed: turn,
            below: HOME[1],
            at: start,
            from: VORTEX_PLACED,
            clears: true,
            late: true,
            ..Orbit::CIRCLE
        };
        let radius = VORTEX_RADIUS + VORTEX_WIDEN * switch as f32;
        let turned = along(HOME, start + turn * switch as f32, radius);
        ((orbit, turned), switch)
    }

    /// Bladesaw Massacre's saws.
    fn bladesaws(&self) -> Vec<Spawn> {
        let held = self.held(true);
        let scale = self.sized(THROW_SCALE * SAW_SIZE);
        (0..self.saws()).map(|i| self.saw(i, held, scale)).collect()
    }

    /// The `i`-th saw: out to its length, resting there and clearing its hits on its tick from
    /// the 21st Step after its arrival, then home.
    fn saw(&self, i: u32, held: Held, scale: f32) -> Spawn {
        let length = SAW_STEP * (i + 1) as f32;
        let arrival = (length / SAW_SPEED).ceil() as u32;
        let tick = (SAW_TICK * SECOND) as f32;
        let first_clear = arrival + 1 + tick.ceil() as u32;
        let switch = switch_age(SAW_TIMER * SECOND);
        let rest = along([SAW_SPEED, 0.], self.aim, length);
        let blade = Spawn {
            object: SAW.into(),
            scale: (scale != THROW_SCALE * SAW_SIZE).then_some([scale; 2]),
            share: share(self.share),
            procs: self.carried(held, scale, self.share, self.aim),
            ..Spawn::default()
        };
        let resting = Spawn {
            tick,
            active_from: Some(0),
            life: Some(switch + 2 - first_clear),
            on_end: vec![homeward(rest, blade.clone())],
            ..blade.clone()
        };
        Spawn {
            orbit: Some(Orbit {
                radius: -SAW_SPEED,
                spread: SAW_SPEED,
                widest: Some(length),
                at: self.aim,
                drift: Some(Drift {
                    from: [SAW_SPEED, 0.],
                    step: [0.; 2],
                }),
                ..Orbit::CIRCLE
            }),
            life: Some(first_clear),
            on_end: vec![resting],
            ..blade
        }
    }

    /// A proc's chance and the share its object deals: at its odds, every hit makes it at the
    /// chance's share of the hit.
    fn odds(&self, chance: f32, share: f32) -> (f32, f32) {
        if self.weighs {
            (1., share * chance)
        } else {
            (chance, share)
        }
    }

    /// What a carrier holding `held`, `scale` big, dealing `share` and heading `direction` makes on
    /// its hits, in collision order; each object holds the rest but its own.
    fn carried(&self, held: Held, scale: f32, share: f32, direction: f32) -> Vec<Proc> {
        let mut procs = Vec::new();
        let rolled = |(chance, spawn): (f32, Spawn)| Proc {
            chance,
            spawn,
            pull: None,
            once: false,
        };
        if held.chain
            && let Some((chance, _)) = self.tree.proc(CHAINING, "")
        {
            let (chance, part) = self.odds(chance, share);
            let rest = Held {
                chain: false,
                ..held
            };
            procs.push(rolled((chance, self.chain(rest, scale, part))));
        }
        if held.ripple
            && let Some((chance, _)) = self.tree.proc(COMBUSTION, "")
        {
            let (chance, part) = self.odds(chance * self.burning, share);
            let rest = Held {
                ripple: false,
                ..held
            };
            procs.push(rolled((chance, self.ripple(rest, scale, part))));
        }
        if held.regard {
            let grown = 1. + self.tree.own(REGARDS, "physical_skill_damage") * PERCENT;
            let rest = Held {
                regard: false,
                ..held
            };
            procs.push(rolled((1., self.regard(rest, share * grown))));
        }
        if held.split {
            let rest = Held {
                split: false,
                ..held
            };
            let n = self.rank_count(SPLITTING);
            let copies = (0..n).map(|i| self.copy(rest, share, direction, i, n));
            procs.extend(copies.map(|spawn| Proc {
                once: true,
                ..rolled((1., spawn))
            }));
        }
        procs
    }

    /// Splitting Chain's chain on the enemy: one hit and its copies when it still holds [826].
    fn chain(&self, held: Held, scale: f32, share: f32) -> Spawn {
        let life = if held.split {
            CHAIN_ACTIVE + 1
        } else {
            chain_end(CHAIN_BOUNCES, 0.) - 1
        };
        Spawn {
            object: CHAIN.into(),
            at_enemy: true,
            scale: Some([scale; 2]),
            tick: CHAIN_TICK,
            active_from: Some(CHAIN_ACTIVE),
            life: Some(life),
            share: Some(share),
            procs: self.carried(held, scale, share, REST_DIRECTION),
            ..Spawn::default()
        }
    }

    /// Bloody Combustion's blood ripple, its carrier's size, dealing its carrier's damage[0]
    /// (case 825 L0x2f adds the node's 0.3r to it).
    fn ripple(&self, held: Held, scale: f32, share: f32) -> Spawn {
        Spawn {
            procs: self.carried(held, scale, share, REST_DIRECTION),
            ..butcher::blood_ripple(scale, Some(share))
        }
    }

    /// Daisy's Regards' pentagram on the enemy.
    fn regard(&self, held: Held, share: f32) -> Spawn {
        let stretch = f64::from(self.tree.mods.duration_pct) / 100.;
        let timer = damage_timer_out(REGARD_TIMER * SECOND, stretch) - 1;
        Spawn {
            object: REGARD.into(),
            at_enemy: true,
            active_from: Some(REGARD_ACTIVE),
            deadly: Some((REGARD_TIMER * SECOND) as u32),
            life: Some(timer),
            fade: (REGARD_SCALE / REGARD_SHRINK).ceil() as u32,
            shrink: REGARD_SHRINK,
            share: Some(share),
            procs: self.carried(held, REGARD_SCALE, share, REST_DIRECTION),
            ..Spawn::default()
        }
    }

    /// The `i`-th of Splitting Blade's `n` copies: out from 8 px off the enemy, then home.
    fn copy(&self, held: Held, share: f32, direction: f32, i: u32, n: u32) -> Spawn {
        let dir = direction + SPLIT_FAN * i as f32 - SPLIT_FAN / 2. * (n - 1) as f32;
        let from = along(self.dummy, dir, SPLIT_OUT);
        let switch = switch_age(THROW_TIMER * SECOND);
        let turned = along(from, dir, SPLIT_SPEED * switch as f32);
        let blade = Spawn {
            object: COPY.into(),
            scale: Some([SPLIT_SCALE; 2]),
            share: Some(share),
            procs: self.carried(held, SPLIT_SCALE, share, dir),
            ..Spawn::default()
        };
        Spawn {
            at_enemy: true,
            orbit: Some(flight(from, dir, SPLIT_SPEED, SPLIT_STILL)),
            active_from: Some(SPLIT_ACTIVE),
            life: Some(switch + 1),
            on_end: vec![homeward(turned, blade.clone())],
            ..blade
        }
    }
}

fn share(value: f32) -> Option<f32> {
    (value != 1.).then_some(value)
}

#[cfg(test)]
#[path = "slicing_throw_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "slicing_throw_tests.rs"]
mod tests;
