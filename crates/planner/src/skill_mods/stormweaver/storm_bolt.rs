//! Stormweaver's Storm Bolt: TalentsStormWeaver case 390 (Sep 16 exe 0x14680d200, L0x266-L0x2e9)
//! fires a bolt 0.75 big × (1 + Expanding Storm's %) at 8 px a frame × (1 + Beaming Cast's %)
//! (L0x26a, L0x2b0, L0x2c0-L0x2c8) for its 3 s destroyTimer (Create_0 L0x1e); its Destroy_0
//! explosion, 32 px ahead, is the bolt's height + 0.75 + Static Explosion's % big (explosionAOE,
//! L0x2c6). Tiny Storms' 5r % roll adds r bolts and makes them 0.75 as big, Quantity of Power's
//! 4r % roll one (L0x288-L0x28e); past two bolts they fan 0, 8, 16, −16, −8° off the aim, while two
//! both fly on it (L0x2db-L0x2df). Pulsating Bolt and Bouncing Charge make the bolt pierce
//! (projType 0, L0x2a0, L0x2a5), so it explodes far past the dummy, and Bouncing Charge's bounce
//! finds no second enemy (PC22 L0x13e-L0x13f). Pulsating Bolt's Step_0 leaves a (1 + its %) big
//! Loaded_Pulse_obj where the bolt is 0.1 s in and every 0.25 s after (L0xe-L0x31), hitting once
//! with the bolt's damage until its 16 frames at 50 fps end (Other_7).
//! ProjectileCollision22StormWeaver rolls the hit effects the explosion and the pulses inherit:
//! Unleash Discharge's [733] an Apocalyptic Thunder with the hit's damage plus a flat bonus, once
//! (L0x165-L0x177); Storm Breeds Storm's [734] a 0.4 Storm Cloud for 1 s with its % (L0xe2-L0xf2);
//! Storm Claw's [737] 3r Stormbolt_Surge_obj 15° apart, 8 px out, with the hit's damage
//! (L0xfa-L0x10f), each growing as Lightning Surge's ray does while its width is under 1, at 6 px
//! a frame (Create_0, Step_0 L0x5-L0xc). Magnetize's [738] makes a (1 + its area %) big
//! Storm_Bolt_Magnetize_obj and is zeroed before the bolt ends (L0x118-L0x137); a
//! Player_Ability_Parent_obj, it hits only through the Explosion_Item_obj as big with (1 + its %)
//! of the damage its Destroy_0 makes after 2 s. What these make inherits the effects as well; the
//! sim leaves those cascades out.
use super::lightning_surge::{self, BURST, Odds};
use super::storm_cloud;
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::{Mods, Tree};
use crate::skill_motion::Trail;
use crate::skill_scale::Grow;
use crate::skill_sim::{Placement, Spawn};

