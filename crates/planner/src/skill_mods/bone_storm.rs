//! Demonspawn's Bone Storm: talent case 204 (Sep 16 exe 0x1465130e4) circles 10 + Forming
//! Storm's 5r Demonspawn_Bone_Storm_obj round the player, or with Bone Tornado or Bone Devils
//! makes a Demonspawn_Bone_Storm_Controller_obj whose Alarm_0 circles a ring of smaller bones
//! round itself (L0x18b). A hit of a bone holding [645] runs PC12 case 645: Spontanious
//! Dislocation's roll for a Bone Fragment on the enemy; of one holding [648] PC12 case 648:
//! Cycloning Bones' roll for a controller there with four bones. What either makes holds its
//! carrier's effects but its own (InheritModifiers), so the chain ends two objects down.
//! Orbit_Parent_obj's Alarm_0 reads as if the first bone destroyed its siblings; the
//! preview keeps every bone, as the engine does, until the game shows otherwise.
use super::Tree;
use super::bone_fragments::{FALL, PIERCING};
use super::demonspawn::{odds, rolled, unless_one};
use super::jotunn::{damage_life, flight};
use crate::skill_centre::Drift;
use crate::skill_effects::{Orbit, Proc};
use crate::skill_sim::{self, Spawn, TARGET_ABOVE};

const SKILL: &str = "bone_storm";
const FORMING: &str = "forming_storm";
const WINDS: &str = "demonic_winds";
const DISLOCATION: &str = "spontanious_dislocation";
const CYCLONING: &str = "cycloning_bones";
const TORNADO: &str = "bone_tornado";
const EVERLASTING: &str = "everlasting_storm";
const DEVILS: &str = "bone_devils";
const PERCENT: f64 = 0.01;
pub(super) const BONE: &str = "Demonspawn_Bone_Storm_obj";
pub(super) const CONTROLLER: &str = "Demonspawn_Bone_Storm_Controller_obj";
/// L0x12c, L0x14b: 10 bones and Forming Storm's.
const BONES: u32 = 10;
/// L0x13c, L0x1ad, L0x1ba: R0 = floor(16 × (1 + Forming Storm's size)); bone i circles
/// 2·R0 + R0·floor(c) px out, c rising 0.2 a bone from 1 in the game's doubles: six bones at
/// 3·R0 (1 + 5 × 0.2 falls short of 2), four at 4·R0, then five a ring.
const UNIT: f64 = 16.;
const C_STEP: f64 = 0.2;
/// L0x1ae, L0x1bb: bone i starts 72·i + 25·i degrees round.
const BONE_ANGLE: f32 = 97.;
/// L0x131, L0x1af: orbit_speed, degrees turned and px widened a Step, × (1 + Demonic Winds').
const SPEED: f64 = 4.;
/// Create_0: orbitRadius 1 widens orbit_speed a Step to orbit_radius_max, where Step_0 makes it
/// deadly; Orbit_Parent_obj turns it after its hit check round a point 6 px below its centre
/// and forgets whom it hit as the angle passes 360°, read a Step late (as Avalanche's flakes).
const START: f32 = 1.;
const BELOW: f32 = 6.;
/// L0x12d: destroyTimer 8 s; Everlasting Storm's −1 never ends it, held as 8 s are in the
/// preview, Skill Duration aside.
const TIMER: f64 = 480.;
/// Controller Alarm_0 (age 1): boneStormAmount bones 360/n° apart, 32 px out, 0.65 big, at
/// Create_0's orbit_speed 4 (Demonic Winds never reaches them), keeping the controller's
/// destroyTimer of 2 s.
const RING_FRAME: u32 = 1;
const RING_RADIUS: f32 = 32.;
const RING_SCALE: f32 = 0.65;
const RING_SPEED: f32 = 4.;
const RING_TIMER: f64 = 120.;
/// PC12 648: four bones round the enemy, dealing 36r % of the hit.
const CYCLONE_BONES: u32 = 4;
/// PC12 645: a Demonspawn_Bone_Fragment_obj on the enemy, as big as its carrier, flying on
/// (projType 0) at Create_0's deltaSpeed 8 from age 2, lobbed as Bone Fragments' are.
const FRAGMENT_SPEED: f32 = 8.;
const FRAGMENT_STILL: u32 = 2;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], false)
}

