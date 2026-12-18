//! Redneck's Pickup Raid (Sep 16 exe, TalentsRedneck case 100, L0x1d4-L0x28d): each vehicle is
//! made facing the aim with the cursor as its target and lives 4 s (L0x22b-L0x236). More than one
//! of a kind stand 96 px apart across the aim (L0x224-L0x228), so with an even count none drives
//! over the cursor.
//! - 1 + Freedom Convoy's r trucks come while there is at most one plane and one motorcycle
//!   (L0x220), 1 + Tarethiel MC's r motorcycles with it or Billy Little Bob while there is at most
//!   one truck and one plane (L0x23e), and 1 + Drunken Air Raid's r planes with it or Moonshine
//!   Miles while there is at most one truck and one motorcycle: two of the three send nothing.
//! - All speed up by 0.1 + 5 % a frame to 3 × (1 + V12 Engine's 0.1r) px a frame (L0x206).
//! - A truck falls from 128 px behind the player and shoots both barrels on image_index 2 and 5 of
//!   its 24-frame loop, 1 + Double Barrel's r bullets each, 8° apart at travel ± 40° at random
//!   (Step L0x57-L0x62).
//! - Suicide Squad blows a truck or plane up within 8 px of the cursor (Step L0x6-L0x8), anything
//!   else where its life ends: Destroy_0 makes an Explosion_Item_obj × 3 and, from a truck, 8r
//!   Redneck_Tire_obj 360 / n° apart 8 px out at 2 px a frame, all dealing 1 + 3r of the hit
//!   (L0x5-L0x1f).
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_sim::{Fall, Placement, Spawn};
use std::iter::once;

const TRUCK: &str = "Redneck_Pickup_Truck_obj";
const BLAST: &str = "Explosion_Item_obj";
const TIRE: &str = "Redneck_Tire_obj";
const BILLY: &str = "billy_little_bob";
const DOUBLE: &str = "double_barrel";
const MOONSHINE: &str = "moonshine_miles";
const SUICIDE: &str = "suicide_squad";
const FREEDOM: &str = "freedom_convoy";
const DRUNKEN: &str = "drunken_air_raid";
const TARETHIEL: &str = "tarethiel_mc";
const V12: &str = "v12_engine";
const COUNT: &str = "projectile_count";
const PERCENT: f32 = 0.01;
/// The cursor, the vehicles' target, where the preview's dummy stands.
pub(super) const CURSOR: [f32; 2] = [160., 0.];
const LANE: f32 = 96.;
const TRUCK_START: f32 = -128.;
const LANDS: u32 = 25;
const ENDS: u32 = 240;
const TOP_SPEED: f32 = 3.;
const RAMP_STEP: f32 = 0.1;
const RAMP_RATE: f32 = 0.05;
const STOPS_WITHIN: f32 = 8.;
const LOOP: u32 = 24;
const SHOTS: [u32; 2] = [6, 15];
const BARRELS: [[f32; 2]; 2] = [[42., -33.], [72., -42.]];
const BULLET_FAN: f32 = 8.;
/// irandom(80): the 81 whole degrees from -40 to 40.
pub(super) const SPREAD: f32 = 40.;
pub(super) const HEADINGS: u32 = 81;
const GOLDEN: f32 = 0.618_034;
const BLAST_SIZE: f32 = 3.;
const BLAST_FROM: u32 = 4;
const BLAST_LIFE: u32 = 24;
const TIRES_OUT: f32 = 8.;
const TIRE_SPEED: f32 = 2.;
const TIRE_FROM: u32 = 2;
const TIRE_LIFE: u32 = 150;
const TIRE_FALL: Fall = Fall {
    height: 32.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.25,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let [falling, truck, landing, bullet] = spawns else {
        return spawns.to_vec();
    };
    let raid = Raid::new(tree);
    let kit = Kit {
        falling,
        truck,
        landing,
        bullet,
    };
    let trucks = lanes(raid.trucks).flat_map(|lane| kit.truck(&raid, lane));
    let riders = lanes(raid.riders).flat_map(|lane| riders::motorcycle(&kit, &raid, lane));
    let planes = lanes(raid.planes).flat_map(|lane| riders::plane(&kit, &raid, lane));
    trucks.chain(riders).chain(planes).collect()
}

/// Every bullet the use's trucks fire.
#[cfg(test)]
pub(super) fn bullets(tree: &Tree) -> Vec<Shot> {
    let raid = Raid::new(tree);
    lanes(raid.trucks)
        .flat_map(|lane| raid.shots(lane))
        .collect()
}

