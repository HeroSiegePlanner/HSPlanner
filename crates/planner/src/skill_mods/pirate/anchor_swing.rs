//! Pirate's Anchor Swing: TalentsPirate case 71 (Sep 16 exe, L0x4fa-L0x59e). Each anchor (two
//! when iAnchor's 3r % roll comes up) is a Pirate_Anchor_obj swung round the player from the
//! aim - 90° - 45·i at 8° a frame × (1 + Aerodynamic Chain's 20r %), 1.5 px × (1 + range) a frame
//! further out for 2.5 s × (1 + Spin to Win's 12.5r %), then back in at 8 px a frame; range is
//! Anchoring the Anchor's 35r % plus Colossal Anchor's 20r %, and Man of War makes it 15r %
//! bigger. Its Alarm_1 spans a Pirate_Anchor_Chain_obj from its centre to it with half its damage
//! and makes Extended Weight's r satellites, each circling it the same way but twice as fast the
//! other way, with a chain of its own. Baby Anchor's 4r % roll adds one at the aim - 180°, half
//! as fast out, 0.35 the size. The cast's objects share the player's singleHitPackId until an
//! anchor's first clear, every 350°, drops it for it and its chain; satellites never clear.
//! Anchoring the Anchor and Trembling Smash throw a Pirate_Anchor_Augment_obj at the cursor
//! instead, the i-th along the aim - 45·i: Alarm_1 times its fall from 12 px to land the cursor's
//! distance away, it hits on the way and its landing leaves an anchor with its chain circling
//! there for 4 s at 8° a frame (augment Step_0 L0x1b-L0x30) or, with Trembling Smash, 5r rays of
//! Pirate_Torrent_obj markers 48 + 50k px out (L0x36-L0x40); its flight chain has no
//! orbitObject and is gone before it can hit. That anchor gets no extendedWeight, so a thrown
//! cast has no satellites.
//! Hit lists clear every 360°; a cast draws at most 128 torrent markers.
use crate::skill_centre::{Drift, Swirl};
use crate::skill_effects::Dice;
use crate::skill_hops::Hops;
use crate::skill_mods::Tree;
use crate::skill_orbit::{Narrow, Orbit};
use crate::skill_sim::{self, ACTIVATION, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "anchor_swing";
const SPIN: &str = "spin_to_win";
const MAN_OF_WAR: &str = "man_of_war";
const AERODYNAMIC: &str = "aerodynamic_chain";
const BABY: &str = "baby_anchor";
const IANCHOR: &str = "ianchor";
const ANCHORING: &str = "anchoring_the_anchor";
const EXTENDED: &str = "extended_weight";
const COLOSSAL: &str = "colossal_anchor";
const TREMBLING: &str = "trembling_smash";
const RANGE: &str = "skill_range";
const COUNT: &str = "projectile_count";
const CHAIN: &str = "Pirate_Anchor_Chain_obj";
const AUGMENT: &str = "Pirate_Anchor_Augment_obj";
const TORRENT: &str = "Pirate_Torrent_obj";
const EXPLOSION: &str = "Explosion_Item_obj";
const PERCENT: f32 = 0.01;
const SWING: f32 = 150.;
const START: f32 = 1.;
const WIDENS: f32 = 1.5;
const REELS: f32 = 8.;
const SQUARE: f32 = 90.;
const BEHIND: f32 = 45.;
const BABY_AT: f32 = -180.;
const BABY_WIDENS: f32 = 0.5;
const BABY_SCALE: f32 = 0.35;
/// Hitbox_Katana_spr's width, which the chain's xscale divides its span by (Step_0 L5).
const CHAIN_LENGTH: f32 = 84.;
const CHAIN_SHARE: f32 = 0.5;
const SATELLITE_TURN: f32 = -2.;
/// The augment's Create: yy 12, zSpeed 4, gravityPower 0.3.
const FLIGHT: Fall = Fall {
    height: 12.,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.3,
};
/// Its anchor's durationTimer 4 s; it keeps Create's orbit_speed 8.
const ANCHORED: f32 = 240.;
const ANCHORED_TURN: f32 = 8.;
const RAY_START: f32 = 48.;
const RAY_STEP: f32 = 50.;
const RAY_TORRENTS: u32 = 8;
/// A marker makes the next a frame after its torrentTimer: 0.2 s for the first two, then
/// Create's 0.5 s torrentTimerMax, which the Step hands on.
const RAY_FIRST: u32 = 13;
const RAY_LATER: u32 = 31;
/// Torrent's markers explode at Create's 2.5 when Pirate_Torrent_Ground_spr ends.
const MARKER_LIFE: u32 = 36;
const MARKER_SCALE: f32 = 2.5;
const BLAST_ACTIVE: u32 = 4;
const BLAST_LIFE: u32 = 40;
/// Torrent markers a cast draws at most; every ray keeps the two nearest its landing, the only
/// ones that reach the dummy.
const MARKERS: u32 = 128;
const REACHING: u32 = 2;
/// The cast's singleHitPackId; each landing takes the next.
const PACK: u32 = 0;
/// Casts replayed, so both rolls of a cast show.
pub(super) const CASTS: u64 = 8;

/// What a cast rolled.
#[derive(Clone, Copy, Default)]
pub(super) struct Rolls {
    pub baby: bool,
    pub ianchor: bool,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let mut roll = |node| {
        tree.proc(node, "")
            .is_some_and(|(chance, _)| dice.roll(chance))
    };
    let rolls = Rolls {
        baby: roll(BABY),
        ianchor: roll(IANCHOR),
    };
    cast(spawns, tree, rolls, 0.)
}

/// A cast whose rolls came up as `rolls` says, aimed `turn`° off the dummy.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: Rolls, turn: f32) -> Vec<Spawn> {
    let [anchor] = spawns else {
        return spawns.to_vec();
    };
    let Some(orbit) = anchor.orbit else {
        return spawns.to_vec();
    };
    let swing = Swing::of(tree, anchor, orbit, turn);
    let thrown = tree.learned(ANCHORING) || tree.learned(TREMBLING);
    let rays = tree.own(TREMBLING, COUNT).round().max(0.) as u32;
    let augments = 1 + u32::from(rolls.ianchor);
    let markers = (MARKERS / (rays * augments).max(1)).clamp(REACHING, RAY_TORRENTS + 1);
    let anchors = (0..augments).flat_map(|i| match thrown {
        true => swing.thrown(i, rays, markers),
        false => swing.swung(i),
    });
    let baby = rolls.baby.then(|| swing.baby()).into_iter().flatten();
    anchors.chain(baby).collect()
}

