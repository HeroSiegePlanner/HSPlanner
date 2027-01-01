//! Pirate's Bomb Barrage: TalentsPirate case 63 (Sep 16 exe) leaves a
//! Pirate_Bomb_Barrage_Controller_obj on the player, 6 px below its origin, throwing bombAmount =
//! 25 + Bombardation's 5r throws 7 frames apart. A throw is bombMultiShot = 1 + Bomb Shower's 4r
//! Pirate_Bomb_Rain_obj (Controller Step_0 L0xd–L0x48): the i-th turns 360/n · i further than the
//! one before it, and bombLen and bombDir step once a bomb, so a throw aims 330 + bombLen px out
//! along the aim + bombDir as they stood when it began (bombLen stepping 8 from 0 and wrapping past
//! 32 to -32, bombDir stepping 8 from 0 and wrapping past 16 to -16, L0x3e–L0x45). Crossed Spot's
//! bombX and bombY (case 63 L0x307–L0x30a: tupm[6] px out along tupm[7], the cursor) send every
//! bomb there at 60r % of its damage (L0x12–L0x1b). Alarm_1 sets the speed that lands a bomb on
//! its target from yy 12 (zSpeed 4, gravity 0.4), and Destroy_0 explodes it 1 + Barrage Blasting
//! Radius' 10r % + Rapid Barrage's 35r % big. A bomb that rolled Molten Heat's 3r % leaves a
//! Pirate_Barrel_Blaze_obj dealing 5r % of its damage where it lands (L0x2a–L0x2b, Destroy_0
//! L0x42–L0x49); one that rolled Sharp Scatter's 4r % (L0x2e–L0x33) throws 6
//! Player_Projectile_Shred_obj heading 72° · i (Destroy_0 L0x21–L0x3d), each lobbed from yy 32
//! with zSpeed 2, 3, 4 or 5 and gravity 0.35 at 1, 1.5 or 2 px a frame, exploding 0.65 times the
//! bomb's size where it lands (Shred Create_0, Destroy_0).
//! Rain of Bombs makes a Pirate_Bomb_Barrage_Rain_obj instead (case 63 L0x318–L0x31b): it lobs
//! from yy 32 to the cursor, explodes 1 + 1.5 big (L0x33a–L0x33c), always leaves Molten Heat's
//! blaze, and its Destroy_0 (L0x48–L0x56) leaves a controller throwing
//! floor(bombAmount · (1 + 0.35r)) throws from yy 200, 225 px out at random(360) (Step_0 L0xa–L0xb,
//! L0x1c), or onto bombX and bombY.
//! The cursor is on the dummy; random(360) is drawn in golden-angle steps, as no ring
//! bomb reaches the dummy 225 px away; shreds landing past SHRED_REACH px of the dummy are left out,
//! as their blasts cannot reach it, and each kind of lob is one object dealing its odds' share.
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::{explosion, unless_one};
use crate::skill_sim::{Fall, Placement, Spawn};

use super::blaze;

const BOMBARDATION: &str = "bombardation";
const RADIUS: &str = "barrage_blasting_radius";
const RAPID: &str = "rapid_barrage";
const MOLTEN: &str = "molten_heat_bombs";
const SCATTER: &str = "sharp_scatter";
const CROSSED: &str = "crossed_spot";
const SHOWER: &str = "bomb_shower";
const RAIN: &str = "rain_of_bombs";
const COUNT: &str = "projectile_count";
const AREA: &str = "area_of_effect";
const DAMAGE: &str = "of_total_damage";
const BLAZE_DAMAGE: &str = "fire_skill_damage";
const PERCENT: f32 = 0.01;
const BOMBS: u32 = 25;
const EVERY: u32 = 7;
const RANGE: f32 = 330.;
const LEN_STEP: f32 = 8.;
const LEN_SPAN: u32 = 9;
/// bombLen steps up to 32 px, then wraps to -32.
const LEN_TOP: u32 = 4;
pub(super) const SKILL: &str = "bomb_barrage";
const DIRS: [f32; 5] = [0., 8., 16., -16., -8.];
const FULL_TURN: f32 = 360.;
/// Alarm_1: frames of flight the speed is worked out for, (4 + √(16 + 2 · 0.4 · 12)) / 0.4.
pub(super) const FLIGHT: f32 = 22.65;
/// Sharp Scatter's chance a bomb per rank (case 63 L0x2fa).
const SCATTER_CHANCE: f32 = 0.04;
const SHRED: &str = "Player_Projectile_Shred_obj";
const SHREDS: u32 = 6;
const SHRED_TURN: f32 = 72.;
const SHRED_SPEEDS: [f32; 3] = [1., 1.5, 2.];
const SHRED_LIFTS: [f32; 4] = [2., 3., 4., 5.];
const SHRED_HEIGHT: f32 = 32.;
const SHRED_GRAVITY: f32 = 0.35;
const SHRED_BLAST: f32 = 0.65;
const SHRED_REACH: f32 = 80.;
const MARKER_HEIGHT: f32 = 32.;
/// (4 + √(16 + 2 · 0.4 · 32)) / 0.4.
const MARKER_FLIGHT: f32 = 26.12;
const MARKER_BLAST: f32 = 2.5;
const RAIN_HEIGHT: f32 = 200.;
/// (4 + √(16 + 2 · 0.4 · 200)) / 0.4.
const RAIN_FLIGHT: f32 = 43.17;
const RAIN_RING: f32 = 225.;
const GOLDEN: f32 = 137.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, None)
}

