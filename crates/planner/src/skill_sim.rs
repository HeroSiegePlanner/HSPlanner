//! Frame-by-frame skill simulation against a training dummy (data/skill-fx.json).
use crate::hitbox::{self, HitObject, SkillHitbox};
use crate::skill_chain::Chain;
use crate::skill_clock::HitClock;
use crate::skill_effects::{
    Buff, Dice, Drain, Effects, Frostbite, Orbit, Proc, Pull, Ramp, Scatter, Stacks, Swell,
};
use crate::skill_hops::{Hopping, Hops};
use crate::skill_mods::{self, Mods};
use crate::skill_motion::{Accel, Course, Rebound, Trail};
pub(crate) use crate::skill_overlap::overlaps;
use crate::skill_scale;
pub(crate) use crate::skill_scale::Grow;
use crate::skill_stage::Stage;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex};

/// The dummy's collision circle, as the dps cards count it.
pub(crate) const DUMMY_RADIUS: i32 = 12;
/// Cursor skills appear 6 px above the cursor, which sits 24 px above the dummy.
pub(crate) const TARGET_ABOVE: f32 = 30.;
/// Damage objects turn deadly and start falling 2 frames after creation (parent Alarm_11).
pub(crate) const ACTIVATION: u32 = 2;
/// A destroyTimer that runs out sets alarm[10] = 1; Alarm_10 starts the fade a frame later.
pub(crate) const FADE_DELAY: u32 = 2;
/// Life of an object whose end the game leaves to its animation.
const ANIMATION_LIFE: u32 = 30;
/// Safety stop for objects that end only on landing or contact.
const MAX_FRAMES: u32 = 3600;
/// Live objects of a use at most: what procs make past it is left out, to keep cascades drawable.
const MAX_LIVE: usize = 256;
/// The player's own mover in a use: its chains are drawn from where it is.
const PLAYER: &str = "Player_obj";

static FX: LazyLock<SkillFxFile> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../data/skill-fx.json"))
        .expect("embedded skill motion must be valid")
});

/// Uses replayed with other dice when chance plays a part in a use.
const CHANCY_USES: u64 = 8;

/// The last uses simulated per skill.
static TIMELINES: LazyLock<Mutex<HashMap<String, Simulated>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Deserialize)]
struct SkillFxFile {
    skills: HashMap<String, SkillFx>,
}

#[derive(Deserialize)]
pub(crate) struct SkillFx {
    /// Distance from the player at which the engine's dummyHits count holds.
    pub dummy: f32,
    /// Degrees between the projectiles of one volley, centred on the aim.
    #[serde(default)]
    pub fan: f32,
    /// Degrees a volley of more than one turns past its centre.
    #[serde(default)]
    pub skew: f32,
    /// The engine counts an average over random layouts; `spawn` replays one of them.
    #[cfg(test)]
    #[serde(default)]
    pub random: bool,
    pub spawn: Vec<Spawn>,
}

