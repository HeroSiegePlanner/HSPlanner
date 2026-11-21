//! Jotunn's Blizzard: TalentsJotunn case 334 (Sep 16 exe) makes a Jotunn_Blizzard_Controller_obj at
//! the cursor point, or a second one a radius further on with Winter Echoes. Each controller's
//! Step_0 drops a Jotunn_Blizzard_obj at irandom(skillRadius) px and irandom(360)° from where it
//! is, once its skillTimer runs out; a flake falls 400 px and lands as an Explosion_Item_obj, and
//! with Frost Flurries also as a Jotunn_Ice_Nova_obj. Tracking Snowinds walks the controller to
//! the enemy, Frigid Eruption sends it from the player along the aim, and Snowmageddon grows the
//! flakes and drops a boulder with the last one.
use super::{Tree, jotunn, pyro};
use crate::skill_effects::{Dice, Frostbite};
use crate::skill_sim::{Fall, Placement, Spawn};

const SKILL: &str = "blizzard";
const WINTER: &str = "eternal_winter";
const DOMAIN: &str = "frost_domain";
const CRACKLING: &str = "crackling_ice";
const TRACKING: &str = "tracking_snowinds";
const CORROSIVE: &str = "corrosive_ice";
const ECHOES: &str = "winter_echoes";
const NECROSIS: &str = "cold_necrosis";
const SNOWSTORM: &str = "snowstorm_maelstrom";
const FLURRIES: &str = "frost_flurries";
const ERUPTION: &str = "frigid_eruption";
const SNOWMAGEDDON: &str = "snowmageddon";
/// Nodes that change what a cast makes; without them a cast drops the base use's flakes.
const SHAPING: [&str; 11] = [
    WINTER,
    DOMAIN,
    CRACKLING,
    TRACKING,
    CORROSIVE,
    ECHOES,
    NECROSIS,
    SNOWSTORM,
    FLURRIES,
    ERUPTION,
    SNOWMAGEDDON,
];
/// Casts replayed, so the per-cast and per-flake rolls show their odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x207-L0x22c).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
const FULL_TURN: u32 = 360;

/// Case 334 L0x1ea, L0x1ee-L0x1ef: skillAmount 25 flakes, skillRadius 128 px, skillFrequency
/// 0.075 s; L0x230-L0x234: the nodes' shares add to the amount and the radius, then
/// floor(ReturnExtraSpellProjectiles) (L0x247).
const FLAKES: f64 = 25.;
const RADIUS: f64 = 128.;
const FREQUENCY: f64 = 0.075;
/// L0x21f, L0x226: Snowstorm Maelstrom and Frigid Eruption shorten skillFrequency.
const STORM_FREQUENCY: f64 = 0.75;
const ERUPTION_FREQUENCY: f64 = 0.5;
/// Controller Create_0 L8-L9: travelingSpeed 5 and trackingSpeed 2 px a frame (roomSpd 1).
const TRAVEL_SPEED: f32 = 5.;
const TRACK_SPEED: f32 = 2.;
/// Controller Step_0 L8-L0xd: it heads for the nearest enemy within 280 px while more than 8 px
/// away, else it stands (L0x12).
const TRACK_RANGE: f32 = 280.;
const TRACK_NEAR: f32 = 8.;
/// Controller Create_0 L0x14 and Step_0 L0x17-L0x1e: every 0.5 s Snowmageddon adds its size to
/// skillSize and takes its share off skillFrequency.
const SNOWMAGEDDON_EVERY: f64 = 30.;
/// Flake Create_0 L6-L7 and StepAbilityParentGravity L4-L6: it falls from yy 400, its zSpeed
/// losing gravityPower 0.45 a frame; Step_0 L3-L0x34 makes the explosion once yy reaches 0.
const FLAKE: &str = "Jotunn_Blizzard_obj";
const FLAKE_HEIGHT: f32 = 400.;
const FLAKE_GRAVITY: f32 = 0.45;
/// Flake Step_0 L0x36-L0x38: Frost Flurries' (projEffect 806) nova grows to maxScale 0.66.
const NOVA_MAX: f32 = 0.66;
/// Controller Step_0 L0x63-L0x6a: Snowmageddon's last flake makes Jotunn_Blizzard_Snowmageddon_obj
/// where the controller is, skillRadius / 70 big; its Create_0 (L5, L9) drops it from yy 320 under
/// gravityPower 0.3 and its Destroy_0 leaves an explosion as big.
const BOULDER: &str = "Jotunn_Blizzard_Snowmageddon_obj";
const BOULDER_PER: f64 = 70.;
const BOULDER_HEIGHT: f32 = 320.;
const BOULDER_GRAVITY: f32 = 0.3;
/// A frostbite lasts a second after the hit that leaves it, the engine's ailment uptime.
const FROSTBITE_FRAMES: u32 = 60;