/// What the cast's nodes make of its anchors.
struct Swing<'s> {
    anchor: &'s Spawn,
    orbit: Orbit,
    /// Frames an anchor widens: its durationTimer.
    swing: f32,
    /// px a frame it widens: orbit_radius_speed.
    spread: f32,
    scale: f32,
    satellites: u32,
    /// The aim's angle off the dummy, which only turns the circles and rays.
    turn: f32,
}

impl<'s> Swing<'s> {
    fn of(tree: &Tree, anchor: &'s Spawn, orbit: Orbit, turn: f32) -> Self {
        let range = (tree.own(ANCHORING, RANGE) + tree.own(COLOSSAL, RANGE)) * PERCENT;
        let faster = 1. + tree.own(AERODYNAMIC, "projectile_speed_pct") * PERCENT;
        Self {
            anchor,
            orbit: Orbit {
                speed: orbit.speed * faster,
                ..orbit
            },
            swing: (SWING * (1. + tree.own(SPIN, "skill_duration") * PERCENT)).round(),
            spread: WIDENS * (1. + range),
            scale: 1. + tree.own(MAN_OF_WAR, "projectile_size") * PERCENT,
            satellites: tree.own(EXTENDED, COUNT).round().max(0.) as u32,
            turn,
        }
    }

    /// A circle from `at` widening `widens` × the cast's spread for `frames`, and its life.
    fn circle(&self, at: f32, widens: f32, frames: f32) -> (Orbit, u32) {
        let spread = self.spread * widens;
        let widest = START + spread * frames;
        let orbit = Orbit {
            radius: START,
            at: at + self.turn,
            spread,
            widest: Some(widest),
            narrow: Some(Narrow {
                from: frames as u32,
                step: REELS,
            }),
            ..self.orbit
        };
        (orbit, frames as u32 + (widest / REELS).ceil() as u32)
    }

    /// The `i`-th anchor swung round the player, its chain and its satellites.
    fn swung(&self, i: u32) -> Vec<Spawn> {
        let (orbit, life) = self.circle(-SQUARE - BEHIND * i as f32, 1., self.swing);
        let satellites = (0..self.satellites).flat_map(|k| self.satellite(orbit, life, k));
        let pair = self.pair(orbit, life, self.scale, Some(PACK));
        pair.into_iter().chain(satellites).collect()
    }

    /// Satellite `k` of the anchor on `orbit`: made with it, widening as it does round it.
    fn satellite(&self, orbit: Orbit, life: u32, k: u32) -> [Spawn; 2] {
        let anchor = Swirl {
            radius: orbit.radius,
            speed: orbit.speed,
            at: orbit.at + orbit.speed,
            spread: orbit.spread,
            widest: orbit.widest,
            narrow: orbit.narrow,
        };
        let circling = Orbit {
            at: orbit.at + 360. / self.satellites as f32 * k as f32,
            speed: SATELLITE_TURN * orbit.speed,
            clears: false,
            swirl: Some(anchor),
            ..orbit
        };
        self.pair(circling, life, self.scale, None)
    }

    fn baby(&self) -> [Spawn; 2] {
        let (orbit, life) = self.circle(BABY_AT, BABY_WIDENS, self.swing);
        self.pair(orbit, life, self.scale * BABY_SCALE, Some(PACK))
    }

