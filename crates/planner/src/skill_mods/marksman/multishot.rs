//! Marksman's Multishot: talent case 40 (Sep 16 exe 0x14628cdd9) arms an attack whose
//! attackClasses fires [76] = round(round(n·(1 + p12.s9%))·(1 + p13.s9%)) weapon arrows, n = 4 +
//! Stacked Quiver's 2r, [77] = 8° apart on one singleHitPackId ([78] = 0, L0xfb-L0x107; attackClasses
//! 0x1402b406d, 0x1402c2e25): the salvo hits the dummy once. Concentration Volley sets [77] = 2
//! and [78] (L0x121-L0x122), so every arrow keeps a pack of its own. An arrow's hit makes
//! Tornadoshot's r Marksman_Cycloning_Projectile_obj on the enemy, ceil(damage / r) each ([363]),
//! and Arrow Nova's 2 + 2r Marksman_Turret_Arrow_obj (PC03 case 364, 0x145180a50).
//! The build's extra projectiles (XPR) are left out; one pack hits once whatever its count.
//! [363]'s creator is unread: every tornado starts at orbitAngle 0 (Create_0) and the nova's
//! arrows head 360/m·i°; the arrows start on the enemy, so their heading changes no hit.
use super::{around, arrow, fan, turret_arrow};
use crate::skill_effects::{Breakout, Drift, Orbit, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::demonspawn::unless_one;
use crate::skill_mods::jotunn::damage_life;
use crate::skill_mods::pyro::sure;
use crate::skill_sim::{self, Spawn};

const SKILL: &str = "multishot";
const QUIVER: &str = "stacked_quiver";
const TORNADOSHOT: &str = "tornadoshot";
const NOVA: &str = "arrow_nova";
const VOLLEY: &str = "concentration_volley";
const PERCENT: f64 = 0.01;
/// L0x19: arrows before the nodes, and [77] without and with Concentration Volley.
const ARROWS: f64 = 4.;
const APART: f32 = 8.;
const VOLLEY_APART: f32 = 2.;
/// p12.s9 = −(20 + 10r)%: Arrow Nova's fewer arrows (talent table p12).
const NOVA_FEWER: f64 = 20.;
const NOVA_FEWER_STEP: f64 = 10.;
/// Marksman_Cycloning_Projectile_obj Create_0 (0x1488ac430): orbitRadius 16, orbit_speed 20,
/// orbitTimer 0.4 s, destroyTimer 0.85 s, 0.8 big. Step_0 (0x1488ade50) widens its circle 2 px
/// and turns it 20° a Step, image_angle = orbitAngle + 90, until the Step that finds orbitTimer
/// out sends it along image_angle at 1.4 × orbit_speed.
pub(super) const TORNADO: &str = "Marksman_Cycloning_Projectile_obj";
const TORNADO_RADIUS: f32 = 16.;
const TORNADO_TURN: f32 = 20.;
pub(super) const TORNADO_WIDEN: f32 = 2.;
pub(super) const TORNADO_FACE: f32 = 90.;
pub(super) const TORNADO_ORBIT: u32 = 25;
const TORNADO_SPEED: f32 = 28.;
pub(super) const TORNADO_TIMER: f64 = 51.;
pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let Some(fx) = skill_sim::skill(SKILL) else {
        return spawns.to_vec();
    };
    salvo(tree, [fx.dummy, 0.])
}

/// One attack's arrows with the dummy at `dummy`: every arrow of its own pack hits, otherwise
/// the one nearest the aim does and the rest fly through.
fn salvo(tree: &Tree, dummy: [f32; 2]) -> Vec<Spawn> {
    let volley = tree.learned(VOLLEY);
    let apart = if volley { VOLLEY_APART } else { APART };
    let turns: Vec<f32> = fan(arrows(tree), apart).collect();
    let nearest = turns
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| a.abs().total_cmp(&b.abs()))
        .map(|(i, _)| i);
    let arrow = |(i, &turn): (usize, &f32)| {
        let hits = volley || Some(i) == nearest;
        Spawn {
            procs: if hits { procs(tree, dummy) } else { Vec::new() },
            ability: !hits,
            ends_on_contact: hits,
            ..arrow(turn)
        }
    };
    turns.iter().enumerate().map(arrow).collect()
}

/// [76]: the arrows after Arrow Nova's fewer and Concentration Volley's more, in GML's round.
fn arrows(tree: &Tree) -> u32 {
    let n = ARROWS + f64::from(tree.own(QUIVER, "projectile_count"));
    let fewer = tree
        .node(NOVA)
        .map_or(0., |(_, r)| NOVA_FEWER + NOVA_FEWER_STEP * f64::from(r));
    let more = f64::from(tree.own(VOLLEY, "of_total_damage"));
    let n = (n * (1. - fewer * PERCENT)).round_ties_even() * (1. + more * PERCENT);
    n.round_ties_even().max(1.) as u32
}

/// What an arrow's hit makes: Tornadoshot's tornados and Arrow Nova's arrows.
fn procs(tree: &Tree, dummy: [f32; 2]) -> Vec<Proc> {
    let tornados = tree.own(TORNADOSHOT, "projectile_count") as u32;
    let novas = tree.own(NOVA, "projectile_count") as u32;
    let stretch = f64::from(tree.mods.duration_pct) * PERCENT;
    let tornado = (0..tornados).map(|_| tornado(dummy, 1. / tornados as f32, stretch));
    let nova = around(novas).map(|heading| turret_arrow(dummy, heading));
    tornado.chain(nova).map(sure).collect()
}

/// A tornado dealing `share` round the enemy at `dummy`: out along its widening circle, then off.
fn tornado(dummy: [f32; 2], share: f32, stretch: f64) -> Spawn {
    Spawn {
        object: TORNADO.into(),
        at_enemy: true,
        orbit: Some(Orbit {
            radius: TORNADO_RADIUS,
            speed: TORNADO_TURN,
            spread: TORNADO_WIDEN,
            turns: true,
            face: TORNADO_FACE,
            fly: TORNADO_FACE,
            drift: Some(Drift {
                from: dummy,
                step: [0., 0.],
            }),
            breakout: Some(Breakout {
                at: TORNADO_ORBIT,
                speed: TORNADO_SPEED,
            }),
            ..Orbit::CIRCLE
        }),
        life: Some(damage_life(TORNADO_TIMER, stretch)),
        share: unless_one(share),
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "multishot_parity_tests.rs"]
mod parity;
#[cfg(test)]
#[path = "multishot_tests.rs"]
mod tests;
