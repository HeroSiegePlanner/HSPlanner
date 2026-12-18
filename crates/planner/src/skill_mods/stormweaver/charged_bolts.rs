//! Stormweaver's Charged Bolts: TalentsStormWeaver case 380 (Sep 16 exe 0x14680d200) makes 3 +
//! Bigger Outlet's + Electric Field's bolts, and Additive Voltage's on its 5r % roll (L0x36-L0x51),
//! each 19 px out along its own direction, 3.5 px a frame × (1 + Flash Bolt's and Railgun's %) and
//! 0.725 big × (1 + Static Buildup's and World Ender's %) (L0x18, L0x1b, L0x62, L0x64). The fan
//! keeps the base three's 19° (L0x19 takes max(22 − n, 5) before the nodes add bolts); Electric
//! Field rings them 360/n apart (L0x76), Railgun streams them 0, 12, 24, −24, −12° off the aim,
//! the i-th woken at the player by alarm[0] = 1 + 4.5i (L0x74, L0x8c-L0x96). A cast's bolts share
//! one singleHitPackId (L0x8f), Railgun's none. World Ender folds them into one bolt twice as big
//! (L0x55-L0x59) whose Destroy_0 (0x14a0b9d00) rings that many bolts 0.85 big 12 px out, sharing
//! a pack of their own. Electric Field's bolts turn to the player after 1 s (Create_0 L0x1b,
//! Step_0 L0x6-L0xe) and forget their hits under the pack id the player hands out next
//! (StepDamageParentSingleHitClear L0x13e-L0x146), the next cast's in continuous casting, so a
//! return keeps its pack here. ProjectileCollision22StormWeaver rolls Halting Storm's [720]
//! (L0xe-L0x1c) for a Universal_Damage_Return_obj and Loaded Thunder's [723] (L0x1b4-L0x1c4) for
//! a Stormweaver_Symphony_Storm_obj, both where the bolt is; the storm's Alarm_1 (0x14a0fc1f0)
//! makes a Thunder_Shockwave_New_obj with its damage, and its animation's end ends it.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::shaman::storm_shockwave;
use crate::skill_mods::{Mods, Tree};
use crate::skill_motion::Trail;
use crate::skill_sim::{Placement, Spawn};

const OUTLET: &str = "bigger_outlet";
const HALTING: &str = "halting_storm";
const FLASH: &str = "flash_bolt";
const BUILDUP: &str = "static_buildup";
const VOLTAGE: &str = "additive_voltage";
const FIELD: &str = "electric_field";
const ENDER: &str = "world_ender";
const LOADED: &str = "loaded_thunder";
const RAILGUN: &str = "railgun";
const COUNT: &str = "projectile_count";
const SPEED: &str = "projectile_speed_pct";
const SIZE: &str = "projectile_size";
pub(super) const RETURN: &str = "Universal_Damage_Return_obj";
pub(super) const STORM: &str = "Stormweaver_Symphony_Storm_obj";
/// Casts replayed, so Additive Voltage's roll shows its odds.
const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
const BOLTS: u32 = 3;
const SPREAD: f32 = 19.;
const FULL_TURN: f32 = 360.;
const ENDER_GROWTH: f32 = 2.;
const RAIL_STEP: f32 = 12.;
const RAIL_SPAN: f32 = 24.;
/// 0.075 s a bolt, GameMaker keeping the alarm's whole frames.
const RAIL_DELAY: f32 = 4.5;
const FIELD_TURN: u32 = 60;
const BACK: f32 = 180.;
const SHARD_SCALE: f32 = 0.85;
const SHARD_OUT: f32 = 12.;
/// Create_0's destroyTimer, 1.25 s: the cast sets 2 s, World Ender's shards keep it.
const SHARD_LIFE: u32 = 75;
const RETURN_LIFE: u32 = 6;
/// Stormweaver_Storm_spr's 8 frames at 30 fps, then Other_7.
const STORM_LIFE: u32 = 16;
/// alarm[1] = 1: the storm's Alarm_1 makes the shockwave a Step in.
const SHOCKWAVE_AFTER: u32 = 1;
const ONCE: u32 = u32::MAX;
const CAST_PACK: u32 = 1;
const SHARD_PACK: u32 = 2;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let lucky = tree
        .proc(VOLTAGE, COUNT)
        .is_some_and(|(chance, _)| dice.roll(chance));
    cast(spawns, tree, lucky)
}

pub(crate) fn casts(mods: &Mods) -> u64 {
    if mods.rank(VOLTAGE) > 0 { CASTS } else { 1 }
}

/// A cast whose Additive Voltage roll comes up as given.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, lucky: bool) -> Vec<Spawn> {
    spawns
        .iter()
        .flat_map(|bolt| Cast::new(bolt, tree, lucky).bolts())
        .collect()
}

struct Cast<'a> {
    tree: &'a Tree<'a>,
    bolt: Spawn,
    count: u32,
    /// World Ender's worldEnder: the bolts its one bolt stands for.
    ender: Option<u32>,
    field: bool,
    rail: bool,
}

