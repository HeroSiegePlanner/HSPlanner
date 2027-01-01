//! Amazon's Death from Above: talent case 167 (Sep 16 exe 0x14649aaf1, L0x184-L0x1ee) calls an
//! Amazon_Death_From_Above_obj down on the cursor. Its Alarm_0 rains a ring of falling
//! Amazon_Raining_Spear_Dummy_obj spears and an Amazon_Death_From_Above_Damage_obj as big as
//! itself, then rains again every 12 Steps while waves are left. Spear Delivery throws 1 + r
//! Delivery arrows instead, each calling a controller down where it lands; Ancient Device sets
//! towers that call one down on the nearest enemy every 61 Steps. Controllers the case does not
//! make keep Create's waves 1: two rains each. Dual Spearshower rolls once a cast, Detonation
//! Shower once a rain.
//! A ring's spears fall together from 360 px (the game drops spear j from 360 + 10j),
//! Storm of Spears' followNearest is left out (the disc already touches the dummy) and so are the
//! sentry stats that speed or widen the tower's shots.
use super::Tree;
use super::demonspawn::unless_one;
use super::flash_freeze::Fate;
use crate::skill_effects::Dice;
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "death_from_above";
const HEAVY: &str = "heavy_spears";
const SAFEHEAVEN: &str = "safeheaven";
const DUAL: &str = "dual_spearshower";
const DELIVERY: &str = "spear_delivery";
const DEVICE: &str = "ancient_device";
const DETONATION: &str = "detonation_shower";
const STORM: &str = "storm_of_spears";
/// Casts replayed, so the once-a-cast and once-a-rain rolls show.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
/// Create's alarm[0] 1 rains; Alarm_0 L0x46-L0x4a rains again 0.2 FPS later while waves are left.
pub(super) const CONTROLLER: &str = "Amazon_Death_From_Above_obj";
const FIRST_RAIN: u32 = 1;
const WAVE_EVERY: u32 = 12;
/// L0x1db: alarm[0] = 1 + 0.15 FPS i, Dual Spearshower's volley 9 Steps after the first.
const DUAL_DELAY: u32 = 9;
/// Create's waves 1, which the controllers the Device and the Delivery make keep.
const MADE_RAINS: u32 = 2;
/// Deadly from PDP Alarm_11 (age 2), tick_frequency 0.25 FPS; damageTimer 0.4 FPS, then
/// destroyTimer 0.51 FPS: 24 + 31 + 1 Steps, 4 hits.
pub(super) const RAIN: &str = "Amazon_Death_From_Above_Damage_obj";
const RAIN_LIFE: u32 = 56;
const RAIN_TICK: f32 = 15.;
/// Alarm_0 L0x20-L0x31: rings of spears 32 px apart within sprite_width / 2, yy 360 + 10j under
/// gravityPower fallSpeed (0.75, Heavy Spears' 20r % faster); landed, each turns into a
/// Visual_Effect_Simple_obj playing Amazon_Hit_Poison_spr, or Amazon_Explosion_spr when the rain
/// detonates (8 and 9 frames at 30 fps).
pub(super) const SPEARS: &str = "Amazon_Raining_Spear_Dummy_obj";
const SPEAR_HEIGHT: f32 = 360.;
const FALL_SPEED: f32 = 0.75;
pub(super) const SPLASH: &str = "Visual_Effect_Simple_obj:Amazon_Hit_Poison_spr";
const SPLASH_LIFE: u32 = 16;
pub(super) const BLAST: &str = "Visual_Effect_Simple_obj:Amazon_Explosion_spr";
const BLAST_LIFE: u32 = 18;
/// L0x1ce-L0x1d2: more than one object leaves the player 20° apart, each for the point the
/// cursor's distance away along its own direction.
const FAN: f32 = 20.;
/// Delivery Create: zSpeed 4, gravityPower 0.75, yy 22, singleHit; its Alarm_0 speeds it to land
/// on its point, the sim's fall landing it at age 15. Case L0x1e6-L0x1e7: image scale 0.66 s,
/// skillScale s; landed (Step_0 L0x22) it calls a controller 0.4 (image_xscale + skillScale) big.
pub(super) const ARROW: &str = "Amazon_Death_From_Above_Delivery_obj";
const ARROW_FALL: Fall = Fall {
    height: 22.,
    height_step: 0.,
    z_speed: 4.,
    gravity: 0.75,
};
const ARROW_LANDING: f32 = 15.;
const ARROW_SCALE: f32 = 0.66;
const LANDED_SCALE: f32 = 0.4;
/// Device Create: destroyTimer 5 s; Step_0 (0x149e27690) fires at the nearest enemy when its
/// attackTimer (15) runs out, then every 60 + 1 Steps: 5 shots, each a controller on the enemy.
pub(super) const TOWER: &str = "Amazon_Death_From_Above_Ancient_Device_obj";
const TOWER_LIFE: u32 = 300;
const FIRST_SHOT: u32 = 17;
const SHOT_EVERY: usize = 61;

