//! Demon Slayer's Demon's Calling: talent case 192 (Sep 16 exe 0x1464e6d9d, L0x34b-L0x3b2) jumps
//! the player in place, and skillsBasic (L0x3c-L0x4e) makes Demon_Slayer_Demons_Calling_obj 6 px
//! below the player on the landing frame, [71] = 1.75·(1 + aoe) big. Its Step_0 shrinks it
//! 0.05·maxScale a Step once its destroyTimer is out, then re-arms it while pulses are left:
//! maxScale grows by Unholy Aftershock's 0.15r, Pentagram Shockwave moves it 42·maxScale along the
//! aim, deadly 15 Steps, its hit list cleared after the first check. Dark Meteors rolls on every
//! hit; Demon's Mind and Hell Infused Aftershock roll once a cast.
//! The landing frame is an estimate (playerJumpGravity's integration is unread); Shadow
//! Flames' controller and passive 194's anomalies are left out.
use super::Tree;
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::damage_timer_out;
use crate::skill_effects::{Dice, Proc};
use crate::skill_sim::{self, Fall, Placement, Spawn};

const SKILL: &str = "demons_calling";
const RADIUS: &str = "pentagram_radius";
const METEORS: &str = "dark_meteors";
const MIND: &str = "demons_mind";
const INFUSED: &str = "hell_infused_aftershock";
const UNHOLY: &str = "unholy_aftershock";
const SHADOWS: &str = "appearing_from_shadows";
const SHOCKWAVE: &str = "pentagram_shockwave";
/// Casts replayed, so the once-a-cast rolls of Demon's Mind and Hell Infused Aftershock show.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
/// L0x38b: [71] = 1.75·(1 + aoe).
const SCALE: f32 = 1.75;
/// playerJumpGravity from z 30 at vz 4 (8 with Demon's Mind's proc, L0x395), gravity 0.35.
const LANDING: u32 = 29;
const MIND_LANDING: u32 = 49;
/// skillsBasic L0x3f: 6 px below the player; Appearing from Shadows puts the player on the
/// cursor, 24 px above the dummy.
const BELOW: f32 = 6.;
const CURSOR_ABOVE: f32 = 24.;
pub(super) const PENTAGRAM: &str = "Demon_Slayer_Demons_Calling_obj";
/// Create: destroyTimer and deadlyFrames 15 (checks at ages 2-16).
const TIMER: f64 = 15.;
const DEADLY: u32 = 15;
/// Step_0 L118-L206: the fade takes 0.05·maxScale a Step, from the Step after the timer is out.
const SHRINK: f32 = 0.05;
/// The sim's fade starts 2 frames past its life (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;
/// Step_0 L212-L424: re-armed after its Step's check, a pulse first checks a Step on, 15 checks in
/// all, its hit list cleared after the first; it shrinks from then for 20 Steps (2 + 18 here).
const PULSE_ACTIVE: u32 = 1;
const PULSE_DEADLY: u32 = 14;
const PULSE_CLEAR: u32 = 2;
const PULSE_FADE: u32 = 18;
/// Pentagram Shockwave's step: lengthdir(42·maxScale, pulsesDir).
const STEP: f32 = 42.;
/// Demons_Calling_Meteor_obj Create: yy 320, gravityPower 0.225; Step_0 lands it into an
/// Explosion_Item_obj as big as itself, Demon_Slayer_Explosion_spr's 9 frames at 0.5 a frame.
pub(super) const METEOR: &str = "Demon_Slayer_Demons_Calling_Meteor_obj";
const METEOR_HEIGHT: f32 = 320.;
const METEOR_GRAVITY: f32 = 0.225;
const EXPLOSION_LIFE: u32 = 18;
/// Steps short of a whole count that still round down, against f32 noise in scale / shrink.
const ROUNDING: f32 = 1e-3;

pub(super) fn apply(_spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(tree, &mut Dice::of_cast(tree.cast))
}

/// The use, its once-a-cast rolls decided by `fate`: each way they come up, at its weight.
pub(super) fn cast(tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let weighs = fate.weighs();
    let [mind, no_mind] = roll(tree, MIND, fate);
    let [infused, plain] = roll(tree, INFUSED, fate);
    let ways = [(true, mind), (false, no_mind)]
        .into_iter()
        .flat_map(|(minds, w)| [(1, infused), (0, plain)].map(|(extra, v)| (minds, extra, w * v)));
    ways.filter(|&(.., weight)| weight > 0.)
        .map(|(minds, extra, weight)| {
            Pentagram::new(tree, dummy, minds, extra).blast(weight, weighs)
        })
        .collect()
}

/// The weights of `node`'s once-a-cast roll coming up and not; an unlearned node never does.
fn roll(tree: &Tree, node: &str, fate: &mut impl Fate) -> [f32; 2] {
    tree.proc(node, "")
        .map_or([0., 1.], |(chance, _)| fate.split(chance))
}

