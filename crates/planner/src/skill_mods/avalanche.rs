//! Jotunn's Avalanche: TalentsJotunn case 341 (Sep 16 exe) drops a Jotunn_Avalanche_obj on the
//! player, or Neverending Winter's flakes round the player, or Snowshade Bait's clone there that
//! drops them in turn; Glacial Radiance lays a tectonic slab under them, and
//! ProjectileCollision18Jotunn's 819 marks every avalanche hit with a Nordic Stigma that strikes.
use super::{Tree, jotunn};
use crate::skill_effects::{Dice, Frostbite, Orbit, Proc};
use crate::skill_sim::Spawn;

const SNOWPOUR: &str = "devouring_snowpour";
const TIMELESS: &str = "timeless_cold";
const COLLAPSE: &str = "further_collapse";
const WINTER: &str = "neverending_winter";
const RADIANCE: &str = "glacial_radiance";
const BAIT: &str = "snowshade_bait";
const STIGMA: &str = "nordic_stigma";
/// Casts replayed, so Further Collapse's roll shows its odds.
pub(super) const CASTS: u64 = 8;
/// zpm1: the case turns a node's percent into a share (L0x40a-L0x42d).
const PERCENT: f64 = 0.01;
/// game_get_speed: frames a second.
const SECOND: f64 = 60.;
/// A frostbite lasts a second after the hit that leaves it, the engine's ailment uptime.
const FROSTBITE_FRAMES: u32 = 60;
/// A destroyTimer that runs out starts the fade 2 frames later (skill_sim's FADE_DELAY).
const FADE_DELAY: u32 = 2;

/// Case 341 L0x43b-L0x446 and Jotunn_Avalanche_Tectonic_Energy_obj: the slab under the player,
/// 1 + the nodes' added size big, ticking every 0.4 s (Create_0 L10); once activateTimer (2 s ×
/// (1 + Glacial Radiance's duration), L0x43e) runs out its Step_0 (L5-L0x12) takes 0.005 off its
/// scale and alpha a frame until the alpha is gone. The fade's 2-frame delay comes off the wait.
const SLAB: &str = "Jotunn_Avalanche_Tectonic_Energy_obj";
const SLAB_TICK: f32 = 24.;
const SLAB_WAIT: f64 = 2.;
const SLAB_FADE: u32 = 200;
const SLAB_SHRINK: f32 = 0.005;

/// Neverending Winter: case 341 L0x44b makes floor(40 × (1 + the added size)) flakes and the
/// winter's Alarm_0 (L10-L0x22) lays them a frame after the cast, 32° apart, seven to a ring
/// from 32 px out, each ring 16 px wider. Jotunn_Avalanche_Snow_Flake_obj (Create_0 L3-L5,
/// Step_0 L5-L0xc): from 1 px out its circle widens 4 px a frame to its ring and it turns deadly
/// there. Orbit_Parent_obj turns it 4° a frame (Step_0 L7) round a point 6 px below the winter,
/// which keeps 6 px below the player (winter Step_0 L9; Orbit_Parent_obj L5, L0x1e), and sets
/// singleHitListClear as its angle passes 360° (L0x16-L0x19), after event_inherited: the parent
/// reads it after its next check, a frame late. Its hit check comes before its
/// Step places it, so the circle runs a frame behind. It keeps the winter's 4 s destroyTimer
/// (Create_0 L5) and is 0.65 big (Alarm_0 L0x15-L0x16).
const FLAKE: &str = "Jotunn_Avalanche_Snow_Flake_obj";
const FLAKES: f64 = 40.;
const FIRST_RING: f32 = 32.;
const RING_STEP: f32 = 16.;
const RING_FLAKES: u32 = 7;
const FLAKE_ANGLE: f32 = 32.;
const FLAKE_SPEED: f32 = 4.;
const FLAKE_START: f32 = 1.;
const FLAKE_BELOW: f32 = 12.;
const FLAKE_SCALE: f32 = 0.65;
const FLAKE_FRAME: u32 = 1;
const FLAKE_TIMER: f64 = 4.;