const BEAMING: &str = "beaming_cast";
const EXPANDING: &str = "expanding_storm";
const STATIC: &str = "static_explosion";
const TINY: &str = "tiny_storms";
const POWER: &str = "quantity_of_power";
const UNLEASH: &str = "unleash_discharge";
const BREEDS: &str = "storm_breeds_storm";
const PULSATING: &str = "pulsating_bolt";
const BOUNCING: &str = "bouncing_charge";
const CLAW: &str = "storm_claw";
const MAGNETIZE: &str = "magnetize";
const MORE: &str = "expected_additional_projectiles";
const AREA: &str = "area_of_effect";
const PULSE: &str = "Stormweaver_Loaded_Pulse_obj";
const SURGE: &str = "Stormweaver_Stormbolt_Surge_obj";
const MAGNET: &str = "Stormweaver_Storm_Bolt_Magnetize_obj";
/// Casts replayed, so Tiny Storms' and Quantity of Power's rolls show their odds.
const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
/// The explosion's scale past the bolt's height (Destroy_0).
const BLAST: f32 = 0.75;
/// Tiny Storms' bolts are 0.75 as big (L0x28a).
const TINY_SCALE: f32 = 0.75;
/// The hits Storm Breeds Storm's cloud deals its damage in.
const CLOUD_HITS: f32 = 3.;
const FAN: [f32; 5] = [0., 8., 16., -16., -8.];
const ON_THE_AIM: u32 = 2;
const LIFE: u32 = 180;
/// pulsatingBoltTimer: 0.1 s to the first pulse, 0.25 s between pulses.
const PULSE_FIRST: u32 = 6;
const PULSE_EVERY: u32 = 15;
/// Stormweaver_Pulsing_Charge_spr's 16 frames at 50 fps, then Other_7.
const PULSE_LIFE: u32 = 20;
const ARMED: u32 = 2;
const SURGE_TURN: f32 = 15.;
const SURGE_OUT: f32 = 8.;
const SURGE_SPEED: f32 = 6.;
const SURGE_SCALE: [f32; 2] = [0.05, 1.85];
/// Step_0's 0.185 and 0.145 a frame at half the delta, and its thinning once grown.
const SURGE_STEP: f32 = 0.0925;
const SURGE_Y_STEP: f32 = 0.0725;
const SURGE_TOP: f32 = 1.;
const SURGE_THINS: f32 = 0.1;
/// Magnetize's destroyTimer, 2 s.
const MAGNET_LIFE: u32 = 120;
const CERTAIN: f32 = 1.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let rolls = [TINY, POWER].map(|node| {
        tree.proc(node, MORE)
            .is_some_and(|(chance, _)| dice.roll(chance))
    });
    cast(spawns, tree, rolls, &|_, chance| chance)
}

pub(crate) fn casts(mods: &Mods) -> u64 {
    if mods.rank(TINY) + mods.rank(POWER) > 0 {
        CASTS
    } else {
        1
    }
}

/// A cast whose Tiny Storms and Quantity of Power rolls come up as given, its procs at `odds`.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: [bool; 2], odds: Odds) -> Vec<Spawn> {
    spawns
        .iter()
        .flat_map(|base| {
            let blast = base.on_end.first().cloned().unwrap_or_default();
            Storm { tree, odds, blast }.bolts(base, rolls)
        })
        .collect()
}

struct Storm<'a> {
    tree: &'a Tree<'a>,
    odds: Odds<'a>,
    /// The bolt's Explosion_Item_obj as the skill's motion has it.
    blast: Spawn,
}