/// The cast with the dummy at `dummy`, the cursor above it and the aim along +x; `weighs` lays
/// every proc out at its odds, as the engine averages them.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], weighs: bool) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, weighs);
    if controlled(tree) {
        return cast.controller();
    }
    cast.storm()
}

/// Frames Everlasting Storm's storm is held before the next use takes over.
pub(super) fn held_frames(tree: &Tree) -> Option<u32> {
    (tree.learned(EVERLASTING) && !controlled(tree)).then(|| damage_life(TIMER, 0.))
}

/// L0x18b: Bone Tornado or Bone Devils makes the controller instead of the storm.
fn controlled(tree: &Tree) -> bool {
    tree.learned(TORNADO) || tree.learned(DEVILS)
}

/// Made `speed` px out a Step from 1 px to `ring`, turning `speed`° a Step from `at`, a Step
/// behind the game's: its hit check comes before its Step turns it.
fn widening(ring: f32, speed: f32, at: f32) -> Orbit {
    Orbit {
        radius: START - speed,
        spread: speed,
        widest: Some(ring),
        speed,
        at: at - speed,
        wraps: true,
        late: true,
        ..Orbit::CIRCLE
    }
}

/// The age at which a bone widening `speed` px a Step reaches `ring` and turns deadly.
fn armed(ring: f32, speed: f32) -> u32 {
    ((ring - START) / speed).ceil() as u32
}

/// Which collision effects a bone or fragment holds: Spontanious Dislocation's [645], Cycloning
/// Bones' [648].
#[derive(Clone, Copy)]
struct Held {
    dislocation: bool,
    cycloning: bool,
}