/// Snowshade Bait (L0x42a, L0x466-L0x468): Jotunn_Avalanche_Snowshade_obj on the player in place
/// of the avalanche, destroyTimer 2 s × (1 + the node's duration), avalancheFreq 1.2 s × (1 − its
/// rate), avalancheTimer 0.5 s (Create_0 L0xc). Alarm_0 shows it as the idle clone 0.66 big; its
/// Step_0 counts the timer down only while idle, then casts Aurgelmir_Jotunn_Attack_Down_spr and
/// drops an avalanche once the cast passes frame 7 (L4-L0x15); Other_7 ends the cast. The sprites
/// play 10 fps, the case's Jotunn_Avalanche_spr 12 fps until Alarm_0, and a new sprite keeps the
/// frame the last one reached.
const CLONE: &str = "Jotunn_Avalanche_Snowshade_obj";
const CLONE_CAST: &str = "Jotunn_Avalanche_Snowshade_obj:Aurgelmir_Jotunn_Attack_Down_spr";
const CLONE_SCALE: f32 = 0.66;
const CLONE_FIRST: f64 = 0.5;
const CLONE_FREQ: f64 = 1.2;
const CLONE_TIMER: f64 = 2.;
const CLONE_DROP: f64 = 7.;
const CLONE_FRAMES: f64 = 12.;
const CLONE_SPEED: f64 = 10. / 60.;
const CASE_SPEED: f64 = 12. / 60.;

/// Nordic Stigma: PC18 819 (case 1) marks the enemy with Jotunn_Avalanche_Nordic_Stigma_obj, 1.25
/// big, following it for its 0.75 s destroyTimer (Create_0 L5); its Destroy_0 strikes an
/// Explosion_Item_obj with Jotunn_Avalanche_spr there, as big, deadly at 4 frames and gone with
/// the sprite's 8 frames at 12 fps × 0.75.
const MARK: &str = "Jotunn_Avalanche_Nordic_Stigma_obj";
const MARK_SCALE: f32 = 1.25;
const MARK_TIMER: f64 = 0.75;
const STRIKE: &str = "Explosion_Item_obj:Jotunn_Avalanche_spr";
const STRIKE_ACTIVE: u32 = 4;
const STRIKE_LIFE: u32 = 53;

/// What a cast rolls before its objects exist (case 341 L0x416): Further Collapse's echo.
pub(super) struct Rolls {
    echo: bool,
}

/// The cast's rolls, `roll` deciding each node's from its chance.
pub(super) fn rolls(tree: &Tree, mut roll: impl FnMut(&str, f32) -> bool) -> Rolls {
    let echo = tree
        .proc(COLLAPSE, "")
        .is_some_and(|(chance, _)| roll(COLLAPSE, chance));
    Rolls { echo }
}

/// The rolls the cast's own dice make.
fn dealt(tree: &Tree) -> Rolls {
    let mut dice = Dice::of_cast(tree.cast);
    rolls(tree, |_, chance| dice.roll(chance))
}

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &dealt(tree))
}

/// The cast's spawns: the slab, when learned, under the winter's flakes, the clone or the
/// avalanche (L0x43a, L0x449, L0x457).
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, rolls: &Rolls) -> Vec<Spawn> {
    let Some(base) = spawns.first() else {
        return Vec::new();
    };
    let cast = Cast { tree, rolls, base };
    let main = if tree.learned(WINTER) {
        cast.flakes()
    } else if tree.learned(BAIT) {
        cast.bait()
    } else {
        vec![cast.avalanche()]
    };
    let slab = tree.learned(RADIANCE).then(|| cast.slab());
    main.into_iter().chain(slab).collect()
}

/// One stretch of the clone's look from `frame` for `frames`, idle or casting.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Pose {
    pub frame: u32,
    pub frames: u32,
    pub casting: bool,
}

