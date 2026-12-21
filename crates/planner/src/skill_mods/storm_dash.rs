//! Amazon's Storm Dash: talent case 177 (Sep 16 exe 0x1464b578f) leaps to the cursor with
//! Charge_Controller_obj holding the subtree. skillsLeap moves the player d / T px a call along
//! the line from its (x, y + 6) to the cursor (L0x112-L0x127) and, before each move, lets an
//! Amazon_Storm_Dash_obj chain lightning out at (x, y + 6) once the player is [162] px past the
//! last one (L0x143). Its case 177 lands it (L0x24a): Landing Surge's nova and Lightning Strikes'
//! strike at (x, y + 6). Lightning Trail's Amazon_Storm_Dash_Trail_obj, made at the cast, stretches
//! to the player while it leaps. Storm Orbs' orbs, made at the landing, zap the dummy. With Storm
//! Gates the cast blinks instead (skillsBlink) and leaves a storm where the player lands.
//! Every chain reaches the dummy (Hopping Surge's range is 260 px at least, the dummy
//! never past 90 px) and the trail keeps its last angle while it stretches.
use super::Tree;
use super::leap::Jump;
use crate::skill_centre::Drift;
use crate::skill_orbit::Orbit;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "storm_dash";
const ZAPPER: &str = "agile_zapper";
const SURGE: &str = "landing_surge";
const STRIKES: &str = "lightning_strikes";
const TRAIL: &str = "lightning_trail";
const ORBS: &str = "storm_orbs";
const PERCENT: f32 = 0.01;
/// Case 177: the leap from 16 px up with [144] -48 under the jump gravity pSt[42] 0.35.
pub(super) const LEAP: Jump = Jump {
    takeoff: 16.,
    rise: 64. - 48.,
    gravity: 0.35,
};
/// The chains, the landing and the trail's end are at the player's (x, y + 6).
const BELOW: f32 = 6.;
/// L0x143: [162] = floor(72 (1 - Agile Zapper's 6.25r %)) px between chains.
const SPACING: f32 = 72.;
/// Chain_Lightning_Parent_obj without projTravel: on the dummy it hits once from frame 2 and, with
/// no other enemy to jump to, is gone at its first jump, 13 frames in.
pub(super) const CHAIN: &str = "Amazon_Storm_Dash_obj";
const CHAIN_LIFE: u32 = 13;
/// What the chain draws: Amazon_Chainlightning_spr stretched from where it leaves to the dummy.
pub(super) const BOLT: &str = "Amazon_Storm_Dash_obj:Amazon_Chainlightning_spr";
const BOLT_WIDTH: f32 = 424.;
/// Landing_Surge Create_0 and Step_0: scale 0.1 lerped 0.075 a Step toward 1 + [601], singleHit,
/// destroyed once its dissolveAmount (1, 0.03 less a Step) runs out.
pub(super) const NOVA: &str = "Amazon_Storm_Dash_Landing_Surge_obj";
const NOVA_SCALE: f32 = 0.1;
const NOVA_LERP: f32 = 0.075;
const NOVA_LIFE: u32 = 34;
/// Lightning_Strikes Create_0: 2 (1 + [601]) big, destroyTimer 0.1 s, singleHit.
pub(super) const STRIKE: &str = "Amazon_Storm_Dash_Lightning_Strikes_obj";
const STRIKE_SCALE: f32 = 2.;
const STRIKE_LIFE: u32 = 6;
/// Trail Create_0 and Step_0: xscale 0, stretched to the player's (x, y + 6) over the 424 px sprite
/// while it leaps, then destroyTimer 2 s, which PDP Step_0 counts down that Step (L0x86) and turns
/// into alarm[10] a Step after it runs out (L0x83); tick_frequency 0.25 s.
pub(super) const TRAIL_OBJ: &str = "Amazon_Storm_Dash_Trail_obj";
const TRAIL_WIDTH: f32 = 424.;
const TRAIL_AFTER: u32 = 120;
const TRAIL_TICK: f32 = 15.;
/// L0x266-L0x273: [605] Amazon_Storm_Dash_Orbs_obj at the landing turn 7° a Step 64 px round the
/// player's (x, y + 6) (Orbs Create_0, Orbit_Parent_obj Step_0) until destroyTimer 1.25 s runs out;
/// their stormTimer lets a Chain_Lightning_Parent_obj out at the nearest enemy within 280 px 0.25 s
/// in and every 0.5 s after (Orbs Step_0). Their own 39 px box never reaches the dummy.
pub(super) const ORB: &str = "Amazon_Storm_Dash_Orbs_obj";
const ORB_RADIUS: f32 = 64.;
const ORB_TURN: f32 = 7.;
const ORB_TIMER: u32 = 75;
const ORB_FIRST_ZAP: u32 = 15;
const ORB_ZAP_EVERY: usize = 30;
const GATES: &str = "storm_gates";
/// Case 177 L0x418: with Storm Gates [129] = floor(0.7 × the cursor's distance) and skillsBlink
/// puts the player that far toward it instead of the leap (L0x25-L0x41). Player_obj Step_0 runs
/// it before TalentUseClass, so a frame after the cast.
const BLINK_SHARE: f32 = 0.7;
pub(super) const BLINK: u32 = 1;
/// skillsBlink case 177: Amazon_Storm_Dash_Storm_obj at the player's new (x, y), destroyTimer
/// game_get_speed × 3 × (1 + [606]); its own Alarm_11 skips PDP's, so Skill Duration leaves it be.
/// Create_0: tick_frequency 0.5 s, no singleHit. Alarm_10 only sets fade, which Step_0 takes 0.05
/// alpha off a Step: it keeps hitting 20 Steps more.
pub(super) const STORM: &str = "Amazon_Storm_Dash_Storm_obj";
const STORM_TIMER: f32 = 180.;
const STORM_TICK: f32 = 30.;
const STORM_FADE: u32 = 20;
/// skill_sim's 2 frames from a destroyTimer running out to the fade.
const FADE_DELAY: u32 = 2;
/// skillsBlink L0xb and case 177: Teleport_Effect_obj where the player stood and where it lands.
const TELEPORT: &str = "Teleport_Effect_obj";
const TELEPORT_LIFE: u32 = 28;
/// L0x28-L0x2c: Skill_Ground_Effect_obj at the landing's (x, y + 6), 0.5 big, fading from alpha 1.5.
const GROUND: &str = "Skill_Ground_Effect_obj";
const GROUND_SCALE: f32 = 0.5;
const GROUND_LIFE: u32 = 8;
const GROUND_FADE: u32 = 20;
const PLAYER: &str = "Player_obj";
const PILLAR: &str = "pillar_of_storm";
/// Case 177 L0x44c: Amazon_Storm_Dash_Pillar_obj where the player stands at the cast, shown from its
/// Alarm_2 a Step on. It never attacks: Shaman_Totem_Parent_obj Step_0 sets alarm[1], which neither
/// defines. Its Pillar_Link_obj to the last pillar has no length when every use starts from the same
/// place. Drawn until the rest of the use is gone, not for its destroyTimer of
/// 5 s × (1 + 25r %) (L0x44d).
pub(super) const PILLAR_OBJ: &str = "Amazon_Storm_Dash_Pillar_obj";

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    Dash::new(tree, fx.dummy).spawns()
}

