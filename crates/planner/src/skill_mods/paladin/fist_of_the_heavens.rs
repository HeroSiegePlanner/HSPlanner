//! Paladin's Fist of the Heavens: TalentsPaladin case 161 (Sep 16 exe, L0x36c-L0x403) drops a
//! Paladin_Fist_of_Heavens_obj, 0.75 big, at the cursor from yy 320 + 100i under gravity 0.4
//! (L0x3e4-L0x3e8). Landing, its Step_0 throws n = 3 + One with the Faith's 2r
//! Paladin_Holy_Bolt_obj 30 − n degrees apart round the aim, 8 px out, 12 px a frame for 0.4 s
//! (L0x1e-L0x50); Blessed One's Holynova of 0.1r × n, as big as the fist, takes their place, and
//! Divine Explosion adds a blast as big as the fist dealing 0.5r × n, the fist 5r % × n bigger
//! (L0x396-L0x398). Heaven's Wrath turns each bolt back to where it started for 0.5 s, its hits
//! 5r % stronger (Holy Bolt Alarm_10). Crusader of Heavens' 3r % runs the loop once more
//! (L0x38c). Forceful Salvation's fist leaves the player along the aim at 8 px a frame, releasing
//! all a landing makes every 30 frames from 15 and flying home after 81 (Alarm_0, Step_0).
//! Immaculate Warrior's warrior spirals out from the player and, its angle past 200, strikes a
//! Divine Explosion myRadius px along the aim dealing n hits (Warrior Step_0 L0x4-L0xc). Tiring
//! Combat's 1 + r orbits, 0.4 big, widen from 32 px round the player (Orbit Create_0, Step_0),
//! each hit rolling 15 + 5r % for a ring of n bolts at 0.4r (ProjectileCollision09Paladin 561).
//! The forceful fist is taken to live until it is home (its destroyTimer is set at run
//! time); a bolt keeps its size while it fades.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::pyro::{cursor, toward};
use crate::skill_motion::Trail;
use crate::skill_orbit::{Orbit, Slowdown, Spinup};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "fist_of_the_heavens";
const FAITH: &str = "one_with_the_faith";
const WRATH: &str = "heavens_wrath";
const CRUSADER: &str = "crusader_of_heavens";
const BLESSED: &str = "blessed_one";
const EXPLOSION: &str = "divine_explosion";
const FORCEFUL: &str = "forceful_salvation";
const WARRIOR: &str = "immaculate_warrior";
const TIRING: &str = "tiring_combat";
const COUNT: &str = "projectile_count";
const DAMAGE: &str = "of_total_damage";
const ARCANE: &str = "arcane_skill_damage";
const PERCENT: f32 = 0.01;
const BOLTS: f32 = 3.;
/// The fan steps 30 − n degrees.
const FAN: f32 = 30.;
const FIST_SIZE: f32 = 0.75;
const HEIGHT_STEP: f32 = 100.;
const BOLT_SKILL: &str = "holy_bolt";
const NOVA_SKILL: &str = "holy_nova";
const BOLT_OUT: f32 = 8.;
const BOLT_SPEED: f32 = 12.;
/// destroyTimer 0.4 s; Heaven's Wrath's way back 0.5 s.
const BOLT_LIFE: u32 = 24;
const RETURN_LIFE: u32 = 30;
const BLAST: &str = "Paladin_Fist_of_Heavens_Divine_Explosion_obj";
/// Other_7 ends it after its 14 frames at 30 fps.
const BLAST_LIFE: u32 = 28;
const FORCEFUL_FIST: &str = "Paladin_Fist_of_Heavens_obj:Forceful";
const RELEASE: &str = "Paladin_Fist_of_Heavens_obj_Step_0";
const FORCEFUL_SPEED: f32 = 8.;
/// returnTimer 1.35 s; forcefulTimer 0.25 s, then 0.5 s.
const RETURN_AT: u32 = 81;
const RELEASE_FIRST: u32 = 15;
const RELEASE_EVERY: u32 = 30;
/// Destroyed once within 48 px of the player.
const HOME: f32 = 48.;
const WARRIOR_OBJ: &str = "Paladin_Fist_of_Heavens_Warrior_obj";
/// myAngle passes 200 after 22 turns of angleForce, 3 growing 1.1 times a turn; myRadius is then
/// 8 + 8 × 22.
const STRIKE_STEPS: u32 = 22;
const WARRIOR_RADIUS: f32 = 8.;
const WARRIOR_SPIN: f32 = 3.;
const WARRIOR_SPINUP: f32 = 0.1;
const ORBIT: &str = "Paladin_Fist_of_Heavens_Orbit_obj";
const ORBIT_SIZE: f32 = 0.4;
const ORBIT_RADIUS: f32 = 32.;
const ORBIT_SPREAD: f32 = 3.35;
const ORBIT_SPEED: f32 = 6.75;
const ORBIT_SLOWDOWN: f32 = 0.005;
/// destroyTimer 0.75 s.
const ORBIT_LIFE: u32 = 45;
const RING: &str = "Paladin_Fist_of_Heavens_Orbit_obj:Ring";
/// maxScale 0.6 × the orbit's, deltaSpeed 6 from Holy Bolt's Create_0, destroyTimer 0.25 s.
const RING_SIZE: f32 = 0.6;
const RING_SPEED: f32 = 6.;
const RING_LIFE: u32 = 15;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let again = tree
        .proc(CRUSADER, DAMAGE)
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, again)
}