#[derive(Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Spawn {
    pub object: String,
    /// Frames after the use, or after its creator makes it, at which it is created.
    pub frame: u32,
    /// Rolled once per use, or each time its creator ends: made, with all it makes, if it comes up.
    pub chance: Option<f32>,
    /// Created at a random distance and direction from where it would be.
    pub scatter: Option<Scatter>,
    /// Created at the cursor instead of in front of the player.
    pub target: bool,
    /// Turned toward the dummy from where it is created.
    pub aim: bool,
    /// One instance per entry instead of one per projectile.
    pub layout: Vec<Placement>,
    /// Projectiles it adds to the use's volley, fanned out with them.
    pub extra: u32,
    /// Created at the enemy its parent touched.
    pub at_enemy: bool,
    /// Made by another: created at the player instead of where its creator is.
    pub at_player: bool,
    /// Distance in front of the player along the aim; made by another, out from its creator
    /// along its own direction.
    pub offset: f32,
    /// Placed by lengthdir_x for y as well: (x + offset·cos, y + offset·cos).
    pub cos_y: bool,
    /// Made by another: flies this many degrees from the line from the player through its creator.
    pub turn: Option<f32>,
    /// Made by another: keeps to the line from its creator, turned from the creator to the enemy
    /// it is made at, or as the creator is turned when it is made where the creator stands.
    pub along: bool,
    /// Heads this many degrees instead of along +x: made from its layout, or by another.
    pub heading: Option<f32>,
    /// Its mask and sprite turned this many degrees whatever way it flies (image_angle).
    pub faces: Option<f32>,
    /// px per frame along the aim.
    pub speed: f32,
    /// Starts slower and speeds up to `speed`.
    pub accel: Option<Accel>,
    pub fall: Option<Fall>,
    /// Height speed it loses each frame it lies over the dummy while falling.
    pub sink: f32,
    /// Bounces off the first enemy it touches.
    pub bounce: Option<Bounce>,
    /// Bounces where it lands instead of ending there.
    pub hops: Option<Box<Hops>>,
    /// Leaves this chain on the enemy whose touch ends it.
    pub chain: Option<Box<Chain>>,
    pub rebound: Option<Rebound>,
    pub trail: Option<Box<Trail>>,
    pub scale: Option<[f32; 2]>,
    /// Made by another: this share of its creator's scale as it is made.
    pub of_scale: Option<f32>,
    pub grow: Option<Grow>,
    pub life: Option<u32>,
    /// Frames it lives on after `life`, losing `shrink` scale per frame.
    pub fade: u32,
    pub shrink: f32,
    pub active_from: Option<u32>,
    /// deadlyFrames, counted down from activation: the last frame it can hit.
    pub deadly: Option<u32>,
    /// Frames between hit-map clears; 0 hits each target once.
    pub tick: f32,
    /// Age at which an alarm makes it forget whom it hit, once, before that frame's contact check
    /// (singleHitListClear).
    pub clears_at: Option<u32>,
    /// Starts with its creator's hit map, as an object the game re-arms keeps its own until a clear.
    pub keeps_hits: bool,
    /// Goes on as its creator's object, counting its hits on from the creator's, so a proc that
    /// goes off once doesn't go off again.
    pub continues: bool,
    /// Shares one hit map with the objects of its singleHitPackId: one hit lands between them.
    pub pack: Option<u32>,
    /// A Player_Ability_Parent_obj: it hits only through what it creates.
    pub ability: bool,
    pub ends_on_contact: bool,
    /// Carries the enemy it was made for and sets it down where it ends, so what it makes at its
    /// end stands on the dummy (Viking_Monster_Throw_obj Step_0 L0x58-L0x5b).
    pub carries: bool,
    pub on_end: Vec<Spawn>,
    /// Made the first frame it meets the dummy, as Redneck_Pipe_Bomb_obj's Step_1 rolls
    /// Splitting Explosive once (L0x6-L0x1e).
    pub on_touch: Vec<Spawn>,
    /// Height under which a falling object creates `on_low`, once.
    pub low: f32,
    pub on_low: Vec<Spawn>,
    /// Circles the player instead of flying: one instance per `count`, evenly spread.
    pub orbit: Option<Orbit>,
    /// Where its orbit's centre stands at each frame of its age, kept at the last past the end,
    /// as Carrion Worm's objects follow the worm.
    pub route: Vec<[f32; 2]>,
    /// Chance rolls on each of its hits that create another object.
    pub procs: Vec<Proc>,
    /// Its hits roll `procs` only this many times, as the game counts an effect down each time it
    /// goes off.
    pub proc_hits: Option<u32>,
    /// Frames after a hit that rolled its procs before its hits roll them again, as Ymir's
    /// Champion's axe holds collateralCooldown 0.5 s (ProjectileCollision01Viking L0x128-L0x136).
    pub proc_cooldown: u32,
    /// Chance rolls that raise its maximum scale while it lives.
    pub swell: Option<Swell>,
    pub ascend: Option<skill_scale::Ascend>,
    /// Share of the skill's hit each of its hits deals; 1 when unset.
    pub share: Option<f32>,
    /// Grows its hits, and the hits of all it creates, while it lives.
    pub ramp: Option<Ramp>,
    /// Made by another: deals its own share, ungrown by its creator's hits.
    pub fixed: bool,
    /// Rolled once per use; then each of its hits frostbites the enemy.
    pub frostbite: Option<Frostbite>,
    /// Extra share of its hits on a frostbitten enemy.
    pub vs_frostbitten: f32,
    /// Mana it takes from the player while it lives.
    pub drain: Option<Drain>,
    /// A buff the player gets when it is created.
    pub buff: Option<Buff>,
    /// Pulls the enemy each of its hits touches.
    pub pull: Option<Pull>,
    /// Made by a proc only on the hit that finds the player's stacks full.
    pub stacks: Option<Stacks>,
    pub knock: crate::skill_knock::Knock,
    /// Made by a proc: more objects the same roll makes with it.
    pub with: Vec<Spawn>,
    /// Made by a proc: its creator ends as it is made, as the game sets the creator's alarm[10].
    pub ends_creator: bool,
    /// Made by another: heads this many degrees off its creator's flight.
    pub veer: Option<f32>,
    /// Made by another: starts at its creator's speed, as the game copies deltaSpeed.
    pub of_speed: bool,
    /// Made by another: its x scale reaches from where it is made to the dummy, this many px a
    /// unit of scale.
    pub stretch: Option<f32>,
    /// The turnRate its homing starts from when its maker sets one, as Restless Spirits' cast
    /// sets 5 - 2/n (TalentsWhiteMage#237 L0x157).
    pub turn_rate: Option<f32>,
}

