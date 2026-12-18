//! Stormweaver's Storm Cloud: TalentsStormWeaver case 387 (Sep 16 exe 0x14680d200, L0x1d0-L0x25c)
//! makes a cloud at the cursor that hits every 0.5 s × (1 − Rapid and Intense Glaciation's %), at
//! most every 0.1 s (L0x1d4, L0x229, L0x23d), for 8 s × (1 + Supercell Storm's %) and the build's
//! duration, then fades for 20 frames. Storm Front doubles its size and Maelstorm adds its %
//! (L0x21b, L0x226, L0x23e-L0x23f). Thunder's Roar's 3r % roll adds a cloud floor(80 × size) px
//! further along the throw (L0x20d-L0x20e, L0x232, L0x23a). Orbiting Tempest makes 1 + r clouds
//! 360/n° apart (L0x235-L0x237) that Step_0 puts 140 px round the player, a degree further each
//! frame (Create_0 L0x1c-L0x1d, Step_0 L0x27-L0x2c), after event_inherited's hit check. Homing
//! Tempest turns a cloud to the dummy when it is nearer than 320 px and moves it 4 × (1 + its %)
//! px a frame (Step_0 L0x2f-L0x34), which the parent's Begin Step does before that hit check.
//! Aftershock's Alarm_0 (L0x16-L0x24) makes a second cloud where the first is, (1 + its %) as big,
//! 2 s longer, with its % of the damage and every effect but Apocalyptic Event's. The cloud's hits
//! roll ProjectileCollision22StormWeaver's effects where it is: Destructive Cloudburst's [729]
//! rings r Charged Bolts 360/r° apart with its damage (L0x63-L0x72), Heatcharged Lightning's [730]
//! makes Storm_Cloud_Flames_obj with its % (L0x7b-L0x86), and Storm Front's [731] and Apocalyptic
//! Event's [732] make Apocalyptic Thunder with (1 + Storm Front's %) and, as the game adds its %,
//! the cloud's damage (L0x8e-L0x99, L0x14e-L0x15d). Shocking Thunder's [728] deals no damage.
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_mods::{Mods, Tree};
use crate::skill_motion::Trail;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "storm_cloud";
const THUNDER_SKILL: &str = "apocalyptic_thunder";
const GLACIATION: &str = "rapid_and_intense_glaciation";
const SUPERCELL: &str = "supercell_storm";
const MAELSTORM: &str = "maelstorm";
const STORM_FRONT: &str = "storm_front";
const ROAR: &str = "thunders_roar";
const ORBITING: &str = "orbiting_tempest";
const HOMING: &str = "homing_tempest";
const AFTERSHOCK: &str = "aftershock";
const CLOUDBURST: &str = "destructive_cloudburst";
const HEATCHARGED: &str = "heatcharged_lightning";
const EVENT: &str = "apocalyptic_event";
const LIGHTNING: &str = "lightning_skill_damage";
const TOTAL: &str = "of_total_damage";
pub(super) const BOLT: &str = "Stormweaver_Charged_Bolts_obj";
pub(super) const FLAMES: &str = "Stormweaver_Storm_Cloud_Flames_obj";
/// ProjectileCollision22StormWeaver making Destructive Cloudburst's ring: unseen, it ends at once.
pub(super) const BURST: &str = "ProjectileCollision22StormWeaver";
/// Casts replayed, so Thunder's Roar's roll shows its odds.
const CASTS: u64 = 8;
/// Frames between ticks at the fastest: 0.1 s (L0x23d).
const FASTEST: f64 = 6.;
const PERCENT: f32 = 0.01;
const ROAR_STEP: f32 = 80.;
const ORBIT_RADIUS: f32 = 140.;
const ORBIT_SPEED: f32 = 1.;
const FULL_TURN: f32 = 360.;
const HOMING_SPEED: f32 = 4.;
const HOMING_REACH: f32 = 320.;
/// The parent's Begin Step moves a cloud once its Alarm_11 has armed it.
const MOVES_FROM: u32 = 3;
const AFTERSHOCK_AFTER: u32 = 1;
const AFTERSHOCK_LONGER: u32 = 120;
const BOLT_SPEED: f32 = 2.75;
/// Charged Bolts' Create_0 destroyTimer, 1.25 s, then Alarm_10's 0.1 a frame off scale 1.
const BOLT_LIFE: u32 = 75;
const BOLT_SHRINK: f32 = 0.1;
const FLAMES_FROM: f32 = 0.1;
const FLAMES_GROWTH: f32 = 0.05;
const FLAMES_TOP: f32 = 1.;
const FLAMES_LIFE: u32 = 180;
const FLAMES_TICK: f32 = 30.;
const FADE: u32 = 20;
const ONCE: u32 = u32::MAX;

