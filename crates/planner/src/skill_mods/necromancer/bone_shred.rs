//! Necromancer's Bone Shred: TalentsNecromancer case 110 (Sep 16 exe, L0x1e-L0x8f) throws
//! n = 3 + Endochondral Ossification's 5r Necromancer_Bone_Shred_obj s = max(18 − n, 5)° apart,
//! each from s px along its heading (L0x64-L0x6c), at 4 px a frame × (1 + Bone Disruption's
//! 15r %) (L0x78). A cast rolls Osteochondroma's 3r % to grow all it throws 15r % (L0x37-L0x38)
//! and Bone Spurs' 4r % to throw it again, alarm[0] 1 + 9 holding the second (L0x3f, L0x75).
//! Orbiting Remains rings the shards round the player instead (L0x88-L0x8c, Step_0 L0x12-L0x17);
//! Bomb of Bones lobs one Necromancer_Bone_Shred_Bomb_obj onto the cursor instead (L0x44-L0x47,
//! Alarm_0 L0x3-L0x5), landing as an Explosion_Item_obj 1.5 × its size and a ring of
//! 3 + 5e + 3r shards (Step_0 L0x36-), both with all its collision effects.
//! ProjectileCollision07Necromancer on a first hit makes Skeletal Split's r shards ahead
//! (L0x26-L0x39), then Shattering Carcass' 2r round the hitter (L0xe-L0x1f); each takes the
//! hitter's effects but the one that made it, so a split shard still shatters.
//! A made shard's mask stays at 20°: Create's choose(0, 90, 180, 270) two frames into
//! its 10° spin leaves the box near square whichever it rolls.
use crate::skill_effects::{Dice, Drift, Orbit, Proc};
use crate::skill_homing::point_direction;
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_mods::jotunn::{along, flight};
use crate::skill_motion::Accel;
use crate::skill_sim::{self, Fall, Spawn, TARGET_ABOVE};

const SKILL: &str = "bone_shred";
const ENDOCHONDRAL: &str = "endochondral_ossification";
const DISRUPTION: &str = "bone_disruption";
const OSTEO: &str = "osteochondroma";
const SPURS: &str = "bone_spurs";
const BOMB: &str = "bomb_of_bones";
const CARCASS: &str = "shattering_carcass";
const ORBITING: &str = "orbiting_remains";
const SPLIT: &str = "skeletal_split";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
const FULL_TURN: f32 = 360.;
/// Casts replayed, so the on-cast rolls show their odds.
pub(super) const CASTS: u64 = 8;
const SHARD: &str = "Necromancer_Bone_Shred_obj";
/// L0x64-L0x6c: 3 shards, s = max(18 − n, 5) degrees apart and px out.
const SHARDS: f32 = 3.;
const WIDEST: f32 = 18.;
const NARROWEST: f32 = 5.;
/// Create_0: deltaSpeed 4, destroyTimer 2 s counted from Alarm_0, image_angle 10° a frame on.
const SPEED: f32 = 4.;
const LIFE: u32 = 121;
const SPIN: f32 = 10.;
/// Alarm_0 (alarm[0] 1) arms it, Alarm_11 turns it deadly at 2; it first moves before its
/// age-3 check.
const STILL: u32 = 3;
/// Bone Spurs' volley: alarm[0] 1 + 9 arms it 9 frames on, long deadly by then.
const AGAIN: u32 = 9;
const AGAIN_ARMED: u32 = 1;
/// Orbiting Remains: its age-1 Step places it at orbitRadius 32 on its heading after the hit
/// check, then 1.25 px wider and 4 × (1 + Bone Disruption) ° on a frame, its deltaSpeed pushing
/// it a frame along its heading; the sim's circle is placed before the check, from age 2.
const RADIUS: f32 = 32.;
const WIDENS: f32 = 1.25;
const TURN: f32 = 4.;
const CIRCLING: u32 = 2;
/// Bomb of Bones: 17 px out (s for n = 1), aimed from 6 px below the player at the cursor;
/// Alarm_0 flies it to the target over the frames its lob takes, from its age-1 Step.
const BOMB_OBJ: &str = "Necromancer_Bone_Shred_Bomb_obj";
const BOMB_OUT: f32 = 17.;
const EYE: [f32; 2] = [0., 6.];
/// yy 0 a hair up, so the sim's lob doesn't land as it is made.
const LOB: Fall = Fall {
    height: 0.001,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.225,
};
const LOB_STILL: u32 = 1;
const BLAST: f32 = 1.5;
/// Landed: 3 + Endochondral's + Bomb's shards 8 px out round its heading.
const RING: &str = "Necromancer_Bone_Shred_obj:Ring";
const RING_OUT: f32 = 8.;
/// PC07 463: r shards 12° apart from 12 px out.
const SPLIT_SHARD: &str = "Necromancer_Bone_Shred_obj:Split";
const SPLIT_STEP: f32 = 12.;
const SPLIT_OUT: f32 = 12.;
/// PC07 462: 2r shards round the hitter from 4 px out, destroyTimer 0.75 s.
const CARCASS_SHARD: &str = "Necromancer_Bone_Shred_obj:Carcass";
const CARCASS_OUT: f32 = 4.;
const CARCASS_LIFE: u32 = 45;
/// A shard made in another's Step arms at its Alarm_0 a frame later, turns deadly the frame
/// after and first moves the frame after that.
const MADE_ARMED: u32 = 1;
const MADE_FACES: f32 = 2. * SPIN;
const WAIT: Accel = Accel {
    from: 0.,
    step: SPEED,
    rate: 0.,
    steer: None,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut roll = |node: &str| (tree.proc(node, "")).is_some_and(|(chance, _)| dice.roll(chance));
    let big = roll(OSTEO);
    let again = roll(SPURS);
    rolled(spawns, tree, big, again)
}

