//! Jotunn's Frost Sunder: TalentsJotunn case 340 (Sep 16 exe) swings the weapon (melee::strike)
//! and makes 4 + Frost Shrapnel's + Unstoppable Assault's Jotunn_Frost_Sunder_Icicle_obj 8 px out
//! round the player, 8° apart about the aim (L0x3ba-L0x3c1): one wave, or 1 + its rank on Gelid
//! Riptide's lucky cast, woken 0.1 s apart (L0x392-L0x393, L0x3bd, L0x3c8). An icicle flies 8 px a
//! frame and hits each enemy once, or spirals round the player with Unstoppable Assault
//! (L0x3d9-L0x3e1, Step_0 L4-L0x10). Its hits run ProjectileCollision18Jotunn: Onslaught's explosion
//! on each one (case 12) and, on a cast Frozen to the Core frostbites, Dissecting Vortex turning it
//! back for a second hit (case 13).
use super::flash_freeze::Fate;
use super::{Tree, jotunn, melee};
use crate::skill_effects::{Dice, Frostbite, Orbit, Proc};
use crate::skill_homing::VORTEX_WAIT;
use crate::skill_sim::{self, Spawn, replay_use};

const SKILL: &str = "frost_sunder";
const FROZEN: &str = "frozen_to_the_core";
const SHRAPNEL: &str = "frost_shrapnel";
const ONSLAUGHT: &str = "frost_sunder_onslaught";
const VORTEX: &str = "dissecting_vortex";
const RIPTIDE: &str = "gelid_riptide";
const ASSAULT: &str = "unstoppable_assault";
/// Casts replayed, so Frozen to the Core's and Gelid Riptide's rolls show their odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x37e, L0x38c, L0x38f).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;

/// L0x361, L0x3ba, L0x3bf: 4 icicles, 8° apart about the aim (dir + 8i - 4n + 4).
const ICICLES: u32 = 4;
const APART: f32 = 8.;
/// L0x3c1: made 8 px out from the player along its angle.
const OUT: f32 = 8.;
/// L0x362, L0x3e4: deltaSpeed 8 x roomSpd.
const SPEED: f32 = 8.;
/// L0x363: destroyTimer 1.5 s; L0x397: x 0.625 with Unstoppable Assault.
const TIMER: f64 = 1.5;
const ORBIT_TIMER: f64 = 0.625;
/// L0x3c8: wave w's icicles wake at alarm[0] = 1 + 0.1 s x w.
const WAVE_GAP: f64 = 0.1;
/// Jotunn_Frost_Sunder_Icicle_obj Create_0 L0x16-L0x1a: 0.9 big, invisible and asleep; Alarm_0
/// wakes it a frame on and only then does Step_1 let the parent's Begin Step set its speed:
/// made in the player's Step, its hit check at age 2 still sees where it was made.
const ICICLE: &str = "Jotunn_Frost_Sunder_Icicle_obj";
const ICICLE_SCALE: f32 = 0.9;
const STILL: u32 = 3;
/// L0x3d9-L0x3e1 and Step_0 L4-L0x10: with Unstoppable Assault it circles the player from
/// orbitAngle dir + 360 / n x i at orbitRadius 8 + 8 x (k mod 4), k counted on over the waves,
/// 4 px wider and 7° further each Step (Create_0 L5, L8), facing its turn + 90°; its hit check
/// sees the placement a Step behind.
const ORBIT_FIRST: f32 = 8.;
const ORBIT_RING: f32 = 8.;
const ORBIT_RINGS: u32 = 4;
const ORBIT_SPREAD: f32 = 4.;
const ORBIT_TURN: f32 = 7.;
const ORBIT_FACE: f32 = 90.;
/// Onslaught (PC18 case 12 L0xe1-L0xf7): an Explosion_Item_obj with Pirate_Explosion_Ice_spr on
/// the enemy, 1 + [821][1] big, dealing [821][0] of the icicle's damage; deadly at 4 frames, gone
/// with the sprite's 9 frames at 30 fps x imgSpeedMult 0.75.
const BLAST: &str = "Explosion_Item_obj:Pirate_Explosion_Ice_spr";
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 24;
/// Dissecting Vortex (PC18 case 13 L0xfe-L0x106): with [35] set, the hit slows the icicle to 0.65
/// of its speed from the next Begin Step and adds 1.25 s to its destroyTimer; 0.25 s on it forgets
/// whom it hit and homes back (skill_homing.rs). Drawn from the frame after the hit, a move on.
const RETURN: &str = "Jotunn_Frost_Sunder_Icicle_obj:Vortex";
const SLOWED: f32 = 0.65;
const RETURN_TIMER: f64 = 1.25;
/// A frostbite lasts a second after the hit that leaves it, the engine's ailment uptime.
const FROSTBITE_FRAMES: u32 = 60;
/// Frames an icicle alone is followed for the age of its first hit.
const PROBE_LIFE: u32 = 60;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &mut Dice::of_cast(tree.cast))
}

