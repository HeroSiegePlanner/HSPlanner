//! Butcher's Blender: TalentsButcher case 379 (Sep 16 exe 0x1468074f5) makes 2 + Extra Cleaver
//! Addon's 2r Butcher_Blender_obj at the player (L0x405, L0x41c, L0x44b-L0x44d), the i-th turned
//! 360 i / n degrees round in world angles, whatever the aim (L0x44c-L0x450). Each spins on the
//! spot, 1 px out from 6 px under the player (Step_0 L6-L7, L0x3f-L0x40), its big cleaver sweeping
//! a disc round the player: 4° a Step, 0.0095° faster each Step (Create_0 L7, Step_0 L0x24-L0x27),
//! growing 0.075 a Step from 0.1 to 0.66 (L0x406, Step_0 L0x53-L0x5a). A blade hits each enemy once
//! (Create_0 L0x10 singleHit) until its spinAngle passes 360° (Step_0 L0x44-L0x46), which sets
//! singleHitListClear: the parent reads it only after its next hit check. After its 5 s
//! destroyTimer (L0x403) Alarm_10 fades it, 0.075 a Step, still hitting. Every blade deals damage[0]
//! (L0x457), the physical part. Nanoblenders makes 2 + r Butcher_Blender_Nanoblades_obj instead,
//! each carrying the blades 0.4 as big round itself 160 px out (L0x42c-L0x431); Blenderang flies
//! the blades out along the aim and back (Step_0 L9-L0x20); Attachable Microblades' hits make a
//! small blender on the enemy (ProjectileCollision21Butcher case 840).
use super::flash_freeze::Fate;
use super::{Tree, jotunn};
use crate::skill_attach::Attach;
use crate::skill_centre::{Drift, Swirl, Throw};
use crate::skill_effects::{Dice, Proc};
use crate::skill_orbit::{Orbit, Slowdown, Spinup};
use crate::skill_sim::{self, Grow, Spawn};

const SKILL: &str = "blender";
const INDUSTRIAL: &str = "industrial_sized";
const RAGEFUELED: &str = "ragefueled_energy";
const EXTRA: &str = "extra_cleaver_addon";
const NANO: &str = "a_i_empowered_nanoblenders";
const BLENDERANG: &str = "blenderang";
const MICRO: &str = "attachable_microblades";
const ATTACHMENT: &str = "attachment_malfunction";
/// Casts replayed: a cast carries nothing to the next and rolls nothing before its blades exist.
pub(super) const CASTS: u64 = 1;
/// zpm1: the case turns a node's percent into a share (L0x419-L0x43a), in doubles.
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// The aim: the sim's +x.
const AIM: f32 = 0.;
/// Season 11 notes: "Blender: Now only benefits 40% of any AOE" (the hit area atlas's bonus 0.4;
/// Industrial Sized, its own node, still counts fully).
pub(super) const AOE_EFFECTIVENESS: f32 = 0.4;

/// Butcher_Blender_obj (object 702, a Player_Damage_Parent_obj child; Create_0 0x1473f4620).
pub(super) const BLADE: &str = "Butcher_Blender_obj";
/// L0x405 two blades, L0x406 maxScale 0.66, L0x403 destroyTimer GetTalentInfo(379, 25) = 5 s.
const BLADES: u32 = 2;
const BLADE_SCALE: f32 = 0.66;
const TIMER: f64 = 5.;
/// L0x404 spinRadius 1; Step_0 L7 centres it 6 px under its host.
const RADIUS: f32 = 1.;
const BELOW: f32 = 6.;
/// Create_0 L7 spinSpeed 4; Step_0 L0x24-L0x25 turn image_angle and spinAngle by it, L0x27 adds
/// 0.0095 to it.
const SPIN: f32 = 4.;
const SPIN_UP: f32 = 0.0095;
/// Never reached: the spin keeps speeding up.
const SPIN_CAP: f32 = 1000.;
/// Create_0 L0x32-L0x33 image scale 0.1; Step_0 L0x54 grows it 0.075 a Step, L0x4d shrinks it as
/// much once it fades, L0x4f-L0x50 destroy it at 0.
const GROW_FROM: f32 = 0.1;
const GROW: f32 = 0.075;