/// What decides a cast's rolls: a chance roll, and where a flake lands from its controller.
pub(super) trait Fate {
    /// Whether a roll of `chance` (0 to 1) comes up.
    fn lucky(&mut self, chance: f32) -> bool;
    /// Controller Step_0 L0x25-L0x26: lengthdir(irandom(radius), irandom(360)).
    fn spot(&mut self, radius: u32) -> [f32; 2];
}

impl Fate for Dice {
    fn lucky(&mut self, chance: f32) -> bool {
        self.roll(chance)
    }

    fn spot(&mut self, radius: u32) -> [f32; 2] {
        let heading = pyro::irandom(self, FULL_TURN);
        pyro::lengthdir(pyro::irandom(self, radius), heading)
    }
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let cast = Cast::new(base, tree);
    if cast.plain() {
        return spawns.to_vec();
    }
    cast.spawns(&mut Dice::of_cast(tree.cast))
}

/// A cast whose rolls `fate` decides.
#[cfg(test)]
pub(super) fn apply_rolled(spawns: &[Spawn], tree: &Tree, fate: &mut impl Fate) -> Vec<Spawn> {
    spawns
        .first()
        .map_or_else(Vec::new, |base| Cast::new(base, tree).spawns(fate))
}

/// One flake dropped: the frame, where its controller is and skillSize then.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Drop {
    pub frame: u32,
    pub at: [f32; 2],
    pub size: f32,
}

/// One cast: what case 334 reads from the subtree for its controllers (L0x207-L0x22c).
pub(super) struct Cast<'a> {
    tree: &'a Tree<'a>,
    base: &'a Spawn,
    /// floor(25 × (1 + Eternal Winter + Snowstorm + Frigid Eruption)) flakes (L0x230, L0x247).
    pub amount: u32,
    /// 128 × (1 + Frost Domain + Snowstorm) px (L0x231).
    pub radius: f64,
    /// skillFrequency in seconds (L0x1ef, L0x21f, L0x226).
    frequency: f64,
    /// Snowmageddon's size and frequency shares (L0x22b-L0x22c).
    swell: (f64, f64),
}

impl<'a> Cast<'a> {
    pub(super) fn new(base: &'a Spawn, tree: &'a Tree<'a>) -> Self {
        let part = |node: &str, key: &str| f64::from(tree.own(node, key)) * PERCENT;
        let more = part(WINTER, "skill_duration")
            + part(SNOWSTORM, "area_of_effect")
            + part(ERUPTION, "skill_duration");
        let wider = part(DOMAIN, "area_of_effect") + part(SNOWSTORM, "area_of_effect");
        let mut frequency = FREQUENCY;
        if tree.learned(SNOWSTORM) {
            frequency *= STORM_FREQUENCY;
        }
        if tree.learned(ERUPTION) {
            frequency *= ERUPTION_FREQUENCY;
        }
        Self {
            tree,
            base,
            amount: (FLAKES + FLAKES * more).floor() as u32,
            radius: RADIUS + RADIUS * wider,
            frequency,
            swell: (
                part(SNOWMAGEDDON, "projectile_size"),
                part(SNOWMAGEDDON, "faster_cast_rate"),
            ),
        }
    }

    fn plain(&self) -> bool {
        let learned = SHAPING.iter().any(|node| self.tree.learned(node));
        !learned && self.tree.mods.size_bonus == 0.
    }

    /// The build's size bonus, which each flake object adds at its Alarm_11.
    fn bonus(&self) -> f32 {
        self.tree.mods.size_bonus
    }