#[derive(Deserialize, Clone, Copy)]
pub(crate) struct Placement {
    pub frame: u32,
    /// px from where the spawn is created, y down.
    pub offset: [f32; 2],
}

#[derive(Deserialize, Default, Clone, Copy)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct Fall {
    pub height: f32,
    /// Added to the height of each further projectile.
    pub height_step: f32,
    pub z_speed: f32,
    pub gravity: f32,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Bounce {
    pub z_speed: f32,
    pub speed_mult: f32,
    pub gravity: f32,
}

pub(crate) fn skill(id: &str) -> Option<&'static SkillFx> {
    FX.skills.get(id)
}

pub(crate) struct Instance<'a> {
    pub(crate) spawn: &'a Spawn,
    pub(crate) object: &'static HitObject,
    pub(crate) pos: [f32; 2],
    /// Degrees, counter-clockwise with y down, as GameMaker turns sprites.
    pub(crate) angle: f32,
    pub(crate) scale: [f32; 2],
    pub(crate) speed: f32,
    /// Height above the ground, its speed and the gravity pulling it.
    pub(crate) fall: Option<[f32; 3]>,
    pub(crate) bounced: bool,
    pub(crate) touched: bool,
    pub(crate) hopping: Hopping,
    /// The scale it grows toward, raised by a swell.
    pub(crate) max: Option<f32>,
    /// Share of the skill's hit a swell added to its hits.
    pub(crate) bonus: f32,
    /// Growth its creator's hits had when it made it.
    pub(crate) carry: f32,
    /// Whether this use's frostbite roll came up.
    pub(crate) frostbites: bool,
    /// Whether it already fell under its `low` height.
    pub(crate) lowered: bool,
    pub(crate) course: Course,
    pub(crate) age: u32,
    pub(crate) end: u32,
    pub(crate) clock: HitClock,
    /// Its singleHitPackId until its first orbit clear sets it to -1 (Pirate_Anchor_obj Step_0).
    pub(crate) pack: Option<u32>,
    /// Its age from which its hits roll its procs again.
    pub(crate) cooled: u32,
}