/// Butcher_Blender_Nanoblades_obj (701, a Skill_Controller_obj child, never drawn): L0x42f-L0x431
/// 2 + r of them, 0.4 as big, spinRadius 160; Step_0 (0x1473f3c70) L10-L0xc turns them 8 × 0.5
/// degrees a Step round 6 px under the player. Alarm_0 (0x1473f22a0) gives each orbitBlades
/// blades (the case's count, L0x463-L0x464) 8 px round 6 px under itself.
pub(super) const CONTROLLER: &str = "Butcher_Blender_Nanoblades_obj";
const NANO_SIZE: f32 = 0.4;
const NANO_RADIUS: f32 = 160.;
const NANO_TURN: f32 = 4.;
const NANO_BLADE_RADIUS: f32 = 8.;
/// Blades a micro controller carries (Create_0 L10 orbitBlades 3), their maxScale 0.3 (L0xb) and
/// its destroyTimer 2 s (L6): PC21 case 840 sets none of them.
const MICRO_BLADES: u32 = 3;
const MICRO_SCALE: f32 = 0.3;
const MICRO_TIMER: f64 = 2.;

/// Blenderang: Alarm_0 L0x14-L0x15 doubles spinSpeed; Step_0 L10 turns it home once it is
/// floor(320 × (1 + 30r %)) px from where it was made, L0x1e-L0x20 fly it 12 px a Step along the
/// aim (direction, L0x44f), L0xf-L0x19 15 px a Step toward 6 px under the player; the Step that
/// finds it within 10 px fades it (L0x13-L0x14), and from then on L0x1b multiplies spinSpeed by
/// 1.025 a Step. It sits on its centre (L0x3c-L0x3d).
const RANG_SPIN: f32 = 2.;
const RANG_REACH: f64 = 320.;
const RANG_OUT: f32 = 12.;
const RANG_BACK: f32 = 15.;
const RANG_NEAR: f32 = 10.;
const RANG_SPINUP: f32 = 0.025;

/// Attachment Malfunction (PC21 case 838, Step_0 L0x29-L0x38; skill_attach.rs): 260 px past the
/// blade, out 8 px a Step, back 15, each leg ending within 8 px.
const ATTACH_REACH: f32 = 260.;
const ATTACH_OUT: f32 = 8.;
const ATTACH_BACK: f32 = 15.;
const ATTACH_NEAR: f32 = 8.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], &mut Dice::of_cast(tree.cast))
}

/// The cast with the dummy at `dummy`, aimed along +x, its procs decided by `fate`.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], fate: &mut impl Fate) -> Vec<Spawn> {
    aimed(tree, dummy, AIM, fate)
}

/// The cast aimed `aim` degrees: the nanoblenders' blades, or the blades.
pub(super) fn aimed(tree: &Tree, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    let cast = Cast::new(tree, dummy, aim, fate);
    if tree.learned(NANO) {
        return cast.nanoblenders();
    }
    vec![cast.blades()]
}

/// When a blade's first Step comes: the frame after the player's Step made it, or the frame an
/// alarm made it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Made {
    InStep,
    InAlarm,
}

impl Made {
    /// The age of its first Step.
    fn first(self) -> u32 {
        match self {
            Made::InStep => 1,
            Made::InAlarm => 0,
        }
    }
}

/// The Step at which a blade's destroyTimer of `timer` frames is out under `stretch` (the build's
/// Skill Duration as a share): the damage objects' rule, a Step later for a blade the player's
/// Step made (its first Step comes a frame after it is made).
pub(super) fn timer_out(timer: f64, stretch: f64, made: Made) -> u32 {
    jotunn::damage_timer_out(timer + f64::from(made.first()), stretch)
}

/// Shrinks of 0.075 that take a blade of `scale` to nothing (Step_0 L0x4d-L0x50).
pub(super) fn shrinks(scale: f64) -> u32 {
    let mut left = scale;
    let mut steps = 0;
    while left > 0. {
        left -= f64::from(GROW);
        steps += 1;
    }
    steps
}

/// One cast: the tree, the dummy, the aim and what every blade of it shares.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    dummy: [f32; 2],
    aim: f32,
    /// damage[0], the physical part.
    share: f32,
    /// The size bonus the parent's Alarm_11 adds, 40 % of the build's.
    bonus: f32,
    /// Skill Duration as a share.
    stretch: f64,
    /// The case's destroyTimer in frames with Ragefueled Energy (L0x41b, L0x440).
    timer: f64,
    /// Odds of a microblade group on each blade's hit, and whether they are laid out at their odds.
    micro: f32,
    weighs: bool,
    /// Attachment Malfunction's excursions, its rolls planned when the odds are laid out.
    attach: Option<Attach>,
}