impl<'a> Cast<'a> {
    fn new(base: &Spawn, tree: &'a Tree<'a>, lucky: bool) -> Self {
        let own = |node, key| tree.own(node, key) * PERCENT;
        let voltage = tree.proc(VOLTAGE, COUNT).filter(|_| lucky);
        let added =
            tree.own(OUTLET, COUNT) + voltage.map_or(0., |(_, n)| n) + tree.own(FIELD, COUNT);
        let n = BOLTS + added as u32;
        let ender = tree.learned(ENDER).then_some(n);
        let grown = if ender.is_some() { ENDER_GROWTH } else { 1. };
        let size = grown * (1. + own(BUILDUP, SIZE) + own(ENDER, SIZE));
        let scale = base.scale.map(|s| s.map(|s| s * size));
        let bolt = Spawn {
            speed: base.speed * (1. + own(FLASH, SPEED) + own(RAILGUN, SPEED)),
            fade: scale.map_or(base.fade, |[x, _]| (x / base.shrink).ceil() as u32),
            scale,
            extra: 0,
            procs: procs(tree, 1.),
            ..base.clone()
        };
        Cast {
            tree,
            bolt,
            count: if ender.is_some() { 1 } else { n },
            ender,
            field: tree.learned(FIELD),
            rail: tree.learned(RAILGUN),
        }
    }

    fn bolts(&self) -> Vec<Spawn> {
        (0..self.count).map(|i| self.made(i)).collect()
    }

    /// The i-th bolt: in the fan, the ring or Railgun's stream, made when it wakes.
    fn made(&self, i: u32) -> Spawn {
        let (angle, frame, at) = if self.rail {
            let woken = (1. + RAIL_DELAY * i as f32) as u32;
            (rail_turn(i), woken - 1, [0., 0.])
        } else {
            let angle = if self.field {
                FULL_TURN * i as f32 / self.count as f32
            } else {
                SPREAD * (i as f32 - (self.count - 1) as f32 / 2.)
            };
            (angle, 0, self.bolt.start([0., 0.], angle))
        };
        let bolt = Spawn {
            layout: vec![Placement { frame, offset: at }],
            heading: Some(angle),
            pack: (!self.rail).then_some(CAST_PACK),
            on_end: self.shards(),
            ..self.bolt.clone()
        };
        self.fielded(bolt, FIELD_TURN.saturating_sub(frame))
    }

    /// World Ender's Destroy_0: its worldEnder bolts ringed 12 px out from where it ends.
    fn shards(&self) -> Vec<Spawn> {
        let Some(n) = self.ender else {
            return Vec::new();
        };
        let share = 1. / n as f32;
        let shard = |k: u32| Spawn {
            layout: Vec::new(),
            heading: None,
            turn: Some(FULL_TURN * k as f32 / n as f32),
            offset: SHARD_OUT,
            scale: Some([SHARD_SCALE; 2]),
            life: Some(SHARD_LIFE),
            fade: (SHARD_SCALE / self.bolt.shrink).ceil() as u32,
            pack: Some(SHARD_PACK),
            share: Some(share),
            procs: procs(self.tree, share),
            on_end: Vec::new(),
            ..self.bolt.clone()
        };
        (0..n).map(|k| self.fielded(shard(k), FIELD_TURN)).collect()
    }

    /// `bolt` with Electric Field: `out` frames out, then back to the player under its pack.
    fn fielded(&self, bolt: Spawn, out: u32) -> Spawn {
        if !self.field {
            return bolt;
        }
        let back = Spawn {
            layout: Vec::new(),
            heading: None,
            turn: Some(BACK),
            offset: 0.,
            of_scale: Some(1.),
            life: Some(bolt.life.unwrap_or(0).saturating_sub(out)),
            active_from: Some(0),
            ..bolt.clone()
        };
        Spawn {
            life: Some(out),
            fade: 0,
            on_end: vec![back],
            ..bolt
        }
    }
}

/// Railgun's turn off the aim for the i-th bolt: 0, 12, 24, then from −24 up again.
fn rail_turn(i: u32) -> f32 {
    let steps = (2. * RAIL_SPAN / RAIL_STEP) as u32 + 1;
    let k = (i + steps / 2) % steps;
    k as f32 * RAIL_STEP - RAIL_SPAN
}

/// Halting Storm's and Loaded Thunder's rolls on a bolt's hits, `share` its damage.
fn procs(tree: &Tree, share: f32) -> Vec<Proc> {
    let proc = |chance, spawn| Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    };
    let halting = tree.proc(HALTING, "").map(|(chance, _)| {
        let damage = tree.own(HALTING, "extra_lightning_dmg_slow") * PERCENT;
        let udr = Spawn {
            object: RETURN.into(),
            faces: Some(0.),
            life: Some(RETURN_LIFE),
            share: Some(share * damage),
            ..Spawn::default()
        };
        proc(chance, udr)
    });
    let loaded = tree
        .proc(LOADED, "lightning_skill_damage")
        .map(|(chance, damage)| {
            let share = Some(share * damage * PERCENT);
            let area = tree
                .proc(LOADED, "area_of_effect")
                .map_or(0., |(_, area)| area);
            let shockwave = Spawn {
                scale: Some([1., 1.]),
                share,
                ..storm_shockwave()
            };
            let storm = Spawn {
                object: STORM.into(),
                scale: Some([1. + area * PERCENT; 2]),
                faces: Some(0.),
                life: Some(STORM_LIFE),
                share,
                trail: Some(Box::new(Trail {
                    every: ONCE,
                    first: SHOCKWAVE_AFTER,
                    gap: 0.,
                    spawn: shockwave,
                    next: None,
                })),
                ..Spawn::default()
            };
            proc(chance, storm)
        });
    halting.into_iter().chain(loaded).collect()
}

#[cfg(test)]
#[path = "charged_bolts_parity_tests.rs"]
mod parity;
