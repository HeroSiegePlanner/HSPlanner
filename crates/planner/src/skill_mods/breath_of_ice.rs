//! Jotunn's Breath of Ice: TalentsJotunn case 327 (Sep 16 exe) rolls the cast, lays Ice Skating's
//! plates and makes 1 + Frosted Throat breaths fanned 20° apart; Breath_of_Ice_obj Step_0 grows
//! and fades them; ProjectileCollision18Jotunn turns their hits into cascades (797), pulls (798)
//! and Frost Charged avalanches (799).
use super::{Tree, jotunn};
use crate::hitbox;
use crate::skill_effects::{Dice, Frostbite, Proc, Pull, Stacks};
use crate::skill_motion::Trail;
use crate::skill_sim::{self, Grow, Spawn};

const SKILL: &str = "breath_of_ice";
const GASP: &str = "expansive_gasp";
const IRONFROST: &str = "ironfrost_lungs";
const SKATING: &str = "ice_skating";
const FROSTBOURNE: &str = "frostbourne_winds";
const CASCADING: &str = "cascading_exhale";
const VACUUMING: &str = "vacuuming_inhale";
const LUNGS: &str = "frostbitten_lungs";
const CHARGED: &str = "frost_charged_breath";
const CONTROL: &str = "absolute_control";
const THROAT: &str = "frosted_throat";
/// Casts replayed: enough breath hits for an avalanche at the most Frost Charged stacks (6 × 5).
pub(super) const CASTS: u64 = 16;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;
/// Step_0 L0x11-L0x13: the fade takes 0.2 a frame off the height and ends it at 0 or below.
const FADE_SHRINK: f64 = 0.2;
/// Case 327 L0xb8-L0xb9: tick_frequency = 0.5 s × (1 − Frostbitten Lungs' rate), else none.
const TICK: f32 = 30.;
/// PC18 798 L0x44: TalentPullMonster pulls the enemy for 1 s toward a point 16 px from the breath.
const PULL: Pull = Pull {
    frames: 60,
    beyond: 16.,
    at: None,
};
/// Case 327 L0xdb and Skating_obj Step_0 L0x16-L0x24: the first plate 50 px in front of the
/// player; once its numbTimer (0.25 s) runs out each lays the next 50 px on, numb (4) times.
const PLATE: &str = "Jotunn_Breath_of_Ice_Skating_obj";
const PLATE_OUT: f32 = 50.;
const PLATE_EVERY: u32 = 15;
const PLATES_AFTER: u32 = 4;
/// Skating_obj Create_0 L7-L0xd and Step_0 L5-L0x12: tick_frequency 0.4 s; once activateTimer
/// (1.5 s) runs out it loses 0.005 scale and alpha a frame until the alpha is gone (200 frames).
/// The fade's 2-frame delay comes off the 90 frames it waits.
const PLATE_TICK: f32 = 24.;
const PLATE_LIFE: u32 = 90 - FADE_DELAY;
const PLATE_FADE: u32 = 200;
const PLATE_SHRINK: f32 = 0.005;
/// A frostbite lasts a second after the hit that leaves it, the engine's ailment uptime.
const FROSTBITE_FRAMES: u32 = 60;

/// What a cast rolls before its objects exist (case 327 L0xa9, L0xb2), each roll its own draw.
pub(super) struct Rolls {
    pull: bool,
    skating: bool,
}

/// The cast's rolls, `roll` deciding each node's from its chance.
pub(super) fn rolls(tree: &Tree, mut roll: impl FnMut(&str, f32) -> bool) -> Rolls {
    let mut lucky = |node: &str| {
        tree.proc(node, "")
            .is_some_and(|(chance, _)| roll(node, chance))
    };
    let pull = lucky(VACUUMING);
    let skating = lucky(SKATING);
    Rolls { pull, skating }
}

/// The rolls the cast's own dice make.
fn dealt(tree: &Tree) -> Rolls {
    let mut dice = Dice::of_cast(tree.cast);
    rolls(tree, |_, chance| dice.roll(chance))
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &dealt(tree), stacks_before(spawns, tree))
}

/// The cast's spawns, `from` Frost Charged stacks left by the casts before it.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: &Rolls, from: u32) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let cast = Cast {
        tree,
        rolls,
        base,
        from,
    };
    let plates = rolls.skating.then(|| cast.plates());
    std::iter::once(cast.volley()).chain(plates).collect()
}

