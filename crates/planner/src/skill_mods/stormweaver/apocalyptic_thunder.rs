//! Stormweaver's Apocalyptic Thunder: TalentsStormWeaver case 396 (Sep 16 exe 0x14680d200,
//! L0x2f5-L0x35f) strikes 30 px above the dummy, hitting every 15 frames for its 28-frame
//! animation; Speed of Sound makes it bigger. Lightning Rod's roll (L0x328-L0x32b) shrinks it to
//! 0.7 and hands it 3 + r waves, Symphony of the Storm (L0x32d-L0x32e) its echoes and Superstorm
//! (L0x334-L0x335) a shockwave. Its Step_0 (0x14a0b3740) makes the shockwave on its first Step
//! with 1 + Superstorm's % of the damage (L0x5-L0x24); each 0.15 s countdown makes one more strike
//! and hands it the count left: a wave 64 px on along the throw, 0.8 as big (L0x27-L0x3e), and an
//! echo within 32 px of where the first struck (L0x45-L0x5d), each with 0.8 of its maker's damage.
//! ProjectileCollision22StormWeaver's [739] (L0xc6-L0xda), Spontaneous Rupture, strikes again
//! where a strike, wave or echo hits on 4r % of its hits, as big, with 10r % of its damage.
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::Tree;
use crate::skill_mods::shaman::storm_shockwave;
use crate::skill_sim::{self, Placement, Spawn, TARGET_ABOVE};

const SKILL: &str = "apocalyptic_thunder";
const SPEED_OF_SOUND: &str = "speed_of_sound";
const RUPTURE: &str = "spontanious_rupture";
const ROD: &str = "lightning_rod";
const SYMPHONY: &str = "symphony_of_the_storm";
const SUPERSTORM: &str = "superstorm";
/// Casts replayed, so Lightning Rod's roll and the echoes' spots show their odds.
pub(super) const CASTS: u64 = 8;
const PERCENT: f32 = 0.01;
const ROD_SCALE: f32 = 0.7;
/// A wave's size and a wave's or echo's damage against its maker's.
const FALLOFF: f32 = 0.8;
const WAVE_STEP: f32 = 64.;
/// 0.15 s counted down 1/60 a Step in doubles runs out on the 10th Step.
const NEXT: u32 = 10;
/// An echo strikes at xSpawn − 32 + irandom(64), ySpawn − 32 + irandom(64).
pub(super) const ECHO_SPREAD: f32 = 64.;
const SHOCKWAVE_FRAME: u32 = 1;

pub(super) fn apply(spawns: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    let mut dice = Dice::of_cast(tree.cast);
    let lucky = tree
        .proc(ROD, "projectile_count")
        .is_some_and(|(chance, _)| dice.roll(chance));
    let mut irandom = || (dice.unit() * (ECHO_SPREAD + 1.)).floor() - ECHO_SPREAD / 2.;
    cast(spawns, tree, lucky, || [irandom(), irandom()])
}

/// A cast whose Lightning Rod roll comes up as given, its echoes where the first strikes.
#[cfg(test)]
pub(super) fn apply_rolled(spawns: &[Spawn], tree: &Tree, lucky: bool) -> Vec<Spawn> {
    cast(spawns, tree, lucky && tree.learned(ROD), || [0., 0.])
}

fn cast(spawns: &[Spawn], tree: &Tree, lucky: bool, spot: impl FnMut() -> [f32; 2]) -> Vec<Spawn> {
    let [strike] = spawns else {
        return spawns.to_vec();
    };
    let rod = if lucky { ROD_SCALE } else { 1. };
    let bigger = rod * (1. + tree.own(SPEED_OF_SOUND, "area_of_effect") * PERCENT);
    let first = Spawn {
        scale: Some(strike.scale.unwrap_or([1., 1.]).map(|s| s * bigger)),
        ..strike.clone()
    };
    let waves = if lucky {
        waves(tree, &first)
    } else {
        Vec::new()
    };
    let echoes = echoes(tree, &first, spot);
    let shockwave = tree.learned(SUPERSTORM).then(|| Spawn {
        target: true,
        frame: SHOCKWAVE_FRAME,
        scale: Some([1., 1.]),
        share: Some(1. + tree.own(SUPERSTORM, "lightning_skill_damage") * PERCENT),
        ..storm_shockwave()
    });
    let strikes = [ruptured(first, tree)]
        .into_iter()
        .chain(waves)
        .chain(echoes);
    strikes.chain(shockwave).collect()
}

/// Lightning Rod's waves, each 64 px further along the throw from the player to the cursor.
fn waves(tree: &Tree, first: &Spawn) -> Vec<Spawn> {
    let count = tree.proc(ROD, "projectile_count").map_or(0., |(_, n)| n);
    let dummy = skill_sim::skill(SKILL).map_or(0., |fx| fx.dummy);
    let (sin, cos) = TARGET_ABOVE.atan2(dummy).sin_cos();
    let wave = |k: u32| {
        let out = WAVE_STEP * k as f32;
        let size = FALLOFF.powi(k as i32);
        let at = Placement {
            frame: NEXT * k,
            offset: [cos * out, -sin * out],
        };
        struck(first, tree, k, size, at)
    };
    (1..=count.round().max(0.) as u32).map(wave).collect()
}

/// Symphony of the Storm's echoes, each at its own `spot` off where the first strikes.
fn echoes(tree: &Tree, first: &Spawn, mut spot: impl FnMut() -> [f32; 2]) -> Vec<Spawn> {
    let count = tree.own(SYMPHONY, "projectile_count").round().max(0.) as u32;
    let echo = |k: u32| {
        let at = Placement {
            frame: NEXT * k,
            offset: spot(),
        };
        struck(first, tree, k, 1., at)
    };
    (1..=count).map(echo).collect()
}

/// The `k`-th strike after the first, `size` times as big, at `at`.
fn struck(first: &Spawn, tree: &Tree, k: u32, size: f32, at: Placement) -> Spawn {
    let strike = Spawn {
        layout: vec![at],
        scale: first.scale.map(|scale| scale.map(|s| s * size)),
        share: Some(first.share.unwrap_or(1.) * FALLOFF.powi(k as i32)),
        ..first.clone()
    };
    ruptured(strike, tree)
}

/// `strike` with Spontaneous Rupture's roll on each of its hits.
fn ruptured(strike: Spawn, tree: &Tree) -> Spawn {
    let Some((chance, damage)) = tree.proc(RUPTURE, "of_total_damage") else {
        return strike;
    };
    let rupture = Spawn {
        frame: 0,
        target: false,
        layout: Vec::new(),
        of_scale: Some(1.),
        share: Some(strike.share.unwrap_or(1.) * damage * PERCENT),
        ..strike.clone()
    };
    let procs = vec![Proc {
        chance,
        spawn: rupture,
        pull: None,
        once: false,
    }];
    Spawn { procs, ..strike }
}

#[cfg(test)]
#[path = "apocalyptic_thunder_parity_tests.rs"]
mod parity;
