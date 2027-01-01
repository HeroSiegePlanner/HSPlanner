//! Samurai's Quickslash, TalentsSamurai case 128 (Sep 16 exe). The player charges to the cursor,
//! Lightspeed and Multiplicative Duality adding 10 % and 20 % a rank to the speed, and skillsCharge
//! steps whole frames, so the charge ends up to one step past it. Its case-128 end (L0x394-L0x3c4)
//! loops 1 + Dual Hit's r times: each time a Viking_Charge_obj ring where the player stops, the i-th
//! made 0.15 s × i later, or with Switch It Up its r Samurai_Explosive_Kunai_obj 8 px out, 8° apart
//! round the charge (L0x395-L0x3a7), and with Now You See Me a Samurai_Smoke_Bomb_obj (L0x3ba-
//! L0x3c4). Ring, kunai and smoke take the area [71]: Greater Slash's 15 % and Now You See Me's 30 %
//! a rank. Mechanical Advantage throws a kunai every 3 frames of the charge, 8 px behind the player,
//! 180° ± 45° at random (L0x1d6-L0x1e9; here straight back, from the charge's first frame); they
//! are shrapnel, so they burst without throwing any of their own.
//! Spirit Double sends Multiplicative Duality's r (1 unlearned) Samurai_Quickslash_Spirit_Double_obj
//! from 8 px toward the nearest enemy, 8° apart (L0x85-L0xa0): 5 px a frame for 1.5 s, re-hitting
//! every 0.25 s for 20 %/r of the hit; Origin Point leaves one standing where the charge starts, for
//! 25 %/r (L0xa4-L0xb0). Each 30-frame loop of a double's animation ends in a Samurai_Shadowstep_obj
//! at its maxSize 0.75 (Other_7), a ring hollow out to 34 px.
//! Plan Ahead throws Samurai_Battle_Glance_Shadow_obj instead (L0x5c-L0x6b): it flies the charge's
//! speed for 0.4 s, leaving a ring (or Switch It Up's kunai) at 0.25 s and where it ends; then the
//! player charges after it and stops in 1 + Dual Hit's r rings, without Switch It Up, Mechanical
//! Advantage or Now You See Me, whose projEffects the shadow does not hand on.
use crate::skill_mods::Tree;
use crate::skill_sim::{Placement, Spawn, skill};

const SKILL: &str = "quickslash";
const DUAL_HIT: &str = "dual_hit";
const LIGHTSPEED: &str = "lightspeed";
const GREATER_SLASH: &str = "greater_slash";
const SPIRIT_DOUBLE: &str = "spirit_double";
const ORIGIN_POINT: &str = "origin_point";
const SWITCH_IT_UP: &str = "switch_it_up";
const PLAN_AHEAD: &str = "plan_ahead";
const DUALITY: &str = "multiplicative_duality";
const MECHANICAL_ADVANTAGE: &str = "mechanical_advantage";
const NOW_YOU_SEE_ME: &str = "now_you_see_me";
const KUNAI_SKILL: &str = "explosive_kunai";
const KUNAI: &str = "Samurai_Explosive_Kunai_obj";
const DOUBLE: &str = "Samurai_Quickslash_Spirit_Double_obj";
const BURST: &str = "Samurai_Shadowstep_obj";
const SMOKE: &str = "Samurai_Smoke_Bomb_obj";
const SHADOW: &str = "Samurai_Battle_Glance_Shadow_obj";
const PERCENT: f32 = 0.01;
const RING_GAP: u32 = 9;
const SPREAD: f32 = 8.;
const OUT: f32 = 8.;
const HALF: f32 = 0.5;
const BACK: f32 = 180.;
const WAKE_EVERY: usize = 3;
const DOUBLE_SPEED: f32 = 5.;
const DOUBLE_TICK: f32 = 15.;
const DOUBLE_LIFE: u32 = 90;
const DOUBLE_LOOP: u32 = 30;
const BURST_LIFE: u32 = 5;
const SMOKE_TICK: f32 = 60.;
const SMOKE_LIFE: u32 = 210;
const SMOKE_FROM: u32 = 2;
const SHADOW_LIFE: u32 = 24;
const SHADOW_EVERY: u32 = 15;
const EXPLOSION_SCALE: f32 = 1.5;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let quick = Quick::of(tree);
    let target = skill(SKILL).map_or(0., |fx| fx.dummy);
    let used = |charge: &Spawn| quick.used(charge, target);
    let mut made: Vec<Spawn> = spawns.iter().flat_map(used).collect();
    made.extend(quick.doubles(tree));
    made
}