pub(crate) struct Frame {
    pub(crate) hit: bool,
    /// Able to hit in this frame.
    pub(crate) active: bool,
    /// Fell under its `low` height in this frame.
    pub(crate) low: bool,
    /// The bounce it landed in this frame and the growth its hits had before it.
    pub(crate) bounce: Option<(usize, f32)>,
    /// Gone after this frame; true when it ended on touching the dummy.
    pub(crate) ended: Option<bool>,
    /// Met the dummy for the first time in this frame.
    pub(crate) touched: bool,
}

/// One object as the preview draws it in one frame.
#[derive(Clone, Copy)]
pub(crate) struct Shape {
    pub object: &'static HitObject,
    pub pos: [f32; 2],
    /// Degrees it is turned, counter-clockwise with y down.
    pub angle: f32,
    /// Height above the ground of a falling object.
    pub height: f32,
    pub scale: [f32; 2],
    pub active: bool,
    /// Frames since it was created.
    pub age: u32,
    /// Share of its fade-out already gone: 0 until `life` ends, 1 when it is gone.
    pub fade: f32,
    /// Where the player stands: the use's Player_obj mover, else the origin.
    pub anchor: [f32; 2],
}

/// One use replayed frame by frame: what is on screen and when the dummy is hit.
pub(crate) struct Timeline {
    pub dummy: [f32; 2],
    pub frames: Vec<Vec<Shape>>,
    pub hits: Vec<u32>,
    pub effects: Effects,
}

impl<'a> Instance<'a> {
    fn new(
        spawn: &'a Spawn,
        hitbox: &'static SkillHitbox,
        pos: [f32; 2],
        angle: f32,
        index: u32,
    ) -> Option<Self> {
        let object = hitbox.objects.iter().find(|o| o.name == spawn.object)?;
        let fall = spawn.fall.map(|f| {
            [
                f.height + f.height_step * index as f32,
                f.z_speed,
                f.gravity,
            ]
        });
        let end = match (spawn.life, fall) {
            (Some(_), _) => fade_from(spawn).unwrap_or(0) + spawn.fade,
            (None, Some(_)) => MAX_FRAMES,
            (None, None) => ANIMATION_LIFE.max(spawn.deadly.unwrap_or(0)),
        };
        Some(Self {
            spawn,
            object,
            pos,
            angle: spawn.orbit.map_or(angle, |orbit| orbit.facing(angle)),
            scale: spawn.scale.unwrap_or(object.scale.map(|s| s as f32)),
            speed: spawn.accel.map_or(spawn.speed, |accel| accel.from),
            fall,
            bounced: false,
            touched: false,
            hopping: Hopping::default(),
            max: spawn.grow.and_then(|grow| grow.max),
            bonus: 0.,
            carry: 1.,
            frostbites: false,
            lowered: false,
            course: Course::new(spawn, angle),
            age: 0,
            end,
            clock: HitClock::default(),
            pack: spawn.pack,
            cooled: 0,
        })
    }

    /// GameMaker's lengthdir around the player, recomputed every frame.
    fn circle(&mut self, orbit: Orbit) {
        let forgets = (self.course).orbit(orbit, self.age, &mut self.pos, &mut self.angle);
        let route = &self.spawn.route;
        if let Some(at) = route.get(self.age as usize).or(route.last()) {
            self.pos = [self.pos[0] + at[0], self.pos[1] + at[1]];
        }
        self.clock.hit_map &= !forgets;
        self.pack = self.pack.filter(|_| !forgets);
        self.scale = orbit.scaled(self.scale, self.age);
    }

    /// The growth of its hits in this step: what its creator handed down and its own ramp.
    pub(crate) fn grown(&self) -> f32 {
        let steps = self.age.saturating_sub(1);
        self.carry * self.spawn.ramp.map_or(1., |ramp| ramp.growth(steps))
    }