/// A use whose Crusader of Heavens roll comes up `again`: the fists, the warriors or the orbits.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, again: bool) -> Vec<Spawn> {
    let ([fist], Some(cast)) = (spawns, Cast::new(tree)) else {
        return spawns.to_vec();
    };
    let loops = 1 + u32::from(again);
    if let Some((_, more)) = tree.proc(TIRING, COUNT) {
        return vec![cast.orbits(tree, loops + more.round().max(0.) as u32)];
    }
    let one = |i: u32| {
        if tree.learned(WARRIOR) {
            cast.warrior()
        } else if tree.learned(FORCEFUL) {
            cast.forceful()
        } else {
            cast.falling(fist, i)
        }
    };
    (0..loops).map(one).collect()
}

/// What a use sets before its loop: the bolts, the aim and the shares its nodes give.
struct Cast {
    n: u32,
    aim: f32,
    /// The fist's growth from Divine Explosion.
    size: f32,
    wrath: f32,
    blessed: f32,
    blast: f32,
    bolt: Spawn,
    nova: Spawn,
}

impl Cast {
    fn new(tree: &Tree) -> Option<Self> {
        let bolt = skill_sim::skill(BOLT_SKILL)?.spawn.first()?.clone();
        let nova = skill_sim::skill(NOVA_SKILL)?.spawn.first()?.clone();
        let n = (BOLTS + tree.own(FAITH, COUNT)).round().max(1.) as u32;
        let size = tree.own(EXPLOSION, "projectile_size") * PERCENT * n as f32;
        Some(Cast {
            n,
            aim: toward([0.; 2], cursor(SKILL)),
            size: 1. + size,
            wrath: tree.own(WRATH, ARCANE) * PERCENT,
            blessed: tree.own(BLESSED, DAMAGE) * PERCENT,
            blast: tree.own(EXPLOSION, ARCANE) * PERCENT,
            bolt,
            nova,
        })
    }

    /// The fan's headings round `around`, 30 − n degrees apart.
    fn fan(&self, around: f32) -> impl Iterator<Item = f32> {
        let (n, step) = (self.n, FAN - self.n as f32);
        let from = around - (n - 1) as f32 / 2. * step;
        (0..n).map(move |i| from + step * i as f32)
    }

    /// A Paladin_Holy_Bolt_obj heading `heading` from 8 px out at `speed` px a frame for `life`,
    /// growing to `size` and dealing `share`; Heaven's Wrath then turns it back the way it came.
    fn bolt(&self, heading: f32, speed: f32, life: u32, size: f32, share: f32) -> Spawn {
        let thrown = Spawn {
            heading: Some(heading),
            offset: BOLT_OUT,
            speed,
            life: Some(life),
            grow: self.bolt.grow.map(|grow| Grow {
                max: Some(size),
                ..grow
            }),
            share: unless_one(share),
            ..self.bolt.clone()
        };
        if self.wrath <= 0. {
            return thrown;
        }
        let back = Spawn {
            heading: Some(heading + 180.),
            offset: 0.,
            scale: Some([size; 2]),
            grow: None,
            life: Some(RETURN_LIFE),
            active_from: Some(0),
            share: unless_one(share * (1. + self.wrath)),
            ..thrown.clone()
        };
        Spawn {
            fade: 0,
            on_end: vec![back],
            ..thrown
        }
    }

    /// A Paladin_Fist_of_Heavens_Divine_Explosion_obj `scale` big dealing `share`.
    fn explosion(scale: f32, share: f32) -> Spawn {
        Spawn {
            object: BLAST.into(),
            scale: Some([scale; 2]),
            life: Some(BLAST_LIFE),
            share: unless_one(share),
            ..Spawn::default()
        }
    }

    /// What the fist makes where it lands or releases, its fan round `around`: Divine Explosion's
    /// blast, then Blessed One's nova or the bolts.
    fn burst(&self, around: f32) -> Vec<Spawn> {
        let (fist, n) = (FIST_SIZE * self.size, self.n as f32);
        let blast = (self.blast > 0.).then(|| Self::explosion(fist, self.blast * n));
        let made: Vec<_> = if self.blessed > 0. {
            vec![Spawn {
                grow: self.nova.grow.map(|grow| Grow {
                    max: Some(fist),
                    ..grow
                }),
                share: unless_one(self.blessed * n),
                ..self.nova.clone()
            }]
        } else {
            let bolt = |heading| self.bolt(heading, BOLT_SPEED, BOLT_LIFE, 1., 1.);
            self.fan(around).map(bolt).collect()
        };
        blast.into_iter().chain(made).collect()
    }