/// One way a cast goes: where its pentagram lands and when, how big, its pulses and its share.
struct Pentagram<'a> {
    tree: &'a Tree<'a>,
    landing: u32,
    at: [f32; 2],
    scale: f32,
    /// maxScale: the scale and the build's size bonus (PDP Alarm_11), which only the pulses and
    /// the fade's pace feel.
    max: f32,
    growth: f32,
    pulses: u32,
    shifts: bool,
    share: f32,
    stretch: f64,
}

impl<'a> Pentagram<'a> {
    fn new(tree: &'a Tree<'a>, dummy: f32, minds: bool, extra: u32) -> Self {
        let mind = tree.proc(MIND, "area_of_effect").filter(|_| minds);
        let aoe = tree.own(RADIUS, "area_of_effect") + mind.map_or(0., |(_, aoe)| aoe);
        let scale = SCALE * (1. + aoe * PERCENT);
        let pulses = tree.own(UNHOLY, "projectile_count") + tree.own(SHOCKWAVE, "projectile_count");
        let at = if tree.learned(SHADOWS) {
            [dummy, BELOW - CURSOR_ABOVE]
        } else {
            [0., BELOW]
        };
        Self {
            tree,
            landing: if minds { MIND_LANDING } else { LANDING },
            at,
            scale,
            max: scale + tree.mods.size_bonus,
            growth: tree.own(UNHOLY, "area_of_effect") * PERCENT,
            pulses: pulses as u32 + extra,
            shifts: tree.learned(SHOCKWAVE),
            share: mind_share(tree, minds),
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The pentagram made on landing, dealing `weight` of the cast's share, its pulses after it.
    fn blast(&self, weight: f32, weighs: bool) -> Spawn {
        let share = self.share * weight;
        let shrink = SHRINK * self.max;
        let steps = (self.scale / shrink - ROUNDING).ceil() as u32;
        Spawn {
            object: PENTAGRAM.into(),
            layout: vec![Placement {
                frame: self.landing,
                offset: self.at,
            }],
            scale: Some([self.scale; 2]),
            life: Some(damage_timer_out(TIMER, self.stretch)),
            deadly: Some(DEADLY),
            fade: steps.saturating_sub(FADE_DELAY),
            shrink,
            share: unless_one(share),
            procs: self.meteors(share, weighs),
            on_end: self.pulse(1, share, weighs),
            ..Spawn::default()
        }
    }

    /// Pulse `k` and those after it, each made as the one before fades out.
    fn pulse(&self, k: u32, share: f32, weighs: bool) -> Vec<Spawn> {
        if k > self.pulses {
            return Vec::new();
        }
        let max = self.max + k as f32 * self.growth;
        vec![Spawn {
            object: PENTAGRAM.into(),
            offset: if self.shifts { STEP * max } else { 0. },
            scale: Some([max; 2]),
            life: Some(0),
            fade: PULSE_FADE,
            shrink: SHRINK * max,
            active_from: Some(PULSE_ACTIVE),
            deadly: Some(PULSE_DEADLY),
            clears_at: Some(PULSE_CLEAR),
            keeps_hits: true,
            share: unless_one(share),
            procs: self.meteors(share, weighs),
            on_end: self.pulse(k + 1, share, weighs),
            ..Spawn::default()
        }]
    }

    /// PC11 616 on each hit dealing `share`: a meteor falling on the enemy into an explosion
    /// dealing 0.15r of it.
    fn meteors(&self, share: f32, weighs: bool) -> Vec<Proc> {
        let Some((chance, damage)) = self.tree.proc(METEORS, "arcane_skill_damage") else {
            return Vec::new();
        };
        let (chance, part) = odds(weighs, chance, share * damage * PERCENT);
        let blast = Spawn {
            share: unless_one(part),
            life: Some(EXPLOSION_LIFE),
            ..explosion(1.)
        };
        vec![rolled(
            chance,
            Spawn {
                object: METEOR.into(),
                at_enemy: true,
                ability: true,
                fall: Some(Fall {
                    height: METEOR_HEIGHT,
                    gravity: METEOR_GRAVITY,
                    ..Fall::default()
                }),
                on_end: vec![blast],
                ..Spawn::default()
            },
        )]
    }
}

/// L0x34f, L0x370-L0x372: a lucky Demon's Mind adds its 10r% to the subtree damage the hit holds.
fn mind_share(tree: &Tree, minds: bool) -> f32 {
    let bonus = tree
        .proc(MIND, "subtree_damage_on_proc")
        .filter(|_| minds)
        .map_or(0., |(_, damage)| damage);
    let subtree = 100. + tree.stat("subtree_damage");
    (subtree + bonus) / subtree
}

#[cfg(test)]
#[path = "demons_calling_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "demons_calling_tests.rs"]
mod tests;