/// A proc's chance as given its node and its own chance.
pub(super) type Odds<'a> = &'a dyn Fn(&str, f32) -> f32;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let lucky = tree
        .proc(ROAR, TOTAL)
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, lucky, &|_, chance| chance)
}

pub(crate) fn casts(mods: &Mods) -> u64 {
    if mods.rank(ROAR) > 0 { CASTS } else { 1 }
}

/// A cast whose Thunder's Roar roll comes up as given, its procs at `odds`.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, lucky: bool, odds: Odds) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let storm = Storm {
        tree,
        odds,
        dummy: [dummy, 0.],
        cursor: [dummy, -TARGET_ABOVE],
    };
    let copies = if lucky { 2 } else { 1 };
    spawns
        .iter()
        .flat_map(|spawn| storm.clouds(&storm.cloud(spawn), copies))
        .collect()
}

struct Storm<'a> {
    tree: &'a Tree<'a>,
    odds: Odds<'a>,
    dummy: [f32; 2],
    cursor: [f32; 2],
}

impl Storm<'_> {
    fn own(&self, node: &str, key: &str) -> f32 {
        self.tree.own(node, key) * PERCENT
    }

    /// The cloud's tick, duration and size, its procs and Aftershock's cloud.
    fn cloud(&self, spawn: &Spawn) -> Spawn {
        // In doubles, as the game: 30 × (1 − 0.8) must stay at the 6-frame floor.
        let faster = 1. - f64::from(self.tree.own(GLACIATION, "faster_cast_rate")) / 100.;
        let longer = (1. + self.own(SUPERCELL, "skill_duration"))
            * (1. + self.tree.mods.duration_pct * PERCENT);
        let front = if self.tree.learned(STORM_FRONT) {
            2.
        } else {
            1.
        };
        let bigger = front * (1. + self.own(MAELSTORM, "area_of_effect"));
        let cloud = Spawn {
            tick: (f64::from(spawn.tick) * faster).max(FASTEST) as f32,
            life: spawn.life.map(|life| (life as f32 * longer).round() as u32),
            scale: Some(spawn.scale.unwrap_or([1., 1.]).map(|s| s * bigger)),
            procs: self.procs(1., true),
            ..spawn.clone()
        };
        Spawn {
            trail: self.aftershock(&cloud),
            ..cloud
        }
    }

    fn aftershock(&self, cloud: &Spawn) -> Option<Box<Trail>> {
        if !self.tree.learned(AFTERSHOCK) {
            return None;
        }
        let share = self.own(AFTERSHOCK, TOTAL);
        let spawn = Spawn {
            target: false,
            of_scale: Some(1. + self.own(AFTERSHOCK, "area_of_effect")),
            life: cloud.life.map(|life| life + AFTERSHOCK_LONGER),
            share: Some(share),
            procs: self.procs(share, false),
            ..cloud.clone()
        };
        Some(Box::new(Trail {
            every: ONCE,
            first: AFTERSHOCK_AFTER,
            gap: 0.,
            spawn,
            next: None,
        }))
    }

    /// Orbiting Tempest's ring of clouds, or the cloud at the cursor and Thunder's Roar's past it.
    fn clouds(&self, cloud: &Spawn, copies: usize) -> Vec<Spawn> {
        let speed = HOMING_SPEED * (1. + self.own(HOMING, "projectile_speed_pct"));
        let homes = self.tree.learned(HOMING).then_some(speed);
        if self.tree.learned(ORBITING) {
            let n = 1 + self.tree.own(ORBITING, "projectile_count") as u32;
            let ring = (0..n).map(|i| self.circling(cloud, FULL_TURN * i as f32 / n as f32, homes));
            return ring.flat_map(|c| std::iter::repeat_n(c, copies)).collect();
        }
        let size = cloud.scale.map_or(1., |[x, _]| x);
        let [x, y] = self.cursor;
        let turn = (-y).atan2(x);
        let past = (ROAR_STEP * size).floor();
        let starts = [[0., 0.], [past * turn.cos(), -past * turn.sin()]];
        let made = starts[..copies].iter().map(|&offset| match homes {
            Some(speed) => self.homing(cloud, [x + offset[0], y + offset[1]], speed),
            None => Spawn {
                layout: vec![Placement { frame: 0, offset }],
                ..cloud.clone()
            },
        });
        made.collect()
    }

    /// A cloud round the player from `at`°, pulled toward the dummy by Homing Tempest's step.
    fn circling(&self, cloud: &Spawn, at: f32, homes: Option<f32>) -> Spawn {
        let frames = cloud.life.unwrap_or(0) + cloud.fade + 1;
        let route = homes.map_or_else(Vec::new, |speed| {
            let pull = |age: u32| {
                let turn = (at + ORBIT_SPEED * (age + 1) as f32).to_radians();
                let on = [ORBIT_RADIUS * turn.cos(), -ORBIT_RADIUS * turn.sin()];
                let to = pulled(on, self.dummy, speed);
                [to[0] - on[0], to[1] - on[1]]
            };
            (0..frames)
                .map(|age| {
                    if age < MOVES_FROM {
                        [0., 0.]
                    } else {
                        pull(age)
                    }
                })
                .collect()
        });
        Spawn {
            target: false,
            orbit: Some(Orbit {
                radius: ORBIT_RADIUS,
                speed: ORBIT_SPEED,
                at,
                ..Orbit::CIRCLE
            }),
            route,
            ..cloud.clone()
        }
    }

    /// A cloud made at `start` that Homing Tempest moves to the dummy, frame by frame.
    fn homing(&self, cloud: &Spawn, start: [f32; 2], speed: f32) -> Spawn {
        let frames = cloud.life.unwrap_or(0) + cloud.fade + 1;
        let route = (0..frames).scan(start, |at, age| {
            if age >= MOVES_FROM {
                *at = pulled(*at, self.dummy, speed);
            }
            Some(*at)
        });
        Spawn {
            target: false,
            orbit: Some(Orbit::CIRCLE),
            route: route.collect(),
            ..cloud.clone()
        }
    }

    /// The effects a cloud dealing `share` holds; Aftershock's cloud has no Apocalyptic Event.
    fn procs(&self, share: f32, event: bool) -> Vec<Proc> {
        let proc = |node: &str, chance: f32, spawn: Spawn| Proc {
            chance: (self.odds)(node, chance),
            spawn,
            pull: None,
            once: false,
        };
        let front = self
            .tree
            .proc(STORM_FRONT, LIGHTNING)
            .map(|(chance, bonus)| {
                proc(STORM_FRONT, chance, thunder(share * (1. + bonus * PERCENT)))
            });
        let doom = self.tree.proc(EVENT, LIGHTNING).filter(|_| event);
        let doom = doom.map(|(chance, _)| proc(EVENT, chance, thunder(share)));
        let burst = self.tree.proc(CLOUDBURST, "projectile_count");
        let burst = burst.map(|(chance, n)| proc(CLOUDBURST, chance, cloudburst(n as u32, share)));
        let flames = self
            .tree
            .proc(HEATCHARGED, TOTAL)
            .map(|(chance, damage)| proc(HEATCHARGED, chance, flames(share * damage * PERCENT)));
        [front, doom, burst, flames].into_iter().flatten().collect()
    }
}