/// The player's place after each call of `leap`, from the cast (call 0) to the landing on
/// `cursor`: d / T px a call toward it, snapped onto it once within that (PlayerMoveSkill).
pub(super) fn path(leap: Jump, cursor: [f32; 2]) -> Vec<[f32; 2]> {
    let (g, h) = (leap.gravity, leap.takeoff);
    let v = (2. * g * leap.rise).sqrt();
    let frames = (v + (v * v + 2. * g * h).sqrt()) / g;
    let aim = [f64::from(cursor[0]), f64::from(cursor[1] - BELOW)];
    let distance = aim[0].hypot(aim[1]);
    let step = [aim[0] / frames, aim[1] / frames];
    let mut at = [0f64; 2];
    let mut path = vec![[0.; 2]];
    for _ in 0..frames.ceil() as u32 {
        let left = (f64::from(cursor[0]) - at[0]).hypot(f64::from(cursor[1]) - at[1]);
        at = if left <= distance / frames {
            cursor.map(f64::from)
        } else {
            [at[0] + step[0], at[1] + step[1]]
        };
        path.push(at.map(|c| c as f32));
    }
    path
}

/// The calls that let a chain out and where the player is then, [162] = `spacing` px apart.
pub(super) fn chains(path: &[[f32; 2]], spacing: f32) -> Vec<(u32, [f32; 2])> {
    let mut last = path[0];
    let mut out = Vec::new();
    for (call, &at) in (1..).zip(&path[..path.len() - 1]) {
        if (at[0] - last[0]).hypot(at[1] - last[1]) >= spacing {
            out.push((call, at));
            last = at;
        }
    }
    out
}