    /// An anchor on `orbit` and the chain spanning the circle's centre and it.
    fn pair(&self, orbit: Orbit, life: u32, scale: f32, pack: Option<u32>) -> [Spawn; 2] {
        let anchor = Spawn {
            orbit: Some(orbit),
            life: Some(life),
            scale: (scale != 1.).then_some([scale; 2]),
            pack,
            ..self.anchor.clone()
        };
        let chain = Spawn {
            object: CHAIN.into(),
            orbit: Some(Orbit {
                turns: true,
                stretch: Some(CHAIN_LENGTH),
                ..orbit
            }),
            share: Some(CHAIN_SHARE),
            ..anchor.clone()
        };
        [anchor, chain]
    }

    /// The `i`-th augment thrown at the cursor and what its landing leaves.
    fn thrown(&self, i: u32, rays: u32, markers: u32) -> Vec<Spawn> {
        let [x, y] = cursor();
        let aim = (-y).atan2(x).to_degrees();
        let heading = aim - BEHIND * i as f32;
        let speed = x.hypot(y) / flight_frames();
        let lands = landing_age();
        // The case's deltaSpeed moves it in its first frame, before Alarm_1's takes over.
        let ahead = self.orbit.speed - speed;
        let flown = ahead + speed * lands as f32;
        let (sin, cos) = heading.to_radians().sin_cos();
        let landing = [cos * flown, -sin * flown];
        let left = match rays {
            0 => self
                .anchored(landing, heading, lands, PACK + 1 + i)
                .to_vec(),
            n => rays_of(landing, heading + self.turn, lands, n, markers),
        };
        let linger = if rays == 0 { left[0].life } else { None };
        let augment = Spawn {
            object: AUGMENT.into(),
            layout: vec![Placement {
                frame: 0,
                offset: [cos * ahead, -sin * ahead],
            }],
            heading: Some(heading),
            faces: Some(aim),
            speed,
            fall: Some(FLIGHT),
            hops: Some(Box::new(Hops {
                halts: true,
                linger: linger.unwrap_or(0),
                ..Hops::default()
            })),
            scale: (self.scale != 1.).then_some([self.scale; 2]),
            pack: Some(PACK),
            ..Spawn::default()
        };
        std::iter::once(augment).chain(left).collect()
    }

    /// The anchor an augment leaves circling `landing` from `frame`, with its chain.
    fn anchored(&self, landing: [f32; 2], heading: f32, frame: u32, pack: u32) -> [Spawn; 2] {
        let (orbit, life) = self.circle(heading - SQUARE, 1., ANCHORED);
        let orbit = Orbit {
            speed: ANCHORED_TURN,
            drift: Some(Drift {
                from: landing,
                step: [0.; 2],
            }),
            ..orbit
        };
        self.pair(orbit, life, self.scale, Some(pack))
            .map(|spawn| Spawn { frame, ..spawn })
    }
}

/// Trembling Smash's `n` rays of `markers` markers out of `landing` from `frame`, 360/n° apart.
fn rays_of(landing: [f32; 2], heading: f32, frame: u32, n: u32, markers: u32) -> Vec<Spawn> {
    let made = |k: u32| RAY_FIRST * k.min(2) + RAY_LATER * k.saturating_sub(2);
    let place = |j: u32, k: u32| {
        let out = RAY_START + RAY_STEP * k as f32;
        let (sin, cos) = (heading + 360. / n as f32 * j as f32)
            .to_radians()
            .sin_cos();
        Placement {
            frame: frame + made(k),
            offset: [landing[0] + cos * out, landing[1] - sin * out],
        }
    };
    let blast = Spawn {
        object: EXPLOSION.into(),
        active_from: Some(BLAST_ACTIVE),
        life: Some(BLAST_LIFE),
        scale: Some([MARKER_SCALE; 2]),
        ..Spawn::default()
    };
    let marker = |k: u32| Spawn {
        object: TORRENT.into(),
        ability: true,
        layout: (0..n).map(|j| place(j, k)).collect(),
        life: Some(MARKER_LIFE),
        scale: Some([MARKER_SCALE; 2]),
        on_end: vec![blast.clone()],
        ..Spawn::default()
    };
    (0..markers).map(marker).collect()
}

/// Where the augment is thrown: 6 px over the cursor, 24 px above the dummy.
fn cursor() -> [f32; 2] {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    [dummy, -TARGET_ABOVE]
}

/// Alarm_1's flight time: (zSpeed + √(zSpeed² + 2·gravityPower·yy)) / gravityPower.
fn flight_frames() -> f32 {
    let Fall {
        height,
        z_speed,
        gravity,
        ..
    } = FLIGHT;
    (z_speed + (z_speed * z_speed + 2. * gravity * height).sqrt()) / gravity
}

/// The sim's age at which the augment's fall ends: gravity pulls from ACTIVATION on.
fn landing_age() -> u32 {
    let (mut height, mut z_speed) = (FLIGHT.height, FLIGHT.z_speed);
    let mut lands = |_: &u32| {
        z_speed -= FLIGHT.gravity;
        height += z_speed;
        height <= 0.
    };
    (ACTIVATION..).find(|age| lands(age)).unwrap_or(ACTIVATION)
}

#[cfg(test)]
#[path = "anchor_swing_parity_tests.rs"]
mod parity;