/// A use's bombs, Molten Heat's and Sharp Scatter's chances a bomb set to `odds` when given.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, odds: Option<[f32; 2]>) -> Vec<Spawn> {
    let [bomb] = spawns else {
        return spawns.to_vec();
    };
    Barrage::of(tree, bomb, odds).thrown(bomb)
}

struct Barrage {
    throws: u32,
    shots: u32,
    blast: f32,
    share: f32,
    crossed: bool,
    rain: Option<f64>,
    molten: Option<(f32, f32)>,
    scatter: f32,
    from: [f32; 2],
    dummy: [f32; 2],
}

impl Barrage {
    fn of(tree: &Tree, bomb: &Spawn, odds: Option<[f32; 2]>) -> Self {
        let count = |node| tree.own(node, COUNT).round().max(0.) as u32;
        let area = [RADIUS, RAPID].map(|node| tree.own(node, AREA));
        let crossed = tree.learned(CROSSED);
        let molten = tree.proc(MOLTEN, BLAZE_DAMAGE);
        let scatter = SCATTER_CHANCE * tree.mods.rank(SCATTER) as f32;
        let [molten_odds, scatter_odds] = odds.unwrap_or([f32::NAN; 2]);
        let pick = |odds: f32, chance: f32| if odds.is_nan() { chance } else { odds };
        Self {
            throws: BOMBS + count(BOMBARDATION),
            shots: 1 + count(SHOWER),
            blast: 1. + area.iter().sum::<f32>() * PERCENT,
            share: if crossed {
                tree.own(CROSSED, DAMAGE) * PERCENT
            } else {
                1.
            },
            crossed,
            rain: tree
                .learned(RAIN)
                .then(|| f64::from(tree.own(RAIN, DAMAGE)) * 0.01),
            molten: molten.map(|(chance, damage)| (pick(molten_odds, chance), damage * PERCENT)),
            scatter: if scatter > 0. {
                pick(scatter_odds, scatter)
            } else {
                0.
            },
            from: bomb.layout.first().map_or([0.; 2], |at| at.offset),
            dummy: [
                crate::skill_sim::skill(SKILL).map_or(RANGE, |fx| fx.dummy),
                0.,
            ],
        }
    }

    fn thrown(&self, bomb: &Spawn) -> Vec<Spawn> {
        match self.rain {
            None => (0..self.throws).flat_map(|k| self.throw(bomb, k)).collect(),
            Some(more) => self.rained(bomb, more),
        }
    }

    /// The k-th throw from the controller on the player.
    fn throw(&self, bomb: &Spawn, k: u32) -> Vec<Spawn> {
        let step = k * self.shots;
        let wrap = step % LEN_SPAN;
        let len = LEN_STEP * (wrap as f32 - if wrap > LEN_TOP { LEN_SPAN as f32 } else { 0. });
        let heading = self.towards(self.from).0 + DIRS[(step % DIRS.len() as u32) as usize];
        let at = Placement {
            frame: EVERY * k,
            offset: self.from,
        };
        let fall = bomb.fall;
        (0..self.shots)
            .map(|i| {
                self.bomb(
                    bomb,
                    &at,
                    heading + self.turn(i),
                    RANGE + len,
                    (fall, FLIGHT),
                )
            })
            .collect()
    }

    /// Rain of Bombs' marker to the cursor and the throws it leaves there.
    fn rained(&self, bomb: &Spawn, more: f64) -> Vec<Spawn> {
        let lob = |height| bomb.fall.map(|fall| Fall { height, ..fall });
        let (heading, len) = self.towards(self.from);
        let blasts = bomb
            .on_end
            .iter()
            .map(|end| self.blasted(end, MARKER_BLAST));
        let marker = Spawn {
            layout: vec![Placement {
                frame: 0,
                offset: self.from,
            }],
            heading: Some(heading),
            speed: len / MARKER_FLIGHT,
            fall: lob(MARKER_HEIGHT),
            on_end: blasts
                .chain(self.molten.map(|(_, damage)| blaze(self.share * damage)))
                .collect(),
            ..bomb.clone()
        };
        let throws = f64::from(self.throws);
        let throws = (throws + throws * more).floor() as u32;
        let landed = MARKER_FLIGHT.ceil() as u32;
        let fall = lob(RAIN_HEIGHT);
        let rain = (0..throws).flat_map(|k| {
            let at = Placement {
                frame: landed + EVERY * k,
                offset: self.dummy,
            };
            let heading = GOLDEN * k as f32;
            (0..self.shots).map(move |i| {
                self.bomb(
                    bomb,
                    &at,
                    heading + self.turn(i),
                    RAIN_RING,
                    (fall, RAIN_FLIGHT),
                )
            })
        });
        std::iter::once(marker).chain(rain).collect()
    }

