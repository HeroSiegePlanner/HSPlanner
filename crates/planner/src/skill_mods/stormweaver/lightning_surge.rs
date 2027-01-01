//! Stormweaver's Lightning Surge: TalentsStormWeaver case 383 (Sep 16 exe 0x14680d200) makes a ray
//! 8 px out along the aim at 0.75 of 7.5 px a frame (S11). Its Step_0 (0x14a0c0e50) grows its width
//! and height while both are under 1 and otherwise thins its height by 0.1, until the height is
//! gone. Supercharged fans 3 + r rays 12° apart, each dealing 0.5r of the hit, with heights growing
//! 1.4× faster (L0xe2-L0xe5, L0xf0). Alarm_0 restores the full speed once a ray is 0.75 long
//! (Step_0 L0xb-L0xc), after it has passed the dummy, so the rays keep 0.75 of it here.
//! Surging Comeback's ray, once its height is gone, turns to the player at 0.05 × 1.85, steps
//! 0.05 of its 424 px sprite on, clears its hit list and deals (1 + its %) (Step_0 L0x1b-L0x25);
//! the list clears after the next hit check (Player_Damage_Parent_obj Step_0 L0x67-L0x69).
//! ProjectileCollision22StormWeaver rolls a ray's hit effects where the ray is: Grounding Surge's
//! [725] makes r rays 22° apart, 8 px out, capped at 0.6, with its % (L0x1cc-L0x1e5); Storm
//! Summoner's [724] a 0.4 Storm Cloud for 1 s with its % (L0xa1-L0xb6); Concurrent Current's
//! [726] a tether from the player to the target for 2 s, hitting it every 0.4 s with its %
//! (L0x18c-L0x1a5, tether Create_0 L0x5-L0x6), which a later hit on the same target adds its
//! damage to (L0x1a7-L0x1a9) and the sim plays as a tether of its own. Player_Damage_Parent_obj's
//! Alarm_11 arms what PC22 makes at age 2 (Create_0 L0xd6, Alarm_11 L0xfe).
use crate::skill_effects::Proc;
use crate::skill_mods::Tree;
use crate::skill_scale::{self, Grow};
use crate::skill_sim::Spawn;

const SUPERCHARGED: &str = "supercharged";
const COMEBACK: &str = "surging_comeback";
const GROUNDING: &str = "grounding_surge";
const SUMMONER: &str = "storm_summoner";
const CURRENT: &str = "concurrent_current";
const TOTAL: &str = "of_total_damage";
const SURGE: &str = "Stormweaver_Lightning_Surge_obj";
pub(super) const CLOUD: &str = "Stormweaver_Storm_Cloud_obj";
pub(super) const TETHER: &str = "Stormweaver_Lightning_Surge_Tether_obj";
/// ProjectileCollision22StormWeaver making Grounding Surge's rays: unseen, it ends at once.
pub(super) const BURST: &str = "ProjectileCollision22StormWeaver";
/// Supercharged's yScaling × (1 + 0.4) (L0xe5, L0xf0).
const TALLER: f32 = 1.4;
const PERCENT: f32 = 0.01;
/// Frames searched for the end of a ray's height.
const LONGEST: usize = 600;
/// Alarm_0's share of the speed a ray starts with (L0xa).
const SLOWED: f32 = 0.75;
const BACK: f32 = 180.;
const RETURN_SCALE: [f32; 2] = [0.05, 1.85];
const SPRITE_WIDTH: f32 = 424.;
const RETURN_HITS_FROM: u32 = 1;
const SPLIT_TURN: f32 = 22.;
const SPLIT_OUT: f32 = 8.;
const SPLIT_TOP: f32 = 0.6;
/// Lightning_Surge_obj's Create_0 scale, which Grounding Surge's rays keep.
const SPLIT_SCALE: [f32; 2] = [0.2, 1.55];
const ARMED: u32 = 2;
const CLOUD_SCALE: f32 = 0.4;
const CLOUD_LIFE: u32 = 60;
const CLOUD_FADE: u32 = 20;
const CLOUD_TICK: f32 = 30.;
const TETHER_LIFE: u32 = 120;
const TETHER_TICK: f32 = 24.;
const CERTAIN: f32 = 1.;

/// A proc's chance as given its node and its own chance.
pub(super) type Odds<'a> = &'a dyn Fn(&str, f32) -> f32;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    cast(spawns, tree, &|_, chance| chance)
}

/// The rays of a cast, their procs at `odds`.
pub(super) fn cast(spawns: &[Spawn], tree: &Tree, odds: Odds) -> Vec<Spawn> {
    let surge = Surge { tree, odds };
    spawns.iter().map(|spawn| surge.ray(spawn)).collect()
}

struct Surge<'a> {
    tree: &'a Tree<'a>,
    odds: Odds<'a>,
}

