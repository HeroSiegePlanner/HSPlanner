//! Jotunn's Freezing Leap: TalentsJotunn case 337 (Sep 16 exe 0x14675cafe) starts a leap to the
//! cursor (playerEffect[142] = 1, [144] = 32, [155] = 0.5, [150]/[151] the player + lengthdir(tupm[6],
//! tupm[7]), L0x328-L0x32f) with Charge_Controller_obj holding the subskill values (L0x331-L0x343)
//! and, with Tectonic Stampede, a cascade of Jotunn_Freezing_Leap_Shockwave_obj from the player
//! along the aim (L0x345-L0x352). skillsLeap's case 337 (0x146116a9b) lands it: a
//! Jotunn_Freezing_Leap_obj 6 px under the player with Seismic Icequake's and Echoing Frostquake's
//! echoes (L0x37d-L0x394), Frosted Territory's slab (L0x396-L0x3a2) and Superhero Landing's fans of
//! shockwaves (L0x3a5-L0x3b8). The preview's player cannot move: an unseen mover leaps for it.
use super::flash_freeze::Fate;
use super::{Tree, jotunn};
use crate::skill_effects::{Dice, Drift, Orbit, Pull};
use crate::skill_sim::{self, Fall, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "freezing_leap";
const GRAND: &str = "grand_impact";
const CONCENTRATED: &str = "concentrated_detonation";
const ECHOING: &str = "echoing_frostquake";
const TERRITORY: &str = "frosted_territory";
const SUPERHERO: &str = "superhero_landing";
const SEISMIC: &str = "seismic_icequake";
const STAMPEDE: &str = "tectonic_stampede";
const FROSTBENDING: &str = "frostbending_leap";
/// Casts replayed, so Echoing Frostquake's roll shows its odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x2f4-L0x314).
const PERCENT: f64 = 0.01;

/// skillsLeap L0x16-L0x1d: the player starts at playerEffect[146] = its height pSt[40] + 16 (case
/// 337 L0x32d) and rises sqrt(2 g (64 + [144])) px a frame under g = the jump gravity pSt[42] (0.35)
/// + [155]; playerJumpGravity L0x33-L0x38 lands it once its height is 0 or less.
const TAKEOFF: f64 = 16.;
const RISE: f64 = 64. + 32.;
const GRAVITY: f64 = 0.35 + 0.5;
const MAX_FLIGHT: u32 = 600;
/// The mover, drawn as the leaping player.
const PLAYER: &str = "Player_obj";
/// skillsLeap L0x385: the leap object at the player's (x, y + 6). Create_0 L8-L0x10 make it
/// singleHit and invisible until Alarm_1 shows Jotunn_Freezing_Leap_spr; Other_7 ends it with the
/// sprite's 14 frames at 32 fps (27 frames) unless echo > 0, which restarts it with a cleared hit
/// map (L3-L5): an echo is a fresh object 27 frames on, deadly at the same age.
const LEAP: &str = "Jotunn_Freezing_Leap_obj";
const ECHO: &str = "Jotunn_Freezing_Leap_obj:Echo";
const LEAP_BELOW: f32 = 6.;
const LEAP_LIFE: u32 = 27;
/// L0x396-L0x3a2: Frosted Territory's Jotunn_Breath_of_Ice_Skating_obj at the player, activateTimer
/// 3 s (unstretched), tick 0.4 s (Create_0 L7); Step_0 L0xc-L0x12 then takes 0.005 off its scale
/// and alpha a frame until the alpha is gone. The fade's 2-frame delay comes off the wait.
const SLAB: &str = "Jotunn_Breath_of_Ice_Skating_obj";
const SLAB_WAIT: u32 = 180;
const SLAB_TICK: f32 = 24.;
const SLAB_FADE: u32 = 200;
const SLAB_SHRINK: f32 = 0.005;
const FADE_DELAY: u32 = 2;
/// Jotunn_Freezing_Leap_Shockwave_obj: singleHit (Create_0 L4), Alarm_1 restarts its 9 frames at
/// 30 fps at age 1, Other_7 ends it at age 18; Step_0 L6-L0x32 makes the next one floor(48 ×
/// image_xscale) px on along its direction once image_index passes 3 (age 8), numb − 1 left.
const WAVE: &str = "Jotunn_Freezing_Leap_Shockwave_obj";
const WAVE_LIFE: u32 = 19;
const WAVE_NEXT: u32 = 8;
const WAVE_STEP: f64 = 48.;
/// skillsLeap L0x3a9-L0x3ad: Superhero Landing's [813][1] shockwaves 15° apart about the aim
/// (playerEffect[154]), each 16 px out from the player.
const FAN_APART: f32 = 15.;
const FAN_OUT: f32 = 16.;
/// The aim: the brief's +x (the game's is the player→cursor ray, 10.6° above it).
const AIM: f32 = 0.;
/// PC18 817 (case 4, L0x4b-L0x4f): TalentPullMonster pulls the enemy hit for 1 s toward a point
/// 16 px from the object.
const PULL: Pull = Pull {
    frames: 60,
    beyond: 16.,
    at: None,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &mut Dice::of_cast(tree.cast))
}