/// `bullet` fired as `shot` says, `heading` off the aim.
pub(super) fn fire(bullet: &Spawn, shot: Shot, heading: f32) -> Spawn {
    Spawn {
        layout: placed(shot.frame, shot.from),
        heading: Some(heading),
        ..bullet.clone()
    }
}

/// One truck bullet: the frame it is fired on, where it leaves its barrel and its turn in the
/// barrel's fan, before travel ± 40° at random.
#[derive(Clone, Copy)]
pub(super) struct Shot {
    pub frame: u32,
    pub from: [f32; 2],
    pub fan: f32,
}

/// The base use's spawns every vehicle is made from.
struct Kit<'a> {
    falling: &'a Spawn,
    truck: &'a Spawn,
    landing: &'a Spawn,
    bullet: &'a Spawn,
}

impl Kit<'_> {
    /// The truck in `lane`: its fall, landing, drive, bullets and Suicide Squad's end.
    fn truck(&self, raid: &Raid, lane: f32) -> Vec<Spawn> {
        let start = [TRUCK_START, lane];
        let stop = raid
            .stop(path(start, LANDS, raid.top))
            .map(|(frame, _)| frame);
        let drive = Spawn {
            on_end: raid.wreck(true),
            ..self.driving(TRUCK, start, LANDS, raid.top, stop)
        };
        let shots = raid.shots(lane).into_iter().enumerate();
        let bullets = shots.map(|(k, shot)| fire(self.bullet, shot, shot.fan + drawn(k)));
        [self.fallen(TRUCK, start), drive, self.landed(start)]
            .into_iter()
            .chain(bullets)
            .collect()
    }

    /// `object` falling at `start` from the use's first frame, as the truck does.
    fn fallen(&self, object: &str, start: [f32; 2]) -> Spawn {
        Spawn {
            object: object.into(),
            layout: placed(0, start),
            ..self.falling.clone()
        }
    }

    /// The Hitbox_obj a vehicle's landing at `start` leaves (Step L0x13).
    fn landed(&self, start: [f32; 2]) -> Spawn {
        Spawn {
            layout: placed(LANDS, start),
            ..self.landing.clone()
        }
    }

    /// `object` driving from `start` on frame `from` till its life ends, fading after, or through
    /// the frame Suicide Squad stops it on.
    fn driving(
        &self,
        object: &str,
        start: [f32; 2],
        from: u32,
        top: f32,
        stop: Option<u32>,
    ) -> Spawn {
        Spawn {
            object: object.into(),
            layout: placed(from, start),
            speed: top,
            life: Some(stop.map_or(ENDS, |frame| frame + 1) - from),
            fade: if stop.is_some() { 0 } else { self.truck.fade },
            ..self.truck.clone()
        }
    }
}

/// What one use sends, from the learned nodes (L0x1e7-L0x206).
struct Raid {
    trucks: u32,
    riders: u32,
    planes: u32,
    barrel: u32,
    buckshots: u32,
    bombs: u32,
    top: f32,
    suicide: Option<Suicide>,
}

impl Raid {
    fn new(tree: &Tree) -> Self {
        let count = |node| tree.own(node, COUNT).round().max(0.) as u32;
        let trucks = 1 + count(FREEDOM);
        let riders = 1 + count(TARETHIEL);
        let planes = 1 + count(DRUNKEN);
        let (buckshot, bombs) = (count(BILLY), count(MOONSHINE));
        let suicide = tree.learned(SUICIDE).then(|| Suicide {
            share: 1. + tree.own(SUICIDE, "fire_skill_damage") * PERCENT,
            tires: count(SUICIDE),
        });
        let rides = (buckshot > 0 || riders > 1) && trucks <= 1 && planes <= 1;
        let flies = (bombs > 0 || planes > 1) && trucks <= 1 && riders <= 1;
        Self {
            trucks: if planes <= 1 && riders <= 1 {
                trucks
            } else {
                0
            },
            riders: if rides { riders } else { 0 },
            planes: if flies { planes } else { 0 },
            barrel: 1 + count(DOUBLE),
            buckshots: 1 + buckshot,
            bombs: 1 + bombs,
            top: TOP_SPEED * (1. + tree.own(V12, "movement_speed") * PERCENT),
            suicide,
        }
    }

