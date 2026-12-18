//! Butcher's Furious Strike: TalentsButcher case 363 (Sep 16 exe 0x1467cf390) fills the player's
//! projEffect slots, draws the slash and attackClasses swings the weapon (melee::strike). The
//! swing's hit runs ProjectileCollision00Skills case 1025, a stack of rabies (buff 41) on the
//! enemy, then ProjectileCollision21Butcher (0x145275f50): Flames of Fury's cinders, one per stack,
//! which land and burn 44-103 px from the enemy (case 831), and Spread the Word's flies circling
//! the player (case 829). Mediocre Unit (828) and The Absolute Unit (832) need Holy or Unholy Form,
//! which the preview leaves down; Consumed by Hatred (830) and Flames of Fury's Firenova need more
//! stacks than EnemyAddBuff ever piles up.
use super::jotunn::{self, flight};
use super::pyro::sure;
use super::{Tree, melee};
use crate::skill_effects::{Dice, Orbit, Proc};
use crate::skill_sim::{self, Fall, Grow, Spawn};

const SKILL: &str = "furious_strike";
const REACH: &str = "furious_reach";
const UPPERCUT: &str = "blade_uppercut";
const FEVER: &str = "serious_fever";
const SPREAD: &str = "spread_the_word";
const FLAMES: &str = "flames_of_fury";
const SICK: &str = "sick_to_the_core";
/// Casts replayed: a turn piles up the most rabies stacks granted ranks allow (3 + 2 × (2 + 6))
/// and shows the rolls' odds.
pub(super) const CASTS: u64 = 20;
/// zpm1: the case turns a node's percent into a share (L0xc2-L0xe0).
const PERCENT: f32 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
const FULL_TURN: f32 = 360.;

/// L0xae: [1026] = 3 stacks before Serious Fever's and Sick to the Core's 2 + r (L0xc4, L0xdb).
/// PC00Skills case 1025 (0x14508d3e3) adds a stack a hit for 5 s; EnemyAddBuff (0x141855cb0)
/// L0x16-L0x1b counts up only while under [1026] and clamps to it.
const STACKS: u32 = 3;
/// PC21 case 831 L0xd2-L0xe0: a Butcher_Furious_Strike_Cinder_obj per stack at the enemy, flying
/// irandom(64) + 48 px along irandom(360) (L0xd4-L0xdb; the Aug 25 exe adds the 48 as well).
const CINDER: &str = "Butcher_Furious_Strike_Cinder_obj";
const CINDER_NEAREST: f32 = 48.;
const CINDER_SPREAD: u32 = 64;
/// Cinder (Player_Ability_Parent_obj child) Create_0 L3-L6: yy 12, zSpeed 4, gravityPower 0.25;
/// StepAbilityParentGravity takes the gravity off the speed, then adds it, each Step from its
/// first. Alarm_0 (alarm[0] = 2) aims it from where that first Step left it: deltaSpeed =
/// distance / ((zSpeed + sqrt(zSpeed² + 2 × gravity × yy)) / gravity), its speed from the next
/// Begin Step, so it moves 31 times and lands (Step_0 L5, yy <= 0) in its 34th Step.
const CINDER_HEIGHT: f32 = 12.;
const CINDER_RISE: f32 = 4.;
const CINDER_GRAVITY: f32 = 0.25;
const CINDER_STILL: u32 = 3;
/// Cinder Step_0 L6-L0xf: a Butcher_Furious_Strike_Cinder_Flame_obj where it lands, 0.85 big, its
/// damage[3] and a 2 s destroyTimer. Flame Create_0 L9: tick_frequency 0.5 s; Alarm_0 (a frame
/// on) shows it 0.05 big and Step_0 L0x1a-L0x21 grows it 0.075 a frame to maxScale; Alarm_10
/// starts the fade, which takes 0.05 alpha a frame off (L0x15-L0x17), deadly all along.
const FLAME: &str = "Butcher_Furious_Strike_Cinder_Flame_obj";
const FLAME_MAX: f32 = 0.85;
const FLAME_TIMER: f64 = 2.;
const FLAME_TICK: f32 = 30.;
const FLAME_START: f32 = 0.05;
const FLAME_GROW: f32 = 0.075;
const FLAME_FADE: u32 = 20;
/// PC21 case 829 L0x15d-L0x16b: a lucky hit makes 5 Butcher_Furious_Strike_Fly_obj at the player,
/// orbitAngle the carrier's direction + 72° × i. Fly Create_0: orbitRadius 32, orbit_speed 5,
/// destroyTimer 3 s, shown from Alarm_2 (a frame on); made in the swing's Step, it sits on its
/// creation point until the Orbit_Parent_obj Step places it. With no Step_0 of its own it runs
/// Orbit_Parent_obj's, whose wrap (L0x16-L0x19) sets singleHitListClear after event_inherited.
const FLY: &str = "Butcher_Furious_Strike_Fly_obj";
const FLIES: u32 = 5;
const FLY_RADIUS: f32 = 32.;
const FLY_TURN: f32 = 5.;
const FLY_TIMER: f64 = 3.;
const FLY_PLACED: u32 = 2;
/// What makes the flies together on the hit: unseen, it ends as it is made.
const UNSEEN: &str = "Draw_Player_Buff_obj";

