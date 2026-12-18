//! Shaman's Earth Totem: TalentsShaman case 227 (Sep 16 exe 0x14654e1f0) sizes the totem 1, three
//! quarters with Fragmented Volley, then by Runic Earth's 17.5r % (L0x3d9, L0x405, L0x414). Its
//! Alarm_1 (0x149e004b0) throws 1 + Wind Totem's r series 0.1 s apart, each of 1 + Fragmented
//! Volley's 2r objects 15° apart round the way to the enemy at the totem's scale times their own:
//! a Shaman_Totem_Earth_Projectile_obj at 0.5, with The Rolling Stones a
//! Shaman_Totem_Earth_Rolling_Stone_obj at 0.4, with Wind Totem a Shaman_Tornado_obj at 0.3 that
//! stays where it was thrown, as ignoreHost keeps it off the player (L0x5-L0x31).
//! A rock lands as far out as the enemy and leaves an Explosion_Item_obj at its scale + 1. Dense
//! Earth's roll in its Alarm_1 bounces it the rank's times, 10 px up at 4 px a frame and 0.85 of
//! its speed, each landing blasting again, and every landing rolls Fragmenting Totemstones for
//! five Player_Projectile_Shred_obj that arc out and blast at 0.65 of their scale (Step_0
//! L0x17-L0x54, the shard's Create_0 and Destroy_0). Entangling Roots drops a
//! Shaman_Totem_Earth_Entangling_obj each time the rock is floor(42 × (1 + its 30r %)) px past the
//! last (L0x4-L0x13). A rolling stone falls from 10 px at 2 px a frame up under 0.175 and rolls on
//! at 1 px a frame for 1.5 s, hitting once (Create_0, Alarm_1 L0x4c).
use crate::skill_effects::Dice;
use crate::skill_hops::Hops;
use crate::skill_mods::{Tree, pyro};
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Placement, Spawn};

const ROCK: &str = "Shaman_Totem_Earth_Projectile_obj";
const STONE: &str = "Shaman_Totem_Earth_Rolling_Stone_obj";
const TORNADO: &str = "Shaman_Tornado_obj";
const SHARD: &str = "Player_Projectile_Shred_obj";
const ROOT: &str = "Shaman_Totem_Earth_Entangling_obj";
/// The skill whose tornado Wind Totem throws: it flies as it does there.
const TORNADO_SKILL: &str = "tornado";
const FRAGMENTED: &str = "fragmented_volley";
const RUNIC: &str = "runic_earth";
const WIND: &str = "wind_totem";
const ROLLING: &str = "the_rolling_stones";
const DENSE: &str = "dense_earth";
const FRAGMENTING: &str = "fragmenting_totemstones";
const ENTANGLING: &str = "entangling_roots";
const PERCENT: f32 = 0.01;
const ROCK_SCALE: f32 = 0.5;
const STONE_SCALE: f32 = 0.4;
const TORNADO_SCALE: f32 = 0.3;
const VOLLEY_TOTEM: f32 = 0.75;
const FAN: f32 = 15.;
const SERIES_APART: u32 = 6;
const BOUNCE_HEIGHT: f32 = 10.;
const BOUNCE_LIFT: f32 = 4.;
const BOUNCE_KEEPS: f32 = 0.85;
const SHARDS: u32 = 5;
const SHARD_TURN: f32 = 72.;
/// The shard's Create_0 picks its deltaSpeed and zSpeed with choose().
const SHARD_SPEEDS: [f32; 3] = [1., 1.5, 2.];
const SHARD_LIFTS: [f32; 4] = [2., 3., 4., 5.];
const SHARD_HEIGHT: f32 = 32.;
const SHARD_GRAVITY: f32 = 0.35;
const SHARD_BLAST: f32 = 0.65;
const ROOT_GAP: f32 = 42.;
/// The roots' Create_0, Step_0 and Alarm_10: from 0.25 they grow 0.05 of their maxScale a frame,
/// tick every 0.5 s and last 2 s before shrinking away as fast.
const ROOT_START: f32 = 0.25;
const ROOT_GROWTH: f32 = 0.05;
const ROOT_LIFE: u32 = 120;
const ROOT_FADE: u32 = 20;
const ROOT_TICK: f32 = 30.;
const STONE_SPEED: f32 = 1.;
const STONE_FALL: Fall = Fall {
    height: 10.,
    height_step: 0.,
    z_speed: 2.,
    gravity: 0.175,
};
const STONE_LIFE: u32 = 90;
/// Frames past which a rock that never lands stops being followed.
const FLIGHT_LIMIT: usize = 600;

/// The rolls a throw makes: Dense Earth's in a rock's Alarm_1, Fragmenting Totemstones' at each
/// landing, and the shard's choose() of its speed and lift.
trait Luck {
    fn bounces(&mut self, chance: f32) -> bool;
    fn breaks(&mut self, chance: f32) -> bool;
    fn throw(&mut self) -> (f32, f32);
}

impl Luck for Dice {
    fn bounces(&mut self, chance: f32) -> bool {
        self.roll(chance)
    }