/// The cast whose rolls `fate` decides: the swing and the icicles of every wave.
pub(super) fn cast(_: &[Spawn], tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, fate);
    std::iter::once(cast.strike())
        .chain(cast.icicles())
        .collect()
}

/// The odds `node`'s roll for the cast came up (irandom(99) < its chance): 0 when not learned.
fn roll(tree: &Tree, node: &str, fate: &mut impl Fate) -> f32 {
    match tree.proc(node, "") {
        Some((chance, _)) if chance > 0. => fate.split(chance)[0],
        _ => 0.,
    }
}

/// Frames between two waves.
fn wave_frames() -> u32 {
    (WAVE_GAP * SECOND).round() as u32
}

/// One cast: what case 340 reads from the subtree (L0x379-L0x398) and rolls for it.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    /// Icicles a wave holds: 4 + Frost Shrapnel's + Unstoppable Assault's (L0x382, L0x396).
    count: u32,
    /// Unstoppable Assault: they circle the player (L0x398, L0x3d9).
    orbits: bool,
    /// The odds of each wave: the first, then Gelid Riptide's (L0x392-L0x393).
    waves: Vec<f32>,
    /// The odds Frozen to the Core's roll came up (L0x37d-L0x37e).
    frost: f32,
    /// [35]: the frostbite a hit leaves, as a share of the icicle's damage.
    bite: f32,
    /// [821]: Onslaught's share of the icicle's damage and its added size (L0x38c).
    blast: Option<[f32; 2]>,
    /// [822]: Dissecting Vortex turns a frostbitten icicle back (L0x390).
    vortex: bool,
    /// [185]: Dissecting Vortex's extra share of a hit on a frostbitten enemy (L0x38f).
    frostbitten: f32,
    scale: f32,
    life: u32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, fate: &mut impl Fate) -> Self {
        let count = |node: &str| tree.own(node, "projectile_count").round().max(0.) as u32;
        let share = |node: &str, key: &str| (f64::from(tree.own(node, key)) * PERCENT) as f32;
        let frost = roll(tree, FROZEN, fate);
        let riptide = roll(tree, RIPTIDE, fate);
        // [s9] = r more waves: the planner's extra_volleys_pct 100r.
        let volleys = tree
            .proc(RIPTIDE, "extra_volleys_pct")
            .map_or(0., |(_, pct)| pct);
        let more = if riptide > 0. {
            (f64::from(volleys) * PERCENT).round() as usize
        } else {
            0
        };
        let orbits = tree.learned(ASSAULT);
        let timer = TIMER * SECOND * if orbits { ORBIT_TIMER } else { 1. };
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        let blast = tree.learned(ONSLAUGHT).then(|| {
            [
                share(ONSLAUGHT, "of_total_damage"),
                share(ONSLAUGHT, "area_of_effect"),
            ]
        });
        Self {
            tree,
            count: ICICLES + count(SHRAPNEL) + count(ASSAULT),
            orbits,
            waves: std::iter::once(1.)
                .chain(std::iter::repeat_n(riptide, more))
                .collect(),
            frost,
            bite: tree.applies(FROZEN, "frostbite") / 100.,
            blast,
            vortex: tree.learned(VORTEX),
            frostbitten: share(VORTEX, "extra_damage_frost_bitten"),
            scale: ICICLE_SCALE + tree.mods.size_bonus,
            life: jotunn::damage_life(timer, stretch),
        }
    }

    /// The weapon's swing, with the player's [185] (L0x3b1).
    fn strike(&self) -> Spawn {
        Spawn {
            vs_frostbitten: self.frostbitten,
            ..melee::strike(1. + self.tree.mods.size_bonus)
        }
    }

    /// Every wave's icicles, each wave woken 0.1 s after the last (L0x3bd-L0x3e7).
    fn icicles(&self) -> Vec<Spawn> {
        let contacts: Vec<Option<u32>> = (0..self.count)
            .map(|i| {
                if self.returns() {
                    self.contact(i)
                } else {
                    None
                }
            })
            .collect();
        let waves = self.waves.iter().enumerate();
        let made = waves.flat_map(|(wave, &weight)| {
            let contacts = &contacts;
            (0..self.count).map(move |i| {
                let icicle = if self.orbits {
                    self.circling(i, wave as u32 * self.count + i, weight)
                } else {
                    self.flying(i, weight, contacts[i as usize])
                };
                Spawn {
                    frame: wave as u32 * wave_frames(),
                    ..icicle
                }
            })
        });
        made.collect()
    }

    /// The `i`-th icicle's angle about the aim.
    fn angle(&self, i: u32) -> f32 {
        APART * (i as f32 - (self.count as f32 - 1.) / 2.)
    }

    /// Whether a frostbitten icicle turns back: Dissecting Vortex on a cast Frozen to the Core
    /// frostbites; a circling one is placed on its circle whatever its direction.
    fn returns(&self) -> bool {
        self.vortex && self.frost > 0. && !self.orbits
    }

    /// The `i`-th icicle flying straight from 8 px out.
    fn plain(&self, i: u32) -> Spawn {
        let angle = self.angle(i);
        let from = jotunn::along([0., 0.], angle, OUT);
        Spawn {
            object: ICICLE.into(),
            scale: Some([self.scale; 2]),
            orbit: Some(jotunn::flight(from, angle, SPEED, STILL)),
            life: Some(self.life),
            ..Spawn::default()
        }
    }

    /// The age at which the `i`-th icicle first hits the dummy, if it does.
    fn contact(&self, i: u32) -> Option<u32> {
        let (fx, hitbox) = (skill_sim::skill(SKILL)?, crate::hitbox::skill(SKILL)?);
        let probe = Spawn {
            life: Some(PROBE_LIFE),
            ..self.plain(i)
        };
        replay_use(fx, hitbox, &[probe], 1, 0).hits.first().copied()
    }

    /// The `i`-th icicle at odds `weight`, ended by its hit at age `contact` when it turns back.
    fn flying(&self, i: u32, weight: f32, contact: Option<u32>) -> Spawn {
        let back = contact.map(|hit| self.returning(hit, weight));
        Spawn {
            ends_on_contact: back.is_some(),
            on_end: back.into_iter().collect(),
            ..self.hitting(self.plain(i), weight)
        }
    }

    /// Dissecting Vortex's turn back of an icicle that hit at age `hit`: on along its flight at
    /// 0.65 of its speed, it forgets whom it hit and homes on the dummy 0.25 s after the hit
    /// (skill_homing.rs), passing through it, until its stretched destroyTimer runs out.
    fn returning(&self, hit: u32, weight: f32) -> Spawn {
        let lasts = self.life + (RETURN_TIMER * SECOND).round() as u32;
        let back = Spawn {
            object: RETURN.into(),
            offset: SPEED,
            turn: Some(0.),
            speed: SPEED * SLOWED,
            scale: Some([self.scale; 2]),
            active_from: Some(VORTEX_WAIT),
            life: Some(lasts.saturating_sub(hit + 1)),
            ..Spawn::default()
        };
        self.hitting(back, weight * self.frost)
    }

    /// The `i`-th icicle of a wave on Unstoppable Assault's spiral, the `ring`-th made over the
    /// waves (its radius cycles with them), at odds `weight`.
    fn circling(&self, i: u32, ring: u32, weight: f32) -> Spawn {
        let start = FULL_TURN / self.count as f32 * i as f32;
        let radius = ORBIT_FIRST + ORBIT_RING * (ring % ORBIT_RINGS) as f32;
        let icicle = Spawn {
            object: ICICLE.into(),
            scale: Some([self.scale; 2]),
            orbit: Some(Orbit {
                radius: radius - ORBIT_SPREAD,
                spread: ORBIT_SPREAD,
                speed: ORBIT_TURN,
                at: start - 2. * ORBIT_TURN,
                turns: true,
                face: ORBIT_FACE,
                ..Orbit::CIRCLE
            }),
            life: Some(self.life),
            ..Spawn::default()
        };
        self.hitting(icicle, weight)
    }

    /// `spawn` dealing the icicle's hit at odds `weight`, with what the case hands its hits:
    /// Onslaught's explosion, the frostbite and Dissecting Vortex's [185] (L0x3cb-L0x3d6).
    fn hitting(&self, spawn: Spawn, weight: f32) -> Spawn {
        Spawn {
            share: (weight != 1.).then_some(weight),
            procs: self.blast(weight).into_iter().collect(),
            frostbite: self.frostbite(1.),
            vs_frostbitten: self.frostbitten,
            ..spawn
        }
    }

    /// Onslaught's explosion on an icicle's hit (it keeps the icicle's [35] and [185], L0xf1-L0xf2).
    fn blast(&self, weight: f32) -> Option<Proc> {
        let [share, size] = self.blast?;
        let spawn = Spawn {
            object: BLAST.into(),
            at_enemy: true,
            scale: Some([1. + size + self.tree.mods.size_bonus; 2]),
            active_from: Some(BLAST_ACTIVE),
            life: Some(BLAST_LIFE),
            share: Some(share * weight),
            frostbite: self.frostbite(1. / share),
            vs_frostbitten: self.frostbitten,
            ..Spawn::default()
        };
        Some(Proc {
            chance: 1.,
            spawn,
            pull: None,
            once: false,
        })
    }

    /// Frozen to the Core's frostbite (L0x37e, L0x3ce): floor((physical + cold) x 30r%) a hit,
    /// `per` of it on an object dealing the icicle's hit 1 / `per` times.
    fn frostbite(&self, per: f32) -> Option<Frostbite> {
        (self.frost > 0. && self.bite > 0.).then_some(Frostbite {
            chance: self.frost,
            share: self.bite * per,
            lasts: FROSTBITE_FRAMES,
        })
    }
}

#[cfg(test)]
#[path = "frost_sunder_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "frost_sunder_tests.rs"]
mod tests;
