//! Butcher's Chain Swing: TalentsButcher case 376 (Sep 16 exe 0x1467feb5b) throws a
//! Butcher_Chain_Swing_obj from the player along the aim (L0x364-L0x376), 12 px a Step from its
//! first, arcing up from yy 10 (Create_0 0x147421910). Its Step_0 (0x147425d50) lands it where its
//! point first falls on an enemy's mask (position_meeting, L0x1a) or once it is down (L0x2b); the
//! player then leaps onto it (L0x40-L0x56, skillsLeap L0x16-L0x211), and each enemy
//! within hookRange of the landing gets a Butcher_Chain_Rip_obj thrown from the player (L0x5b-
//! L0x72) and, with Warm Welcome, a burning fissure (L0x74-L0x7c). Alarm_0 (0x147422b80) adds the
//! line from the player to the hook, Butcher_Chain_Swing_Chain_obj. Every object deals damage[0],
//! the physical part. Hookstorm adds five hooks circling the player (L0x37d-L0x391); Centrifugal
//! Force flies the hook to the cursor and spins the player round it for 3 s before the leap.
use super::Tree;
use super::butcher::{self, HOOK, UNSEEN};
use super::jotunn::along;
use super::pyro::toward;
use crate::skill_centre::{Path, Spin};
use crate::skill_effects::{Narrow, Orbit, Pull, Slowdown};
use crate::skill_hops::Hops;
use crate::skill_orbit::Toward;
use crate::skill_sim::{self, DUMMY_RADIUS, Fall, Grow, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "chain_swing";
const HUNTSMAN: &str = "the_huntsman";
const FEAR: &str = "introduce_fear";
const UNBLESSED: &str = "unblessed_path";
const WARM: &str = "warm_welcome";
const HOOKSTORM: &str = "hookstorm";
const PREY: &str = "prey_of_the_day";
const CENTRIFUGAL: &str = "centrifugal_force";
/// Casts replayed: Immobilizing Hit's and Physical Torture's once-a-cast rolls make no object.
pub(super) const CASTS: u64 = 1;
/// zpm1: the case turns a node's percent into a share (L0x334-L0x351).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
/// Safety stop for a flight that never comes down.
const MAX_FLIGHT: u32 = 600;

/// Butcher_Chain_Swing_obj (711): Create_0 L0x24-L0x29 yy 10, zSpeed 6, gravityPower 0.3,
/// singleHit, image scale 2 (L0x31-L0x32); StepDamageParentGravity (0x1452d71d0) takes gravity off
/// zSpeed then adds it to yy from Step 2, once PDP Alarm_11 lists it.
pub(super) const SWING: &str = "Butcher_Chain_Swing_obj";
const SWING_SCALE: f32 = 2.;
const LIFT: f64 = 10.;
const RISE: f64 = 6.;
const GRAVITY: f64 = 0.3;
/// Alarm_0 L0x21-L0x24: Centrifugal Force's hook falls under 0.5 at the speed that brings it to
/// (xTarget, yTarget) in the time the fall takes; it is set after the first Step's speed.
const SPIN_GRAVITY: f64 = 0.5;
/// L0x323 hookSpeed 12; Hookstorm halves it (L0x34e, xmm7 = 0.5 from 0x1467c833c), Prey of the
/// Day takes a quarter off (L0x353), Centrifugal Force zeroes it (L0x357), The Huntsman adds its
/// share last (L0x35a).
const HOOK_SPEED: f64 = 12.;
const STORM_SLOW: f64 = 0.5;
const PREY_SLOW: f64 = 0.75;
/// Step_0 L0x11-L0x16: a fading hook loses 0.2 of its scale a Step until none is left.
const FADE_STEPS: u32 = 10;
const FADE_FROM: u32 = 2;

/// L0x40-L0x56: the leap to the hook, from pSt[40] = 8 + 16 = 24 px up ([146], L0x47). skillsLeap's
/// first Step (0x1460e9110 L0x16-L0x108, [142] == 1) rises it sqrt(2 × 0.85 × 80) px a Step under
/// pSt[42] + [155] = 0.85 and overwrites the case's [145] (15, 8 with Hookstorm) with the distance
/// over the flight time (L0x101-L0x103): the dash (L0x202-L0x20a) puts it on the hook the Step
/// after it is down, and only then does the leap end (L0x211). The swing fades once it is down.
const TAKEOFF: f64 = 24.;
const LEAP_RISE: f64 = 80.;
const LEAP_GRAVITY: f64 = 0.85;
/// Centrifugal Force: [163] = 3 s of spinning, 4° a Step, 64 px up (skillsLeap L0x10c-L0x118). It
/// measures the player 6 px under where it puts it back, so it turns round a point 3 cot 2° px
/// right of and 3 px over the hook. Then it hops 4 px a Step up (L0x11f) onto the hook, [145] again
/// the distance over the flight time (L0x125-L0x127).
const SPIN_STEPS: u32 = 180;
const SPIN_TURN: f32 = 4.;
const SPIN_SLIP: f32 = 6.;
const SPIN_HEIGHT: f64 = 64.;
const SPIN_HOP: f64 = 4.;

/// Butcher_Chain_Swing_Chain_obj (709), made in Alarm_0: Hitbox_Katana_spr's 84 × 20 box from its
/// origin at the player, image_xscale = the player-to-hook length / 84 (Step_0 0x14741cb60 L5-L9,
/// after its hit check), singleHit; each time the spin's [164] passes 360° it sets
/// singleHitListClear (L0xb-L0xd), which the parent reads after its next check: a frame late.
pub(super) const LINE: &str = "Butcher_Chain_Swing_Chain_obj";
const LINE_WIDTH: f32 = 84.;
const FULL_TURN: f32 = 360.;

/// L0x322 hookRange 128 × (1 + Introduce Fear's and Prey of the Day's shares), floored (L0x368).
const RANGE: f64 = 128.;
/// L0x68: each chain's hookSpeed 11; its Alarm_1 adds a px a Step per 32 px from the landing to
/// its enemy (butcher.rs). Step_0 reels it out from the player to the enemy, then back in until
/// 0.35 of the length is left.
const CHAIN_SPEED: f64 = 11.;
const SPEED_STEP: f64 = 32.;
const LEFT: f64 = 0.35;

/// Butcher_Chain_Swing_Warm_Welcome_obj (712): Create_0 0x147432720 singleHit, shown by Alarm_1;
/// Other_7 ends it with Butcher_Chain_Warm_Welcome_spr's 10 frames at 25 fps (24 frames).
pub(super) const WELCOME: &str = "Butcher_Chain_Swing_Warm_Welcome_obj";
const WELCOME_LIFE: u32 = 24;

/// Butcher_Chain_Swing_Hookstorm_obj (710): L0x37e-L0x387 five, round from the aim, orbitRadius
/// 32, orbitSpeedMax 12, orbitMaxRange floor(220 (1 + 0.15r)); Create_0 0x14741d670 image scale
/// 0.5, destroyTimer 1 s, orbitSpeed 2. Step_0 (0x14741eef0), after its hit check, widens the
/// circle 2 px (L0xd), speeds the turn 0.25° up to the max (L0x1a-L0x1e), sets
/// singleHitListClear after each 360° (L0x23-L0x27; read after the next check, a frame late) and
/// puts it round the player 6 px down (L0x2b-L0x2c); once faded
/// (Alarm_10 0x14741ede0) the circle narrows 4 px a Step and it ends within 8 px (L6-L9).
pub(super) const STORM: &str = "Butcher_Chain_Swing_Hookstorm_obj";
const STORM_COUNT: u32 = 5;
const STORM_RADIUS: f32 = 32.;
const STORM_RANGE: f64 = 220.;
const STORM_WIDEN: f32 = 2.;
const STORM_NARROW: f32 = 4.;
const STORM_LEAST: f32 = 8.;
const STORM_TURN: f32 = 2.;
const STORM_SPEED_UP: f32 = 0.25;
const STORM_TURN_MAX: f32 = 12.;
const STORM_BELOW: f32 = 6.;
const STORM_SCALE: f32 = 0.5;
const STORM_TIMER: f64 = 1.;

/// The player's own mover: no Butcher body sprite exists, the preview draws its shadow.
pub(super) const PLAYER: &str = "Player_obj";

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.])
}

