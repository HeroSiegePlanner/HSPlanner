//! Demonspawn's Blood Surge: talent case 215 (Sep 16 exe 0x146538c27) makes a
//! Demonspawn_Blood_Surge_obj stuck 8 px out from the player along the aim, two turning apart
//! with Blood Line, or with Unlimited Power a Demonspawn_Blood_Surge_Unlimited_Power_obj flying
//! along the aim that makes Demonspawn_Blood_Surge_Orb_obj beams turned to the enemy.
use super::Tree;
use super::jotunn::{ability_last, along, flight};
use crate::skill_effects::{Drift, Orbit};
use crate::skill_orbit::Toward;
use crate::skill_sim::{self, Grow, Spawn};

const SKILL: &str = "blood_surge";
const WIDE: &str = "wide_veins";
const CELLS: &str = "white_blood_cells";
const HEMATOPOIESIS: &str = "hematopoiesis";
const CHANNEL: &str = "channeling_surge";
const LINE: &str = "blood_line";
const POWER: &str = "unlimited_power";
/// tal_frequency, which the planner keeps as faster_cast_rate.
const FREQUENCY: &str = "faster_cast_rate";
const PERCENT: f64 = 0.01;
const SECOND: f64 = 60.;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
pub(super) const BEAM: &str = "Demonspawn_Blood_Surge_obj";
pub(super) const CHILD: &str = "Demonspawn_Blood_Surge_Orb_obj";
pub(super) const ORB: &str = "Demonspawn_Blood_Surge_Unlimited_Power_obj";
/// Beam Create_0: 2 wide and 0.35 high. Step_0 L0x28-L0x30, after its hit check, grows it
/// 0.125 × 0.075 maxScale while narrower than 3.5 maxScale, then counts durationTimer down, then
/// thins it 0.05 maxScale a Step and destroys it at 0.
const START: [f64; 2] = [2., 0.35];
const WIDEN: f64 = 0.125;
const THICKEN: f64 = 0.075;
const WIDEST: f64 = 3.5;
const THIN: f64 = 0.05;
/// A size bonus under −90 % would never thin a beam out.
const LEAST_SCALE: f64 = 0.1;
/// Case 215 L0x3b7-L0x3b8, L0x41b: durationTimer 0.5 s, a hit every 0.75 s, at most every 0.1 s.
const DURATION: f64 = 30.;
const TICK: f64 = 45.;
const MIN_TICK: f64 = 6.;
/// Step_0 L0x10-L0x11: 8 px out from the player along its turn.
const OUT: f32 = 8.;
/// L0x40f, L0x42a-L0x42c: Blood Line's two beams start 10° off the aim and turn 3° a Step out to
/// 90° off it, with a durationTimer of 1.
const LINE_START: f32 = 10.;
const LINE_TURN: f32 = 3.;
const LINE_STOP: f32 = 90.;
const LINE_DURATION: f64 = 1.;
/// L0x3e7-L0x3ea: a channelled beam never ends (durationTimer −666) and hits every 0.25 s until
/// a recast switches it off; the preview holds it 4 s.
const CHANNEL_TICK: f64 = 15.;
const CHANNEL_SHOWN: u32 = 240;
/// Unlimited Power's orb (Create_0): destroyTimer 2 s, 3 px a Step, 0.25 big growing 0.05 a Step
/// to maxScale; its surgeTimer makes a child at 0.1 s, then every 0.75 s × (1 − frequency).
const ORB_TIMER: f64 = 2.;
const ORB_SPEED: f32 = 3.;
const ORB_START: f32 = 0.25;
const ORB_GROW: f32 = 0.05;
const FIRST_SURGE: f64 = 6.;
const SURGE: f64 = 45.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.])
}

/// The cast with the dummy at `dummy`, aimed along +x.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2]) -> Vec<Spawn> {
    aimed(tree, dummy, AIM)
}

/// The cast aimed `aim` degrees: a beam, or the orb, for each direction of the case's loop
/// (L0x40a-L0x45a).
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32) -> Vec<Spawn> {
    let cast = Cast::new(tree);
    let lines: Vec<(f32, f32)> = if tree.learned(LINE) {
        vec![(aim - LINE_START, -1.), (aim + LINE_START, 1.)]
    } else {
        vec![(aim, 0.)]
    };
    if tree.learned(POWER) {
        let orbs = lines.iter().map(|&(heading, _)| cast.power(heading, dummy));
        return orbs.flatten().collect();
    }
    let beam = |&(heading, side): &(f32, f32)| cast.beam(heading, side, aim);
    lines.iter().map(beam).collect()
}

/// Frames a channelled beam is shown before the next use takes over, when the channel shapes
/// the use.
pub(super) fn held_frames(tree: &Tree) -> Option<u32> {
    let cast = Cast::new(tree);
    cast.channels()
        .then(|| phases(cast.scale, 0.)[0] + CHANNEL_SHOWN)
}