pub(super) fn apply(_spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(tree, &mut Dice::of_cast(tree.cast))
}

/// The use, its rolls decided by `fate`.
pub(super) fn cast(tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    Shower::new(tree, dummy).spawns(fate)
}

/// What every object of a cast shares: where the dummy stands, the scale, the spears' fall and
/// the rolls.
struct Shower {
    dummy: f32,
    /// 1 + Safeheaven's and Storm of Spears' area (L0x19c, L0x1b3, L0x1bc).
    scale: f32,
    gravity: f32,
    /// The case controller's rains: 1 + Storm of Spears' waves.
    rains: u32,
    /// [581]: the chance a rain detonates and the damage it adds.
    detonation: Option<(f32, f32)>,
    arrows: u32,
    towers: bool,
    dual: Option<f32>,
}

impl Shower {
    fn new(tree: &Tree, dummy: f32) -> Self {
        let area = tree.own(SAFEHEAVEN, "area_of_effect") + tree.own(STORM, "area_of_effect");
        let detonation = tree.proc(DETONATION, "secondary_damage_increased");
        Self {
            dummy,
            scale: 1. + area * PERCENT,
            gravity: FALL_SPEED * (1. + tree.own(HEAVY, "projectile_speed_pct") * PERCENT),
            rains: 1 + tree.own(STORM, "wave_count").round().max(0.) as u32,
            detonation: detonation.map(|(chance, more)| (chance, more * PERCENT)),
            arrows: tree.own(DELIVERY, "projectile_count").round().max(0.) as u32,
            towers: tree.learned(DEVICE),
            dual: tree.proc(DUAL, "").map(|(chance, _)| chance),
        }
    }

    /// L0x1c7-L0x1ee: two volleys when Dual Spearshower comes up (one with the Device) of
    /// 1 + Spear Delivery's objects, each a controller, an arrow or a tower.
    fn spawns(&self, fate: &mut impl Fate) -> Vec<Spawn> {
        let [dual, _] = self.dual.map_or([0., 1.], |chance| fate.split(chance));
        let volleys = if self.towers { 1 } else { 2 };
        let mut spawns = Vec::new();
        for (i, weight) in [1., dual].into_iter().take(volleys).enumerate() {
            if weight > 0. {
                spawns.extend(self.volley(i as u32 * DUAL_DELAY, weight, fate));
            }
        }
        spawns
    }

    /// One volley alarmed `delay` Steps after the first, dealing `weight` of its hits.
    fn volley(&self, delay: u32, weight: f32, fate: &mut impl Fate) -> Vec<Spawn> {
        let count = 1 + self.arrows;
        let cursor = [self.dummy, -TARGET_ABOVE];
        let aim = TARGET_ABOVE.atan2(self.dummy).to_degrees();
        let reach = self.dummy.hypot(TARGET_ABOVE);
        let mut spawns = Vec::new();
        for j in 0..count {
            let heading = aim + FAN * (j as f32 - (count - 1) as f32 / 2.);
            let from = if count > 1 { [0.; 2] } else { cursor };
            if self.towers {
                spawns.extend(self.tower(from, weight, fate));
            } else if self.arrows > 0 {
                spawns.push(self.arrow(delay, heading, reach, weight, fate));
            } else {
                let rains = self.rain(self.scale, self.rains, weight, fate);
                spawns.push(placed(called(rains), delay, from));
            }
        }
        spawns
    }