/// The cast with the dummy at `dummy`, aimed along +x.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2]) -> Vec<Spawn> {
    aimed(tree, dummy, AIM)
}

/// The cast aimed `aim` degrees (Centrifugal Force's hook goes for the cursor whatever the aim).
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32) -> Vec<Spawn> {
    Cast::new(tree, dummy, aim).spawns()
}

/// The hook's flight: px a move, the Step whose motion makes its first move, its way and gravity.
#[derive(Clone, Copy)]
pub(super) struct Flight {
    pub speed: f64,
    pub start: u32,
    pub dir: f32,
    pub gravity: f64,
}

impl Flight {
    /// Where its Step `k` finds it: the moves made after the Steps before.
    pub(super) fn at(self, k: u32) -> [f32; 2] {
        let moves = k.saturating_sub(self.start);
        along([0.; 2], self.dir, (self.speed * f64::from(moves)) as f32)
    }

    /// Its yy after Step `k`: gravity from Step 2.
    pub(super) fn height(self, k: u32) -> f64 {
        let fall = |(yy, z): (f64, f64), _| (yy + z - self.gravity, z - self.gravity);
        (1..k).fold((LIFT, RISE), fall).0
    }

    /// The Step it lands in: on the first enemy mask its point falls on when it stops on enemies
    /// (L0x1a), else once it is down (L0x2b).
    pub(super) fn landing(self, dummy: [f32; 2], stops: bool) -> u32 {
        let meets = |p: [f32; 2]| (p[0] - dummy[0]).hypot(p[1] - dummy[1]) <= DUMMY_RADIUS as f32;
        let lands = |k: u32| (stops && meets(self.at(k))) || (k >= 2 && self.height(k) <= 0.);
        (1..MAX_FLIGHT).find(|&k| lands(k)).unwrap_or(MAX_FLIGHT)
    }
}