/// The clone step by step until playerAbilityParentStep destroys it in its Step at `last` (the
/// rest of that Step still runs): the ages it drops an avalanche at and how it looks meanwhile.
pub(super) fn snowshade(freq: f64, last: u32) -> (Vec<u32>, Vec<Pose>) {
    let (mut index, mut speed) = (0., CASE_SPEED);
    let (mut casting, mut armed) = (false, true);
    let mut timer = CLONE_FIRST * SECOND;
    let mut drops = Vec::new();
    let mut looks = Vec::new();
    for age in 0..=last {
        if age == 1 {
            speed = CLONE_SPEED;
        }
        if casting {
            if armed && index > CLONE_DROP {
                drops.push(age);
                armed = false;
            }
        } else if timer > 0. {
            timer -= 1.;
            if timer <= 0. {
                timer = freq;
                casting = true;
            }
        }
        if age == last {
            break;
        }
        index += speed;
        if index >= CLONE_FRAMES {
            index -= CLONE_FRAMES;
            armed |= casting;
            casting = false;
        }
        looks.push(casting);
    }
    (drops, poses(&looks))
}

/// The stretches of `looks`, the clone's look in each frame, from the frame Alarm_0 shows it.
fn poses(looks: &[bool]) -> Vec<Pose> {
    let mut poses: Vec<Pose> = Vec::new();
    for (age, &casting) in looks.iter().enumerate().skip(1) {
        match poses.last_mut() {
            Some(pose) if pose.casting == casting => pose.frames += 1,
            _ => poses.push(Pose {
                frame: age as u32,
                frames: 1,
                casting,
            }),
        }
    }
    poses
}

/// One cast: its rolls and the base avalanche.
struct Cast<'a> {
    tree: &'a Tree<'a>,
    rolls: &'a Rolls,
    base: &'a Spawn,
}