/// What one cast rolls: Blade Uppercut's lucky cast and the cinders' landing spots.
#[derive(Clone, Debug)]
pub(super) struct Rolls {
    /// Weight of Blade Uppercut's lucky cast (L0xcd): 1 or 0 rolled, its chance laid out at its
    /// odds.
    pub uppercut: f32,
    /// Each cinder's irandom(64) and irandom(360).
    pub spots: Vec<[u32; 2]>,
}

impl Rolls {
    /// The cast's rolls drawn from `dice`: Blade Uppercut's chance, then each cinder's spot.
    pub(super) fn rolled(tree: &Tree, dice: &mut Dice) -> Self {
        let uppercut = match tree.proc(UPPERCUT, "") {
            Some((chance, _)) if dice.roll(chance) => 1.,
            _ => 0.,
        };
        let spot = |dice: &mut Dice| [irandom(dice, CINDER_SPREAD), irandom(dice, 360)];
        let spots = (0..cinders(tree)).map(|_| spot(dice)).collect();
        Self { uppercut, spots }
    }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(
        spawns,
        tree,
        &Rolls::rolled(tree, &mut Dice::of_cast(tree.cast)),
    )
}

/// The cast whose rolls came up as `rolls` says: the slash, then the swing with what its hit makes.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: &Rolls) -> Vec<Spawn> {
    let (Some(slash), Some(fx)) = (spawns.first(), skill_sim::skill(SKILL)) else {
        return spawns.to_vec();
    };
    let cast = Cast::new(tree, [fx.dummy, 0.], rolls);
    vec![slash.clone(), cast.strike()]
}

/// GameMaker's irandom(`bound`): 0 to `bound` alike.
fn irandom(dice: &mut Dice, bound: u32) -> u32 {
    ((dice.unit() * (bound + 1) as f32) as u32).min(bound)
}

/// [1026], the stacks the dummy can hold.
pub(super) fn cap(tree: &Tree) -> u32 {
    let more = |node: &str| tree.own(node, "max_skill_stacks").round().max(0.) as u32;
    STACKS + more(FEVER) + more(SICK)
}

/// The stacks the dummy holds once this cast's hit lands: one a cast so far, up to the cap.
pub(super) fn stacks(tree: &Tree) -> u32 {
    let piled = u32::try_from(tree.cast.saturating_add(1)).unwrap_or(u32::MAX);
    piled.min(cap(tree))
}

/// Flames of Fury's cinders on the cast's hit: one per stack.
fn cinders(tree: &Tree) -> u32 {
    if tree.learned(FLAMES) {
        stacks(tree)
    } else {
        0
    }
}

/// Frames a cinder flies from Alarm_0 to the ground, as Alarm_0 works them out.
fn flight_frames() -> f32 {
    let rise = CINDER_RISE - CINDER_GRAVITY;
    let height = CINDER_HEIGHT + rise;
    (rise + (rise * rise + 2. * CINDER_GRAVITY * height).sqrt()) / CINDER_GRAVITY
}