/// One cast: the tree, the dummy, the cursor and what every hit of the cast shares.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    flight: Flight,
    /// The Step the hook lands in, where it lands and where its last move leaves it.
    landing: u32,
    landed: [f32; 2],
    rest: [f32; 2],
    /// The player's own move, by frame of the use.
    path: Path,
    /// Share of the skill's hit each hit deals: damage[0], the physical part.
    share: Option<f32>,
    /// The size bonus on the masks, which the case's objects carry (SetAllModifiersNew).
    bonus: f32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32) -> Self {
        let flight = flight(tree, dummy, aim);
        let stops = !tree.learned(UNBLESSED) || tree.learned(PREY);
        let landing = flight.landing(dummy, stops);
        let (landed, rest) = (flight.at(landing), flight.at(landing + 1));
        let physical = 1. - tree.mods.elemental;
        Self {
            tree,
            dummy,
            flight,
            landing,
            landed,
            rest,
            path: player_path(tree, landing, landed),
            share: (physical != 1.).then_some(physical),
            bonus: tree.mods.size_bonus,
        }
    }

    fn part(&self, node: &str, key: &str) -> f64 {
        f64::from(self.tree.own(node, key)) * PERCENT
    }

    fn spinning(&self) -> bool {
        self.tree.learned(CENTRIFUGAL) && !self.tree.learned(PREY)
    }

    /// The frame the leap ends on the hook (skillsLeap L0x211), after Centrifugal Force's spin and
    /// hop when it spins.
    fn leap_end(&self) -> u32 {
        let leap = if self.spinning() {
            SPIN_STEPS + dash_steps(SPIN_HOP, SPIN_HEIGHT)
        } else {
            dash_steps(leap_rise(), TAKEOFF)
        };
        self.landing + leap
    }

    /// The frame the swing sees the player down: then it fades and the line goes (L0x8e-L0x96);
    /// with Centrifugal Force it waits for the leap's end.
    fn down(&self) -> u32 {
        if self.spinning() {
            self.leap_end()
        } else {
            self.landing + leap_steps()
        }
    }

    /// Frames from the cast until the player may cast again: the leap holds [142] (L0x40) until
    /// skillsLeap ends it; Prey of the Day never leaps.
    #[cfg(test)]
    fn free(&self) -> u32 {
        if self.tree.learned(PREY) {
            0
        } else {
            self.leap_end()
        }
    }

    /// The first Step the swing fades in: once the player is down, or at once with Prey of the
    /// Day (L0x86).
    fn fade_from(&self) -> u32 {
        if self.tree.learned(PREY) {
            self.landing + 1
        } else {
            self.down() + 1
        }
    }

    fn spawns(&self) -> Vec<Spawn> {
        let mut made = vec![self.swing(), self.line()];
        made.extend(self.spin_line());
        made.extend(self.landing_objects());
        made.extend(self.storm());
        let end = made.iter().map(|s| s.frame + span(s)).max().unwrap_or(0);
        made.insert(0, self.player(end));
        made
    }

    /// The player's mover, drawn as its shadow, there until `end`.
    fn player(&self, end: u32) -> Spawn {
        Spawn {
            object: PLAYER.into(),
            ability: true,
            orbit: Some(Orbit {
                path: Some(self.path),
                ..Orbit::CIRCLE
            }),
            life: Some(end),
            ..Spawn::default()
        }
    }

    /// The hook: out from the player until it lands (and one more move), arcing up and down.
    fn swing(&self) -> Spawn {
        let Flight { speed, start, .. } = self.flight;
        let speed = speed as f32;
        let reach = self.rest[0].hypot(self.rest[1]);
        Spawn {
            object: SWING.into(),
            orbit: Some(Orbit {
                radius: -speed * start as f32,
                spread: speed,
                widest: Some(reach),
                at: self.flight.dir,
                turns: true,
                from: start,
                ..Orbit::CIRCLE
            }),
            fall: Some(Fall {
                height: LIFT as f32,
                z_speed: RISE as f32,
                gravity: self.flight.gravity as f32,
                ..Fall::default()
            }),
            hops: Some(Box::new(Hops {
                linger: MAX_FLIGHT * 2,
                ..Hops::default()
            })),
            scale: Some([SWING_SCALE + self.bonus; 2]),
            life: Some(self.fade_from().saturating_sub(FADE_FROM)),
            fade: FADE_STEPS,
            shrink: (SWING_SCALE + self.bonus) / FADE_STEPS as f32,
            share: self.share,
            ..Spawn::default()
        }
    }

    /// The line from the player to the hook while it flies: made in Alarm_0 a frame in, it
    /// stretches with the hook a check behind; the leap only shortens it from the player's end.
    fn line(&self) -> Spawn {
        let Flight { speed, start, .. } = self.flight;
        let step = speed as f32 / LINE_WIDTH;
        let reach = self.rest[0].hypot(self.rest[1]) / LINE_WIDTH;
        let life = if self.spinning() {
            self.landing
        } else if self.tree.learned(PREY) {
            self.fade_from() + FADE_STEPS
        } else {
            self.down() - 1
        };
        Spawn {
            object: LINE.into(),
            frame: 1,
            orbit: Some(Orbit {
                at: self.flight.dir,
                turns: true,
                ..Orbit::CIRCLE
            }),
            scale: Some([-step * start as f32, 1.]),
            grow: Some(Grow {
                step,
                max: Some(reach),
                x_only: true,
                ..Grow::default()
            }),
            life: Some(life),
            share: self.share,
            ..Spawn::default()
        }
    }

    /// Centrifugal Force's line once the spin starts: on the hook, facing the player as it turns,
    /// forgetting the dummy each 360° of spin; as long as the shortest player-to-hook length.
    fn spin_line(&self) -> Option<Spawn> {
        if !self.spinning() {
            return None;
        }
        let shortest = (0..=SPIN_STEPS)
            .map(|s| {
                let at = self.path.at(self.landing + s);
                (at[0] - self.rest[0]).hypot(at[1] - self.rest[1])
            })
            .fold(f32::MAX, f32::min);
        Some(Spawn {
            object: LINE.into(),
            layout: vec![Placement {
                frame: self.landing + 1,
                offset: self.rest,
            }],
            orbit: Some(Orbit {
                path: Some(Path {
                    wait: 0,
                    ..self.path
                }),
                toward: Some(Toward {
                    at: self.rest,
                    reach: true,
                }),
                speed: SPIN_TURN,
                turns: true,
                face: FULL_TURN / 2.,
                clears: true,
                late: true,
                from: FADE_FROM,
                ..Orbit::CIRCLE
            }),
            scale: Some([shortest / LINE_WIDTH, 1.]),
            life: Some(self.leap_end() - self.landing - 1),
            share: self.share,
            ..Spawn::default()
        })
    }

    /// The chain and Warm Welcome's fissure the landing throws at the dummy when it is in
    /// hookRange (L0x5b-L0x7c), made in the swing's Step: their sim age runs a Step behind.
    fn landing_objects(&self) -> Vec<Spawn> {
        let range = (RANGE * (1. + self.part(FEAR, "skill_range") + self.part(PREY, "skill_range")))
            .floor() as f32;
        if !butcher::finds(self.landed, range, self.dummy) {
            return Vec::new();
        }
        let chain = self.chain();
        let welcome = self.tree.learned(WARM).then(|| Spawn {
            object: WELCOME.into(),
            layout: vec![Placement {
                frame: self.landing + 1,
                offset: self.dummy,
            }],
            active_from: Some(1),
            life: Some(WELCOME_LIFE),
            scale: (self.bonus != 0.).then_some([1. + self.bonus; 2]),
            share: self.share,
            ..Spawn::default()
        });
        chain.into_iter().chain(welcome).collect()
    }

    /// The Butcher_Chain_Rip_obj thrown at the dummy from the player, out `speed` px a Step until
    /// it reaches it, then back in; and its pull line from the catch to the drop.
    fn chain(&self) -> Vec<Spawn> {
        let dummy = self.dummy;
        let made = (dummy[0] - self.landed[0]).hypot(dummy[1] - self.landed[1]);
        let speed = CHAIN_SPEED + (f64::from(made) / SPEED_STEP).floor();
        let host = Path {
            wait: 0,
            ..self.path
        };
        let off = |b: u32| {
            let at = self.path.at(self.landing + b);
            f64::from((dummy[0] - at[0]).hypot(dummy[1] - at[1]))
        };
        let caught = (1..MAX_FLIGHT)
            .find(|&k| speed * f64::from(k) >= off(k))
            .unwrap_or(MAX_FLIGHT);
        let length = off(caught);
        let back = (1..MAX_FLIGHT)
            .find(|&m| length - speed * f64::from(m) <= LEFT * length)
            .unwrap_or(1);
        let life = caught + back;
        let speed = speed as f32;
        let hook = Spawn {
            object: HOOK.into(),
            layout: vec![Placement {
                frame: self.landing + 1,
                offset: self.landed,
            }],
            orbit: Some(Orbit {
                path: Some(host),
                toward: Some(Toward {
                    at: dummy,
                    reach: false,
                }),
                radius: -speed,
                spread: speed,
                widest: Some(length as f32),
                narrow: Some(Narrow {
                    from: caught + 1,
                    step: speed,
                }),
                from: 1,
                ..Orbit::CIRCLE
            }),
            active_from: Some(1),
            life: Some(life),
            scale: (self.bonus != 0.).then_some([1. + self.bonus; 2]),
            share: self.share,
            ..Spawn::default()
        };
        let drop_at = self.path.at(self.landing + life);
        let dir = toward(drop_at, dummy);
        let pull = Spawn {
            object: UNSEEN.into(),
            frame: self.landing + 1 + caught,
            ability: true,
            scale: Some([0.; 2]),
            life: Some(0),
            pull: Some(Pull {
                frames: life - caught,
                beyond: 0.,
                at: Some(along(drop_at, dir, (LEFT * length) as f32)),
            }),
            ..Spawn::default()
        };
        vec![hook, pull]
    }

    /// Hookstorm's five hooks round the player from the aim, each dealing (1 + 0.3r) of the hit.
    fn storm(&self) -> Vec<Spawn> {
        if !self.tree.learned(HOOKSTORM) {
            return Vec::new();
        }
        let range =
            (STORM_RANGE * (1. + self.part(HOOKSTORM, "secondary_range_increased"))).floor();
        let share = 1. + self.part(HOOKSTORM, "secondary_damage_increased") as f32;
        let stretch = f64::from(self.tree.mods.duration_pct) / 100.;
        let fades = storm_fade(stretch);
        let widest = (STORM_RADIUS + STORM_WIDEN * (fades - 1) as f32).min(range as f32);
        let narrowed = ((widest - STORM_LEAST) / STORM_NARROW).ceil() as u32;
        let life = fades - 1 + narrowed + 1;
        let around = Path {
            wait: self.path.wait + 1,
            ..self.path
        };
        (0..STORM_COUNT)
            .map(|i| {
                let angle = self.flight_aim() + FULL_TURN * i as f32 / STORM_COUNT as f32;
                let [dx, _] = along([0.; 2], angle, STORM_RADIUS);
                Spawn {
                    object: STORM.into(),
                    layout: vec![Placement {
                        frame: 0,
                        offset: [dx, dx],
                    }],
                    orbit: Some(Orbit {
                        path: Some(around),
                        below: STORM_BELOW,
                        radius: STORM_RADIUS - STORM_WIDEN,
                        spread: STORM_WIDEN,
                        widest: Some(widest),
                        narrow: Some(Narrow {
                            from: fades,
                            step: STORM_NARROW,
                        }),
                        speed: STORM_TURN - STORM_SPEED_UP * 2.,
                        slowdown: Some(Slowdown {
                            rate: -STORM_SPEED_UP,
                            floor: STORM_TURN_MAX,
                        }),
                        at: angle,
                        clears: true,
                        late: true,
                        from: 2,
                        ..Orbit::CIRCLE
                    }),
                    life: Some(life),
                    scale: Some([STORM_SCALE + self.bonus; 2]),
                    share: Some(share * self.share.unwrap_or(1.)),
                    ..Spawn::default()
                }
            })
            .collect()
    }

    /// The aim the case gave the swing's direction (L0x365): the flight's way.
    fn flight_aim(&self) -> f32 {
        self.flight.dir
    }
}