    fn advance(&mut self) {
        let (sin, cos) = self.angle.to_radians().sin_cos();
        self.pos = [
            self.pos[0] + cos * self.speed,
            self.pos[1] - sin * self.speed,
        ];
        if let Some(accel) = self.spawn.accel.filter(|a| a.ramps(self.course.hits())) {
            self.speed = accel.next(self.speed, self.spawn.speed);
        }
        let gravity_from = if self.spawn.ability { 1 } else { ACTIVATION };
        if self.age >= gravity_from
            && let Some(fall) = self.fall.as_mut()
        {
            fall[1] -= fall[2];
            fall[0] += fall[1];
        }
        let fading = fade_from(self.spawn).is_some_and(|from| self.age >= from);
        let aloft = self.fall.is_some_and(|[height, ..]| height > 0.);
        let waits = (self.spawn.grow).is_some_and(|grow| !grow.grows_at(self.age + 1));
        if fading || !waits {
            self.scale = skill_scale::next(self.spawn, self.scale, self.max, fading, aloft);
        }
    }

    fn step(&mut self, dummy: [f32; 2], dice: &mut Dice) -> Frame {
        if let Some(orbit) = self.spawn.orbit {
            self.circle(orbit);
        }
        if self.age > 0 {
            self.recoil(dummy);
            self.advance();
        }
        self.angle = self.course.home(self.pos, dummy, self.angle, &mut self.end);
        if let (Some(swell), Some(max)) = (self.spawn.swell, self.max.as_mut())
            && self.age > 0
            && !swell.on_hit
            && self.age.is_multiple_of(swell.every.max(1))
            && dice.roll(swell.chance)
        {
            *max += swell.step;
            self.bonus += swell.damage;
        }
        if self.spawn.ascend.is_some_and(|ascend| ascend.due(self.age)) {
            let rise = 1. + self.spawn.ascend.map_or(0., |ascend| ascend.scale);
            self.scale = self.scale.map(|s| s * rise);
            self.max = self.max.map(|max| max.max(self.scale[0]));
        }
        let spawn = self.spawn;
        let (landed, bounce) = self.land(dummy);
        self.sink(dummy);
        let low = !self.lowered
            && !spawn.on_low.is_empty()
            && self.fall.is_some_and(|[height, ..]| height < spawn.low);
        self.lowered |= low;
        let active = self.age >= spawn.active_from.unwrap_or(ACTIVATION)
            && spawn.deadly.is_none_or(|deadly| self.age <= deadly + 1);
        let feels = spawn.ends_on_contact || !spawn.on_touch.is_empty();
        let looks =
            (active && (!spawn.ability || feels)) || (spawn.bounce.is_some() && !self.bounced);
        let overlap = looks && overlaps(self.object, self.scale, self.pos, self.facing(), dummy);
        let touched = overlap && !self.touched;
        self.touched |= overlap;
        if overlap
            && !self.bounced
            && let (Some(bounce), Some(fall)) = (spawn.bounce, self.fall.as_mut())
        {
            self.bounced = true;
            self.speed *= bounce.speed_mult;
            fall[1] = bounce.z_speed;
            fall[2] = bounce.gravity;
        }
        self.clock.hit_map &= spawn.clears_at != Some(self.age);
        let tick = self.course.tick(spawn);
        let tick = spawn
            .ascend
            .map_or(tick, |ascend| ascend.tick(tick, self.age));
        let hit = active && !self.harmless() && self.clock.frame(overlap, tick);
        if hit
            && let Some(swell) = spawn.swell.filter(|swell| swell.on_hit)
            && dice.roll(swell.chance)
        {
            self.scale = self.scale.map(|s| s + swell.step);
        }
        let keeps = spawn.hops.as_deref().is_some_and(|hops| hops.remembers);
        self.clock.hit_map &= keeps || bounce.is_none();
        if self.course.react(spawn, self.pos, dummy, hit, dice) {
            self.angle = aim(self.pos, dummy);
            self.clock.hit_map = false;
        }
        self.age += 1;
        let ended = if spawn.ends_on_contact && active && overlap {
            Some(true)
        } else {
            (landed || self.age >= self.end).then_some(false)
        };
        Frame {
            hit,
            active: active && !spawn.ability,
            low,
            bounce,
            ended,
            touched,
        }
    }