    fn breaks(&mut self, chance: f32) -> bool {
        self.roll(chance)
    }

    fn throw(&mut self) -> (f32, f32) {
        let speed = pyro::irandom(self, SHARD_SPEEDS.len() as u32 - 1) as usize;
        let lift = pyro::irandom(self, SHARD_LIFTS.len() as u32 - 1) as usize;
        (SHARD_SPEEDS[speed], SHARD_LIFTS[lift])
    }
}

#[derive(Clone, Copy)]
enum Thrown {
    Rock,
    Stone,
    Tornado,
}

/// What the totem's Alarm_1 throws, as its nodes set it.
struct Volley {
    series: u32,
    count: u32,
    thrown: Thrown,
    /// The totem's image_xscale.
    scale: f32,
    /// Dense Earth's chance and bounces.
    bounce: Option<(f32, u32)>,
    breaks: f32,
    /// Entangling Roots' share added to the gap between its roots and to their size.
    roots: Option<f32>,
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    thrown(spawns, &Volley::of(tree), &mut Dice::of_cast(tree.cast))
}

fn thrown(spawns: &[Spawn], volley: &Volley, luck: &mut impl Luck) -> Vec<Spawn> {
    let mut made = Vec::new();
    for spawn in spawns {
        match spawn.object.as_str() {
            ROCK => made.extend(volley.throws(spawn, luck)),
            _ => made.push(spawn.clone()),
        }
    }
    made
}

impl Volley {
    fn of(tree: &Tree) -> Self {
        let count = |node, key| tree.own(node, key).round().max(0.) as u32;
        let wind = count(WIND, "projectile_count");
        let thrown = match (wind > 0, tree.learned(ROLLING)) {
            (true, _) => Thrown::Tornado,
            (false, true) => Thrown::Stone,
            (false, false) => Thrown::Rock,
        };
        let totem = if tree.learned(FRAGMENTED) {
            VOLLEY_TOTEM
        } else {
            1.
        };
        let bounce = tree.proc(DENSE, "projectile_bounces");
        Self {
            series: 1 + wind,
            count: 1 + count(FRAGMENTED, "projectile_count"),
            thrown,
            scale: totem * (1. + tree.own(RUNIC, "projectile_size") * PERCENT),
            bounce: bounce.map(|(chance, bounces)| (chance, bounces.round().max(0.) as u32)),
            breaks: tree.proc(FRAGMENTING, "").map_or(0., |(chance, _)| chance),
            roots: (tree.learned(ENTANGLING))
                .then(|| tree.own(ENTANGLING, "area_of_effect") * PERCENT),
        }
    }

    /// Every series the totem throws in place of the fx's one rock.
    fn throws(&self, rock: &Spawn, luck: &mut impl Luck) -> Vec<Spawn> {
        let mut made = Vec::new();
        for placed in self.placed(rock) {
            made.extend(self.throw(placed, luck));
        }
        made
    }

    /// The rock at each of the volley's places: the i-th series 0.1 s after the first, the j-th of
    /// a series 15° round from the one before.
    fn placed<'a>(&'a self, rock: &'a Spawn) -> impl Iterator<Item = Spawn> + 'a {
        let aim = rock.heading.unwrap_or(0.);
        let centre = (self.count - 1) as f32 / 2.;
        let series = move |i: u32| {
            let later = move |place: &Placement| Placement {
                frame: place.frame + SERIES_APART * i,
                ..*place
            };
            (0..self.count).map(move |j| Spawn {
                layout: rock.layout.iter().map(later).collect(),
                heading: Some(aim + FAN * (j as f32 - centre)),
                ..rock.clone()
            })
        };
        (0..self.series).flat_map(series)
    }

    fn throw(&self, placed: Spawn, luck: &mut impl Luck) -> Vec<Spawn> {
        match self.thrown {
            Thrown::Tornado => tornado(&placed, self.scale * TORNADO_SCALE)
                .into_iter()
                .collect(),
            Thrown::Stone => vec![stone(&placed, self.scale * STONE_SCALE)],
            Thrown::Rock => self.rock(placed, luck),
        }
    }

    /// A rock with its bounces and what each landing leaves, and the roots it drops on the way.
    fn rock(&self, placed: Spawn, luck: &mut impl Luck) -> Vec<Spawn> {
        let scale = self.scale * ROCK_SCALE;
        let bounce = self
            .bounce
            .filter(|&(chance, bounces)| chance > 0. && bounces > 0);
        let bounces = match bounce {
            Some((chance, bounces)) if luck.bounces(chance) => bounces,
            _ => 0,
        };
        let lands: Vec<_> = (0..bounces)
            .map(|_| self.landing(&placed, scale, luck))
            .collect();
        let on_end = self.landing(&placed, scale, luck);
        let roots = (self.roots).map_or_else(Vec::new, |aoe| roots(&placed, bounces, aoe));
        let hops = (bounces > 0).then(|| Hops {
            count: bounces,
            height: BOUNCE_HEIGHT,
            lift: BOUNCE_LIFT,
            keeps: Some(BOUNCE_KEEPS),
            lands,
            ..Hops::default()
        });
        let rock = Spawn {
            scale: Some([scale; 2]),
            hops: hops.map(Box::new),
            on_end,
            ..placed
        };
        let mut made = vec![rock];
        made.extend(roots);
        made
    }

