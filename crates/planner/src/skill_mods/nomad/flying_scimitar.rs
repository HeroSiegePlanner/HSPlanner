//! Nomad's Flying Scimitar: TalentsNomad case 87 (Sep 16 exe) throws 1 + RSS391 Flying_Scimitar_obj
//! (1743) from the player, 8° apart round the aim (L0x46e), or 360/n° apart with Orbital Blade
//! Strike's ring (L0x46b); Afterslice's cast roll (L0x430-L0x431) throws a second volley, woken
//! 0.2 s later (L0x475). Each flies out spinning until its returnTimer runs out, forgets whom it
//! hit and flies back at its own speed to the player: one hit out and one back. Sticking Blade's
//! first hit glues it to the enemy until then, its hits ticking (PC05 L0x12b-L0x131).
use crate::hitbox;
use crate::skill_centre::Throw;
use crate::skill_effects::{Dice, Drift, Orbit, Slowdown};
use crate::skill_mods::Tree;
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::jotunn::along;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "flying_scimitar";
const AFTERSLICE: &str = "afterslice";
const FLIGHT: &str = "slice_and_flight";
const WIDENED: &str = "widened_blade";
const SWARM: &str = "flying_swarm";
const STICKING: &str = "sticking_blade";
const ORBITAL: &str = "orbital_blade_strike";
const PERCENT: f32 = 0.01;
/// Casts replayed, so Afterslice's second volley shows now and then.
pub(super) const CASTS: u64 = 8;
/// The aim, the sim's +x.
const AIM: f32 = 0.;
/// game_get_speed: frames a second.
const SECOND: f32 = 60.;
/// Flying_Scimitar_obj colliding as its sprite's box (sepMasks 0), turned.
pub(super) const SCIMITAR: &str = "Flying_Scimitar_obj:Hit";
/// L0x414-L0x416: deltaSpeed 9, 0.9 big, returnTimer 0.575 s; the speed bonus b takes 0.75 b of
/// the timer (L0x452) and adds b to the speed (L0x456).
const SPEED: f32 = 9.;
const SCALE: f32 = 0.9;
const RETURN_TIMER: f32 = 0.575;
const TIMER_CUT: f32 = 0.75;
/// L0x459, L0x46e: the fan's spacing.
const FAN: f32 = 8.;
const FULL_TURN: f32 = 360.;
/// L0x441: Flying Swarm's blades are 0.4 as big.
const SWARM_SCALE: f32 = 0.4;
/// L0x475: alarm[1] = 1 + 0.2 s × i wakes volley i (Alarm_1: activated, visible); asleep, it
/// already flies, unseen and harmless.
const VOLLEY_GAP: f32 = 0.2;
/// Made in the player's Step, it takes its speed in the parent's next Begin Step: the check at
/// age 2 sees its first move.
pub(crate) const FIRST_MOVE: u32 = 2;
/// Step_0 L0x2f-L0x48: returning, it heads for (host.x, host.y + 6) each Step and ends where its
/// check finds it within its speed of it.
const HOME: [f32; 2] = [0., 6.];
/// Create_0 spinForce 80; Step_0 L6-L0xc turns it after the parent's hit check, 2.5 less each
/// Step down to 20.
const SPIN: f32 = 80.;
const SPIN_SLOW: f32 = 2.5;
const SPIN_FLOOR: f32 = 20.;
/// PC05 L0x12b-L0x12f: Sticking Blade's hit sets tick_frequency 0.25 s × (1 − min(cut, 0.9)),
/// the cut 25 % a rank (L0x444, L0x48b).
const TICK: f32 = 0.25;
const TICK_CUT_CAP: f32 = 0.9;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy`, Afterslice's roll decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    let blades = Blades::new(tree);
    let second = tree
        .proc(AFTERSLICE, "")
        .map_or(0., |(chance, _)| fate.split(chance)[0]);
    let volleys = [(0, 1.), (1, second)].into_iter();
    let woken = volleys.filter(|&(_, weight)| weight > 0.);
    let thrown = woken.flat_map(|(i, weight)| (0..blades.count).map(move |j| (i, j, weight)));
    thrown
        .map(|(i, j, weight)| blades.blade(i, blades.heading(j), weight, dummy))
        .collect()
}

/// spinForce in the `step`-th Step after its waking: 82.5 before the first, which the sim turns
/// a Step early.
fn spin_force(step: u32) -> f32 {
    (SPIN - SPIN_SLOW * (step as f32 - 1.)).max(SPIN_FLOOR)
}

/// Its turn at its check `age` Steps after its making, woken at age 1.
fn turned(age: u32) -> f32 {
    (1..age).map(spin_force).sum()
}

/// The mask's turn of a leg made at the blade's age `from`, from then on as the blade's.
pub(crate) fn spun(from: u32) -> Orbit {
    Orbit {
        face: if from == 0 {
            -spin_force(0)
        } else {
            turned(from)
        },
        spin: spin_force(from),
        spindown: Some(Slowdown {
            rate: SPIN_SLOW,
            floor: SPIN_FLOOR,
        }),
        ..Orbit::CIRCLE
    }
}

/// The checks of a blade's way `home` from `from`, the last finding it within its speed of home.
pub(crate) fn way_home(from: [f32; 2], home: [f32; 2], speed: f32) -> u32 {
    let gap = (home[0] - from[0]).hypot(home[1] - from[1]);
    (gap / speed - 1.).ceil().max(1.) as u32
}

/// What the case sets for every blade of the cast.
struct Blades {
    count: u32,
    ring: bool,
    speed: f32,
    /// returnTimer frames.
    timer: f32,
    scale: f32,
    share: f32,
    tick: f32,
}

impl Blades {
    fn new(tree: &Tree) -> Self {
        let multiplier = |node: &str, key: &str| {
            if tree.learned(node) {
                tree.own(node, key) * PERCENT
            } else {
                1.
            }
        };
        let speed_pct =
            tree.own(FLIGHT, "projectile_speed_pct") + tree.own(ORBITAL, "projectile_speed_pct");
        let bonus = speed_pct * PERCENT;
        let extra = tree.own(SWARM, "projectile_count") + tree.own(ORBITAL, "projectile_count");
        let swarm = if tree.learned(SWARM) { SWARM_SCALE } else { 1. };
        let size = 1. + tree.own(WIDENED, "projectile_size") * PERCENT;
        let cut = (tree.own(STICKING, "faster_cast_rate") * PERCENT).min(TICK_CUT_CAP);
        Self {
            count: 1 + extra.round().max(0.) as u32,
            ring: tree.learned(ORBITAL),
            speed: SPEED * (1. + bonus),
            timer: RETURN_TIMER * SECOND * (1. - TIMER_CUT * bonus),
            scale: SCALE * size * swarm + tree.mods.size_bonus,
            share: multiplier(SWARM, "splash_of_total_damage")
                * multiplier(ORBITAL, "of_total_damage"),
            tick: if tree.learned(STICKING) {
                TICK * SECOND * (1. - cut)
            } else {
                0.
            },
        }
    }

    /// The `j`-th blade's direction: the fan or the ring round the aim.
    fn heading(&self, j: u32) -> f32 {
        let n = self.count as f32;
        match (self.count, self.ring) {
            (0 | 1, _) => AIM,
            (_, true) => AIM + FULL_TURN / n * j as f32,
            (_, false) => AIM + FAN * (j as f32 - (n - 1.) / 2.),
        }
    }

    /// The age its returnTimer is out: L0x1a-L0x24 count it down each woken Step while above 0.
    fn switch(&self) -> u32 {
        self.timer.max(0.).ceil() as u32 + 1
    }

    fn base(&self, weight: f32) -> Spawn {
        let share = self.share * weight;
        Spawn {
            object: SCIMITAR.into(),
            scale: Some([self.scale; 2]),
            share: (share != 1.).then_some(share),
            ..Spawn::default()
        }
    }

    /// Volley `i`'s blade flying along `heading`: made when its volley wakes, where the asleep
    /// blade has flown, out and back, or glued to the dummy from its first hit.
    fn blade(&self, i: u32, heading: f32, weight: f32, dummy: [f32; 2]) -> Spawn {
        let asleep = (VOLLEY_GAP * SECOND).round() as u32 * i;
        let from = along([0.; 2], heading, self.speed * asleep as f32);
        let switch = self.switch();
        let out = Throw {
            from,
            aim: heading,
            out: self.speed,
            reach: self.speed * (switch as f32 - 0.5),
            back: self.speed,
            home: HOME,
            near: 0.,
            first: FIRST_MOVE,
        };
        let base = Spawn {
            frame: asleep,
            active_from: Some(1),
            ..self.base(weight)
        };
        let glued = (self.tick > 0.)
            .then(|| self.contact(from, heading, dummy, switch))
            .flatten()
            .filter(|&contact| contact < switch);
        if let Some(contact) = glued {
            return Spawn {
                orbit: Some(Orbit {
                    throw: Some(out),
                    ..spun(0)
                }),
                life: Some(contact + 1),
                on_end: vec![self.glued(heading, contact, switch, weight, dummy)],
                ..base
            };
        }
        let turned = along(from, heading, self.speed * switch as f32);
        Spawn {
            orbit: Some(Orbit {
                throw: Some(out),
                ..spun(0)
            }),
            clears_at: Some(switch + 2),
            life: Some(switch + 2 + way_home(turned, HOME, self.speed)),
            ..base
        }
    }

    /// The first check, from its waking to its switch, that finds the blade on the dummy.
    fn contact(&self, from: [f32; 2], heading: f32, dummy: [f32; 2], last: u32) -> Option<u32> {
        let object = hitbox::skill(SKILL)?
            .objects
            .iter()
            .find(|o| o.name == SCIMITAR)?;
        (1..=last).find(|&age| {
            let pos = along(from, heading, self.speed * age.saturating_sub(1) as f32);
            skill_sim::overlaps(object, [self.scale; 2], pos, turned(age), dummy)
        })
    }

    /// Glued from the Step after its hit at `contact` (PC05 sets attachToTarget and its tick,
    /// Step_0 L0x13-L0x14 puts it on the enemy and its speed moves it on along `heading`) to the
    /// check after its switch; then home with a cleared list, still ticking.
    fn glued(
        &self,
        heading: f32,
        contact: u32,
        switch: u32,
        weight: f32,
        dummy: [f32; 2],
    ) -> Spawn {
        let at = along(dummy, heading, self.speed);
        let home = Throw {
            from: at,
            aim: heading,
            out: self.speed,
            reach: -1.,
            back: self.speed,
            home: HOME,
            near: 0.,
            first: 0,
        };
        let homeward = Spawn {
            orbit: Some(Orbit {
                throw: Some(home),
                ..spun(switch + 2)
            }),
            active_from: Some(0),
            life: Some(way_home(at, HOME, self.speed)),
            tick: self.tick,
            ..self.base(weight)
        };
        Spawn {
            orbit: Some(Orbit {
                drift: Some(Drift {
                    from: at,
                    step: [0.; 2],
                }),
                ..spun(contact + 1)
            }),
            keeps_hits: true,
            active_from: Some(0),
            life: Some(switch - contact + 1),
            tick: self.tick,
            on_end: vec![homeward],
            ..self.base(weight)
        }
    }
}

#[cfg(test)]
#[path = "flying_scimitar_parity_tests.rs"]
mod parity_tests;