/// What the learned nodes make of one use.
struct Quick {
    rings: u32,
    faster: f32,
    area: f32,
    kunai: u32,
    smoke: bool,
    wake: bool,
    plan: bool,
}

impl Quick {
    fn of(tree: &Tree) -> Self {
        let faster =
            tree.own(LIGHTSPEED, "movement_speed") + tree.own(DUALITY, "projectile_speed_pct");
        let area =
            tree.own(GREATER_SLASH, "area_of_effect") + tree.own(NOW_YOU_SEE_ME, "area_of_effect");
        Self {
            rings: 1 + tree.own(DUAL_HIT, "projectile_count").round() as u32,
            faster: 1. + faster * PERCENT,
            area: 1. + area * PERCENT,
            kunai: tree.own(SWITCH_IT_UP, "projectile_count").round() as u32,
            smoke: tree.learned(NOW_YOU_SEE_ME),
            wake: tree.learned(MECHANICAL_ADVANTAGE),
            plan: tree.learned(PLAN_AHEAD),
        }
    }

    /// The charge to `target` px, or Plan Ahead's shadow and the charge after it.
    fn used(&self, charge: &Spawn, target: f32) -> Vec<Spawn> {
        let ring = charge.on_end.first().cloned().unwrap_or_default();
        let speed = charge.speed * self.faster;
        if self.plan {
            return self.planned(charge, &ring, speed);
        }
        let life = (target / speed).ceil() as u32;
        let charged = Spawn {
            speed,
            life: Some(life),
            on_end: self.ends(&ring, true),
            ..charge.clone()
        };
        let wake = self.wake.then(|| self.wake(speed, life));
        std::iter::once(charged).chain(wake).collect()
    }

    fn planned(&self, charge: &Spawn, ring: &Spawn, speed: f32) -> Vec<Spawn> {
        let shadow = Spawn {
            object: SHADOW.into(),
            ability: true,
            speed,
            life: Some(SHADOW_LIFE),
            ..Spawn::default()
        };
        let after = Spawn {
            frame: SHADOW_LIFE,
            speed,
            life: Some(SHADOW_LIFE),
            on_end: self.ends(ring, false),
            ..charge.clone()
        };
        let mut made = vec![shadow, after];
        for frame in [SHADOW_EVERY, SHADOW_LIFE] {
            let left = |spawn: Spawn| {
                let (sin, cos) = spawn.heading.unwrap_or(0.).to_radians().sin_cos();
                let offset = [
                    speed * frame as f32 + spawn.offset * cos,
                    -spawn.offset * sin,
                ];
                Spawn {
                    layout: vec![Placement { frame, offset }],
                    offset: 0.,
                    ..spawn
                }
            };
            made.extend(self.slash(ring, 0).into_iter().map(left));
        }
        made
    }

    /// The case-128 end, once per ring; `own` charges add Switch It Up's fan and the smoke.
    fn ends(&self, ring: &Spawn, own: bool) -> Vec<Spawn> {
        let once = |i: u32| {
            if !own {
                return vec![self.ring(ring, i)];
            }
            let mut made = self.slash(ring, i);
            made.extend(self.smoke.then(|| self.smoke()));
            made
        };
        (0..self.rings).flat_map(once).collect()
    }