/// A cast whose Osteochondroma roll came up `big` and Bone Spurs' `again`.
pub(super) fn rolled(spawns: &[Spawn], tree: &Tree, big: bool, again: bool) -> Vec<Spawn> {
    let ([_], Some(fx)) = (spawns, skill_sim::skill(SKILL)) else {
        return spawns.to_vec();
    };
    let grows = (tree.proc(OSTEO, "projectile_size")).map_or(0., |(_, size)| size * PERCENT);
    let quicker = tree.own(DISRUPTION, "projectile_speed_pct") * PERCENT;
    let cast = Cast {
        tree,
        dummy: fx.dummy,
        scale: if big { 1. + grows } else { 1. },
        speed: SPEED * (1. + quicker),
        turn: TURN * (1. + quicker),
    };
    let volleys = if again { 2 } else { 1 };
    (0..volleys).flat_map(|i| cast.volley(i)).collect()
}

struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: f32,
    scale: f32,
    speed: f32,
    turn: f32,
}

impl Cast<'_> {
    /// Volley `i`: the bomb, or the shards fanned or ringed round the player.
    fn volley(&self, i: u32) -> Vec<Spawn> {
        let (frame, armed) = if i == 0 {
            (0, None)
        } else {
            (AGAIN * i, Some(AGAIN_ARMED))
        };
        if self.tree.learned(BOMB) {
            return vec![self.bomb(frame)];
        }
        let n = SHARDS + self.tree.own(ENDOCHONDRAL, COUNT);
        let step = (WIDEST - n).max(NARROWEST);
        let shard = |j: u32| {
            let made = if self.tree.learned(ORBITING) {
                self.orbiting(FULL_TURN * j as f32 / n)
            } else {
                self.fanned(step * (j as f32 - (n - 1.) / 2.), step)
            };
            Spawn {
                frame,
                active_from: armed,
                ..made
            }
        };
        (0..n as u32).map(shard).collect()
    }

    /// A shard flying `heading` from `out` px along it.
    fn fanned(&self, heading: f32, out: f32) -> Spawn {
        let from = along([0., 0.], heading, out);
        let orbit = flight(from, heading, self.speed, STILL);
        self.shard(
            heading,
            Orbit {
                spin: SPIN,
                ..orbit
            },
        )
    }

    /// A shard spiralling out round the player from `heading`.
    fn orbiting(&self, heading: f32) -> Spawn {
        let orbit = Orbit {
            radius: RADIUS - WIDENS * CIRCLING as f32,
            spread: WIDENS,
            speed: self.turn,
            at: heading - self.turn,
            from: CIRCLING,
            spin: SPIN,
            drift: Some(Drift {
                from: along([0., 0.], heading, self.speed),
                step: [0., 0.],
            }),
            ..Orbit::CIRCLE
        };
        self.shard(heading, orbit)
    }

    fn shard(&self, heading: f32, orbit: Orbit) -> Spawn {
        Spawn {
            object: SHARD.into(),
            orbit: Some(orbit),
            life: Some(LIFE),
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            procs: self.procs(heading, self.scale),
            ..Spawn::default()
        }
    }

    /// The bomb lobbed onto the cursor, landing in its blast and ring.
    fn bomb(&self, frame: u32) -> Spawn {
        let cursor = [self.dummy, -TARGET_ABOVE];
        let aim = point_direction(EYE, cursor);
        let reach = (cursor[0] - EYE[0]).hypot(cursor[1] - EYE[1]) - BOMB_OUT;
        let [v, g] = [LOB.z_speed, LOB.gravity];
        let arc = 2. * v / g;
        let from = along([0., 0.], aim, BOMB_OUT);
        Spawn {
            object: BOMB_OBJ.into(),
            frame,
            ability: true,
            scale: unless_one(self.scale).map(|scale| [scale; 2]),
            orbit: Some(flight(from, aim, reach / arc, LOB_STILL)),
            fall: Some(LOB),
            on_end: self.landed(aim),
            ..Spawn::default()
        }
    }

    /// The blast, heading 0° as made, and the ring round the bomb's `heading`.
    fn landed(&self, heading: f32) -> Vec<Spawn> {
        let scale = BLAST * self.scale;
        let blast = Spawn {
            procs: self.procs(0., scale),
            ..explosion(scale)
        };
        let n = SHARDS + self.tree.own(ENDOCHONDRAL, COUNT) + self.tree.own(BOMB, COUNT);
        let ring = (0..n as u32).map(|i| {
            let heading = heading + FULL_TURN * i as f32 / n;
            let procs = self.procs(heading, self.scale);
            made(RING, heading, RING_OUT, LIFE, self.scale, procs)
        });
        std::iter::once(blast).chain(ring).collect()
    }

    /// What a hitter heading `heading`, `scale` big, makes on its first hit: Skeletal Split's
    /// shards, each still shattering, then Shattering Carcass'.
    fn procs(&self, heading: f32, scale: f32) -> Vec<Proc> {
        let n = self.tree.own(SPLIT, COUNT) as u32;
        let first = heading - SPLIT_STEP / 2. * n.saturating_sub(1) as f32;
        let split = (0..n).map(|i| {
            let heading = first + SPLIT_STEP * i as f32;
            let procs = self.carcass(heading, scale);
            first_hit(made(SPLIT_SHARD, heading, SPLIT_OUT, LIFE, scale, procs))
        });
        split.chain(self.carcass(heading, scale)).collect()
    }

    fn carcass(&self, heading: f32, scale: f32) -> Vec<Proc> {
        let n = self.tree.own(CARCASS, COUNT) as u32;
        let shard = |i: u32| {
            let heading = heading + FULL_TURN * i as f32 / n as f32;
            let shard = made(
                CARCASS_SHARD,
                heading,
                CARCASS_OUT,
                CARCASS_LIFE,
                scale,
                Vec::new(),
            );
            first_hit(shard)
        };
        (0..n).map(shard).collect()
    }
}

/// A shard `object` made by another, flying `heading` from `out` px along it.
fn made(object: &str, heading: f32, out: f32, life: u32, scale: f32, procs: Vec<Proc>) -> Spawn {
    Spawn {
        object: object.into(),
        heading: Some(heading),
        faces: Some(MADE_FACES),
        offset: out,
        speed: SPEED,
        accel: Some(WAIT),
        life: Some(life),
        active_from: Some(MADE_ARMED),
        scale: unless_one(scale).map(|scale| [scale; 2]),
        procs,
        ..Spawn::default()
    }
}

fn first_hit(spawn: Spawn) -> Proc {
    Proc {
        chance: 1.,
        spawn,
        pull: None,
        once: true,
    }
}

#[cfg(test)]
#[path = "bone_shred_parity_tests.rs"]
mod parity;