    /// Case L0x213-L0x214: Winter Echoes' chance of a second controller.
    pub(super) fn echo_odds(&self) -> f32 {
        self.tree.proc(ECHOES, "").map_or(0., |(chance, _)| chance)
    }

    /// L0x23d-L0x23e: the controllers' starting points, the i-th radius × i further along the aim
    /// (+x) from the cursor point, or from the player with Frigid Eruption (L0x227).
    pub(super) fn starts(&self, controllers: u32) -> Vec<[f32; 2]> {
        let first = if self.tree.learned(ERUPTION) {
            [0., 0.]
        } else {
            pyro::cursor(SKILL)
        };
        (0..controllers)
            .map(|i| [first[0] + (self.radius * f64::from(i)) as f32, first[1]])
            .collect()
    }

    /// Where the dummy stands.
    fn dummy() -> [f32; 2] {
        [pyro::cursor(SKILL)[0], 0.]
    }

    /// Controller Step_0 L4-L0x12: its speed this step at `at`, as built-in motion moves it after.
    fn velocity(&self, at: [f32; 2]) -> [f32; 2] {
        if self.tree.learned(ERUPTION) {
            return [TRAVEL_SPEED, 0.];
        }
        if !self.tree.learned(TRACKING) {
            return [0., 0.];
        }
        let dummy = Self::dummy();
        let off = (dummy[0] - at[0]).hypot(dummy[1] - at[1]);
        if off >= TRACK_RANGE || off <= TRACK_NEAR {
            return [0., 0.];
        }
        let share = f64::from(self.tree.own(TRACKING, "movement_speed")) * PERCENT;
        let speed = TRACK_SPEED + (f64::from(TRACK_SPEED) * share) as f32;
        pyro::lengthdir(speed, pyro::toward(at, dummy))
    }

    /// Controller Step_0 from its first step: its moves, Snowmageddon's growth (L0x17-L0x1e) and
    /// its drops (L0x23-L0x88): one whenever skillTimer is out, which then waits
    /// skillFrequency × game_get_speed, a frame off each step.
    pub(super) fn drops(&self, start: [f32; 2]) -> Vec<Drop> {
        let (grow, quicken) = self.swell;
        let (mut at, mut timer, mut size) = (start, 0., 1.);
        let (mut frequency, mut swell_timer) = (self.frequency, SNOWMAGEDDON_EVERY);
        let mut drops = Vec::with_capacity(self.amount as usize);
        let mut frame = 0;
        while drops.len() < self.amount as usize {
            let velocity = self.velocity(at);
            if grow > 0. && swell_timer > 0. {
                swell_timer -= 1.;
                if swell_timer <= 0. {
                    size += grow;
                    frequency *= 1. - quicken;
                    swell_timer = SNOWMAGEDDON_EVERY;
                }
            }
            if timer <= 0. {
                drops.push(Drop {
                    frame,
                    at,
                    size: size as f32,
                });
                timer = SECOND * frequency;
            } else {
                timer -= 1.;
            }
            at = [at[0] + velocity[0], at[1] + velocity[1]];
            frame += 1;
        }
        drops
    }

    /// Crackling Ice (L0x20a-L0x20b, controller L0x3e-L0x44): a lucky flake deals 1 + its share
    /// of the hit; its odds and that share.
    pub(super) fn crackle(&self) -> Option<(f32, f32)> {
        let (chance, bonus) = self.tree.proc(CRACKLING, "cold_skill_damage")?;
        Some((chance, 1. + bonus / 100.))
    }

    /// Corrosive Ice and Snowstorm Maelstrom's frostbite (L0x20c-L0x21c, controller L0x3b-L0x3c),
    /// rolled per flake: its odds and share of the flake's hit.
    fn frostbite(&self) -> Option<(f32, f32)> {
        let share =
            self.tree.applies(CORROSIVE, "frostbite") + self.tree.applies(SNOWSTORM, "frostbite");
        let chance = if self.tree.learned(SNOWSTORM) {
            1.
        } else {
            self.tree
                .proc(CORROSIVE, "")
                .map_or(0., |(chance, _)| chance)
        };
        (share > 0. && chance > 0.).then_some((chance, share / 100.))
    }