    /// One bomb from `at`, onto bombX and bombY with Crossed Spot.
    fn bomb(
        &self,
        bomb: &Spawn,
        at: &Placement,
        heading: f32,
        len: f32,
        (fall, flight): (Option<Fall>, f32),
    ) -> Spawn {
        let (heading, len) = if self.crossed {
            self.towards(at.offset)
        } else {
            (heading, len)
        };
        let lands = ahead(at.offset, heading, len);
        Spawn {
            layout: vec![*at],
            heading: Some(heading),
            speed: len / flight,
            fall,
            on_end: self.ends(bomb, lands),
            ..bomb.clone()
        }
    }

    /// The i-th bomb of a throw turns 360/n further than the one before it, times i.
    fn turn(&self, i: u32) -> f32 {
        FULL_TURN / self.shots as f32 * (i * (i + 1) / 2) as f32
    }

    /// Heading and distance from `from` to the cursor on the dummy.
    fn towards(&self, from: [f32; 2]) -> (f32, f32) {
        let [dx, dy] = [self.dummy[0] - from[0], from[1] - self.dummy[1]];
        (dy.atan2(dx).to_degrees(), dx.hypot(dy))
    }

    /// What a bomb landing at `lands` leaves: its blast, Molten Heat's blaze and the shreds.
    fn ends(&self, bomb: &Spawn, lands: [f32; 2]) -> Vec<Spawn> {
        let blasts = bomb.on_end.iter().map(|end| self.blasted(end, self.blast));
        let blaze = self.molten.map(|(chance, damage)| Spawn {
            chance: Some(chance),
            ..blaze(self.share * damage)
        });
        blasts.chain(blaze).chain(self.shreds(lands)).collect()
    }

    fn blasted(&self, end: &Spawn, scale: f32) -> Spawn {
        Spawn {
            scale: end.scale.map(|size| size.map(|s| s * scale)),
            share: unless_one(self.share),
            ..end.clone()
        }
    }

    /// Sharp Scatter's shreds from a bomb landing at `lands` whose blasts may reach the dummy.
    fn shreds(&self, lands: [f32; 2]) -> Vec<Spawn> {
        if self.scatter <= 0. {
            return Vec::new();
        }
        let off = [lands[0] - self.dummy[0], lands[1] - self.dummy[1]];
        let reach = SHRED_REACH * self.blast;
        shreds(off, reach, self.blast, self.share, Some(self.scatter))
    }
}

/// The shreds a bomb landing `off` px from the dummy throws, made at `chance` and exploding
/// `blast` times as big as a bomb's blast at `share`; those landing past `reach` px of the dummy
/// are left out, as their blasts cannot reach it.
pub(super) fn shreds(
    off: [f32; 2],
    reach: f32,
    blast: f32,
    share: f32,
    chance: Option<f32>,
) -> Vec<Spawn> {
    let kinds = (SHRED_SPEEDS.len() * SHRED_LIFTS.len()) as f32;
    let lobs: Vec<(f32, f32)> = SHRED_SPEEDS
        .iter()
        .flat_map(|&speed| SHRED_LIFTS.iter().map(move |&lift| (speed, lift)))
        .collect();
    let headings = (0..SHREDS).map(|i| SHRED_TURN * i as f32);
    let thrown = headings.flat_map(|heading| lobs.iter().map(move |&lob| (heading, lob)));
    let reaches = |&(heading, (speed, lift)): &(f32, (f32, f32))| {
        let [x, y] = ahead(off, heading, speed * frames(lift));
        x.hypot(y) <= reach
    };
    thrown
        .filter(reaches)
        .map(|(heading, (speed, lift))| Spawn {
            object: SHRED.into(),
            ability: true,
            chance,
            heading: Some(heading),
            speed,
            fall: Some(Fall {
                height: SHRED_HEIGHT,
                height_step: 0.,
                z_speed: lift,
                gravity: SHRED_GRAVITY,
            }),
            on_end: vec![Spawn {
                share: Some(share / kinds),
                ..explosion(SHRED_BLAST * blast)
            }],
            ..Spawn::default()
        })
        .collect()
}

/// Where `len` px along `heading` from `at` lands.
fn ahead(at: [f32; 2], heading: f32, len: f32) -> [f32; 2] {
    let (sin, cos) = heading.to_radians().sin_cos();
    [at[0] + cos * len, at[1] - sin * len]
}

/// Frames a shred lobbed at `lift` from yy 32 falls.
fn frames(lift: f32) -> f32 {
    (lift + (lift * lift + 2. * SHRED_GRAVITY * SHRED_HEIGHT).sqrt()) / SHRED_GRAVITY
}

#[cfg(test)]
#[path = "bomb_barrage_parity_tests.rs"]
mod parity;