struct Dash {
    dummy: [f32; 2],
    cursor: [f32; 2],
    spacing: f32,
    /// [601]: Lightning Strikes' 15r %, which also grows the nova.
    strikes: Option<f32>,
    surge: bool,
    trail: bool,
    /// [605]: Storm Orbs' 2r orbs.
    orbs: u32,
    /// [606]: Storm Gates' 25r % longer storm; with it the cast blinks instead of leaping.
    gates: Option<f32>,
    pillar: bool,
}

impl Dash {
    fn new(tree: &Tree, dummy: f32) -> Self {
        let zapper = tree.own(ZAPPER, "secondary_frequency") * PERCENT;
        Self {
            dummy: [dummy, 0.],
            cursor: [dummy, -TARGET_ABOVE],
            spacing: (SPACING * (1. - zapper)).floor(),
            strikes: tree
                .learned(STRIKES)
                .then(|| tree.own(STRIKES, "skill_range") * PERCENT),
            surge: tree.learned(SURGE),
            trail: tree.learned(TRAIL),
            orbs: tree.own(ORBS, "secondary_projectile_count").round() as u32,
            gates: tree
                .learned(GATES)
                .then(|| tree.own(GATES, "skill_duration") * PERCENT),
            pillar: tree.learned(PILLAR),
        }
    }

    /// The blink or the leap, and the pillar left where the player stood.
    fn spawns(&self) -> Vec<Spawn> {
        let mut spawns = match self.gates {
            Some(longer) => self.blink(longer),
            None => self.leap(),
        };
        if self.pillar {
            let last = spawns.iter().map(gone).max().unwrap_or(0);
            spawns.push(Spawn {
                ability: true,
                life: Some(last),
                ..placed(PILLAR_OBJ, 0, [0.; 2])
            });
        }
        spawns
    }

    /// The leap, its chains, the landing's objects and the trail.
    fn leap(&self) -> Vec<Spawn> {
        let path = path(LEAP, self.cursor);
        let landed = path.len() as u32 - 1;
        let mut spawns = vec![LEAP.mover(1, [0.; 2], self.cursor)];
        for (call, at) in chains(&path, self.spacing) {
            spawns.extend(self.chain(call, [at[0], at[1] + BELOW]));
        }
        let landing = [self.cursor[0], self.cursor[1] + BELOW];
        let grown = 1. + self.strikes.unwrap_or(0.);
        if self.surge {
            spawns.push(Spawn {
                scale: Some([NOVA_SCALE; 2]),
                grow: Some(Grow {
                    lerp: NOVA_LERP,
                    max: Some(grown),
                    ..Grow::default()
                }),
                life: Some(NOVA_LIFE),
                ..placed(NOVA, landed, landing)
            });
        }
        if self.strikes.is_some() {
            spawns.push(Spawn {
                scale: Some([STRIKE_SCALE * grown; 2]),
                life: Some(STRIKE_LIFE),
                ..placed(STRIKE, landed, landing)
            });
        }
        if self.trail {
            spawns.push(trail(path[path.len() - 2], landed));
        }
        if self.orbs > 0 {
            spawns.extend(self.orbs(landed, landing));
        }
        spawns
    }

    /// Storm Gates: the player blinks 70 % of the way to the cursor and leaves a storm there.
    /// The trail made at the cast is left out; without the leap's [142] its Step_0 never
    /// stretches it (Trail Step_0 L5-L9).
    fn blink(&self, longer: f32) -> Vec<Spawn> {
        let distance = self.cursor[0].hypot(self.cursor[1]);
        let at = self
            .cursor
            .map(|c| c * (distance * BLINK_SHARE).floor() / distance);
        let life = (STORM_TIMER * (1. + longer)) as u32;
        let storm = Spawn {
            life: Some(life),
            tick: STORM_TICK,
            fade: STORM_FADE,
            ..placed(STORM, BLINK, at)
        };
        let mut spawns = blink_marks(at, life + FADE_DELAY + STORM_FADE);
        spawns.push(storm);
        spawns
    }