    fn sink(&mut self, dummy: [f32; 2]) {
        let sinks = self.spawn.sink > 0. && self.age > 0;
        if sinks
            && overlaps(self.object, self.scale, self.pos, self.facing(), dummy)
            && let Some(fall) = self.fall.as_mut()
        {
            fall[1] -= self.spawn.sink;
        }
    }

    fn shape(&self, active: bool) -> Shape {
        let fade = match fade_from(self.spawn) {
            Some(from) if self.spawn.fade > 0 => {
                self.age.saturating_sub(from) as f32 / self.spawn.fade as f32
            }
            _ => 0.,
        };
        Shape {
            object: self.object,
            pos: self.pos,
            angle: self.facing(),
            height: self.fall.map_or(0., |[height, ..]| height.max(0.)),
            scale: self.scale,
            active,
            age: self.age,
            fade,
            anchor: [0.; 2],
        }
    }
}

/// The frame its fade starts: a destroyTimer with a fade runs `FADE_DELAY` frames past `life`;
/// an object that ends with its animation goes at once.
fn fade_from(spawn: &Spawn) -> Option<u32> {
    let delay = if spawn.fade > 0 { FADE_DELAY } else { 0 };
    spawn.life.map(|life| life + delay)
}

fn known(spawns: &[Spawn], hitbox: &SkillHitbox) -> bool {
    spawns.iter().all(|spawn| {
        hitbox.objects.iter().any(|o| o.name == spawn.object)
            && known(&spawn.on_end, hitbox)
            && known(&spawn.on_touch, hitbox)
            && known(&spawn.on_low, hitbox)
            && (spawn.hops.iter()).all(|h| h.lands.iter().all(|lands| known(lands, hitbox)))
            && spawn
                .trail
                .iter()
                .all(|t| known(std::slice::from_ref(&t.spawn), hitbox))
            && known(&spawn.with, hitbox)
            && spawn
                .procs
                .iter()
                .all(|proc| known(std::slice::from_ref(&proc.spawn), hitbox))
    })
}

/// GameMaker's point_direction from `from` to `to`.
fn aim(from: [f32; 2], to: [f32; 2]) -> f32 {
    (from[1] - to[1]).atan2(to[0] - from[0]).to_degrees()
}

/// An object another creates: at the enemy it hit or where the creator is, turned to the dummy
/// when it aims, from the creator's throw when it turns or else to its heading, with the use's
/// frostbite roll and the growth of the creator's hits.
pub(crate) fn child<'a>(
    spawn: &'a Spawn,
    hitbox: &'static SkillHitbox,
    creator: &Instance,
    dummy: [f32; 2],
    on_enemy: bool,
) -> Option<Instance<'a>> {
    let on = spawn.at_enemy && on_enemy;
    let at = if on {
        dummy
    } else if spawn.at_player {
        [0., 0.]
    } else {
        creator.pos
    };
    let angle = match (spawn.turn, spawn.veer) {
        (Some(turn), _) => aim([0., 0.], creator.pos) + turn,
        (None, Some(veer)) => creator.angle + veer,
        (None, None) if spawn.along && on => aim(creator.pos, dummy),
        (None, None) if spawn.along => creator.angle,
        (None, None) if spawn.aim => aim(at, dummy),
        (None, None) => spawn.heading.unwrap_or(0.),
    };
    let (sin, cos) = angle.to_radians().sin_cos();
    let at = [at[0] + cos * spawn.offset, at[1] - sin * spawn.offset];
    let mut instance = Instance::new(spawn, hitbox, at, angle, 0)?;
    instance.frostbites = creator.frostbites;
    instance.carry = if spawn.fixed { 1. } else { creator.grown() };
    instance.clock.hit_map = spawn.keeps_hits && creator.clock.hit_map;
    if let Some(share) = spawn.of_scale {
        instance.scale = creator.scale.map(|side| side * share);
    }
    if spawn.of_speed {
        instance.speed = creator.speed;
    }
    if let Some(unit) = spawn.stretch {
        instance.scale[0] = (dummy[0] - at[0]).hypot(dummy[1] - at[1]) / unit;
    }
    if spawn.continues {
        instance.course.go_on_from(creator.course.hits());
    }
    Some(instance)
}