/// The first Step a Hookstorm hook fades in under `stretch`: made in the player's Step, its 1 s
/// destroyTimer loses a frame in Step 1, PDP Alarm_11 stretches the rest before Step 2, the Step
/// that finds it out sets alarm[10] and Alarm_10 fades it the frame after.
pub(super) fn storm_fade(stretch: f64) -> u32 {
    let left = (STORM_TIMER * SECOND - 1.) * (1. + stretch);
    left.max(0.).ceil() as u32 + 3
}

/// Frames a spawn of the cast lives past its own frame.
fn span(spawn: &Spawn) -> u32 {
    let first = spawn.layout.iter().map(|p| p.frame).min().unwrap_or(0);
    first + spawn.life.unwrap_or(0) + spawn.fade + FADE_FROM
}

/// The hook's flight for the tree: along `aim` at hookSpeed, or to the cursor with Centrifugal
/// Force at the speed its arc needs (Alarm_0 L0x22-L0x24).
fn flight(tree: &Tree, dummy: [f32; 2], aim: f32) -> Flight {
    if tree.learned(CENTRIFUGAL) {
        let cursor = [dummy[0], -TARGET_ABOVE];
        let g = SPIN_GRAVITY;
        let time = (RISE + (RISE * RISE + 2. * g * LIFT).sqrt()) / g;
        return Flight {
            speed: f64::from(cursor[0].hypot(cursor[1])) / time,
            start: 2,
            dir: toward([0.; 2], cursor),
            gravity: g,
        };
    }
    let share = |node: &str| f64::from(tree.own(node, "projectile_speed_pct")) * PERCENT;
    let storm = if tree.learned(HOOKSTORM) {
        STORM_SLOW
    } else {
        1.
    };
    let prey = if tree.learned(PREY) { PREY_SLOW } else { 1. };
    let speed = HOOK_SPEED * storm * prey;
    Flight {
        speed: speed + speed * share(HUNTSMAN),
        start: 1,
        dir: aim,
        gravity: GRAVITY,
    }
}