/// One cast: the tree, its rolls, where the dummy stands and the swing's share of the hit.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    rolls: &'a Rolls,
    dummy: [f32; 2],
    share: f32,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], rolls: &'a Rolls) -> Self {
        Self {
            tree,
            rolls,
            dummy,
            share: 1. + rolls.uppercut * (lucky(tree) - 1.),
        }
    }

    fn stretch(&self) -> f64 {
        f64::from(self.tree.mods.duration_pct) / 100.
    }

    /// The swing, Furious Reach's [130] / 100 and the build's size added to its scale (L0xf7,
    /// LoadProjectileMeleeSettings), and what its hit makes.
    fn strike(&self) -> Spawn {
        let reach = self.tree.own(REACH, "skill_range") * PERCENT;
        let spots = self.rolls.spots.iter().take(cinders(self.tree) as usize);
        let cinders = spots.map(|&spot| sure(self.cinder(spot)));
        Spawn {
            share: (self.share != 1.).then_some(self.share),
            procs: cinders.chain(self.flies()).collect(),
            ..melee::strike(1. + reach + self.tree.mods.size_bonus)
        }
    }

    /// A cinder flying from the enemy to `far` + 48 px along `turn`°, leaving its flame there.
    fn cinder(&self, [far, turn]: [u32; 2]) -> Spawn {
        let distance = CINDER_NEAREST + far as f32;
        let rise = CINDER_RISE - CINDER_GRAVITY;
        Spawn {
            object: CINDER.into(),
            at_enemy: true,
            ability: true,
            orbit: Some(flight(
                self.dummy,
                turn as f32,
                distance / flight_frames(),
                CINDER_STILL,
            )),
            fall: Some(Fall {
                height: CINDER_HEIGHT + rise,
                height_step: 0.,
                z_speed: rise,
                gravity: CINDER_GRAVITY,
            }),
            on_end: vec![self.flame()],
            ..Spawn::default()
        }
    }

    /// A cinder's flame, dealing floor(damage[0] × [831][0]) a tick, [831][0] = 25 % × rank of the
    /// swing's physical part; the build's size adds to its maxScale.
    fn flame(&self) -> Spawn {
        let part = self.tree.own(FLAMES, "of_total_damage") * PERCENT;
        let physical = 1. - self.tree.mods.elemental;
        Spawn {
            object: FLAME.into(),
            scale: Some([FLAME_START + FLAME_GROW; 2]),
            grow: Some(Grow {
                step: FLAME_GROW,
                max: Some(FLAME_MAX + self.tree.mods.size_bonus),
                ..Grow::default()
            }),
            tick: FLAME_TICK,
            life: Some(jotunn::damage_timer_out(
                FLAME_TIMER * SECOND,
                self.stretch(),
            )),
            fade: FLAME_FADE,
            share: Some(part * physical * self.share),
            ..Spawn::default()
        }
    }

    /// Spread the Word's lucky hit: 5 flies circling the player with the swing's damage.
    fn flies(&self) -> Option<Proc> {
        let (chance, _) = self.tree.proc(SPREAD, "")?;
        let life = jotunn::damage_life(FLY_TIMER * SECOND, self.stretch());
        let fly = |i: u32| Spawn {
            object: FLY.into(),
            orbit: Some(Orbit {
                radius: FLY_RADIUS,
                speed: FLY_TURN,
                from: FLY_PLACED,
                at: FULL_TURN / FLIES as f32 * i as f32,
                wraps: true,
                late: true,
                ..Orbit::CIRCLE
            }),
            life: Some(life),
            share: (self.share != 1.).then_some(self.share),
            ..Spawn::default()
        };
        let swarm = Spawn {
            object: UNSEEN.into(),
            ability: true,
            scale: Some([0., 0.]),
            life: Some(0),
            on_end: (0..FLIES).map(fly).collect(),
            ..Spawn::default()
        };
        Some(Proc {
            chance,
            ..sure(swarm)
        })
    }
}

/// The swing's share on Blade Uppercut's lucky cast: 0.5r joins the pool P that scales only the
/// raw weapon bonus B (L0xce, L0xe4: W × (1 + B × (1 + P) / 100)), so the weapon part grows by the
/// weapon bonus's share of it × 0.5r / (1 + P).
fn lucky(tree: &Tree) -> f32 {
    let Some((_, bonus)) = tree.proc(UPPERCUT, "subtree_damage_on_proc") else {
        return 1.;
    };
    let pool = 1. + tree.stat("subtree_damage") * PERCENT;
    let weapon = 1. - tree.mods.elemental;
    1. + weapon * tree.mods.weapon_bonus * bonus * PERCENT / pool
}

#[cfg(test)]
#[path = "furious_strike_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "furious_strike_tests.rs"]
mod tests;