    /// The frame and spot at which Suicide Squad stops a vehicle on `path` within 8 px of the
    /// cursor, if it gets there alive.
    fn stop(&self, path: impl Iterator<Item = (u32, [f32; 2])>) -> Option<(u32, [f32; 2])> {
        self.suicide?;
        let near = |at: [f32; 2]| (at[0] - CURSOR[0]).hypot(at[1] - CURSOR[1]) < STOPS_WITHIN;
        path.take_while(|&(frame, _)| frame < ENDS)
            .find(|&(_, at)| near(at))
    }

    /// What Suicide Squad's Destroy_0 makes where a vehicle ends: nothing without it.
    fn wreck(&self, tires: bool) -> Vec<Spawn> {
        self.suicide
            .map_or_else(Vec::new, |suicide| suicide.wreck(tires))
    }

    /// The bullets of the truck in `lane`.
    fn shots(&self, lane: f32) -> Vec<Shot> {
        let start = [TRUCK_START, lane];
        let ends = (self.stop(path(start, LANDS, self.top))).map_or(ENDS, |(frame, _)| frame + 1);
        let barrel = self.barrel;
        let volley = move |(frame, at): (u32, [f32; 2])| {
            BARRELS.into_iter().flat_map(move |[dx, dy]| {
                (0..barrel).map(move |i| Shot {
                    frame,
                    from: [at[0] + dx, at[1] + dy],
                    fan: fan(i, barrel, BULLET_FAN),
                })
            })
        };
        path(start, LANDS, self.top)
            .take_while(|&(frame, _)| frame < ends)
            .filter(|(frame, _)| SHOTS.contains(&(frame % LOOP)))
            .flat_map(volley)
            .collect()
    }
}

/// Suicide Squad's share of the hit and tires per truck.
#[derive(Clone, Copy)]
struct Suicide {
    share: f32,
    tires: u32,
}

impl Suicide {
    /// The blast and, from a truck, the tires, made where a vehicle is destroyed.
    fn wreck(self, tires: bool) -> Vec<Spawn> {
        let n = if tires { self.tires } else { 0 };
        let tire = |i: u32| Spawn {
            object: TIRE.into(),
            offset: TIRES_OUT,
            heading: Some(360. * i as f32 / n as f32),
            speed: TIRE_SPEED,
            active_from: Some(TIRE_FROM),
            life: Some(TIRE_LIFE),
            fall: Some(TIRE_FALL),
            hops: Some(Box::new(Hops {
                rolls: true,
                ..Hops::default()
            })),
            share: Some(self.share),
            ..Spawn::default()
        };
        once(blast(BLAST_SIZE, self.share))
            .chain((0..n).map(tire))
            .collect()
    }
}

/// An Explosion_Item_obj `size` big dealing `share` of the hit.
fn blast(size: f32, share: f32) -> Spawn {
    Spawn {
        object: BLAST.into(),
        scale: Some([size; 2]),
        active_from: Some(BLAST_FROM),
        life: Some(BLAST_LIFE),
        share: Some(share),
        ..Spawn::default()
    }
}

/// Where a vehicle standing at `start` on frame `from` is on each frame after, driving along the
/// aim and speeding up to `top`.
fn path(start: [f32; 2], from: u32, top: f32) -> impl Iterator<Item = (u32, [f32; 2])> {
    let ramp = move |speed: f32| (speed * (1. + RAMP_RATE) + RAMP_STEP).min(top);
    (from..).scan((start[0], 0.), move |(x, speed), frame| {
        let at = (frame, [*x, start[1]]);
        *x += *speed;
        *speed = ramp(*speed);
        Some(at)
    })
}

/// Where each of `count` vehicles of a kind stands across the aim, y down (L0x224-L0x228).
fn lanes(count: u32) -> impl Iterator<Item = f32> {
    let half = count as f32 / 2.;
    (0..count).map(move |i| {
        if count > 1 {
            LANE * (half - i as f32) - LANE / 2.
        } else {
            0.
        }
    })
}

/// The turn of the `i`-th of `count` projectiles `step`° apart: -(n / 2) step + i step + step / 2.
fn fan(i: u32, count: u32, step: f32) -> f32 {
    step * (i as f32 - count as f32 / 2.) + step / 2.
}

/// irandom(80) - 40 for the `k`-th bullet in the preview: a golden-ratio step through the 81.
fn drawn(k: usize) -> f32 {
    (((k + 7) as f32 * GOLDEN).fract() * HEADINGS as f32).floor() - SPREAD
}

fn placed(frame: u32, offset: [f32; 2]) -> Vec<Placement> {
    vec![Placement { frame, offset }]
}

#[path = "pickup_raid_riders.rs"]
mod riders;

#[cfg(test)]
#[path = "pickup_raid_parity_tests.rs"]
mod parity;