    /// A Delivery arrow leaving the player along `heading` as its alarm goes off, landing `reach`
    /// px away into a controller.
    fn arrow(
        &self,
        delay: u32,
        heading: f32,
        reach: f32,
        weight: f32,
        fate: &mut impl Fate,
    ) -> Spawn {
        let scale = ARROW_SCALE * self.scale;
        let landed = LANDED_SCALE * (scale + self.scale);
        let arrow = Spawn {
            object: ARROW.into(),
            heading: Some(heading),
            speed: reach / ARROW_LANDING,
            fall: Some(ARROW_FALL),
            scale: Some([scale; 2]),
            share: unless_one(weight),
            on_end: vec![called(self.rain(landed, MADE_RAINS, weight, fate))],
            ..Spawn::default()
        };
        placed(arrow, FIRST_RAIN + delay, [0.; 2])
    }

    /// An Ancient Device at `at` and the controllers its shots call down on the dummy.
    fn tower(&self, at: [f32; 2], weight: f32, fate: &mut impl Fate) -> Vec<Spawn> {
        let device = Spawn {
            object: TOWER.into(),
            ability: true,
            life: Some(TOWER_LIFE),
            ..Spawn::default()
        };
        let mut spawns = vec![placed(device, 0, at)];
        for frame in (FIRST_SHOT..TOWER_LIFE).step_by(SHOT_EVERY) {
            let rains = self.rain(self.scale, MADE_RAINS, weight, fate);
            spawns.push(placed(called(rains), frame, [self.dummy, 0.]));
        }
        spawns
    }

    /// A rain `scale` big and the waits before the `left` − 1 after it, each dealing `weight` of
    /// its hits and rolling Detonation Shower on its own.
    fn rain(&self, scale: f32, left: u32, weight: f32, fate: &mut impl Fate) -> Vec<Spawn> {
        let [lucky, _] = self
            .detonation
            .map_or([0., 1.], |(chance, _)| fate.split(chance));
        let more = self.detonation.map_or(0., |(_, more)| more);
        let damage = Spawn {
            object: RAIN.into(),
            scale: Some([scale; 2]),
            life: Some(RAIN_LIFE),
            tick: RAIN_TICK,
            share: unless_one(weight * (1. + lucky * more)),
            ..Spawn::default()
        };
        let mut rain = vec![damage, self.spears(scale, lucky > 0.5)];
        if left > 1 {
            rain.push(Spawn {
                life: Some(WAVE_EVERY),
                ..called(self.rain(scale, left - 1, weight, fate))
            });
        }
        rain
    }

    /// The ring of spears falling round a rain `scale` big, splashing or blowing up as it lands.
    fn spears(&self, scale: f32, blown: bool) -> Spawn {
        let (object, life) = if blown {
            (BLAST, BLAST_LIFE)
        } else {
            (SPLASH, SPLASH_LIFE)
        };
        let landed = Spawn {
            object: object.into(),
            ability: true,
            scale: Some([scale; 2]),
            life: Some(life),
            ..Spawn::default()
        };
        Spawn {
            object: SPEARS.into(),
            ability: true,
            scale: Some([scale; 2]),
            fall: Some(Fall {
                height: SPEAR_HEIGHT,
                gravity: self.gravity,
                ..Fall::default()
            }),
            on_end: vec![landed],
            ..Spawn::default()
        }
    }
}

/// A controller that hits only through `rains`, the first of them made as its alarm goes off.
fn called(rains: Vec<Spawn>) -> Spawn {
    Spawn {
        object: CONTROLLER.into(),
        ability: true,
        life: Some(FIRST_RAIN),
        on_end: rains,
        ..Spawn::default()
    }
}

/// `spawn` made by the use on `frame` at `at`, from the player.
fn placed(spawn: Spawn, frame: u32, at: [f32; 2]) -> Spawn {
    Spawn {
        layout: vec![Placement { frame, offset: at }],
        ..spawn
    }
}

#[cfg(test)]
#[path = "death_from_above_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "death_from_above_tests.rs"]
mod tests;