/// Frames in which one use with `projectiles` projectiles hits the dummy.
#[cfg(test)]
pub(crate) fn simulate(skill_id: &str, projectiles: u32) -> Option<Vec<u32>> {
    run(skill_id, &Mods::default(), projectiles).map(|timeline| timeline.hits)
}

/// The modifiers uses were simulated with, and the uses.
type Simulated = (Mods, Arc<[Timeline]>);

/// Uses of a skill with motion data under the build's modifiers, kept until they change: one, or
/// several rolled with other dice when chance plays a part.
pub(crate) fn uses(skill_id: &str, mods: &Mods) -> Option<Arc<[Timeline]>> {
    let mut cache = TIMELINES
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((cached, uses)) = cache.get(skill_id)
        && cached == mods
    {
        return Some(uses.clone());
    }
    let spawns = skill_mods::apply(skill_id, &skill(skill_id)?.spawn, mods);
    let count = skill_mods::casts(
        skill_id,
        mods,
        if chancy(&spawns) { CHANCY_USES } else { 1 },
    );
    let uses: Arc<[Timeline]> = (0..count)
        .map(|n| play(skill_id, mods, 1, n))
        .collect::<Option<_>>()?;
    cache.insert(skill_id.to_string(), (mods.clone(), uses.clone()));
    Some(uses)
}

/// Whether chance plays a part in a use: procs, swells, scatters, frostbite or creation rolls.
fn chancy(spawns: &[Spawn]) -> bool {
    spawns.iter().any(|spawn| {
        !spawn.procs.is_empty()
            || spawn.swell.is_some()
            || spawn.frostbite.is_some()
            || spawn.chance.is_some()
            || spawn.scatter.is_some()
            || chancy(&spawn.on_end)
            || chancy(&spawn.on_touch)
            || chancy(&spawn.on_low)
    })
}

#[cfg(test)]
pub(crate) fn run(skill_id: &str, mods: &Mods, projectiles: u32) -> Option<Timeline> {
    play(skill_id, mods, projectiles, 0)
}

/// The `n`-th use, rolled with its own dice.
fn play(skill_id: &str, mods: &Mods, projectiles: u32, n: u64) -> Option<Timeline> {
    let fx = skill(skill_id)?;
    let hitbox = hitbox::skill(skill_id)?;
    let spawns = skill_mods::apply_cast(skill_id, &fx.spawn, mods, n);
    known(&spawns, hitbox).then(|| replay_use(fx, hitbox, &spawns, projectiles, n))
}

/// The `n`-th use of these spawns against the skill's dummy.
pub(crate) fn replay_use(
    fx: &SkillFx,
    hitbox: &'static SkillHitbox,
    spawns: &[Spawn],
    projectiles: u32,
    n: u64,
) -> Timeline {
    let mut dice = Dice::of_use(n);
    let pending = place(spawns, hitbox, fx, projectiles.max(1), &mut dice);
    replay(pending, hitbox, [fx.dummy, 0.], &mut dice)
}

/// Where a scattered spawn lands instead of `at`.
fn scattered(at: [f32; 2], spawn: &Spawn, dice: &mut Dice) -> [f32; 2] {
    spawn.scatter.map_or(at, |scatter| {
        let [x, y] = scatter.offset(dice);
        [at[0] + x, at[1] + y]
    })
}

