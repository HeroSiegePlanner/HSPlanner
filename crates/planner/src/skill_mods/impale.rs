//! Demonspawn's Impale: talent case 201 (Sep 16 exe 0x1465079a7) makes 1 + Hunger of the Demon's
//! r Demonspawn_Impale_Hitbox_obj (L0xc6-L0xc7, L0xec-L0xfe) at the cursor, fanned
//! atan(96k / dist) off its direction, 3 × (1 + area) big (L0xd8, L0x116-L0x117): Demonic
//! Effect's area and Spiked Fields' once-a-cast roll's (L0xaf, L0xc1-L0xc2). Each lands one hit
//! and its Alarm_0 rings it with spikes. Via Dolorosa makes them 8 px out (L0xd2) and their
//! Alarm_10 steps them on 3r times; Spear of Amaymon throws spears from 12 px out instead
//! (L0xd4-L0xd5, L0xfa-L0xfb). Each hit of an object holding [643] runs PC12 case 643: Hell's
//! Ascension's 1 big impale on the enemy, holding [644] but not [643]; of one holding [644] PC12
//! case 644: Impaling Flames on the enemy, holding neither.
use super::Tree;
use super::demonspawn::{explosion, odds, rolled, unless_one};
use super::flash_freeze::Fate;
use super::jotunn::{along, damage_life, flight};
use crate::skill_effects::{Dice, Proc};
use crate::skill_sim::{self, Fall, Grow, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "impale";
const DEMONIC: &str = "demonic_effect";
const SHARPENED: &str = "sharpened_bones";
const ASCENSION: &str = "hells_ascension";
const IMPALING: &str = "impaling_flames";
const SHATTERING: &str = "shattering_impale";
const SPIKED: &str = "spiked_fields";
const HUNGER: &str = "hunger_of_the_demon";
const VIA: &str = "via_dolorosa";
const AMAYMON: &str = "spear_of_amaymon";
/// Casts replayed, so the case's once-a-cast rolls show their odds.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
/// The aim of what starts at the player: the sim's +x.
const AIM: f32 = 0.;
/// L0x9c, L0xd8: the impales' scale before the size bonus, 3 × (1 + area).
const IMPALE_SCALE: f32 = 3.;
/// L0xdb, L0xf0-L0xf7: impale i of n turns atan(96 × (i − (n − 1) / 2) / dist) off the case's
/// direction.
const FAN_GAP: f32 = 96.;
/// L0xd2: Via Dolorosa's impales start 8 px out; L0xfa-L0xfb: a spear 12 px out.
const VIA_OUT: f32 = 8.;
const SPEAR_OUT: f32 = 12.;
/// Demonspawn_Impale_Hitbox_obj (1201), Create_0: destroyTimer 15, singleHit, deadly from the
/// parent's Alarm_11. With viaDolorosa left its Alarm_10 clears its hit list, deals 1 + 0.15r
/// more, grows 1 + 0.05r, moves 16 × its new scale on and sets destroyTimer 15 again: a step every
/// 16 frames, deadly from the frame it lands.
pub(super) const HITBOX: &str = "Demonspawn_Impale_Hitbox_obj";
const HITBOX_TIMER: f64 = 15.;
const STEP_EVERY: u32 = 16;
const STEP_OUT: f32 = 16.;
const STEP_ACTIVE: u32 = 0;
/// Alarm_0 (alarm[0] = 1 from Create_0 or Alarm_10): Visual_Effect_obj spikes in
/// ceil(sprite_width / 2 / 30) rings round it, Demonspawn_Impale_spr's 11 frames at 15 fps.
pub(super) const SPIKES: &str = "Visual_Effect_obj";
const SPIKES_DELAY: u32 = 1;
const SPIKES_LIFE: u32 = 44;
/// L0xde-L0xdf: without the spear, CreateAoeIndicator at the case's point, floor(32 × scale) px
/// across (Ability_Indicator_spr is 91 px); Alarm_10 leaves one at each step, floor(32 × scale)
/// / 90. Skill_Ground_Effect_obj's Step_0 takes 0.05 alpha a frame off.
pub(super) const GROUND: &str = "Skill_Ground_Effect_obj";
const GROUND_PX: f32 = 32.;
const GROUND_WIDTH: f32 = 91.;
const STEP_GROUND_WIDTH: f32 = 90.;
const GROUND_FADE: u32 = 20;
/// PC12 644: Demonspawn_Impale_Flames_obj (1200) on the enemy, floor(damage × 0.3r). Create_0:
/// destroyTimer 150, tick_frequency 30; Alarm_0 sets it 0.05 big and Step_0 grows it 0.075 a
/// frame to 1, then takes 0.05 alpha a frame off once the timer is out: 20 frames.
pub(super) const FLAMES: &str = "Demonspawn_Impale_Flames_obj";
const FLAMES_START: f32 = 0.05;
const FLAMES_GROW: f32 = 0.075;
const FLAMES_TIMER: f64 = 150.;
const FLAMES_TICK: f32 = 30.;
const FLAMES_FADE: u32 = 20;
/// The sim starts a fade 2 frames past `life`, the game the frame after the timer is out.
const FADE_DELAY: u32 = 2;
/// Demonspawn_Impale_Spear_obj (1202), Create_0: deltaSpeed 6, 0.25 big, yy 12 rising 2 a frame
/// against gravity 0.1; Step_0 grows it 0.5 a frame to maxScale, the case's scale
/// (L0x113-L0x114). It lands ~280 px out, where Destroy_0 leaves an Explosion_Item_obj (1492),
/// 1.75 big, with the spear's damage and no procs.
pub(super) const SPEAR: &str = "Demonspawn_Impale_Spear_obj";
const SPEAR_SPEED: f32 = 6.;
const SPEAR_STILL: u32 = 2;
const SPEAR_START: f32 = 0.25;
const SPEAR_GROW: f32 = 0.5;
const SPEAR_HEIGHT: f32 = 12.;
const SPEAR_RISE: f32 = 2.;
const SPEAR_GRAVITY: f32 = 0.1;
const EXPLOSION_SCALE: f32 = 1.75;
/// Made in another object's Step: a Step behind in the sim.
const STEP_MADE: u32 = 1;
/// What the case's objects hold (L0x109-L0x111): both procs.
const ALL: Held = Held {
    ascension: true,
    flames: true,
};

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy`, the cursor above it and what starts at the player aimed
/// along +x, its rolls decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    aimed(tree, dummy, AIM, fate)
}

/// The cast with what starts at the player, Via Dolorosa's impales and the spears, aimed `aim`
/// degrees; impales at the cursor stand round it whatever the aim. Spiked Fields' sizes each
/// deal their weight.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim, fate);
    let sizes = [(cast.spiked[0], cast.spiked_area), (cast.spiked[1], 0.)];
    sizes
        .into_iter()
        .filter(|&(weight, _)| weight > 0.)
        .flat_map(|(weight, area)| cast.impales(weight, cast.drawn(area)))
        .collect()
}

/// Which collision effects an object still holds: Hell's Ascension's [643], Impaling Flames' [644].
#[derive(Clone, Copy)]
struct Held {
    ascension: bool,
    flames: bool,
}

/// One cast: the tree, the cursor and aim, its rolls and the area its impales take.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    cursor: [f32; 2],
    aim: f32,
    /// Weights of Spiked Fields' roll coming up and not: one whole rolled, both at their odds.
    spiked: [f32; 2],
    /// Spiked Fields' area and Demonic Effect's, in percent.
    spiked_area: f32,
    area: f32,
    /// Whether the procs are laid out at their odds, as the engine averages them.
    weighs: bool,
    stretch: f64,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Self {
        // L0xb5-L0xc2 roll Sharpened Bones, Shattering Impale, then Spiked Fields.
        for node in [SHARPENED, SHATTERING] {
            if let Some((chance, _)) = tree.proc(node, "") {
                fate.split(chance);
            }
        }
        let (spiked, spiked_area) = match tree.proc(SPIKED, "area_of_effect") {
            Some((chance, area)) => (fate.split(chance), area),
            None => ([0., 1.], 0.),
        };
        Self {
            tree,
            cursor: [dummy[0], -TARGET_ABOVE],
            aim,
            spiked,
            spiked_area,
            area: tree.own(DEMONIC, "area_of_effect"),
            weighs: fate.weighs(),
            stretch: f64::from(tree.mods.duration_pct) / 100.,
        }
    }

    /// The case's scale with `extra` area on top of Demonic Effect's (L0xd8): what the spikes
    /// and the indicator are laid out by.
    fn drawn(&self, extra: f32) -> f32 {
        IMPALE_SCALE * (1. + (self.area + extra) * PERCENT)
    }

    fn count(&self, node: &str) -> u32 {
        self.tree.own(node, "projectile_count").round().max(0.) as u32
    }

    /// One size's objects, each dealing `weight`: the spears, else the indicator, the impales and
    /// Via Dolorosa's steps.
    fn impales(&self, weight: f32, drawn: f32) -> Vec<Spawn> {
        let scale = drawn + self.tree.mods.size_bonus;
        let via = self.tree.learned(VIA);
        let reach = self.cursor[0].hypot(self.cursor[1]);
        let turns = fan(1 + self.count(HUNGER), if via { VIA_OUT } else { reach });
        if self.tree.learned(AMAYMON) {
            let spear = |turn: &f32| self.spear(self.aim + turn, scale, weight);
            return turns.iter().map(spear).collect();
        }
        if via {
            return self.via(&turns, weight, drawn, scale);
        }
        let spots: Vec<(u32, [f32; 2])> = (turns.iter())
            .map(|&turn| (0, turned(self.cursor, turn)))
            .collect();
        vec![
            indicator(
                &[(0, self.cursor)],
                (GROUND_PX * drawn).floor() / GROUND_WIDTH,
            ),
            self.hitbox(&spots, scale, weight, false),
            spikes(&spots, drawn),
        ]
    }

    /// Via Dolorosa: impales 8 px out along each turn, then 3r steps of each (Alarm_10), the
    /// first when the case's timer runs out.
    fn via(&self, turns: &[f32], weight: f32, drawn: f32, scale: f32) -> Vec<Spawn> {
        let headings: Vec<f32> = turns.iter().map(|turn| self.aim + turn).collect();
        let mut at: Vec<[f32; 2]> = (headings.iter())
            .map(|&heading| along([0.; 2], heading, VIA_OUT))
            .collect();
        let spots = |frame: u32, at: &[[f32; 2]]| -> Vec<(u32, [f32; 2])> {
            at.iter().map(|&spot| (frame, spot)).collect()
        };
        let point = along([0.; 2], self.aim, VIA_OUT);
        let first = spots(0, &at);
        let mut spawns = vec![
            indicator(&[(0, point)], (GROUND_PX * drawn).floor() / GROUND_WIDTH),
            self.hitbox(&first, scale, weight, false),
            spikes(&first, drawn),
        ];
        let grow = 1. + self.tree.own(VIA, "area_of_effect") * PERCENT;
        let more = 1. + self.tree.own(VIA, "arcane_skill_damage") * PERCENT;
        let (mut scale, mut share) = (scale, weight);
        let first_step = damage_life(HITBOX_TIMER, self.stretch);
        for step in 0..self.count(VIA) {
            scale *= grow;
            share *= more;
            for (spot, &heading) in at.iter_mut().zip(&headings) {
                *spot = along(*spot, heading, STEP_OUT * scale);
            }
            let here = spots(first_step + STEP_EVERY * step, &at);
            let width = (GROUND_PX * scale).floor() / STEP_GROUND_WIDTH;
            spawns.extend([
                indicator(&here, width),
                self.hitbox(&here, scale, share, true),
                spikes(&here, scale),
            ]);
        }
        spawns
    }

    /// Impales at `spots`, `scale` big, dealing `share`: the case's deadly from Alarm_11 until
    /// their timer runs out, a step's from the frame it lands until the next.
    fn hitbox(&self, spots: &[(u32, [f32; 2])], scale: f32, share: f32, step: bool) -> Spawn {
        let (active_from, life) = if step {
            (Some(STEP_ACTIVE), STEP_EVERY)
        } else {
            (None, damage_life(HITBOX_TIMER, self.stretch))
        };
        Spawn {
            object: HITBOX.into(),
            layout: placed(spots),
            active_from,
            life: Some(life),
            scale: Some([scale; 2]),
            share: unless_one(share),
            procs: self.procs(share, ALL),
            ..Spawn::default()
        }
    }

    /// A spear thrown `heading` degrees from 12 px out, growing to `scale`, dealing `share`.
    fn spear(&self, heading: f32, scale: f32, share: f32) -> Spawn {
        let from = along([0.; 2], heading, SPEAR_OUT);
        Spawn {
            object: SPEAR.into(),
            orbit: Some(flight(from, heading, SPEAR_SPEED, SPEAR_STILL)),
            scale: Some([SPEAR_START; 2]),
            grow: Some(Grow {
                step: SPEAR_GROW,
                max: Some(scale),
                ..Grow::default()
            }),
            fall: Some(Fall {
                height: SPEAR_HEIGHT,
                z_speed: SPEAR_RISE,
                gravity: SPEAR_GRAVITY,
                ..Fall::default()
            }),
            share: unless_one(share),
            procs: self.procs(share, ALL),
            on_end: vec![landing(share)],
            ..Spawn::default()
        }
    }

    /// What a hit of an object dealing `share` and holding `held` makes, 643 before 644.
    fn procs(&self, share: f32, held: Held) -> Vec<Proc> {
        let mut procs = Vec::new();
        if let Some((chance, _)) = self.tree.proc(ASCENSION, "")
            && held.ascension
        {
            let rest = Held {
                ascension: false,
                ..held
            };
            let (chance, part) = odds(self.weighs, chance, share);
            procs.push(rolled(chance, self.ascension(part, rest)));
        }
        if let Some((chance, damage)) = self.tree.proc(IMPALING, "of_total_damage")
            && held.flames
        {
            let (chance, part) = odds(self.weighs, chance, share * damage * PERCENT);
            procs.push(rolled(chance, self.flames(part)));
        }
        procs
    }

    /// Hell's Ascension's impale on the enemy (PC12 643): 1 big without the size bonus, dealing
    /// the carrier's `share`, its spikes one ring.
    fn ascension(&self, share: f32, held: Held) -> Spawn {
        let mut procs = vec![rolled(1., enemy_spikes())];
        procs.extend(self.procs(share, held));
        Spawn {
            object: HITBOX.into(),
            at_enemy: true,
            scale: Some([1.; 2]),
            active_from: Some(STEP_MADE),
            life: Some(damage_life(HITBOX_TIMER, self.stretch) - STEP_MADE),
            share: Some(share),
            procs,
            ..Spawn::default()
        }
    }

    /// Impaling Flames on the enemy (PC12 644), dealing `share` a tick.
    fn flames(&self, share: f32) -> Spawn {
        let timer_out = damage_life(FLAMES_TIMER, self.stretch) - STEP_MADE;
        Spawn {
            object: FLAMES.into(),
            at_enemy: true,
            scale: Some([FLAMES_START; 2]),
            grow: Some(Grow {
                step: FLAMES_GROW,
                max: Some(1.),
                ..Grow::default()
            }),
            tick: FLAMES_TICK,
            active_from: Some(STEP_MADE),
            life: Some(timer_out - FADE_DELAY),
            fade: FLAMES_FADE,
            share: Some(share),
            ..Spawn::default()
        }
    }
}

/// Turns off the case's direction of `count` impales `dist` px out (L0xf0-L0xf7).
fn fan(count: u32, dist: f32) -> Vec<f32> {
    let middle = (count as f32 - 1.) / 2.;
    let turn = |i: u32| (FAN_GAP * (i as f32 - middle) / dist).atan().to_degrees();
    (0..count).map(turn).collect()
}

/// `at` turned `degrees` round the player, counter-clockwise on screen as GameMaker turns.
fn turned(at: [f32; 2], degrees: f32) -> [f32; 2] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [at[0] * cos + at[1] * sin, at[1] * cos - at[0] * sin]
}

/// Indicators at `spots`, `scale` big, fading from their second frame.
fn indicator(spots: &[(u32, [f32; 2])], scale: f32) -> Spawn {
    Spawn {
        object: GROUND.into(),
        layout: placed(spots),
        ability: true,
        scale: Some([scale; 2]),
        life: Some(0),
        fade: GROUND_FADE,
        ..Spawn::default()
    }
}

/// The spikes Alarm_0 rings impales made at `spots` with, laid out by a sprite `scale` wide.
fn spikes(spots: &[(u32, [f32; 2])], scale: f32) -> Spawn {
    let shown = spots.iter().map(|&(frame, at)| (frame + SPIKES_DELAY, at));
    Spawn {
        object: SPIKES.into(),
        layout: placed(&shown.collect::<Vec<_>>()),
        ability: true,
        scale: Some([scale; 2]),
        life: Some(SPIKES_LIFE),
        ..Spawn::default()
    }
}

/// The one ring of spikes round Hell's Ascension's impale on the enemy.
fn enemy_spikes() -> Spawn {
    Spawn {
        object: SPIKES.into(),
        at_enemy: true,
        ability: true,
        life: Some(SPIKES_LIFE),
        ..Spawn::default()
    }
}

/// The spear's landing explosion, dealing `share`.
fn landing(share: f32) -> Spawn {
    Spawn {
        share: unless_one(share),
        ..explosion(EXPLOSION_SCALE)
    }
}

/// One instance at each (frame, place) of `spots`.
fn placed(spots: &[(u32, [f32; 2])]) -> Vec<Placement> {
    let place = |&(frame, offset): &(u32, [f32; 2])| Placement { frame, offset };
    spots.iter().map(place).collect()
}

#[cfg(test)]
#[path = "impale_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "impale_tests.rs"]
mod tests;