impl Storm<'_> {
    fn own(&self, node: &str, key: &str) -> f32 {
        self.tree.own(node, key) * PERCENT
    }

    fn bolts(&self, base: &Spawn, [tiny, power]: [bool; 2]) -> Vec<Spawn> {
        let more = |node, rolled| match self.tree.proc(node, MORE) {
            Some((_, n)) if rolled => n as u32,
            _ => 0,
        };
        let n = 1 + more(TINY, tiny) + more(POWER, power);
        let bolt = self.bolt(base, if tiny { TINY_SCALE } else { 1. });
        let turn = |i: u32| match n {
            0..=ON_THE_AIM => 0.,
            _ => FAN[i as usize % FAN.len()],
        };
        (0..n)
            .map(|i| Spawn {
                layout: vec![Placement {
                    frame: 0,
                    offset: bolt.start([0., 0.], turn(i)),
                }],
                heading: Some(turn(i)),
                ..bolt.clone()
            })
            .collect()
    }

    fn bolt(&self, base: &Spawn, shrunk: f32) -> Spawn {
        let bigger = 1. + self.own(EXPANDING, "projectile_size");
        let scale = base.scale.map(|scale| scale.map(|s| s * bigger * shrunk));
        let blast = scale.map_or(BLAST, |[_, height]| height) + BLAST + self.own(STATIC, AREA);
        let on_end = (base.on_end.iter())
            .map(|explosion| Spawn {
                scale: Some([blast; 2]),
                procs: self.procs(1., false),
                ..explosion.clone()
            })
            .collect();
        let pierces = self.tree.learned(PULSATING) || self.tree.learned(BOUNCING);
        Spawn {
            speed: base.speed * (1. + self.own(BEAMING, "projectile_speed_pct")),
            scale,
            ends_on_contact: base.ends_on_contact && !pierces,
            life: Some(LIFE),
            trail: self.pulses(),
            procs: self.procs(1., true),
            on_end,
            ..base.clone()
        }
    }

    fn pulses(&self) -> Option<Box<Trail>> {
        let pulse = Spawn {
            object: PULSE.into(),
            scale: Some([1. + self.own(PULSATING, AREA); 2]),
            faces: Some(0.),
            life: Some(PULSE_LIFE),
            active_from: Some(ARMED),
            procs: self.procs(1., false),
            ..Spawn::default()
        };
        let trail = Trail {
            every: PULSE_EVERY,
            first: PULSE_FIRST,
            gap: 0.,
            spawn: pulse,
            next: None,
        };
        self.tree.learned(PULSATING).then(|| Box::new(trail))
    }

    /// The hit effects of an object dealing `share`; Magnetize's on the bolt alone, which zeroes
    /// it before its explosion inherits them.
    fn procs(&self, share: f32, bolt: bool) -> Vec<Proc> {
        let proc = |node: &str, chance: f32, once: bool, spawn: Spawn| Proc {
            chance: (self.odds)(node, chance),
            spawn,
            pull: None,
            once,
        };
        let unleash = self
            .tree
            .proc(UNLEASH, "discharge_damage")
            .map(|(chance, _)| proc(UNLEASH, chance, true, storm_cloud::thunder(share)));
        let cloud = self.tree.proc(BREEDS, "of_total_damage");
        let cloud = cloud.map(|(chance, damage)| {
            let cloud = lightning_surge::summoned(share * damage * PERCENT / CLOUD_HITS);
            proc(BREEDS, chance, false, cloud)
        });
        let claw = self.tree.proc(CLAW, "secondary_projectile_count");
        let claw = claw.map(|(chance, n)| proc(CLAW, chance, false, surges(n as u32, share)));
        let magnet = (bolt && self.tree.learned(MAGNETIZE))
            .then(|| proc(MAGNETIZE, CERTAIN, true, self.magnet(share)));
        [unleash, cloud, claw, magnet]
            .into_iter()
            .flatten()
            .collect()
    }

    /// Magnetize's pull, ending in its explosion after 2 s.
    fn magnet(&self, share: f32) -> Spawn {
        let scale = Some([1. + self.own(MAGNETIZE, AREA); 2]);
        let more = 1. + self.own(MAGNETIZE, "secondary_damage_increased");
        let explosion = Spawn {
            at_enemy: false,
            turn: None,
            offset: 0.,
            scale,
            share: Some(share * more),
            procs: Vec::new(),
            ..self.blast.clone()
        };
        Spawn {
            object: MAGNET.into(),
            ability: true,
            scale,
            faces: Some(0.),
            life: Some(MAGNET_LIFE),
            on_end: vec![explosion],
            ..Spawn::default()
        }
    }
}

/// Storm Claw's `n` surges fanned on the hit's line.
fn surges(n: u32, share: f32) -> Spawn {
    let mid = n.saturating_sub(1) as f32 / 2.;
    let surge = |i: u32| {
        let surge = Spawn {
            object: SURGE.into(),
            turn: Some(SURGE_TURN * (i as f32 - mid)),
            offset: SURGE_OUT,
            speed: SURGE_SPEED,
            scale: Some(SURGE_SCALE),
            grow: Some(Grow {
                step: SURGE_STEP,
                y_step: Some(SURGE_Y_STEP),
                max: Some(SURGE_TOP),
                x_only: true,
                thins: true,
                ..Grow::default()
            }),
            shrink: SURGE_THINS,
            active_from: Some(ARMED),
            share: Some(share),
            ..Spawn::default()
        };
        Spawn {
            life: lightning_surge::lifetime(&surge),
            ..surge
        }
    };
    Spawn {
        object: BURST.into(),
        ability: true,
        life: Some(0),
        on_end: (0..n).map(surge).collect(),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "storm_bolt_parity_tests.rs"]
mod parity;