/// Frost Charged stacks the turn's earlier casts left on the dummy, in cycles of maxStacks and
/// the avalanche's hit.
fn stacks_before(spawns: &[Spawn], tree: &Tree) -> u32 {
    let Some(max) = max_stacks(tree) else {
        return 0;
    };
    let (Some(fx), Some(hitbox)) = (skill_sim::skill(SKILL), hitbox::skill(SKILL)) else {
        return 0;
    };
    let piled = (0..tree.cast).map(|n| {
        let earlier = Tree {
            nodes: tree.nodes,
            mods: tree.mods,
            cast: n,
        };
        let spawns = cast(spawns, &earlier, &dealt(&earlier), 0);
        skill_sim::replay_use(fx, hitbox, &spawns, 1, n)
            .effects
            .stacks
    });
    piled.sum::<u32>() % (max + 1)
}

/// Case 327 L0xbd: Frost Charged's maxStacks, when learned.
fn max_stacks(tree: &Tree) -> Option<u32> {
    let stacks = tree.own(CHARGED, "max_skill_stacks").round() as u32;
    (tree.learned(CHARGED) && stacks > 0).then_some(stacks)
}

/// Step_0 L0x11-L0x13: frames the fade takes off a `height` 0.2 at a time, in GameMaker's doubles.
fn fade_frames(height: f64) -> u32 {
    let (mut left, mut frames) = (height, 0);
    while left > 0. {
        left -= FADE_SHRINK;
        frames += 1;
    }
    frames
}

/// One cast: its rolls, the base breath and the Frost Charged stacks it starts with.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    rolls: &'a Rolls,
    base: &'a Spawn,
    from: u32,
}