/// Every instance of the spawns and the frame it is created on; the use rolls frostbite once.
fn place<'a>(
    spawns: &'a [Spawn],
    hitbox: &'static SkillHitbox,
    fx: &SkillFx,
    n: u32,
    dice: &mut Dice,
) -> Vec<(u32, Instance<'a>)> {
    let dummy = [fx.dummy, 0.];
    let mut pending = Vec::new();
    let frostbites = spawns
        .iter()
        .find_map(|spawn| spawn.frostbite)
        .is_some_and(|f| dice.roll(f.chance));
    for spawn in spawns {
        if spawn.chance.is_some_and(|chance| !dice.roll(chance)) {
            continue;
        }
        let created = |instance: Option<Instance<'a>>, frame: u32| {
            instance.map(|mut instance| {
                instance.frostbites = frostbites;
                (frame, instance)
            })
        };
        let base = if spawn.target {
            [fx.dummy, -TARGET_ABOVE]
        } else {
            [0., 0.]
        };
        for (i, place) in spawn.layout.iter().enumerate() {
            let at = [base[0] + place.offset[0], base[1] + place.offset[1]];
            let at = scattered(at, spawn, dice);
            pending.extend(created(
                Instance::new(spawn, hitbox, at, spawn.heading.unwrap_or(0.), i as u32),
                place.frame,
            ));
        }
        let count = spawn
            .orbit
            .map_or(n + spawn.extra, |orbit| orbit.count.max(1));
        for i in (0..count).filter(|_| spawn.layout.is_empty()) {
            let angle = if spawn.orbit.is_some() {
                360. * i as f32 / count as f32
            } else if spawn.aim {
                aim(base, dummy)
            } else {
                fx.fanned(i, count)
            };
            let at = scattered(spawn.start(base, angle), spawn, dice);
            pending.extend(created(
                Instance::new(spawn, hitbox, at, angle, i),
                spawn.frame,
            ));
        }
    }
    pending
}

/// The instances played frame by frame against the dummy.
fn replay(
    mut pending: Vec<(u32, Instance)>,
    hitbox: &'static SkillHitbox,
    dummy: [f32; 2],
    dice: &mut Dice,
) -> Timeline {
    let (mut live, mut frames) = (Vec::new(), Vec::new());
    let mut stage = Stage::new(hitbox, dummy, dice);
    for frame in 0..MAX_FRAMES {
        let (due, later): (Vec<_>, Vec<_>) = pending.into_iter().partition(|(at, _)| *at <= frame);
        pending = later;
        for (_, instance) in due {
            stage.effects.created(frame, instance.spawn);
            live.push(instance);
        }
        if live.is_empty() && pending.is_empty() {
            break;
        }
        let mut born = Vec::new();
        let mut shapes = Vec::with_capacity(live.len());
        live.retain_mut(|instance| {
            stage.lend(instance);
            let step = instance.step(dummy, stage.dice);
            stage.keep(instance);
            shapes.push(instance.shape(step.active));
            stage.effects.alive(frame, instance.spawn, instance.age);
            stage.leaves(frame, instance, &step, &mut born);
            step.ended.is_none() && instance.age < instance.end
        });
        let player = shapes.iter().find(|s| s.object.name == PLAYER);
        let anchor = player.map_or([0.; 2], |s| s.pos);
        shapes.iter_mut().for_each(|shape| shape.anchor = anchor);
        frames.push(shapes);
        let room = MAX_LIVE.saturating_sub(live.len() + pending.len());
        for instance in born.into_iter().take(room) {
            match instance.spawn.frame {
                0 => {
                    stage.effects.created(frame, instance.spawn);
                    live.push(instance);
                }
                delay => pending.push((frame + 1 + delay, instance)),
            }
        }
    }
    Timeline {
        dummy,
        frames,
        hits: stage.hits,
        effects: stage.effects.settled(),
    }
}

#[cfg(test)]
#[path = "skill_sim_tests.rs"]
mod tests;
