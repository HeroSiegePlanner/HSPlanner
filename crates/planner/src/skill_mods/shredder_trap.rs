//! Demon Slayer's Shredder Trap: talent case 186 (Sep 16 exe 0x1464cdd6b) makes n = 1 + XPR
//! Demon_Slayer_Shredder_Trap_obj in one frame, 12° apart round the aim (L0x193-L0x1a7), each
//! thrown at the point as far off as the cursor along its own direction (L0x1c4-L0x1c5). A trap
//! lands, hops once and stays, growing on the ground to maxScale (L0x14b, L0x191) and hitting
//! every 0.4 s until Alarm_10 fades it out, still hitting (Step_0 L0x21-L0x3b). Blood Hungry
//! Blades' hit grows it for good (PC11 611), Bits and Pieces' makes three
//! Demon_Slayer_Bullet_Hell_obj round the enemy (PC11 612). Comeback with a Cut halves its life
//! and flies it back at 85r % (L0x17a-L0x17c), Woodshop throws 2r more at maxScale × 0.45 and
//! 50r % (L0x17f-L0x182), Circular Cutting circles 1 + r more round the player instead
//! (L0x185-L0x188), Gigashredder grows it and creeps it at the enemy (L0x18b-L0x18d).
//! Ripping Shredderblade's and Cutting Power's once-a-throw rolls only mark the enemy;
//! the preview leaves them out.
use super::Tree;
use super::blender::shrinks;
use super::demon_slayer::{burst, fragments};
use super::demonspawn::{odds, rolled, unless_one};
use super::jotunn::{damage_life, damage_timer_out};
use crate::skill_effects::{Orbit, Proc, Swell};
use crate::skill_hops::{Back, Hops, Rest};
use crate::skill_orbit::Sway;
use crate::skill_scale::Grow;
use crate::skill_sim::{self, Fall, Spawn};

const SKILL: &str = "shredder_trap";
const BLOOD: &str = "blood_hungry_blades";
const BITS: &str = "bits_and_pieces";
const BIGGER: &str = "bigger_and_sharper_blades";
const COMEBACK: &str = "comeback_with_a_cut";
const WOODSHOP: &str = "woodshop";
const CIRCULAR: &str = "circular_cutting";
const GIGA: &str = "gigashredder";
const PERCENT: f32 = 0.01;
pub(super) const TRAP: &str = "Demon_Slayer_Shredder_Trap_obj";
/// Create_0: yy 10 rising 3 a frame against gravity 0.25 from PDP Alarm_11's frame 2. The sim's
/// age a falls as the game's frame a − 1 and pulls from age 2, so its fall starts a step back.
const HEIGHT: f32 = 10.;
const RISE: f32 = 3.;
const GRAVITY: f32 = 0.25;
const FALL: Fall = Fall {
    height: HEIGHT - RISE,
    height_step: 0.,
    z_speed: RISE + GRAVITY,
    gravity: GRAVITY,
};
/// Step_0 L0x24-L0x25: the hop of its first landing.
const HOP_HEIGHT: f32 = 5.;
const HOP_LIFT: f32 = 1.;
/// Create_0's 0.5, growing 0.075 a frame on the ground to maxScale 0.8 (L0x14b); Alarm_10's fade
/// takes 0.075 a frame (Step_0 L0x2d-L0x3b).
const SCALE: f32 = 0.5;
const MAX_SCALE: f32 = 0.8;
const GROW: f32 = 0.075;
/// destroyTimer 4 s (L0x14a), counted down from Alarm_0's frame 1.
const TIMER: f64 = 241.;
/// tick_frequency 0.4 s.
const TICK: f32 = 24.;
/// Hits a trap lands at most, for the most PC11 611 can grow it.
const MOST_HITS: f32 = 11.;
/// PC11 612: three fragments at deltaSpeed 8, made by an unseen carrier on the enemy hit.
const FRAGMENT_SPEED: f32 = 8.;
const BURST: &str = "ProjectileCollision11DemonSlayer_612";
/// L0x17c: Comeback halves destroyTimer; Alarm_10 then flies the trap back at deltaSpeed 5 and
/// sets destroyTimer 4 s again, unstretched, so a trap still out then fades.
const COMEBACK_TIMER: f64 = 121.;
const COMEBACK_SPEED: f32 = 5.;
const COMEBACK_LIFE: u32 = 240;
/// L0x180: Woodshop's maxScale × 0.45.
const WOODSHOP_SCALE: f32 = 0.45;
/// Step_0 L0x16: Gigashredder's deltaSpeed toward the enemy.
const CREEP: f32 = 3.;
/// Circular Cutting's singleHit blades at scale 1.0 (they never read maxScale), turning 6° a
/// Step: Create_0's orbit_speed 7 and orbitRadius 96 swaying 1 px a Step between 64 and 104,
/// round a point 6 px below the player (Orbit_Parent_obj). Their Step waits for their own Alarm_0's activation
/// (L0x1c), so they first turn at age 2, still 96 px out; the case's destroyTimer, counted from
/// then as the trap's, ends them.
const BLADE: &str = "Demon_Slayer_Shredder_Trap_Orbit_obj";
const BLADE_SPEED: f32 = 7.;
const BLADE_SPIN: f32 = 6.;
const BLADE_RADIUS: f32 = 96.;
const BLADE_SWAY: Sway = Sway {
    low: 64.,
    high: 104.,
    step: 1.,
};
const BLADE_FROM: u32 = 2;
const BELOW: f32 = 6.;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    cast(tree, [fx.dummy, 0.], false)
}