impl Cast<'_> {
    /// A node's own stat as a share.
    fn part(&self, node: &str, key: &str) -> f64 {
        f64::from(self.tree.own(node, key)) / 100.
    }

    /// L0xc5, L0xe8-L0xec: 1 + Frosted Throat breaths, 20° apart about the aim (the fan's own).
    fn volley(&self) -> Spawn {
        let extra = self.tree.own(THROAT, "projectile_count").round() as u32;
        Spawn {
            extra,
            ..self.breath()
        }
    }

    /// destroyTimer: case 327 L0xcb's 0.5 s × (1 + `durations`), what is left of it at Alarm_11
    /// stretched by the build's Skill Duration.
    fn life(&self, durations: f64) -> u32 {
        let timer = f64::from(self.base.life.unwrap_or(0));
        let stretch = f64::from(self.tree.mods.duration_pct) / 100.;
        jotunn::damage_timer_out(timer + timer * durations, stretch)
    }

    /// The cast's breath (L0xef-L0x107): Expansive Gasp's scalePower and Absolute Control's
    /// lengthPower speed up Step_0's growth and raise maxScale (L0xcc); the two lungs lengthen it
    /// (L0x9d, L0xba) and Frostbitten Lungs gives it a tick.
    fn breath(&self) -> Spawn {
        let scale_power = self.part(GASP, "area_of_effect");
        let both = 1. + scale_power + self.part(CONTROL, "skill_range");
        let grow = self.base.grow.unwrap_or_default();
        let grow = Grow {
            step: (f64::from(grow.step) * both) as f32,
            y_step: grow
                .y_step
                .map(|y| (f64::from(y) * (1. + scale_power)) as f32),
            max: (grow.max).map(|max| (f64::from(max) * both) as f32 + self.tree.mods.size_bonus),
            ..grow
        };
        let durations = self.part(IRONFROST, "skill_duration") + self.part(LUNGS, "skill_duration");
        let life = self.life(durations);
        Spawn {
            life: Some(life),
            fade: fade_frames(self.grown_height(grow, life)),
            grow: Some(grow),
            tick: self.tick(),
            procs: self.carried(),
            frostbite: self.frostbite(1.),
            pull: self.rolls.pull.then_some(PULL),
            ..self.base.clone()
        }
    }

    /// Step_0 L0xc-L0xe: the height it grew to by its fade, a step a frame while its width was
    /// under maxScale.
    fn grown_height(&self, grow: Grow, life: u32) -> f64 {
        let [width, height] = self.base.scale.unwrap_or([1.; 2]).map(f64::from);
        let (step, y_step) = (f64::from(grow.step), f64::from(grow.y_step.unwrap_or(0.)));
        let max = grow.max.map_or(f64::INFINITY, f64::from);
        let steps = (0..life + FADE_DELAY - 1).scan(width, |width, _| {
            let under = *width < max;
            *width += step;
            under.then_some(())
        });
        steps.fold(height, |height, ()| height + y_step)
    }

    /// L0xb9: Frostbitten Lungs' tick.
    fn tick(&self) -> f32 {
        if !self.tree.learned(LUNGS) {
            return 0.;
        }
        TICK * (1. - self.tree.own(LUNGS, "faster_cast_rate") / 100.)
    }

    /// Frostbourne Winds' frostbite (L0xa5-L0xa6, projEffect 35), rolled once a cast: the cast's
    /// hit × its share, `per` of it on a carrier that deals the hit 1 / `per` times.
    fn frostbite(&self, per: f32) -> Option<Frostbite> {
        let (chance, _) = self.tree.proc(FROSTBOURNE, "")?;
        Some(Frostbite {
            chance,
            share: self.tree.applies(FROSTBOURNE, "frostbite") / 100. * per,
            lasts: FROSTBITE_FRAMES,
        })
    }

    /// A breath's procs in its collision list's order: its cascade, then the Frost Charged stack.
    fn carried(&self) -> Vec<Proc> {
        let cascade = self.cascade();
        cascade.into_iter().chain(self.charged()).collect()
    }

    /// PC18 797 L0x84-L0xa1: only a Breath_of_Ice_obj rolls it, on its first hit, and the roll
    /// zeroes it; a lucky one makes a breath at the enemy turned to its 2nd-nearest enemy (the
    /// dummy itself: 0°). It inherits scalePower but keeps Create_0's 0.5 s destroyTimer and the
    /// parent's maxScale 0 and tick_frequency 0, so it never grows nor ticks. InheritModifiers
    /// (L0x9e) replaces its collision list with the carrier's effects but 797: it stacks Frost
    /// Charged but never cascades again, though L0x9a copies 797's chance.
    fn cascade(&self) -> Option<Proc> {
        let (chance, _) = self.tree.proc(CASCADING, "of_total_damage")?;
        let grow = self.base.grow.map(|grow| Grow {
            max: Some(0.),
            ..grow
        });
        let height = self.base.scale.map_or(1., |[_, y]| f64::from(y));
        let breath = Spawn {
            at_enemy: true,
            offset: 0.,
            grow,
            life: Some(self.life(0.)),
            fade: fade_frames(height),
            procs: self.charged().into_iter().collect(),
            frostbite: self.frostbite(1.),
            ..self.base.clone()
        };
        Some(Proc {
            chance,
            spawn: breath,
            pull: None,
            once: true,
        })
    }

    /// PC18 799 L99-L0x80, never zeroed: each hit adds a stack of enemy buff 77; the hit that
    /// finds maxStacks makes a Jotunn_Avalanche_obj on the enemy, 1 + value big, dealing the hit ×
    /// maxStacks, and removes the buff. It inherits the carrier's frostbite.
    fn charged(&self) -> Option<Proc> {
        let max = max_stacks(self.tree)?;
        let size = 1. + self.tree.own(CHARGED, "area_of_effect") / 100.;
        let times = max as f32;
        let avalanche = Spawn {
            at_enemy: true,
            share: Some(times),
            frostbite: self.frostbite(1. / times),
            stacks: Some(Stacks {
                max,
                from: self.from,
            }),
            ..jotunn::avalanche(size)
        };
        Some(Proc {
            chance: 1.,
            spawn: avalanche,
            pull: None,
            once: false,
        })
    }

    /// Case 327 L0xda-L0xe3 and Skating_obj Step_0: the plates, each dealing Ice Skating's share
    /// (L0xb3, L0xe0) with no other effect but its slow.
    fn plates(&self) -> Spawn {
        let share = self
            .tree
            .proc(SKATING, "of_total_damage")
            .map_or(0., |(_, value)| value / 100.);
        let plate = |trail: Option<Box<Trail>>| Spawn {
            object: PLATE.into(),
            share: Some(share),
            tick: PLATE_TICK,
            life: Some(PLATE_LIFE),
            fade: PLATE_FADE,
            shrink: PLATE_SHRINK,
            trail,
            ..Spawn::default()
        };
        let next = (0..PLATES_AFTER).fold(None, |next, _| {
            let laid = Spawn {
                turn: Some(0.),
                offset: PLATE_OUT,
                ..plate(next)
            };
            Some(Box::new(Trail {
                every: u32::MAX,
                first: PLATE_EVERY,
                gap: 0.,
                spawn: laid,
                next: None,
            }))
        });
        Spawn {
            offset: PLATE_OUT,
            ..plate(next)
        }
    }
}

#[cfg(test)]
#[path = "breath_of_ice_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "breath_of_ice_tests.rs"]
mod tests;