impl<'a> Cast<'a> {
    fn new(tree: &'a Tree<'a>, dummy: [f32; 2], aim: f32, fate: &mut impl Fate) -> Self {
        let timer = TIMER * SECOND;
        let micro = tree.proc(MICRO, "").map_or(0., |(chance, _)| chance);
        let attach = tree.proc(ATTACHMENT, "").map(|(chance, _)| Attach {
            chance,
            reach: ATTACH_REACH,
            out: ATTACH_OUT,
            back: ATTACH_BACK,
            near: ATTACH_NEAR,
            home: None,
            plan: fate.weighs().then_some(0),
        });
        Self {
            tree,
            dummy,
            aim,
            share: 1. - tree.mods.elemental,
            bonus: AOE_EFFECTIVENESS * tree.mods.size_bonus,
            stretch: f64::from(tree.mods.duration_pct) / 100.,
            timer: timer + timer * part(tree, RAGEFUELED, "skill_duration"),
            micro,
            weighs: fate.weighs(),
            attach,
        }
    }

    /// Whether the preview rolls Attachment Malfunction itself: then the blades always come
    /// (chance 1) and the use counts as chancy, so the preview replays eight of them.
    fn rolls_excursions(&self) -> bool {
        self.attach.is_some() && !self.weighs
    }

    /// Blades a blender holds: 2 and Extra Cleaver Addon's 2r (L0x41c).
    fn count(&self) -> u32 {
        BLADES + self.tree.own(EXTRA, "projectile_count").round().max(0.) as u32
    }

    /// The case's maxScale: 0.66 + 0.66 × Industrial Sized's share (L0x406, L0x43e), 0.4 of it
    /// for the nanoblenders (L0x430), in doubles.
    fn max_scale(&self, size: f64) -> f64 {
        let max = f64::from(BLADE_SCALE) * size;
        max + max * part(self.tree, INDUSTRIAL, "area_of_effect")
    }

    /// The case's blades round the player, or Blenderang's.
    fn blades(&self) -> Spawn {
        let max = self.max_scale(1.);
        let blade = Spawn {
            procs: self.microblades(),
            chance: self.rolls_excursions().then_some(1.),
            ..self.blade(max, self.timer, Made::InStep, self.count())
        };
        if !self.tree.learned(BLENDERANG) {
            return Spawn {
                orbit: Some(Orbit {
                    radius: RADIUS,
                    below: BELOW,
                    ..blade.orbit.expect("a spin")
                }),
                ..blade
            };
        }
        self.blenderang(blade)
    }

    /// `count` blades of maxScale `max` and a destroyTimer of `timer` frames, made as `made` says:
    /// spinning on the spot, growing, then fading.
    fn blade(&self, max: f64, timer: f64, made: Made, count: u32) -> Spawn {
        let first = made.first();
        let top = (max + f64::from(self.bonus)) as f32;
        let out = timer_out(timer, self.stretch, made);
        Spawn {
            object: BLADE.into(),
            orbit: Some(Orbit {
                count,
                turns: true,
                wraps: true,
                late: true,
                from: first + 1,
                attach: self.attach,
                ..spin(SPIN, first + 1)
            }),
            scale: Some([GROW_FROM - GROW * first as f32 + self.bonus; 2]),
            grow: Some(Grow {
                step: GROW,
                max: Some(top),
                ..Grow::default()
            }),
            life: Some(out),
            fade: shrinks(max + f64::from(self.bonus)) - 1,
            shrink: GROW,
            share: unless_one(self.share),
            ..Spawn::default()
        }
    }

    /// Blenderang's blades: spinning twice as fast round a centre thrown along the aim and back,
    /// fading from the Step that finds it home.
    fn blenderang(&self, blade: Spawn) -> Spawn {
        let range = part(self.tree, BLENDERANG, "skill_range");
        let throw = Throw {
            from: [0.; 2],
            aim: self.aim,
            out: RANG_OUT,
            reach: (RANG_REACH * (1. + range)).floor() as f32,
            back: RANG_BACK,
            home: [0., BELOW],
            near: RANG_NEAR,
            first: Made::InStep.first() + 1,
        };
        let home = (1..)
            .find_map(|moves| throw.walk(moves).1)
            .expect("a throw comes home");
        let timer_fade = blade.life.unwrap_or(0) + 1;
        let fades = home.min(timer_fade);
        let orbit = blade.orbit.expect("a spin");
        Spawn {
            orbit: Some(Orbit {
                throw: Some(throw),
                attach: orbit.attach.map(|attach| Attach {
                    home: Some([0., BELOW, RADIUS]),
                    ..attach
                }),
                spinup: Some(Spinup {
                    from: home + 2,
                    rate: RANG_SPINUP,
                }),
                ..spin_of(orbit, SPIN * RANG_SPIN)
            }),
            life: Some(fades - 1),
            ..blade
        }
    }