/// One cast: the tree, where the dummy stands and how its bones turn.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    /// orbit_speed with Demonic Winds, also Bone Tornado's deltaSpeed (L0x1a2).
    speed: f32,
    weighs: bool,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], weighs: bool) -> Self {
        let winds = f64::from(tree.own(WINDS, "projectile_speed_pct")) * PERCENT;
        Self {
            tree,
            dummy,
            speed: (SPEED * (1. + winds)) as f32,
            weighs,
            stretch: f64::from(tree.mods.duration_pct) * PERCENT,
        }
    }

    /// The case's bones hold [645] and [648] as learned (L0x1b6, L0x1b8).
    fn held(&self) -> Held {
        Held {
            dislocation: self.tree.learned(DISLOCATION),
            cycloning: self.tree.learned(CYCLONING),
        }
    }

    /// The storm: the case's loop of bones round the player (L0x1a7-L0x1bb).
    fn storm(&self) -> Vec<Spawn> {
        let count = BONES + self.tree.own(FORMING, "projectile_count") as u32;
        let size = f64::from(self.tree.own(FORMING, "area_of_effect")) * PERCENT;
        let unit = (UNIT * (1. + size)).floor();
        let stretch = if self.tree.learned(EVERLASTING) {
            0.
        } else {
            self.stretch
        };
        let life = damage_life(TIMER, stretch);
        let c = std::iter::successors(Some(1_f64), |c| Some(c + C_STEP));
        let rings = c.map(|c| (2. * unit + unit * c.floor()) as f32);
        let bones = rings.take(count as usize).enumerate();
        bones.map(|(i, ring)| self.bone(i, ring, life)).collect()
    }

    /// Bone `i` of the storm, `ring` px out.
    fn bone(&self, i: usize, ring: f32, life: u32) -> Spawn {
        let scale = 1. + self.tree.mods.size_bonus;
        Spawn {
            object: BONE.into(),
            scale: unless_one(scale).map(|scale| [scale; 2]),
            orbit: Some(Orbit {
                below: BELOW,
                ..widening(ring, self.speed, BONE_ANGLE * i as f32)
            }),
            active_from: Some(armed(ring, self.speed)),
            life: Some(life),
            procs: self.procs(1., scale, self.held()),
            ..Spawn::default()
        }
    }

    /// Bone Tornado's or Bone Devils' controller at the player, or with Bone Devils at the cursor
    /// (L0x18c-L0x191), running along the aim with Bone Tornado (L0x1a0-L0x1a2): Bone Tornado's
    /// 8r bones, else the storm's (L0x168). It holds [645] but not [648]. Its Begin Step moves it
    /// after the bones' Step has placed them, so they circle where it was a Step before.
    /// A tornado bone's lift past 180 px shrinks its circle to 4 px, past the ~133
    /// frames its ring lives without Skill Duration; left out.
    fn controller(&self) -> Vec<Spawn> {
        let tree = self.tree;
        let at = if tree.learned(DEVILS) {
            [self.dummy[0], -TARGET_ABOVE]
        } else {
            [0., 0.]
        };
        let (count, step) = if tree.learned(TORNADO) {
            (tree.own(TORNADO, "projectile_count") as u32, self.speed)
        } else {
            (BONES + tree.own(FORMING, "projectile_count") as u32, 0.)
        };
        let centre = Drift {
            from: [at[0] - step, at[1] + BELOW],
            step: [step, 0.],
        };
        let held = Held {
            cycloning: false,
            ..self.held()
        };
        let ring = self.ring(count, centre, 1., held).into_iter();
        ring.map(|bone| Spawn {
            frame: RING_FRAME,
            ..bone
        })
        .collect()
    }

    /// A controller's `count` bones round `centre`, dealing `share` and holding `held`.
    fn ring(&self, count: u32, centre: Drift, share: f32, held: Held) -> Vec<Spawn> {
        let scale = RING_SCALE + self.tree.mods.size_bonus;
        let life = damage_life(RING_TIMER, self.stretch);
        let bone = |k: u32| Spawn {
            object: BONE.into(),
            scale: Some([scale; 2]),
            orbit: Some(Orbit {
                drift: Some(centre),
                ..widening(RING_RADIUS, RING_SPEED, 360. / count as f32 * k as f32)
            }),
            active_from: Some(armed(RING_RADIUS, RING_SPEED)),
            life: Some(life),
            share: unless_one(share),
            procs: self.procs(share, scale, held),
            ..Spawn::default()
        };
        (0..count).map(bone).collect()
    }

    /// What a hit of an object `scale` big dealing `share` and holding `held` makes, 645 before
    /// 648.
    fn procs(&self, share: f32, scale: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if let Some((chance, _)) = self.tree.proc(DISLOCATION, "")
            && held.dislocation
        {
            let rest = Held {
                dislocation: false,
                ..held
            };
            let (chance, part) = odds(self.weighs, chance, share);
            procs.push(rolled(chance, self.fragment(part, scale, rest)));
        }
        if let Some((chance, damage)) = self.tree.proc(CYCLONING, "arcane_skill_damage")
            && held.cycloning
        {
            let rest = Held {
                cycloning: false,
                ..held
            };
            let (chance, part) = odds(self.weighs, chance, share * damage / 100.);
            procs.push(rolled(chance, self.cyclone(part, rest)));
        }
        procs
    }

    /// PC12 645's fragment on the enemy, dealing `share`.
    /// It flies along +x; the game sends it along its carrier's orbitAngle, which only
    /// moves it, as it hits the dummy once where it is made.
    fn fragment(&self, share: f32, scale: f32, held: Held) -> Spawn {
        Spawn {
            object: PIERCING.into(),
            at_enemy: true,
            orbit: Some(flight(self.dummy, 0., FRAGMENT_SPEED, FRAGMENT_STILL)),
            fall: Some(FALL),
            scale: unless_one(scale).map(|scale| [scale; 2]),
            share: unless_one(share),
            procs: self.procs(share, scale, held),
            ..Spawn::default()
        }
    }

    /// PC12 648's controller on the enemy, dealing `share`: its Alarm_0 rings four bones round
    /// it a Step later. The sim makes them a Step later still; centred on the dummy,
    /// their hits only shift.
    fn cyclone(&self, share: f32, held: Held) -> Spawn {
        let centre = Drift {
            from: [self.dummy[0], self.dummy[1] + BELOW],
            step: [0., 0.],
        };
        Spawn {
            object: CONTROLLER.into(),
            at_enemy: true,
            ability: true,
            life: Some(RING_FRAME),
            on_end: self.ring(CYCLONE_BONES, centre, share, held),
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "bone_storm_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "bone_storm_tests.rs"]
mod tests;
