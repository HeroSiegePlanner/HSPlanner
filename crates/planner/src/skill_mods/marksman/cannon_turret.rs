//! Marksman's Cannon Turret: TalentsMarksman case 50 (Sep 16 exe 0x1462bc5ba) makes one
//! Marksman_Cannon_Turret_obj at the aim point. Its Step_0 (0x1488a4350) locks on the dummy on
//! its first Step and on image 3 of its attack (L0x4) makes 1 + Burst Artillery's 2r
//! Marksman_Turret_Cannonball_obj (L0xd), ball i with alarm[1] = 1 + 0.15 s·i (L0x2a). The ball's
//! Alarm_1 (0x148928030) lobs it from yy 32 at zSpeed 6 under gravityPower 0.5, 0.15 with Mid-Air
//! Crisis, just fast enough to land on the dummy. Its Destroy_0 (0x148922e50) makes an
//! Explosion_Item_obj (cannonBallSize + explosionAOE)·2 big and shrapnelAmount shards (4,
//! Multishred's r and Mid-Air Crisis's 2r on top): 8 px out at 360/n·i°, j running 0, 0.5, 1
//! (L0x54-L0x56). With Mid-Air Crisis the ball goes off once it is 64 px up within 32 px of the
//! dummy (Step_0 0x1489298f8), its blast up there and its shards in a 12° fan along its heading,
//! irandom(12) px above it at 1.5 + random(0.25) px a frame (L0x4f-L0x51). Cannonballs rolls 3r %
//! a volley (turret Step_0 L0x7) for r more balls out of every landing, 360/r·i° at 0.5 px a frame
//! with Create_0's 3 shards and no target or area (L0x1e-L0x33). Megacannon makes the ball and the
//! turret 2.5 big (case 50 L0x477-L0x478).
//! One turret's first volley, as the engine counts per entity action; Doom Ball's bigger
//! ball and the fan's random heights and speeds, taken at their means, are left out.
use super::around;
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::pyro::{self, toward};
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "cannon_turret";
const TURRET: &str = "Marksman_Cannon_Turret_obj";
const BALL: &str = "Marksman_Turret_Cannonball_obj";
const SHARD: &str = "Marksman_Frag_Grenade_Shrapnel_obj";
const BURST: &str = "burst_artillery";
const MULTISHRED: &str = "multishred";
const CRISIS: &str = "mid_air_crisis";
const LANDING_SPOT: &str = "landing_spot";
const MEGACANNON: &str = "megacannon";
const CANNONBALLS: &str = "cannonballs";
/// Unseen: the turret's Step_0 rolling Cannonballs for a ball's spare balls.
const ROLL: &str = "Marksman_Cannon_Turret_obj_Step_0";
const PERCENT: f32 = 0.01;
/// Alarm_0 starts the attack on frame 1; its 4 frames at 10 fps reach image 3 18 frames later.
const FIRE: u32 = 19;
/// 0.15 s a ball.
const STAGGER: u32 = 9;
/// Ball Create_0 and Alarm_1: yy 32, zSpeed 6 under gravityPower 0.5.
const LOB: Fall = Fall {
    height: 32.,
    height_step: 0.,
    z_speed: 6.,
    gravity: 0.5,
};
const CRISIS_GRAVITY: f32 = 0.15;
const CRISIS_HEIGHT: f32 = 64.;
const MEGA_SCALE: f32 = 2.5;
const BLAST_SCALE: f32 = 2.;
const SHARDS: u32 = 4;
/// Ring shards: 8 + j px a frame from yy 12 + 4j at zSpeed 1 + j, under the shard's 0.15.
const SHARD_OUT: f32 = 8.;
const SHARD_J: [f32; 3] = [0., 0.5, 1.];
const SHARD_SPEED: f32 = 8.;
const SHARD_HEIGHT: [f32; 2] = [12., 4.];
const SHARD_LIFT: f32 = 1.;
const SHARD_GRAVITY: f32 = 0.15;
/// Fan shards: 12° apart, irandom(12) px above the ball at 1.5 + random(0.25) px a frame, with
/// the shard Create_0's zSpeed 2.
const FAN: f32 = 12.;
const FAN_RISE: f32 = 6.;
const FAN_SPEED: f32 = 1.625;
const FAN_LIFT: f32 = 2.;
/// Cannonballs' balls: deltaSpeed 0.5, Create_0's shrapnelAmount 3.
const SPARE_SPEED: f32 = 0.5;
const SPARE_SHARDS: u32 = 3;
/// The turret stays this long after its last ball goes off.
const LINGER: u32 = 20;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    let volley = Volley::new(tree, [fx.dummy, 0.]);
    let life = FIRE + STAGGER * (volley.count - 1) + volley.flight + LINGER;
    let scale = tree.learned(MEGACANNON).then_some([MEGA_SCALE; 2]);
    let turret = spawns
        .iter()
        .filter(|spawn| spawn.object == TURRET)
        .map(|spawn| Spawn {
            life: Some(life),
            scale: scale.or(spawn.scale),
            ..spawn.clone()
        });
    turret
        .chain((0..volley.count).flat_map(|i| volley.ball(FIRE + STAGGER * i)))
        .collect()
}

/// What case 50 hands the turret and the turret its balls.
struct Volley<'a> {
    tree: &'a Tree<'a>,
    count: u32,
    heading: f32,
    lob: Fall,
    speed: f32,
    /// Steps a ball moves before it goes off.
    flight: u32,
    /// cannonBallSize.
    size: f32,
    /// explosionAOE.
    aoe: f32,
    shards: u32,
    crisis: bool,
}