    /// What a landing of a rock of `scale` leaves: its blast and the shards it may break into.
    fn landing(&self, rock: &Spawn, scale: f32, luck: &mut impl Luck) -> Vec<Spawn> {
        let mut made = blasts(rock, scale + 1.);
        if self.breaks > 0. && luck.breaks(self.breaks) {
            for k in 0..SHARDS {
                let blast = blasts(rock, scale * SHARD_BLAST);
                made.push(shard(k, scale, luck.throw(), blast));
            }
        }
        made
    }
}

/// The rock's blasts at `scale`.
fn blasts(rock: &Spawn, scale: f32) -> Vec<Spawn> {
    let blast = |blast: &Spawn| Spawn {
        scale: Some([scale; 2]),
        ..blast.clone()
    };
    rock.on_end.iter().map(blast).collect()
}

/// The k-th shard of a landing, thrown at `speed` and `lift`, blasting where it lands.
fn shard(k: u32, scale: f32, (speed, lift): (f32, f32), on_end: Vec<Spawn>) -> Spawn {
    Spawn {
        object: SHARD.into(),
        ability: true,
        heading: Some(SHARD_TURN * k as f32),
        faces: Some(0.),
        speed,
        fall: Some(Fall {
            height: SHARD_HEIGHT,
            height_step: 0.,
            z_speed: lift,
            gravity: SHARD_GRAVITY,
        }),
        scale: Some([scale; 2]),
        on_end,
        ..Spawn::default()
    }
}

/// Wind Totem's tornado, flying as the Tornado skill's from where the rock would start.
fn tornado(placed: &Spawn, scale: f32) -> Option<Spawn> {
    let fx = skill_sim::skill(TORNADO_SKILL)?;
    let tornado = fx.spawn.iter().find(|spawn| spawn.object == TORNADO)?;
    Some(Spawn {
        target: true,
        layout: placed.layout.clone(),
        heading: placed.heading,
        scale: Some([scale; 2]),
        ..tornado.clone()
    })
}

fn stone(placed: &Spawn, scale: f32) -> Spawn {
    Spawn {
        object: STONE.into(),
        target: true,
        layout: placed.layout.clone(),
        heading: placed.heading,
        faces: Some(0.),
        speed: STONE_SPEED,
        fall: Some(STONE_FALL),
        hops: Some(Box::new(Hops {
            rolls: true,
            ..Hops::default()
        })),
        life: Some(STONE_LIFE),
        scale: Some([scale; 2]),
        ..Spawn::default()
    }
}

/// The roots a rock drops on its way, each where it is once it is past the gap from the last.
fn roots(rock: &Spawn, bounces: u32, aoe: f32) -> Vec<Spawn> {
    let Some(place) = rock.layout.first() else {
        return Vec::new();
    };
    let gap = (ROOT_GAP * (1. + aoe)).floor();
    let (sin, cos) = rock.heading.unwrap_or(0.).to_radians().sin_cos();
    let mut last = 0.;
    let mut made = Vec::new();
    for (age, gone) in (0..).zip(flown(rock, bounces)) {
        if gone - last <= gap {
            continue;
        }
        last = gone;
        let offset = [place.offset[0] + cos * gone, place.offset[1] - sin * gone];
        made.push(root(
            Placement {
                frame: place.frame + age + 1,
                offset,
            },
            aoe,
        ));
    }
    made
}

/// How far a rock has flown at each of its Steps, landing and bouncing as the sim moves it.
fn flown(rock: &Spawn, bounces: u32) -> Vec<f32> {
    let Some(fall) = rock.fall else {
        return Vec::new();
    };
    let (mut gone, mut speed, mut left) = (0., rock.speed, bounces);
    let (mut height, mut lift) = (fall.height, fall.z_speed);
    let mut path = vec![gone];
    while path.len() < FLIGHT_LIMIT {
        gone += speed;
        lift -= fall.gravity;
        height += lift;
        path.push(gone);
        if height > 0. {
            continue;
        }
        if left == 0 {
            break;
        }
        left -= 1;
        (height, lift, speed) = (BOUNCE_HEIGHT, BOUNCE_LIFT, speed * BOUNCE_KEEPS);
    }
    path
}

fn root(place: Placement, aoe: f32) -> Spawn {
    let max = 1. + aoe;
    Spawn {
        object: ROOT.into(),
        target: true,
        layout: vec![place],
        faces: Some(0.),
        scale: Some([ROOT_START; 2]),
        grow: Some(Grow {
            step: ROOT_GROWTH,
            per_max: true,
            max: Some(max),
            ..Grow::default()
        }),
        tick: ROOT_TICK,
        life: Some(ROOT_LIFE),
        fade: ROOT_FADE,
        shrink: ROOT_GROWTH * max,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "earth_totem_parity_tests.rs"]
mod parity;