impl Cast<'_> {
    /// A node's own stat as a share, in the case's doubles.
    fn share(&self, node: &str, key: &str) -> f64 {
        f64::from(self.tree.own(node, key)) * PERCENT
    }

    /// L0x40a, L0x421: the size Devouring Snowpour and Neverending Winter add.
    fn added(&self) -> f64 {
        self.share(SNOWPOUR, "area_of_effect") + self.share(WINTER, "area_of_effect")
    }

    /// The build's Skill Duration as a share.
    fn stretch(&self) -> f64 {
        f64::from(self.tree.mods.duration_pct) / 100.
    }

    /// Frames a damage object with a destroyTimer of `timer` frames lives.
    fn damage_life(&self, timer: f64) -> u32 {
        jotunn::damage_life(timer, self.stretch())
    }

    /// The age at which playerAbilityParentStep destroys an ability with a destroyTimer of
    /// `timer` frames.
    fn ability_last(&self, timer: f64) -> u32 {
        jotunn::ability_last(timer, self.stretch())
    }

    /// Timeless Cold's frostbite (L0x40e-L0x40f, projEffect 35), rolled once a cast: the cast's
    /// hit × its share, `per` of it on an object dealing the hit 1 / `per` times.
    fn frostbite(&self, per: f32) -> Option<Frostbite> {
        let (chance, _) = self.tree.proc(TIMELESS, "")?;
        Some(Frostbite {
            chance,
            share: self.tree.applies(TIMELESS, "frostbite") / 100. * per,
            lasts: FROSTBITE_FRAMES,
        })
    }

    /// L0x431, L0x457-L0x464: Jotunn_Avalanche_obj on the player, 1.35 × (1 + the added size) and
    /// the build's size bonus big, with the cast's echo and stigma. Other_7: an echo restarts its
    /// animation once and clears its hit map.
    fn avalanche(&self) -> Spawn {
        let base = f64::from(self.base.scale.map_or(1., |[x, _]| x));
        let scale = (base + base * self.added()) as f32 + self.tree.mods.size_bonus;
        let avalanche = Spawn {
            procs: self.stigma().into_iter().collect(),
            frostbite: self.frostbite(1.),
            ..jotunn::avalanche(scale)
        };
        if !self.rolls.echo {
            return avalanche;
        }
        let life = avalanche.life.unwrap_or(0);
        Spawn {
            life: Some(2 * life),
            clears_at: Some(life),
            ..avalanche
        }
    }

    /// PC18 819 (case 1, L0x1f-L0x2a), never zeroed: each avalanche hit marks the enemy; the
    /// strike deals the hit × (1 + the node's share, L0x24). InheritModifiers leaves 819 out of
    /// the mark's list, so a strike never marks again; it keeps the carrier's frostbite.
    fn stigma(&self) -> Option<Proc> {
        if !self.tree.learned(STIGMA) {
            return None;
        }
        let share = 1. + self.tree.own(STIGMA, "cold_skill_damage") / 100.;
        let strike = Spawn {
            object: STRIKE.into(),
            share: Some(share),
            scale: Some([MARK_SCALE; 2]),
            active_from: Some(STRIKE_ACTIVE),
            life: Some(STRIKE_LIFE),
            frostbite: self.frostbite(1. / share),
            ..Spawn::default()
        };
        let mark = Spawn {
            object: MARK.into(),
            at_enemy: true,
            ability: true,
            scale: Some([MARK_SCALE; 2]),
            life: Some(self.ability_last(MARK_TIMER * SECOND)),
            on_end: vec![strike],
            ..Spawn::default()
        };
        Some(Proc {
            chance: 1.,
            spawn: mark,
            pull: None,
            once: false,
        })
    }

    /// Glacial Radiance's slab: full damage, the freeze, frostbite and cold break but no stigma.
    fn slab(&self) -> Spawn {
        let duration = self.share(RADIANCE, "skill_duration");
        let wait = (SLAB_WAIT * SECOND) * (1. + duration);
        Spawn {
            object: SLAB.into(),
            scale: Some([(1. + self.added()) as f32 + self.tree.mods.size_bonus; 2]),
            tick: SLAB_TICK,
            life: Some((wait.ceil() as u32).saturating_sub(FADE_DELAY)),
            fade: SLAB_FADE,
            shrink: SLAB_SHRINK,
            frostbite: self.frostbite(1.),
            ..Spawn::default()
        }
    }

    /// Neverending Winter's flakes, each dealing the full hit; no echo, no stigma.
    fn flakes(&self) -> Vec<Spawn> {
        let count = (FLAKES * (1. + self.added())).floor() as u32;
        let life = self.damage_life(FLAKE_TIMER * SECOND);
        (0..count).map(|i| self.flake(i, life)).collect()
    }

    /// The `i`-th flake: its ring, its angle and the age its ring is reached.
    fn flake(&self, i: u32, life: u32) -> Spawn {
        let ring = FIRST_RING + RING_STEP * (i / RING_FLAKES) as f32;
        let orbit = Orbit {
            radius: FLAKE_START - FLAKE_SPEED,
            spread: FLAKE_SPEED,
            widest: Some(ring),
            speed: FLAKE_SPEED,
            below: FLAKE_BELOW,
            at: FLAKE_ANGLE * i as f32 - FLAKE_SPEED,
            wraps: true,
            late: true,
            ..Orbit::CIRCLE
        };
        Spawn {
            object: FLAKE.into(),
            frame: FLAKE_FRAME,
            scale: Some([FLAKE_SCALE + self.tree.mods.size_bonus; 2]),
            orbit: Some(orbit),
            active_from: Some(((ring - FLAKE_START) / FLAKE_SPEED).ceil() as u32),
            life: Some(life),
            frostbite: self.frostbite(1.),
            ..Spawn::default()
        }
    }

    /// Snowshade Bait's clone and its avalanches, each with the cast's echo and stigma
    /// (InheritModifiers hands them the clone's effects, Step_0 L0x14).
    fn bait(&self) -> Vec<Spawn> {
        let freq = (CLONE_FREQ * SECOND) * (1. - self.share(BAIT, "faster_cast_rate"));
        let timer = (CLONE_TIMER * SECOND) * (1. + self.share(BAIT, "skill_duration"));
        let (drops, poses) = snowshade(freq, self.ability_last(timer));
        let looks = poses.iter().map(|pose| Spawn {
            object: (if pose.casting { CLONE_CAST } else { CLONE }).into(),
            frame: pose.frame,
            ability: true,
            scale: Some([CLONE_SCALE; 2]),
            life: Some(pose.frames),
            ..Spawn::default()
        });
        let avalanche = self.avalanche();
        let dropped = drops.into_iter().map(|frame| Spawn {
            frame,
            ..avalanche.clone()
        });
        looks.chain(dropped).collect()
    }
}

#[cfg(test)]
#[path = "avalanche_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "avalanche_tests.rs"]
mod tests;