/// The player's own move: none with Prey of the Day; else from the frame after the landing a leap
/// onto where the hook landed at the distance over the flight time, Centrifugal Force spinning it
/// first.
fn player_path(tree: &Tree, landing: u32, landed: [f32; 2]) -> Path {
    let spin = tree.learned(CENTRIFUGAL).then(|| {
        let half = (SPIN_TURN / 2.).to_radians();
        let slip = SPIN_SLIP / 2.;
        Spin {
            about: [landed[0] + slip / half.tan(), landed[1] - slip],
            speed: SPIN_TURN,
            steps: SPIN_STEPS,
        }
    });
    let still = Path {
        from: [0.; 2],
        wait: landing,
        spin: None,
        to: landed,
        speed: 0.,
        moves: MAX_FLIGHT,
    };
    if tree.learned(PREY) {
        return still;
    }
    let path = Path { spin, ..still };
    let (start, time) = match spin {
        Some(spin) => (
            path.at(landing + spin.steps),
            flight_time(SPIN_HOP, SPIN_HEIGHT),
        ),
        None => (path.from, flight_time(leap_rise(), TAKEOFF)),
    };
    let gap = (landed[0] - start[0]).hypot(landed[1] - start[1]);
    Path {
        speed: (f64::from(gap) / time) as f32,
        ..path
    }
}

/// The leap's rise speed in px a Step.
fn leap_rise() -> f64 {
    (2. * LEAP_GRAVITY * LEAP_RISE).sqrt()
}

/// skillsLeap L0x102: the time from `height` px up at `rise` px a Step under 0.85 to the ground.
fn flight_time(rise: f64, height: f64) -> f64 {
    (rise + (rise * rise + 2. * LEAP_GRAVITY * height).sqrt()) / LEAP_GRAVITY
}

/// Steps the dash takes onto the hook at the distance over the flight time, the last a snap.
pub(super) fn dash_steps(rise: f64, height: f64) -> u32 {
    flight_time(rise, height).ceil() as u32
}

/// Steps the leap is in the air: from 24 px at its rise speed under 0.85 until it is down.
pub(super) fn leap_steps() -> u32 {
    let rise = leap_rise();
    let height = |n: f64| TAKEOFF + n * rise - LEAP_GRAVITY * n * (n + 1.) / 2.;
    (1..MAX_FLIGHT)
        .find(|&n| height(f64::from(n)) <= 0.)
        .unwrap_or(MAX_FLIGHT)
}

#[cfg(test)]
#[path = "chain_swing_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "chain_swing_tests.rs"]
mod tests;