    /// Nanoblenders: 2 + r controllers round the player, each with the case's blades round it,
    /// made by its Alarm_0 a frame in (L0x42e-L0x431, L0x463-L0x464).
    fn nanoblenders(&self) -> Vec<Spawn> {
        let groups = self.tree.own(NANO, "projectile_count").round().max(1.) as u32;
        let max = self.max_scale(f64::from(NANO_SIZE));
        let blades = Spawn {
            procs: self.microblades(),
            chance: self.rolls_excursions().then_some(1.),
            ..self.blade(max, self.timer, Made::InAlarm, self.count())
        };
        (0..groups)
            .map(|i| {
                let at = 360. * i as f32 / groups as f32;
                let orbit = blades.orbit.expect("a spin");
                Spawn {
                    frame: 1,
                    orbit: Some(Orbit {
                        radius: NANO_BLADE_RADIUS,
                        below: 2. * BELOW,
                        swirl: Some(Swirl {
                            radius: NANO_RADIUS,
                            speed: NANO_TURN,
                            at,
                            ..Swirl::default()
                        }),
                        ..orbit
                    }),
                    ..blades.clone()
                }
            })
            .collect()
    }

    /// Attachable Microblades on a blade's hit (PC21 case 840): irandom(99) < 3r makes a
    /// controller on the enemy whose Alarm_0 makes three blades 8 px round 6 px under it, 0.3 big,
    /// with a 2 s destroyTimer, dealing damage[0] × (1 + 25r %); they hold the carrier's effects
    /// but 840 (InheritModifiers), so they never make more.
    fn microblades(&self) -> Vec<Proc> {
        let Some((_, damage)) = self.tree.proc(MICRO, "physical_skill_damage") else {
            return Vec::new();
        };
        let (chance, part) = if self.weighs {
            (1., self.micro)
        } else {
            (self.micro, 1.)
        };
        let share = self.share * (1. + damage / 100.) * part;
        let blades = Spawn {
            share: unless_one(share),
            ..self.blade(
                f64::from(MICRO_SCALE),
                MICRO_TIMER * SECOND,
                Made::InAlarm,
                MICRO_BLADES,
            )
        };
        let orbit = blades.orbit.expect("a spin");
        let centre = [self.dummy[0], self.dummy[1] + BELOW];
        let blades = (0..MICRO_BLADES).map(|i| Spawn {
            orbit: Some(Orbit {
                radius: NANO_BLADE_RADIUS,
                count: 1,
                at: 360. * i as f32 / MICRO_BLADES as f32,
                drift: Some(Drift {
                    from: centre,
                    step: [0.; 2],
                }),
                ..late_by_a_frame(orbit)
            }),
            active_from: Some(1),
            scale: blades.scale.map(|[s, _]| [s + GROW; 2]),
            life: blades.life.map(|life| life - 1),
            ..blades.clone()
        });
        vec![Proc {
            chance,
            spawn: Spawn {
                object: CONTROLLER.into(),
                at_enemy: true,
                ability: true,
                scale: Some([0.; 2]),
                life: Some(0),
                on_end: blades.collect(),
                ..Spawn::default()
            },
            pull: None,
            once: false,
        }]
    }
}

/// A node's percent as the case takes it: its value × zpm1, in doubles.
fn part(tree: &Tree, node: &str, key: &str) -> f64 {
    f64::from(tree.own(node, key)) * PERCENT
}

/// A spin of `speed` degrees a Step, 0.0095° faster each Step, the first turn seen at age `from`.
fn spin(speed: f32, from: u32) -> Orbit {
    Orbit {
        speed: speed - SPIN_UP * (from + 1) as f32,
        slowdown: Some(Slowdown {
            rate: -SPIN_UP,
            floor: SPIN_CAP,
        }),
        ..Orbit::CIRCLE
    }
}

/// `orbit` spinning from `speed` instead.
fn spin_of(orbit: Orbit, speed: f32) -> Orbit {
    Orbit {
        speed: spin(speed, orbit.from).speed,
        ..orbit
    }
}

/// `orbit` for a blade made a frame before the sim makes it: its first turn already done at age 0.
fn late_by_a_frame(orbit: Orbit) -> Orbit {
    let from = orbit.from - 1;
    Orbit {
        from,
        speed: orbit.speed + SPIN_UP,
        ..orbit
    }
}

/// `value` unless it is 1, the spawn's default.
fn unless_one(value: f32) -> Option<f32> {
    (value != 1.).then_some(value)
}

#[cfg(test)]
#[path = "blender_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "blender_tests.rs"]
mod tests;
