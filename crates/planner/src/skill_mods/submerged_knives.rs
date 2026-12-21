//! Butcher's Submerged Knives: TalentsButcher case 377 (Sep 16 exe 0x14680487b) makes a
//! Butcher_Submerged_Knives_obj at the cursor, the player plus lengthdir(tupm[6], tupm[7])
//! (L0x3e1), heading along the aim (L0x3e7). Its 112 px circle is deadly for one Step, from the
//! parent's Alarm_11 at age 2 to its own Alarm_1 at age 3, and lands one hit of damage[0], the
//! physical part (L0x3e2). When its 0.225 s destroyTimer runs out its Alarm_10 (0x147474d40) makes
//! Tidal Knives' next knife half its width on along the aim and Impaling Horde's next wave on the
//! spot. Each hit runs ProjectileCollision21Butcher (0x145275f50): Meat Skewer's
//! Butcher_Impale_obj on the enemy on a cast whose roll came up (case 843), Sudden Chaining's chain
//! from the player on a lucky hit (case 842); each holds the other's effect but not its own
//! (InheritModifiers). Knifehoarder makes a controller instead, which drops a knife on the nearest
//! enemy each second. Blunt Cleaver rolls once a cast and leaves no object; Bone Daggers needs
//! corpses, which the dummy never leaves.
use super::Tree;
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use super::pyro::toward;
use crate::skill_effects::{Dice, Proc};
use crate::skill_sim::{self, Grow, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "submerged_knives";
const HORDE: &str = "impaling_horde";
const ENCASED: &str = "encased_cutters";
const CLEAVER: &str = "blunt_cleaver";
const SKEWER: &str = "meat_skewer";
const TIDAL: &str = "tidal_knives";
const CHAINING: &str = "sudden_chaining";
const HOARDER: &str = "knifehoarder";
/// Casts replayed, so Meat Skewer's once-a-cast roll shows its odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x3ae-L0x3d1).
const PERCENT: f32 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;

/// Butcher_Submerged_Knives_obj (730), Create_0 0x14746faf0: alarm[0] = 1 (L3), destroyTimer
/// 0.225 s (L4), singleHit (L7). Its Alarm_0 sets alarm[1] = 2 (L0x20) and Alarm_1 (0x147477c00)
/// turns it harmless: one deadly Step. The case scales it 1 + Encased Cutters' and Knifehoarder's
/// shares (L0x3d6, L0x3e5-L0x3e6); Butcher_Submerged_Knives_Hitbox_spr is 112 px wide. Alarm_10
/// gives the knives it makes loadSettings false (L0x12, L0x28): the parent's Alarm_11 skips its
/// size bonus and Skill Duration for them (L0x2f-L0xc9), and still makes them deadly.
pub(super) const KNIFE: &str = "Butcher_Submerged_Knives_obj";
const KNIFE_TIMER: f64 = 0.225;
const KNIFE_DEADLY: u32 = 1;
const KNIFE_WIDTH: f32 = 112.;
/// Made in another object's Step (the controller's), a knife's sim age runs a Step behind.
const STEP_MADE_ACTIVE: u32 = 1;
const STEP_MADE_DEADLY: u32 = 0;
/// Alarm_0 L9-L0x17: Visual_Effect_Destroy_obj knives in rings round the knife, made at its age
/// 1 and shown from their own (Alarm_0); Step_1 (0x14b271700) resets image_speed to 1, so
/// Butcher_Knife_spr's 11 frames at 15 fps last 44 frames until Other_7 ends them.
pub(super) const VISUAL: &str = "Visual_Effect_Destroy_obj";
const VISUAL_DELAY: u32 = 1;
const VISUAL_LIFE: u32 = 44;
/// L0x3f7: CreateAoeIndicator at the cursor, 112 × (scale + [1086]) px across (Ability_Indicator_
/// spr is 91 px), fade true: Skill_Ground_Effect_obj's Step_0 takes 0.05 alpha a frame off.
pub(super) const GROUND: &str = "Skill_Ground_Effect_obj";
const GROUND_WIDTH: f32 = 91.;
const GROUND_FADE: u32 = 20;

/// Butcher_Impale_obj (721), PC21 case 843 L0x88-L0x94: on the enemy, damage copied. Create_0
/// (0x147450880): tick_frequency 0.4 s (L4), 0.25 × 0.1 big (L7-L8). Step_0 (0x147451aa0) grows it
/// 0.075 a Step to 1 and the Step its height gets there sets destroyTimer 2.85 s (L6-L0xb), never
/// stretched; Alarm_10 stops it and it shrinks 0.075 a Step until gone (L0x16-L0x1a), deadly all
/// along. Made in its carrier's Step: deadly from sim age 1, the fade from 184, gone at 198.
pub(super) const IMPALE: &str = "Butcher_Impale_obj";
const IMPALE_SCALE: [f32; 2] = [0.25, 0.1];
const IMPALE_GROW: f32 = 0.075;
const IMPALE_TICK: f32 = 24.;
const IMPALE_LIFE: u32 = 182;
const IMPALE_FADE: u32 = 14;
/// PC21 case 842 L0x72-L0x7f: a Butcher_Chain_Rip_Chainfueled_Chain_obj (706) at the player,
/// turned to the enemy, damage[0] × (1 + [842][0]). Create_0 (0x147410730): deltaSpeed 8.5,
/// destroyTimer 0.8 s, one hit each. Made in its carrier's Step: a Step behind in the sim.
pub(super) const CHAIN: &str = "Butcher_Chain_Rip_Chainfueled_Chain_obj";
const CHAIN_SPEED: f32 = 8.5;
const CHAIN_TIMER: f64 = 0.8;
const CHAIN_STILL: u32 = 1;
/// Butcher_Submerged_Knives_Knifehoarder_obj (729), made instead of the knife (L0x3c7); Step_0
/// (0x14746cf10) drops a knife on the nearest enemy within 300 px of the player (L5-L0xe) when its
/// skillTimer is out, then waits 1 s (L0x21): every 61 frames from its first Step. Its knives
/// carry the cast's number but not tidalKnives (L0xf-L0x1d). The preview shows three drops.
pub(super) const HOARD: &str = "Butcher_Submerged_Knives_Knifehoarder_obj";
const HOARD_EVERY: u32 = 61;
const HOARD_REACH: f32 = 300.;
pub(super) const HOARD_DROPS: u32 = 3;
/// What the case's knives hold (L0x3d8-L0x3de): both procs' effects.
const ALL: Held = Held {
    skewer: true,
    chaining: true,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy`, aimed along +x, its rolls decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    aimed(tree, dummy, AIM, fate)
}

/// The cast aimed `aim` degrees, its knife at the cursor above the dummy: the case's ground
/// indicator, then Knifehoarder's controller and its drops, else the knives.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim, fate);
    let mut spawns = vec![cast.ground()];
    if tree.learned(HOARDER) {
        spawns.extend(cast.hoard(HOARD_DROPS));
    } else {
        spawns.extend(cast.knives());
    }
    spawns
}

/// Frames from a knife's making to the knives its Alarm_10 makes under `stretch`, the build's
/// Skill Duration as a share: its destroyTimer, stretched at age 2 unless Alarm_10 made it.
pub(super) fn every(stretch: f64) -> u32 {
    damage_life(KNIFE_TIMER * SECOND, stretch)
}

/// The frame the `n`-th generation of knives is made, `first` frames after the cast's knife and
/// then `plain` apart: the cast's knife stretches its timer, Alarm_10's knives do not.
fn generation(n: u32, first: u32, plain: u32) -> u32 {
    match n {
        0 => 0,
        _ => first + plain * (n - 1),
    }
}

/// Which collision effects a carrier still holds: Meat Skewer's [843], Sudden Chaining's [842].
#[derive(Clone, Copy)]
struct Held {
    skewer: bool,
    chaining: bool,
}

/// One cast: the tree, the dummy, the cursor and aim, its rolls and what its knives share.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    cursor: [f32; 2],
    aim: f32,
    /// Weight of Meat Skewer's cast (L0x3b8-L0x3b9): 1 or 0 rolled, its chance at its odds.
    skewer: f32,
    /// Whether the procs are laid out at their odds, as the engine averages them.
    weighs: bool,
    /// Share of the skill's hit a knife deals: damage[0], the physical part.
    share: f32,
    /// The case's scale, which Alarm_0 lays its rings out by, and with the size bonus the
    /// parent's Alarm_11 adds: the knife's circle and every knife made from it.
    drawn: f32,
    scale: f32,
    /// Frames to the next knife: from a knife the case or the controller made (Skill Duration
    /// stretched), and from one Alarm_10 made.
    every: u32,
    plain: u32,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Self {
        let chance = |node: &str| tree.proc(node, "").map_or(0., |(chance, _)| chance);
        // L0x3b4 rolls Blunt Cleaver's stun before L0x3b8 rolls Meat Skewer.
        if tree.learned(CLEAVER) {
            fate.split(chance(CLEAVER));
        }
        let skewer = if tree.learned(SKEWER) {
            fate.split(chance(SKEWER))[0]
        } else {
            0.
        };
        let area = tree.own(ENCASED, "area_of_effect") + tree.own(HOARDER, "area_of_effect");
        let drawn = 1. + area * PERCENT;
        let stretch = f64::from(tree.mods.duration_pct) / 100.;
        Self {
            tree,
            dummy,
            cursor: [dummy[0], -TARGET_ABOVE],
            aim,
            skewer,
            weighs: fate.weighs(),
            share: 1. - tree.mods.elemental,
            drawn,
            scale: drawn + tree.mods.size_bonus,
            every: every(stretch),
            plain: every(0.),
            stretch,
        }
    }

    fn count(&self, node: &str) -> u32 {
        self.tree.own(node, "projectile_count").round().max(0.) as u32
    }

    /// The knives: Tidal Knives' 3 + r further ones half a width apart along the aim (L0x3e9,
    /// Alarm_10 L3-L0x1c), each followed by Impaling Horde's r more on its spot (L0x3e8, Alarm_10
    /// L0x1f-L0x32): knife k's wave j is the (k + j)-th generation.
    fn knives(&self) -> Vec<Spawn> {
        let tidal = if self.tree.learned(TIDAL) {
            self.count(TIDAL)
        } else {
            0
        };
        let waves = 1 + self.count(HORDE);
        let step = KNIFE_WIDTH / 2. * self.scale;
        (0..=tidal)
            .flat_map(|k| {
                let at = along(self.cursor, self.aim, step * k as f32);
                let made = |j: u32| generation(k + j, self.every, self.plain);
                let frames: Vec<u32> = (0..waves).map(made).collect();
                let first = (k == 0).then(|| self.visual(&[(0, at)], self.drawn));
                let later = frames.iter().filter(|&&f| f > 0).map(|&f| (f, at));
                let later: Vec<(u32, [f32; 2])> = later.collect();
                let rest = (!later.is_empty()).then(|| self.visual(&later, self.scale));
                let spots: Vec<(u32, [f32; 2])> = frames.iter().map(|&f| (f, at)).collect();
                let knife = self.knife(&spots, false);
                [Some(knife), first, rest].into_iter().flatten()
            })
            .collect()
    }

    /// Knives made at `spots` (frame, place), each one deadly Step; a controller's are made in
    /// its Step and run a Step behind.
    fn knife(&self, spots: &[(u32, [f32; 2])], step_made: bool) -> Spawn {
        let (active_from, deadly) = if step_made {
            (Some(STEP_MADE_ACTIVE), STEP_MADE_DEADLY)
        } else {
            (None, KNIFE_DEADLY)
        };
        Spawn {
            object: KNIFE.into(),
            layout: placed(spots),
            active_from,
            deadly: Some(deadly),
            life: Some(self.every),
            scale: unless_one(self.scale).map(|s| [s; 2]),
            share: unless_one(self.share),
            procs: self.procs(self.share, ALL),
            ..Spawn::default()
        }
    }

    /// The visual knives of knives made at `spots`, laid out by a sprite `scale` wide.
    fn visual(&self, spots: &[(u32, [f32; 2])], scale: f32) -> Spawn {
        let shown = spots.iter().map(|&(frame, at)| (frame + VISUAL_DELAY, at));
        Spawn {
            object: VISUAL.into(),
            layout: placed(&shown.collect::<Vec<_>>()),
            ability: true,
            scale: Some([scale; 2]),
            life: Some(VISUAL_LIFE),
            ..Spawn::default()
        }
    }

    /// The case's ground indicator at the cursor (L0x3f7), as wide as the knife's circle.
    fn ground(&self) -> Spawn {
        Spawn {
            object: GROUND.into(),
            layout: placed(&[(0, self.cursor)]),
            ability: true,
            scale: Some([KNIFE_WIDTH * self.scale / GROUND_WIDTH; 2]),
            life: Some(0),
            fade: GROUND_FADE,
            ..Spawn::default()
        }
    }

    /// A proc's chance and the share its object deals: at its odds, every hit makes it at the
    /// chance's share.
    fn odds(&self, chance: f32, share: f32) -> (f32, f32) {
        if self.weighs {
            (1., share * chance)
        } else {
            (chance, share)
        }
    }

    /// What a hit of a carrier dealing `share` and holding `held` makes, in collision order
    /// (L0x3d8-L0x3de: 843 before 842); what each makes holds the other effect, not its own.
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if held.skewer && self.skewer > 0. {
            let rest = Held {
                skewer: false,
                ..held
            };
            procs.push(rolled(1., self.impale(share * self.skewer, rest)));
        }
        if let Some((chance, damage)) = self.tree.proc(CHAINING, "physical_skill_damage")
            && held.chaining
        {
            let rest = Held {
                chaining: false,
                ..held
            };
            let grown = share * (1. + damage * PERCENT);
            let (chance, part) = self.odds(chance, grown);
            procs.push(rolled(chance, self.chain(part, rest)));
        }
        procs
    }

    /// Meat Skewer's impale on the enemy, dealing `share` each tick.
    fn impale(&self, share: f32, held: Held) -> Spawn {
        Spawn {
            object: IMPALE.into(),
            at_enemy: true,
            active_from: Some(STEP_MADE_ACTIVE),
            scale: Some(IMPALE_SCALE),
            grow: Some(Grow {
                step: IMPALE_GROW,
                max: Some(1.),
                ..Grow::default()
            }),
            tick: IMPALE_TICK,
            life: Some(IMPALE_LIFE),
            fade: IMPALE_FADE,
            shrink: IMPALE_GROW,
            share: Some(share),
            procs: self.procs(share, held),
            ..Spawn::default()
        }
    }

    /// Sudden Chaining's chain from the player at the dummy, dealing `share`.
    fn chain(&self, share: f32, held: Held) -> Spawn {
        let life = damage_life(CHAIN_TIMER * SECOND, self.stretch) - 1;
        Spawn {
            object: CHAIN.into(),
            at_player: true,
            orbit: Some(flight(
                [0.; 2],
                toward([0.; 2], self.dummy),
                CHAIN_SPEED,
                CHAIN_STILL,
            )),
            active_from: Some(STEP_MADE_ACTIVE),
            life: Some(life),
            share: Some(share),
            procs: self.procs(share, held),
            ..Spawn::default()
        }
    }

    /// Knifehoarder: the controller and `drops` of its knives on the dummy, 61 frames apart from
    /// its first Step, each followed by Impaling Horde's waves; none past 300 px.
    fn hoard(&self, drops: u32) -> Vec<Spawn> {
        let controller = Spawn {
            object: HOARD.into(),
            ability: true,
            scale: Some([0.; 2]),
            life: Some(HOARD_EVERY * drops),
            ..Spawn::default()
        };
        if self.dummy[0].hypot(self.dummy[1]) >= HOARD_REACH {
            return vec![controller];
        }
        let drop_at = |p: u32| HOARD_EVERY * p;
        let dropped: Vec<(u32, [f32; 2])> =
            (0..drops).map(|p| (drop_at(p) + 1, self.dummy)).collect();
        let waves = self.count(HORDE);
        let repeat = move |p: u32, j: u32| drop_at(p) + generation(j, self.every, self.plain);
        let repeats: Vec<(u32, [f32; 2])> = (0..drops)
            .flat_map(|p| (1..=waves).map(move |j| (repeat(p, j), self.dummy)))
            .collect();
        let shown: Vec<(u32, [f32; 2])> = dropped
            .iter()
            .map(|&(f, at)| (f - VISUAL_DELAY, at))
            .collect();
        let mut spawns = vec![
            controller,
            self.knife(&dropped, true),
            self.visual(&shown, self.drawn),
        ];
        if !repeats.is_empty() {
            spawns.push(self.knife(&repeats, false));
            spawns.push(self.visual(&repeats, self.scale));
        }
        spawns
    }
}

/// One instance at each (frame, place) of `spots`.
fn placed(spots: &[(u32, [f32; 2])]) -> Vec<Placement> {
    let place = |&(frame, offset): &(u32, [f32; 2])| Placement { frame, offset };
    spots.iter().map(place).collect()
}

/// `value` unless it is 1, the spawn's default.
fn unless_one(value: f32) -> Option<f32> {
    (value != 1.).then_some(value)
}

/// A proc of `chance` a hit making `spawn`, on every hit of its object.
fn rolled(chance: f32, spawn: Spawn) -> Proc {
    Proc {
        chance,
        spawn,
        pull: None,
        once: false,
    }
}

#[cfg(test)]
#[path = "submerged_knives_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "submerged_knives_tests.rs"]
mod tests;