/// `at` moved `speed` px toward `dummy`, when it is nearer than Homing Tempest's reach.
fn pulled(at: [f32; 2], dummy: [f32; 2], speed: f32) -> [f32; 2] {
    let [dx, dy] = [dummy[0] - at[0], dummy[1] - at[1]];
    let far = dx.hypot(dy);
    if far >= HOMING_REACH || far <= f32::EPSILON {
        return at;
    }
    [at[0] + dx / far * speed, at[1] + dy / far * speed]
}

/// Apocalyptic Thunder's strike as its own skill makes it, dealing `share`.
pub(super) fn thunder(share: f32) -> Spawn {
    let strike = skill_sim::skill(THUNDER_SKILL).and_then(|fx| fx.spawn.first());
    Spawn {
        target: false,
        faces: Some(0.),
        share: Some(share),
        ..strike.cloned().unwrap_or_default()
    }
}

/// Destructive Cloudburst's `n` bolts, 360/n° apart from 0°, at Charged Bolts' Create_0 pace.
fn cloudburst(n: u32, share: f32) -> Spawn {
    let bolt = |k: u32| Spawn {
        object: BOLT.into(),
        heading: Some(FULL_TURN * k as f32 / n.max(1) as f32),
        speed: BOLT_SPEED,
        scale: Some([1., 1.]),
        life: Some(BOLT_LIFE),
        fade: (1. / BOLT_SHRINK).ceil() as u32,
        shrink: BOLT_SHRINK,
        share: Some(share),
        ..Spawn::default()
    };
    Spawn {
        object: BURST.into(),
        ability: true,
        life: Some(0),
        on_end: (0..n).map(bolt).collect(),
        ..Spawn::default()
    }
}

/// Heatcharged Lightning's flames: 0.1 big, growing 0.05 a frame to 1, ticking for 3 s.
fn flames(share: f32) -> Spawn {
    Spawn {
        object: FLAMES.into(),
        scale: Some([FLAMES_FROM; 2]),
        grow: Some(Grow {
            step: FLAMES_GROWTH,
            max: Some(FLAMES_TOP),
            ..Grow::default()
        }),
        faces: Some(0.),
        life: Some(FLAMES_LIFE),
        fade: FADE,
        tick: FLAMES_TICK,
        share: Some(share),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "storm_cloud_parity_tests.rs"]
mod parity;