/// The cast whose Echoing Frostquake roll `fate` decides: the leap, its landing and the stampede.
pub(super) fn cast(_: &[Spawn], tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return Vec::new();
    };
    let leap = Leap::new(tree, [fx.dummy, -TARGET_ABOVE], fate);
    std::iter::once(leap.mover())
        .chain(leap.leaps())
        .chain(leap.slab())
        .chain(leap.fans())
        .chain(leap.stampede())
        .collect()
}

/// The leap's rise speed in px a frame.
fn rise_speed() -> f64 {
    (2. * GRAVITY * RISE).sqrt()
}

/// The player's height `frame` frames into the leap (playerJumpGravity).
pub(super) fn leap_height(frame: u32) -> f64 {
    let n = f64::from(frame);
    TAKEOFF + n * rise_speed() - GRAVITY * n * (n + 1.) / 2.
}

/// The frame of the leap the player lands on; skillsLeap lands it the frame after.
pub(super) fn landing() -> u32 {
    (1..MAX_FLIGHT)
        .find(|&frame| leap_height(frame) <= 0.)
        .unwrap_or(MAX_FLIGHT)
}

/// The odds `node`'s roll for the cast came up (irandom(99) < its chance): 0 when not learned.
fn roll(tree: &Tree, node: &str, fate: &mut impl Fate) -> f32 {
    match tree.proc(node, "") {
        Some((chance, _)) if chance > 0. => fate.split(chance)[0],
        _ => 0.,
    }
}

/// One cast: what case 337 reads from the subtree (L0x2f4-L0x319) and where the player lands.
struct Leap<'a> {
    tree: &'a Tree<'a>,
    /// The cursor: the leap lands on it, well within abilityLength's 320 px (TalentUseClass L0x78).
    at: [f32; 2],
    /// [71]: (1 + Concentrated Detonation's −8r%) × (1 + the area Grand Impact, Tectonic
    /// Stampede and Frostbending Leap add), L0x2e4, L0x2f4, L0x303, L0x30e, L0x314, L0x319.
    size: f64,
    /// [814]: Seismic Icequake's echoes (L0x30b), and the odds of Echoing Frostquake's one more
    /// (skillsLeap L0x37f-L0x380, irandom(99) < [811]).
    echoes: u32,
    lucky: f32,
}

impl<'a> Leap<'a> {
    fn new(tree: &'a Tree<'a>, at: [f32; 2], fate: &mut impl Fate) -> Self {
        let share = |node: &str| f64::from(tree.own(node, "area_of_effect")) * PERCENT;
        let base = 1. + share(CONCENTRATED);
        let added = share(GRAND) + share(STAMPEDE) + share(FROSTBENDING);
        let echoes = tree.own(SEISMIC, "projectile_count").round().max(0.) as u32;
        Self {
            tree,
            at,
            size: base + base * added,
            echoes,
            lucky: roll(tree, ECHOING, fate),
        }
    }

    /// The objects' scale: [71] and the build's size bonus, in the game's doubles.
    fn grown(&self) -> f64 {
        self.size + f64::from(self.tree.mods.size_bonus)
    }

    fn scale(&self) -> f32 {
        self.grown() as f32
    }

    /// Frostbending Leap's 817 rides on every object made with the controller's modifiers.
    fn pull(&self) -> Option<Pull> {
        self.tree.learned(FROSTBENDING).then_some(PULL)
    }

    /// The frame the landing's objects are made on.
    fn landed() -> u32 {
        landing() + 1
    }

    /// The player in the air from the frame after the cast, a straight line to the cursor under
    /// the leap's arc, gone as it lands.
    fn mover(&self) -> Spawn {
        let frames = landing() as f32;
        let step = self.at.map(|v| v / frames);
        let first = leap_height(1);
        Spawn {
            object: PLAYER.into(),
            ability: true,
            layout: vec![Placement {
                frame: 1,
                offset: step,
            }],
            orbit: Some(Orbit {
                drift: Some(Drift { from: step, step }),
                ..Orbit::CIRCLE
            }),
            fall: Some(Fall {
                height: first as f32,
                z_speed: (rise_speed() - GRAVITY) as f32,
                gravity: GRAVITY as f32,
                ..Fall::default()
            }),
            ..Spawn::default()
        }
    }