    /// The `i`-th fist falling on the cursor, its burst where it lands.
    fn falling(&self, fist: &Spawn, i: u32) -> Spawn {
        Spawn {
            scale: Some([FIST_SIZE * self.size; 2]),
            fall: fist.fall.map(|fall| Fall {
                height: fall.height + HEIGHT_STEP * i as f32,
                ..fall
            }),
            on_end: self.burst(self.aim),
            ..fist.clone()
        }
    }

    /// Forceful Salvation's fist: from the player along the aim, then home, releasing a burst
    /// round the way it flies every 30 frames from 15.
    fn forceful(&self) -> Spawn {
        let release = |around: f32, first: u32| {
            let spawn = Spawn {
                object: RELEASE.into(),
                ability: true,
                life: Some(0),
                on_end: self.burst(around),
                ..Spawn::default()
            };
            Box::new(Trail {
                every: RELEASE_EVERY,
                first,
                gap: 0.,
                spawn,
                next: None,
            })
        };
        let gone = (RETURN_AT - RELEASE_FIRST).div_ceil(RELEASE_EVERY) * RELEASE_EVERY;
        let out = Spawn {
            object: FORCEFUL_FIST.into(),
            ability: true,
            layout: vec![Placement {
                frame: 0,
                offset: [0.; 2],
            }],
            heading: Some(self.aim),
            scale: Some([FIST_SIZE * self.size; 2]),
            speed: FORCEFUL_SPEED,
            life: Some(RETURN_AT),
            trail: Some(release(self.aim, RELEASE_FIRST)),
            ..Spawn::default()
        };
        let far = FORCEFUL_SPEED * RETURN_AT as f32;
        let home = Spawn {
            layout: Vec::new(),
            heading: Some(self.aim + 180.),
            life: Some(((far - HOME) / FORCEFUL_SPEED).round() as u32),
            trail: Some(release(self.aim + 180., gone + RELEASE_FIRST - RETURN_AT)),
            ..out.clone()
        };
        Spawn {
            on_end: vec![home],
            ..out
        }
    }

    /// Immaculate Warrior's warrior spiralling out from the player, then its strike myRadius px
    /// along the aim, dealing the n bolts' hit.
    fn warrior(&self) -> Spawn {
        let strike = Spawn {
            at_player: true,
            heading: Some(self.aim),
            offset: WARRIOR_RADIUS * (1 + STRIKE_STEPS) as f32,
            ..Self::explosion(self.size, self.n as f32)
        };
        Spawn {
            object: WARRIOR_OBJ.into(),
            ability: true,
            scale: Some([self.size; 2]),
            life: Some(STRIKE_STEPS + 1),
            orbit: Some(Orbit {
                radius: WARRIOR_RADIUS,
                speed: -WARRIOR_SPIN,
                spread: WARRIOR_RADIUS,
                at: self.aim + 180.,
                turns: true,
                spinup: Some(Spinup {
                    from: 1,
                    rate: WARRIOR_SPINUP,
                }),
                ..Orbit::CIRCLE
            }),
            on_end: vec![strike],
            ..Spawn::default()
        }
    }

    /// Tiring Combat's `count` orbits round the player, each hit rolling for a ring of bolts.
    fn orbits(&self, tree: &Tree, count: u32) -> Spawn {
        let scale = ORBIT_SIZE * self.size;
        let ring = tree.proc(TIRING, ARCANE).map(|(chance, part)| {
            let share = part * PERCENT;
            let size = scale * RING_SIZE;
            let bolt = |i: u32| {
                let heading = 360. * i as f32 / self.n as f32;
                self.bolt(heading, RING_SPEED, RING_LIFE, size, share)
            };
            Proc {
                chance,
                spawn: Spawn {
                    object: RING.into(),
                    ability: true,
                    life: Some(0),
                    on_end: (0..self.n).map(bolt).collect(),
                    ..Spawn::default()
                },
                pull: None,
                once: false,
            }
        });
        Spawn {
            object: ORBIT.into(),
            scale: Some([scale; 2]),
            life: Some(ORBIT_LIFE),
            orbit: Some(Orbit {
                radius: ORBIT_RADIUS,
                speed: ORBIT_SPEED,
                count,
                spread: ORBIT_SPREAD,
                wraps: true,
                slowdown: Some(Slowdown {
                    rate: ORBIT_SLOWDOWN,
                    floor: 0.,
                }),
                ..Orbit::CIRCLE
            }),
            procs: ring.into_iter().collect(),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "fist_of_the_heavens_parity_tests.rs"]
mod parity;