    /// The cast: each controller's flakes, the first controller's first ones where the base use
    /// drops them (stretched to the radius), and Snowmageddon's boulder.
    fn spawns(&self, fate: &mut impl Fate) -> Vec<Spawn> {
        let echo = fate.lucky(self.echo_odds());
        let starts = self.starts(if echo { 2 } else { 1 });
        let stretch = (self.radius / RADIUS) as f32;
        let laid: Vec<[f32; 2]> = self.base.layout.iter().map(|p| p.offset).collect();
        let mut spawns = Vec::new();
        for (i, start) in starts.into_iter().enumerate() {
            let drops = self.drops(start);
            let last = drops.len().saturating_sub(1);
            for (n, drop) in drops.iter().enumerate() {
                let spot = match laid.get(n).filter(|_| i == 0) {
                    Some(&[x, y]) => [x * stretch, y * stretch],
                    None => fate.spot(self.radius as u32),
                };
                let share = self.crackle().filter(|(chance, _)| fate.lucky(*chance));
                let share = share.map_or(1., |(_, share)| share);
                let frost = self.frostbite().filter(|(chance, _)| fate.lucky(*chance));
                spawns.push(self.flake(drop, spot, share, frost));
                if n == last && self.swell.0 > 0. {
                    spawns.push(self.boulder(drop, share, frost));
                }
            }
        }
        spawns
    }

    /// Frost on the objects of a flake whose frostbite roll came up.
    fn frosted(frost: Option<(f32, f32)>) -> Option<Frostbite> {
        frost.map(|(_, share)| Frostbite {
            chance: 1.,
            share,
            lasts: FROSTBITE_FRAMES,
        })
    }

    /// What a flake object hits with: its share, frost and Cold Necrosis (projEffect 185).
    fn hitting(&self, spawn: Spawn, share: f32, frost: Option<(f32, f32)>) -> Spawn {
        Spawn {
            share: (share != 1.).then_some(share),
            frostbite: Self::frosted(frost),
            vs_frostbitten: self.tree.own(NECROSIS, "extra_damage_frost_bitten") / 100.,
            ..spawn
        }
    }

    /// A flake `spot` px from its controller, skillSize big (L0x48-L0x49) and the size bonus its
    /// Alarm_11 adds; it lands in an explosion as big (flake Step_0 L0x1e-L0x1f) and with Frost
    /// Flurries a nova.
    fn flake(&self, drop: &Drop, spot: [f32; 2], share: f32, frost: Option<(f32, f32)>) -> Spawn {
        let scale = drop.size + self.bonus();
        let blast = self.hitting(jotunn::impact(scale), share, frost);
        let nova = self
            .tree
            .learned(FLURRIES)
            .then(|| self.hitting(jotunn::ice_nova(NOVA_MAX + self.bonus()), share, frost));
        Spawn {
            object: FLAKE.into(),
            ability: true,
            layout: vec![Placement {
                frame: drop.frame,
                offset: [drop.at[0] + spot[0], drop.at[1] + spot[1]],
            }],
            scale: Some([scale; 2]),
            fall: Some(Fall {
                height: FLAKE_HEIGHT,
                gravity: FLAKE_GRAVITY,
                ..Fall::default()
            }),
            frostbite: Self::frosted(frost),
            on_end: std::iter::once(blast).chain(nova).collect(),
            ..Spawn::default()
        }
    }

    /// Snowmageddon's boulder where the last flake's controller is, dealing that flake's hit.
    fn boulder(&self, drop: &Drop, share: f32, frost: Option<(f32, f32)>) -> Spawn {
        let scale = (self.radius / BOULDER_PER) as f32 + self.bonus();
        let blast = self.hitting(jotunn::impact(scale), share, frost);
        Spawn {
            object: BOULDER.into(),
            ability: true,
            layout: vec![Placement {
                frame: drop.frame,
                offset: drop.at,
            }],
            scale: Some([scale; 2]),
            fall: Some(Fall {
                height: BOULDER_HEIGHT,
                gravity: BOULDER_GRAVITY,
                ..Fall::default()
            }),
            frostbite: Self::frosted(frost),
            on_end: vec![blast],
            ..Spawn::default()
        }
    }
}

#[cfg(test)]
#[path = "blizzard_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "blizzard_tests.rs"]
mod tests;