    /// The leap object and its echoes, each 27 frames after the last; the lucky one at its odds.
    fn leaps(&self) -> Vec<Spawn> {
        let at = [self.at[0], self.at[1] + LEAP_BELOW];
        let echo = |k: u32, weight: f32| self.leap(ECHO, at, k, weight);
        let first = std::iter::once(self.leap(LEAP, at, 0, 1.));
        let echoes = (1..=self.echoes).map(|k| echo(k, 1.));
        let lucky = (self.lucky > 0.).then(|| echo(self.echoes + 1, self.lucky));
        first.chain(echoes).chain(lucky).collect()
    }

    /// The `k`-th of the leap's animations, at odds `weight`.
    fn leap(&self, object: &str, at: [f32; 2], k: u32, weight: f32) -> Spawn {
        Spawn {
            object: object.into(),
            layout: vec![Placement {
                frame: Self::landed() + LEAP_LIFE * k,
                offset: at,
            }],
            scale: Some([self.scale(); 2]),
            life: Some(LEAP_LIFE),
            share: (weight != 1.).then_some(weight),
            pull: self.pull(),
            ..Spawn::default()
        }
    }

    /// Frosted Territory's slab, dealing floor(damage × [812]) a tick (L0x39d).
    fn slab(&self) -> Option<Spawn> {
        let share = f64::from(self.tree.own(TERRITORY, "of_total_damage")) * PERCENT;
        self.tree.learned(TERRITORY).then(|| Spawn {
            object: SLAB.into(),
            layout: vec![Placement {
                frame: Self::landed(),
                offset: self.at,
            }],
            scale: Some([self.scale(); 2]),
            tick: SLAB_TICK,
            life: Some(SLAB_WAIT - FADE_DELAY),
            fade: SLAB_FADE,
            shrink: SLAB_SHRINK,
            share: Some(share as f32),
            pull: self.pull(),
            ..Spawn::default()
        })
    }

    /// Superhero Landing's [813][1] shockwaves at aim − 7.5 n + 15i + 7.5, each followed by [813][2]
    /// more, dealing floor(damage × (1 + [813][0])) (L0x3a6-L0x3b4).
    fn fans(&self) -> Vec<Spawn> {
        if !self.tree.learned(SUPERHERO) {
            return Vec::new();
        }
        let count = self.tree.own(SUPERHERO, "trail_count").round().max(0.) as u32;
        let numb = self.tree.own(SUPERHERO, "projectile_count").round().max(0.) as u32;
        let share = 1. + self.tree.own(SUPERHERO, "cold_skill_damage") / 100.;
        let middle = count as f32 / 2.;
        let fan = (0..count).flat_map(|i| {
            let angle = AIM + FAN_APART * (i as f32 - middle + 0.5);
            let from = jotunn::along(self.at, angle, FAN_OUT);
            let wave = self.wave(share, self.pull());
            self.cascade(wave, from, angle, numb, Self::landed())
        });
        fan.collect()
    }

    /// Tectonic Stampede: from the player along the aim, numb = ceil(distance / floor(48 × [71]))
    /// more after the first (L0x346-L0x34e), each dealing the leap's damage.
    fn stampede(&self) -> Vec<Spawn> {
        if !self.tree.learned(STAMPEDE) {
            return Vec::new();
        }
        let distance = f64::from(self.at[0].hypot(self.at[1]));
        let numb = (distance / (WAVE_STEP * self.size).floor()).ceil() as u32;
        self.cascade(self.wave(1., None), [0., 0.], AIM, numb, 0)
    }

    /// A shockwave dealing `share` of the hit.
    fn wave(&self, share: f32, pull: Option<Pull>) -> Spawn {
        Spawn {
            object: WAVE.into(),
            scale: Some([self.scale(); 2]),
            life: Some(WAVE_LIFE),
            share: (share != 1.).then_some(share),
            pull,
            ..Spawn::default()
        }
    }

    /// A shockwave made at `from` on `frame` and the `numb` after it, each 8 frames after the last
    /// and floor(48 × its scale) px further along `angle`.
    fn cascade(
        &self,
        wave: Spawn,
        from: [f32; 2],
        angle: f32,
        numb: u32,
        frame: u32,
    ) -> Vec<Spawn> {
        let step = (WAVE_STEP * self.grown()).floor() as f32;
        let made = (0..=numb).map(|k| Spawn {
            layout: vec![Placement {
                frame: frame + WAVE_NEXT * k,
                offset: jotunn::along(from, angle, step * k as f32),
            }],
            ..wave.clone()
        });
        made.collect()
    }
}

#[cfg(test)]
#[path = "freezing_leap_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "freezing_leap_tests.rs"]
mod tests;