/// The use with the dummy, and the cursor on it, at `dummy` and the aim along +x; `weighs` lays
/// Bits and Pieces' rolls out at their odds, as the engine averages them.
pub(super) fn cast(tree: &Tree, dummy: [f32; 2], weighs: bool) -> Vec<Spawn> {
    armed(tree, dummy, weighs, 0)
}

/// The use with `extra` item projectiles, more traps in the fan (L0x194).
pub(super) fn armed(tree: &Tree, dummy: [f32; 2], weighs: bool, extra: u32) -> Vec<Spawn> {
    let stretch = f64::from(tree.mods.duration_pct) / 100.;
    let woodshop = tree.learned(WOODSHOP);
    let cut = if woodshop {
        tree.own(WOODSHOP, "of_total_damage") * PERCENT
    } else {
        1.
    };
    let aoe = (tree.own(BIGGER, "projectile_size") + tree.own(GIGA, "area_of_effect")) * PERCENT;
    let small = if woodshop { WOODSHOP_SCALE } else { 1. };
    let max = MAX_SCALE * small * (1. + aoe) + tree.mods.size_bonus;
    // The engine averages hits, and 611's rare fading hit below maxScale 0.9 has no row
    // (≤ +0.11 a trap at r5); its parity replay leaves the swell out.
    let swell = swell(tree).filter(|_| !weighs);
    let largest = max + swell.map_or(0., |swell| swell.step * MOST_HITS);
    let back = tree.learned(COMEBACK).then(|| Back {
        at: damage_timer_out(COMEBACK_TIMER, stretch) + 1,
        speed: COMEBACK_SPEED,
        share: tree.own(COMEBACK, "of_total_damage") * PERCENT,
    });
    let hits = Spawn {
        swell,
        share: unless_one(cut),
        procs: bits(tree, dummy, weighs, cut, stretch),
        ..Spawn::default()
    };
    if tree.learned(CIRCULAR) {
        let timer = if back.is_some() {
            COMEBACK_TIMER
        } else {
            TIMER
        };
        let more = tree.own(CIRCULAR, "projectile_count") + tree.own(WOODSHOP, "projectile_count");
        return vec![Spawn {
            object: BLADE.into(),
            orbit: Some(Orbit {
                radius: BLADE_RADIUS - (BLADE_FROM - 1) as f32 * BLADE_SWAY.step,
                speed: BLADE_SPEED,
                count: 1 + more as u32 + extra,
                below: BELOW,
                from: BLADE_FROM,
                wraps: true,
                late: true,
                sway: Some(BLADE_SWAY),
                spin: BLADE_SPIN,
                ..Orbit::CIRCLE
            }),
            life: Some(damage_life(timer, stretch)),
            ..hits
        }];
    }
    let rest = Rest {
        throw: dummy[0].hypot(dummy[1]) / airborne(),
        creep: if tree.learned(GIGA) { CREEP } else { 0. },
        back,
    };
    let trap = Spawn {
        object: TRAP.into(),
        extra: extra + tree.own(WOODSHOP, "projectile_count") as u32,
        fall: Some(FALL),
        hops: Some(Box::new(Hops {
            height: HOP_HEIGHT,
            lift: HOP_LIFT,
            rest: Some(rest),
            ..Hops::default()
        })),
        scale: Some([SCALE; 2]),
        grow: Some(Grow {
            step: GROW,
            max: Some(max),
            grounded: true,
            ..Grow::default()
        }),
        life: Some(back.map_or(damage_timer_out(TIMER, stretch), |back| {
            back.at + COMEBACK_LIFE
        })),
        fade: shrinks(f64::from(largest)) - 1,
        shrink: GROW,
        tick: TICK,
        ..hits
    };
    vec![trap]
}

/// Alarm_0's frames in the air: (zSpeed + √(zSpeed² + 2·g·yy)) / g.
fn airborne() -> f32 {
    (RISE + (RISE * RISE + 2. * GRAVITY * HEIGHT).sqrt()) / GRAVITY
}

/// Blood Hungry Blades: a hit's roll adds 0.01r to the trap's scale for good (PC11 611).
fn swell(tree: &Tree) -> Option<Swell> {
    let (chance, size) = tree.proc(BLOOD, "projectile_size")?;
    Some(Swell {
        every: 0,
        chance,
        step: size * PERCENT,
        damage: 0.,
        on_hit: true,
    })
}

/// Bits and Pieces' roll on a trap's hit: three fragments at (1 + 0.2r) of its damage.
/// The fragments head off the aim as 607's do off their carrier; 612's directions are
/// unread.
fn bits(tree: &Tree, dummy: [f32; 2], weighs: bool, cut: f32, stretch: f64) -> Vec<Proc> {
    let Some((chance, damage)) = tree.proc(BITS, "physical_skill_damage") else {
        return Vec::new();
    };
    let (chance, share) = odds(weighs, chance, cut * (1. + damage * PERCENT));
    let then = fragments(dummy, 0., FRAGMENT_SPEED, share, stretch).collect();
    vec![rolled(chance, burst(BURST, then))]
}

#[cfg(test)]
#[path = "shredder_trap_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "shredder_trap_tests.rs"]
mod tests;