impl Surge<'_> {
    fn own(&self, node: &str, key: &str) -> f32 {
        self.tree.own(node, key) * PERCENT
    }

    /// The cast's ray, Supercharged's fan of them, their procs and Surging Comeback's return.
    fn ray(&self, spawn: &Spawn) -> Spawn {
        let rays = self.tree.own(SUPERCHARGED, "projectile_count") as u32;
        let (taller, share) = match rays {
            0 => (1., spawn.share),
            _ => (TALLER, Some(self.own(SUPERCHARGED, TOTAL))),
        };
        let grow = spawn.grow.map(|grow| Grow {
            y_step: grow.y_step.map(|step| step * taller),
            ..grow
        });
        let ray = Spawn {
            grow,
            extra: spawn.extra + rays,
            share,
            procs: self.procs(spawn, share.unwrap_or(1.)),
            ..spawn.clone()
        };
        let ray = Spawn {
            life: lifetime(&ray).or(ray.life),
            ..ray
        };
        Spawn {
            on_end: self.comeback(spawn, &ray).into_iter().collect(),
            ..ray
        }
    }

    fn comeback(&self, spawn: &Spawn, ray: &Spawn) -> Option<Spawn> {
        let more = self.own(COMEBACK, "lightning_skill_damage");
        if more <= 0. {
            return None;
        }
        let share = ray.share.unwrap_or(1.) * (1. + more);
        let back = Spawn {
            turn: Some(BACK),
            offset: SPRITE_WIDTH * RETURN_SCALE[0],
            speed: ray.speed / SLOWED,
            extra: 0,
            scale: Some(RETURN_SCALE),
            active_from: Some(RETURN_HITS_FROM),
            share: Some(share),
            procs: self.procs(spawn, share),
            on_end: Vec::new(),
            ..ray.clone()
        };
        Some(Spawn {
            life: lifetime(&back).or(back.life),
            ..back
        })
    }

    /// The hit effects of a ray dealing `share`.
    fn procs(&self, spawn: &Spawn, share: f32) -> Vec<Proc> {
        let proc = |node: &str, chance: f32, spawn: Spawn| Proc {
            chance: (self.odds)(node, chance),
            spawn,
            pull: None,
            once: false,
        };
        let count = self.tree.proc(GROUNDING, "projectile_count");
        let split = self.tree.proc(GROUNDING, TOTAL).zip(count);
        let split = split.map(|((chance, damage), (_, n))| {
            proc(
                GROUNDING,
                chance,
                grounded(spawn, n as u32, share * damage * PERCENT),
            )
        });
        let cloud = self
            .tree
            .proc(SUMMONER, TOTAL)
            .map(|(chance, damage)| proc(SUMMONER, chance, summoned(share * damage * PERCENT)));
        let tether = Some(self.own(CURRENT, TOTAL))
            .filter(|&damage| damage > 0.)
            .map(|damage| proc(CURRENT, CERTAIN, tethered(share * damage)));
        [split, cloud, tether].into_iter().flatten().collect()
    }
}

/// Grounding Surge's `n` rays fanned on the hit ray's line, each a Create_0 ray capped at 0.6.
fn grounded(spawn: &Spawn, n: u32, share: f32) -> Spawn {
    let mid = n.saturating_sub(1) as f32 / 2.;
    let ray = |i: u32| {
        let ray = Spawn {
            object: SURGE.into(),
            turn: Some(SPLIT_TURN * (i as f32 - mid)),
            offset: SPLIT_OUT,
            speed: spawn.speed,
            scale: Some(SPLIT_SCALE),
            grow: spawn.grow.map(|grow| Grow {
                max: Some(SPLIT_TOP),
                ..grow
            }),
            shrink: spawn.shrink,
            active_from: Some(ARMED),
            share: Some(share),
            ..Spawn::default()
        };
        Spawn {
            life: lifetime(&ray),
            ..ray
        }
    };
    Spawn {
        object: BURST.into(),
        ability: true,
        life: Some(0),
        on_end: (0..n).map(ray).collect(),
        ..Spawn::default()
    }
}

/// Storm Summoner's 0.4 Storm Cloud, ticking every 0.5 s for 1 s and its 20-frame fade.
pub(super) fn summoned(share: f32) -> Spawn {
    Spawn {
        object: CLOUD.into(),
        scale: Some([CLOUD_SCALE; 2]),
        faces: Some(0.),
        life: Some(CLOUD_LIFE),
        fade: CLOUD_FADE,
        tick: CLOUD_TICK,
        active_from: Some(ARMED),
        share: Some(share),
        ..Spawn::default()
    }
}

/// Concurrent Current's tether, held on the target it was made for.
fn tethered(share: f32) -> Spawn {
    Spawn {
        object: TETHER.into(),
        at_enemy: true,
        faces: Some(0.),
        life: Some(TETHER_LIFE),
        tick: TETHER_TICK,
        active_from: Some(ARMED),
        share: Some(share),
        ..Spawn::default()
    }
}

/// Frames until the ray's height is gone.
pub(super) fn lifetime(ray: &Spawn) -> Option<u32> {
    let max = ray.grow.and_then(|grow| grow.max);
    std::iter::successors(ray.scale, |&scale| {
        Some(skill_scale::next(ray, scale, max, false, false))
    })
    .take(LONGEST)
    .position(|[_, height]| height <= 0.)
    .map(|frames| frames as u32)
}

#[cfg(test)]
#[path = "lightning_surge_parity_tests.rs"]
mod parity;