/// One cast: the tree and what the case's accumulators made of it.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    /// maxScale: 1 + Wide Veins' 15r % (L0x3fd) and the build's size bonus.
    scale: f64,
    /// Hematopoiesis' and Unlimited Power's 20r % and 15r % (L0x3e2, L0x3f7).
    frequency: f64,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>) -> Self {
        let share = |node: &str, key: &str| f64::from(tree.own(node, key)) * PERCENT;
        let scale = 1. + share(WIDE, "area_of_effect") + f64::from(tree.mods.size_bonus);
        Self {
            tree,
            scale: scale.max(LEAST_SCALE),
            frequency: share(HEMATOPOIESIS, FREQUENCY) + share(POWER, FREQUENCY),
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// Whether the use is one channelled beam: Blood Line's durationTimer and Unlimited Power's
    /// orb take the channel's place.
    fn channels(&self) -> bool {
        self.tree.learned(CHANNEL) && !self.tree.learned(LINE) && !self.tree.learned(POWER)
    }

    /// Frames between a beam's hits (L0x3ea, L0x3ff).
    fn tick(&self) -> f32 {
        let tick = if self.tree.learned(CHANNEL) {
            CHANNEL_TICK
        } else {
            TICK
        };
        (tick - tick * self.frequency).max(MIN_TICK) as f32
    }

    /// A beam heading `heading`, turning 3° a Step to `side` × 90° off `aim` with Blood Line.
    fn beam(&self, heading: f32, side: f32, aim: f32) -> Spawn {
        let steps = if self.channels() {
            [phases(self.scale, 0.)[0], CHANNEL_SHOWN, 1]
        } else if self.tree.learned(LINE) {
            phases(self.scale, LINE_DURATION)
        } else {
            let cells = f64::from(self.tree.own(CELLS, "skill_duration")) * PERCENT;
            phases(self.scale, DURATION + DURATION * cells)
        };
        let turn = side * LINE_TURN;
        Spawn {
            orbit: Some(Orbit {
                radius: OUT,
                speed: turn,
                at: heading - turn,
                from: 1,
                turns: true,
                stop: (side != 0.).then_some(aim + side * LINE_STOP),
                ..Orbit::CIRCLE
            }),
            ..self.grown(BEAM, steps, self.tick())
        }
    }

    /// A beam `[grow, hold, thin]` Steps long, hitting every `tick` frames. The game grows it
    /// after its hit check and the sim before, so its growth starts a Step back and its turn a
    /// turn back.
    fn grown(&self, object: &str, [grow, hold, thin]: [u32; 3], tick: f32) -> Spawn {
        let m = self.scale;
        Spawn {
            object: object.into(),
            scale: Some([
                (START[0] - WIDEN * m) as f32,
                (START[1] - THICKEN * m) as f32,
            ]),
            grow: Some(Grow {
                step: (WIDEN * m) as f32,
                y_step: Some((THICKEN * m) as f32),
                // Half a Step under the game's last width, so f32 sums stop on its Step.
                max: Some((START[0] + WIDEN * m * (f64::from(grow) - 0.5)) as f32),
                fade_y: true,
                ..Grow::default()
            }),
            life: Some(grow + hold),
            fade: thin.saturating_sub(1),
            shrink: (THIN * m) as f32,
            tick,
            ..Spawn::default()
        }
    }

    /// Unlimited Power's orb flying along `heading` and the beams it makes, each hitting the
    /// dummy once from where the orb is, turned to it every Step; the orb steps before them.
    /// Destroy_0's explosion is left out, ~200 px past the dummy and likely 0 damage.
    fn power(&self, heading: f32, dummy: [f32; 2]) -> Vec<Spawn> {
        let last = ability_last(ORB_TIMER * SECOND, self.stretch);
        let [grow, _, thin] = phases(self.scale, 0.);
        let step = along([0., 0.], heading, ORB_SPEED);
        let child = |made: u32| Spawn {
            frame: made,
            orbit: Some(Orbit {
                turns: true,
                toward: Some(Toward {
                    at: dummy,
                    reach: false,
                }),
                drift: Some(Drift {
                    from: along([0., 0.], heading, ORB_SPEED * (made - 1) as f32),
                    step,
                }),
                ..Orbit::CIRCLE
            }),
            ..self.grown(CHILD, [grow, 0, thin], 0.)
        };
        let orb = Spawn {
            object: ORB.into(),
            ability: true,
            orbit: Some(flight([0., 0.], heading, ORB_SPEED, 1)),
            scale: Some([ORB_START; 2]),
            grow: Some(Grow {
                step: ORB_GROW,
                max: Some(self.scale as f32),
                ..Grow::default()
            }),
            life: Some(last),
            ..Spawn::default()
        };
        let children = surges(self.frequency, last).into_iter().map(child);
        std::iter::once(orb).chain(children).collect()
    }
}

/// Steps a beam `scale` big grows, holds for a durationTimer of `timer` frames and thins out, as
/// its Step_0 counts them in doubles.
fn phases(scale: f64, timer: f64) -> [u32; 3] {
    let (mut wide, mut high, mut grow) = (START[0], START[1], 0);
    while wide < WIDEST * scale {
        wide += WIDEN * scale;
        high += THICKEN * scale;
        grow += 1;
    }
    let (mut left, mut hold) = (timer, 0);
    while left > 0. {
        left -= 1.;
        hold += 1;
    }
    let mut thin = 0;
    while high > 0. {
        high -= THIN * scale;
        thin += 1;
    }
    [grow, hold, thin]
}

/// The ages at which an orb living to `last` makes a beam (Step_0, after
/// playerAbilityParentStep): its surgeTimer counts down from 0.1 s and, reaching 0 in a Step,
/// restarts at 0.75 s × (1 − `frequency`); one that restarts at 0 or below never counts again.
/// The enemy within 400 px it also asks for is always the dummy.
pub(super) fn surges(frequency: f64, last: u32) -> Vec<u32> {
    let reset = SURGE - SURGE * frequency;
    let mut timer = FIRST_SURGE;
    let mut made = Vec::new();
    for age in 1..last {
        if timer > 0. {
            timer -= 1.;
            if timer <= 0. {
                timer = reset;
                made.push(age);
            }
        }
    }
    made
}

#[cfg(test)]
#[path = "blood_surge_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "blood_surge_tests.rs"]
mod tests;