    /// The `i`-th ring, or Switch It Up's fan in its place.
    fn slash(&self, ring: &Spawn, i: u32) -> Vec<Spawn> {
        if self.kunai == 0 {
            return vec![self.ring(ring, i)];
        }
        let n = self.kunai;
        let thrown = |j: u32| Spawn {
            heading: Some(SPREAD * (j as f32 - (n - 1) as f32 * HALF)),
            offset: OUT,
            ..self.kunai(true)
        };
        (0..n).map(thrown).collect()
    }

    fn ring(&self, ring: &Spawn, i: u32) -> Spawn {
        Spawn {
            frame: ring.frame + RING_GAP * i,
            scale: Some([self.area; 2]),
            ..ring.clone()
        }
    }

    /// Explosive Kunai's kunai at the area's scale, bursting at it; shrapnel kunai throw none.
    fn kunai(&self, throws: bool) -> Spawn {
        let base = skill(KUNAI_SKILL).and_then(|fx| fx.spawn.first());
        let base = base.cloned().unwrap_or_default();
        let burst = |end: &Spawn| Spawn {
            scale: Some([EXPLOSION_SCALE * self.area; 2]),
            ..end.clone()
        };
        let ends = base
            .on_end
            .iter()
            .filter(|end| throws || end.object != KUNAI);
        let on_end = ends
            .map(|end| {
                if end.object == KUNAI {
                    end.clone()
                } else {
                    burst(end)
                }
            })
            .collect();
        Spawn {
            scale: Some([self.area; 2]),
            on_end,
            ..base
        }
    }

    fn smoke(&self) -> Spawn {
        Spawn {
            object: SMOKE.into(),
            scale: Some([self.area; 2]),
            active_from: Some(SMOKE_FROM),
            life: Some(SMOKE_LIFE),
            tick: SMOKE_TICK,
            ..Spawn::default()
        }
    }

    /// Mechanical Advantage's kunai thrown back from the charging player.
    fn wake(&self, speed: f32, life: u32) -> Spawn {
        let at = |frame: u32| Placement {
            frame,
            offset: [speed * frame as f32 - OUT, 0.],
        };
        Spawn {
            layout: (0..life).step_by(WAKE_EVERY).map(at).collect(),
            heading: Some(BACK),
            offset: 0.,
            ..self.kunai(false)
        }
    }

    /// Spirit Double's doubles at the nearest enemy and Origin Point's where the charge starts.
    fn doubles(&self, tree: &Tree) -> Vec<Spawn> {
        let spirit = tree.own(SPIRIT_DOUBLE, "splash_of_total_damage") * PERCENT;
        let origin = tree.own(ORIGIN_POINT, "splash_of_total_damage") * PERCENT;
        let n = (tree.own(DUALITY, "projectile_count").round() as u32).max(1);
        let sent = |i: u32| {
            let heading = SPREAD * (i as f32 - (n - 1) as f32 * HALF);
            let (sin, cos) = heading.to_radians().sin_cos();
            Spawn {
                layout: vec![Placement {
                    frame: 0,
                    offset: [OUT * cos, -OUT * sin],
                }],
                heading: Some(heading),
                speed: DOUBLE_SPEED,
                ..double(spirit)
            }
        };
        let sent = (spirit > 0.)
            .then(|| (0..n).map(sent))
            .into_iter()
            .flatten();
        let stays = (origin > 0.).then(|| double(origin));
        sent.chain(stays).collect()
    }
}

/// A double dealing `share` of the hit, each loop of its animation ending in a hollow ring.
fn double(share: f32) -> Spawn {
    let burst = Spawn {
        object: BURST.into(),
        life: Some(BURST_LIFE),
        fade: BURST_LIFE,
        share: Some(share),
        ..Spawn::default()
    };
    Spawn {
        object: DOUBLE.into(),
        faces: Some(0.),
        tick: DOUBLE_TICK,
        life: Some(DOUBLE_LIFE),
        share: Some(share),
        trail: Some(Box::new(crate::skill_motion::Trail {
            every: DOUBLE_LOOP,
            first: DOUBLE_LOOP - 1,
            gap: 0.,
            spawn: burst,
            next: None,
        })),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "quickslash_parity_tests.rs"]
mod parity;