impl<'a> Volley<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2]) -> Self {
        let from = pyro::cursor(SKILL);
        let crisis = tree.learned(CRISIS);
        let lob = Fall {
            gravity: if crisis { CRISIS_GRAVITY } else { LOB.gravity },
            ..LOB
        };
        let z = lob.z_speed;
        let airtime = (z + (z * z + 2. * lob.gravity * lob.height).sqrt()) / lob.gravity;
        let more = tree.own(MULTISHRED, "projectile_count") + tree.own(CRISIS, "projectile_count");
        Self {
            tree,
            count: 1 + tree.own(BURST, "projectile_count") as u32,
            heading: toward(from, dummy),
            lob,
            speed: (dummy[0] - from[0]).hypot(dummy[1] - from[1]) / airtime,
            flight: if crisis {
                risen(lob)
            } else {
                pyro::landing(lob)
            },
            size: if tree.learned(MEGACANNON) {
                MEGA_SCALE
            } else {
                1.
            },
            aoe: tree.own(LANDING_SPOT, "area_of_effect") * PERCENT,
            shards: SHARDS + more as u32,
            crisis,
        }
    }

    /// A ball made at `frame`, and with Mid-Air Crisis its fan.
    fn ball(&self, frame: u32) -> Vec<Spawn> {
        let height = self.crisis.then(|| height_after(self.lob, self.flight));
        let blast = Spawn {
            fall: height.map(|height| Fall {
                height,
                ..Fall::default()
            }),
            ..pyro::blast((self.size + self.aoe) * BLAST_SCALE)
        };
        let ring = (!self.crisis)
            .then(|| ring(self.shards))
            .into_iter()
            .flatten();
        let ball = Spawn {
            object: BALL.into(),
            target: true,
            layout: vec![Placement {
                frame,
                offset: [0., 0.],
            }],
            heading: Some(self.heading),
            speed: self.speed,
            fall: Some(self.lob),
            ability: true,
            scale: Some([self.size; 2]),
            life: self.crisis.then_some(self.flight + 1),
            on_end: std::iter::once(blast)
                .chain(ring)
                .chain(self.spares())
                .collect(),
            ..Spawn::default()
        };
        let fan = height.map(|height| self.fan(frame + self.flight, height));
        std::iter::once(ball)
            .chain(fan.into_iter().flatten())
            .collect()
    }

    /// Mid-Air Crisis's shards from where the ball made at `frame` goes off `height` up.
    fn fan(&self, frame: u32, height: f32) -> impl Iterator<Item = Spawn> + '_ {
        let end = along([0., 0.], self.heading, self.speed * self.flight as f32);
        let middle = (self.shards as f32 - 1.) / 2.;
        around(self.shards).enumerate().map(move |(i, out)| Spawn {
            object: SHARD.into(),
            target: true,
            layout: vec![Placement {
                frame,
                offset: along(end, out, SHARD_OUT),
            }],
            heading: Some(self.heading + FAN * (i as f32 - middle)),
            faces: Some(0.),
            speed: FAN_SPEED,
            fall: Some(Fall {
                height: height + FAN_RISE,
                height_step: 0.,
                z_speed: FAN_LIFT,
                gravity: SHARD_GRAVITY,
            }),
            ..Spawn::default()
        })
    }

    /// Cannonballs' spare balls out of a landing, all or none on one roll.
    /// Each ball rolls on its own where the turret rolls once a shot for Burst
    /// Artillery's whole burst; the odds and the hits expected are the same.
    fn spares(&self) -> Option<Spawn> {
        let (chance, count) = self.tree.proc(CANNONBALLS, "projectile_count")?;
        let blast = pyro::blast(self.size * BLAST_SCALE);
        let ball = |heading| Spawn {
            object: BALL.into(),
            heading: Some(heading),
            speed: SPARE_SPEED,
            fall: Some(LOB),
            ability: true,
            scale: Some([self.size; 2]),
            on_end: std::iter::once(blast.clone())
                .chain(ring(SPARE_SHARDS))
                .collect(),
            ..Spawn::default()
        };
        Some(Spawn {
            object: ROLL.into(),
            chance: Some(chance),
            ability: true,
            life: Some(0),
            on_end: around(count as u32).map(ball).collect(),
            ..Spawn::default()
        })
    }
}

/// Destroy_0's `n` shards round where a ball goes off on the ground.
fn ring(n: u32) -> impl Iterator<Item = Spawn> {
    around(n).enumerate().map(|(i, heading)| {
        let j = SHARD_J[i % SHARD_J.len()];
        let [height, height_per] = SHARD_HEIGHT;
        Spawn {
            object: SHARD.into(),
            heading: Some(heading),
            offset: SHARD_OUT,
            faces: Some(0.),
            speed: SHARD_SPEED + j,
            fall: Some(Fall {
                height: height + height_per * j,
                height_step: 0.,
                z_speed: SHARD_LIFT + j,
                gravity: SHARD_GRAVITY,
            }),
            ..Spawn::default()
        }
    })
}

/// Steps a Mid-Air Crisis ball moves before it is 64 px up.
fn risen(lob: Fall) -> u32 {
    let peak = (lob.z_speed / lob.gravity) as u32;
    (1..=peak)
        .find(|&steps| height_after(lob, steps) >= CRISIS_HEIGHT)
        .unwrap_or(peak)
}

/// Height of a ball thrown `lob` after `steps` Steps: zSpeed −= gravity, then yy += zSpeed.
fn height_after(lob: Fall, steps: u32) -> f32 {
    (1..=steps).fold(lob.height, |height, step| {
        height + lob.z_speed - lob.gravity * step as f32
    })
}

#[cfg(test)]
#[path = "cannon_turret_parity_tests.rs"]
mod parity;