    /// The orbs circling `centre` from `landed` and the chains their stormTimer lets out.
    fn orbs(&self, landed: u32, centre: [f32; 2]) -> Vec<Spawn> {
        let circling = Spawn {
            object: ORB.into(),
            frame: landed,
            orbit: Some(Orbit {
                radius: ORB_RADIUS,
                speed: ORB_TURN,
                count: self.orbs,
                drift: Some(Drift {
                    from: centre,
                    step: [0.; 2],
                }),
                wraps: true,
                ..Orbit::CIRCLE
            }),
            // Gone two Steps after its timer runs out: alarm[10], then Alarm_10.
            life: Some(ORB_TIMER + 2),
            ..Spawn::default()
        };
        // The orb turns in the Step it is made too, so after `age` it has turned age + 1 times.
        let zap = |i: u32, age: u32| {
            let turn = 360. * i as f32 / self.orbs as f32 + ORB_TURN * (age + 1) as f32;
            let (sin, cos) = turn.to_radians().sin_cos();
            let at = [centre[0] + cos * ORB_RADIUS, centre[1] - sin * ORB_RADIUS];
            self.chain(landed + age, at)
        };
        let ages = (ORB_FIRST_ZAP..=ORB_TIMER).step_by(ORB_ZAP_EVERY);
        let zaps = (0..self.orbs).flat_map(|i| ages.clone().flat_map(move |age| zap(i, age)));
        std::iter::once(circling).chain(zaps).collect()
    }

    /// A chain let out at `from` on `call`: its bolt and its hit on the dummy.
    fn chain(&self, call: u32, from: [f32; 2]) -> [Spawn; 2] {
        let (dx, dy) = (self.dummy[0] - from[0], self.dummy[1] - from[1]);
        let middle = [from[0] + dx / 2., from[1] + dy / 2.];
        let bolt = Spawn {
            ability: true,
            heading: Some((-dy).atan2(dx).to_degrees()),
            scale: Some([dx.hypot(dy) / BOLT_WIDTH, 1.]),
            life: Some(CHAIN_LIFE),
            ..placed(BOLT, call, middle)
        };
        let hit = Spawn {
            life: Some(CHAIN_LIFE),
            ..placed(CHAIN, call, self.dummy)
        };
        [bolt, hit]
    }
}

/// The trail made at the player as it takes off, stretched to `end` + 6 px by the call before
/// the landing one and gone 2 s after the landing.
fn trail(end: [f32; 2], landed: u32) -> Spawn {
    let end = [end[0], end[1] + BELOW];
    let stretched = end[0].hypot(end[1]) / TRAIL_WIDTH;
    let frames = landed - 1;
    Spawn {
        heading: Some((-end[1]).atan2(end[0]).to_degrees()),
        scale: Some([0., 1.]),
        grow: Some(Grow {
            step: stretched / frames as f32,
            max: Some(stretched),
            x_only: true,
            ..Grow::default()
        }),
        life: Some(landed + TRAIL_AFTER + 1),
        tick: TRAIL_TICK,
        ..placed(TRAIL_OBJ, 0, [0.; 2])
    }
}

/// skillsBlink's marks of a blink to `at` a frame after the cast: the player there for `stay`
/// frames, the teleports where it stood and where it lands and the ground effect under it.
pub(super) fn blink_marks(at: [f32; 2], stay: u32) -> Vec<Spawn> {
    let marked = |object: &str, life: u32, offset: [f32; 2]| Spawn {
        ability: true,
        life: Some(life),
        ..placed(object, BLINK, offset)
    };
    let ground = Spawn {
        scale: Some([GROUND_SCALE; 2]),
        fade: GROUND_FADE,
        ..marked(GROUND, GROUND_LIFE, [at[0], at[1] + BELOW])
    };
    vec![
        marked(PLAYER, stay, at),
        marked(TELEPORT, TELEPORT_LIFE, [0.; 2]),
        ground,
        marked(TELEPORT, TELEPORT_LIFE, at),
    ]
}

/// The frame `spawn` is gone on, its fade included.
pub(super) fn gone(spawn: &Spawn) -> u32 {
    let made = spawn.layout.first().map_or(spawn.frame, |p| p.frame);
    let delay = if spawn.fade > 0 { FADE_DELAY } else { 0 };
    made + spawn.life.unwrap_or(0) + delay + spawn.fade
}

pub(super) fn placed(object: &str, frame: u32, offset: [f32; 2]) -> Spawn {
    Spawn {
        object: object.into(),
        layout: vec![Placement { frame, offset }],
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "storm_dash_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "storm_dash_tests.rs"]
mod tests;
