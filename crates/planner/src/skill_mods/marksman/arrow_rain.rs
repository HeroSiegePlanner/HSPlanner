//! Marksman's Arrow Rain: TalentsMarksman case 41 (Sep 16 exe 0x14628f573) creates a
//! Marksman_Arrow_Rain_obj (Kill Command: Marksman_Arrow_Rain_Kill_Command_obj) 6 px above the
//! cursor and sets it after its Create_0 (L0x153-L0x1aa): image_xscale 4 × (1 + Coverage's 7r %),
//! 0.55 of that and procPadding 16 instead of 30 with Contract Killer, procProj Rain of Pain's r.
//! Its Step_0 (0x148852dc0) drops 3 waves 0.25 s apart, the first on its first Step:
//! floor(sprite_width / procPadding) rings procPadding apart, ring i holding n arrows 360/n·j + 45i°
//! round it, n from 1 growing 3 + procProj + i a ring. A Marksman_Raining_Arrow_obj falls from
//! 360 + 10j, and its Destroy_0 (0x1488ff030) explodes it with an Explosion_Item_obj its size, 0.35,
//! big; it rolls Split Fall's 3r % for 5 Marksman_Turret_Arrow_obj 8 px out, 120° apart, 15r % of
//! the hit, and Arrow Splinter's 12r % for r of them 360/r·i° from where it lands, 55r % of the hit.
//! Kill Command's object (Step_0 0x14884c810) drops 5r waves 0.1 s apart, floor(100 / 24) = 4 rings
//! 24 px apart from n = 2 without procProj or the rolls, and steps 64 px along the aim after each.
//! The rain's indicators hit nothing and are left out.
use super::{around, turret_arrow};
use crate::skill_mods::Tree;
use crate::skill_mods::jotunn::along;
use crate::skill_mods::pyro::{self, lengthdir, toward};
use crate::skill_sim::{Fall, Placement, Spawn};

const SKILL: &str = "arrow_rain";
const RAIN_OF_PAIN: &str = "rain_of_pain";
const COVERAGE: &str = "coverage";
const SPLIT_FALL: &str = "split_fall";
const SPLINTER: &str = "arrow_splinter";
const KILL_COMMAND: &str = "kill_command";
const CONTRACT_KILLER: &str = "contract_killer";
const DAMAGE: &str = "physical_skill_damage";
const PERCENT: f32 = 0.01;
/// Create_0's image_xscale on the 30 px Marksman_Arrow_Rain_spr, and its procPadding.
const WIDTH: f32 = 30.;
const SCALE: f32 = 4.;
const PADDING: f32 = 30.;
const KILLER_SCALE: f32 = 0.55;
const KILLER_PADDING: f32 = 16.;
const WAVES: u32 = 3;
const WAVE_GAP: u32 = 15;
const FIRST_WAVE: u32 = 1;
const FIRST_RING: u32 = 1;
const RING_GROWTH: u32 = 3;
const RING_TURN: f32 = 45.;
/// Raining_Arrow Create_0: gravity 0.25 from a standstill, pointing down, size 0.35.
const RAIN: &str = "Marksman_Raining_Arrow_obj";
const FALL: Fall = Fall {
    height: 360.,
    height_step: 0.,
    z_speed: 0.,
    gravity: 0.25,
};
const HEIGHT_STEP: f32 = 10.;
const DOWN: f32 = 270.;
const BLAST_SIZE: f32 = 0.35;
/// Destroy_0 L0x1a-L0x31: Split Fall's arrows, two pairs sharing a heading.
const ROLL: &str = "Marksman_Raining_Arrow_obj_Destroy_0";
const SPLIT: u32 = 5;
const SPLIT_TURN: f32 = 120.;
const SPLIT_OUT: f32 = 8.;
const KILL_GAP: u32 = 6;
const KILL_PADDING: f32 = 24.;
const KILL_RINGS: u32 = 4;
const KILL_FIRST_RING: u32 = 2;
const KILL_STEP: f32 = 64.;
// The preview keeps 256 objects, so past 8 waves (240 arrows) it would drop the near
// waves' blasts; the 9th wave on lands at the 1280 px view's edge and beyond, past the dummy.
const DRAWN_WAVES: u32 = 8;

pub(super) fn apply(_: &[Spawn], tree: &Tree) -> Vec<Spawn> {
    if tree.learned(KILL_COMMAND) {
        kill_command(tree)
    } else {
        rain(tree)
    }
}

/// Every arrow of the rain, its waves falling on one spot.
fn rain(tree: &Tree) -> Vec<Spawn> {
    let (shrink, padding) = if tree.learned(CONTRACT_KILLER) {
        (KILLER_SCALE, KILLER_PADDING)
    } else {
        (1., PADDING)
    };
    let coverage = 1. + tree.own(COVERAGE, "area_of_effect") * PERCENT;
    let rings = (WIDTH * SCALE * coverage * shrink / padding).floor() as u32;
    let extra = tree.own(RAIN_OF_PAIN, "projectile_count") as u32;
    let cursor = pyro::cursor(SKILL);
    rings_of(rings, padding, FIRST_RING, extra)
        .into_iter()
        .map(|(offset, j)| {
            let at = [cursor[0] + offset[0], cursor[1] + offset[1]];
            let waves = (0..WAVES).map(|w| (FIRST_WAVE + WAVE_GAP * w, offset));
            let rolls = [split_fall(tree, at), splinter(tree, at)];
            let ends = std::iter::once(blast()).chain(rolls.into_iter().flatten());
            arrow(j, waves, ends.collect())
        })
        .collect()
}

/// Kill Command's arrows, each wave 64 px further along the aim.
fn kill_command(tree: &Tree) -> Vec<Spawn> {
    let waves = (tree.own(KILL_COMMAND, "projectile_count") as u32).min(DRAWN_WAVES);
    let aim = toward([0., 0.], pyro::cursor(SKILL));
    rings_of(KILL_RINGS, KILL_PADDING, KILL_FIRST_RING, 0)
        .into_iter()
        .map(|(offset, j)| {
            let wave = |w: u32| {
                let spot = along(offset, aim, KILL_STEP * w as f32);
                (FIRST_WAVE + KILL_GAP * w, spot)
            };
            arrow(j, (0..waves).map(wave), vec![blast()])
        })
        .collect()
}

/// Where a wave's arrows land out from the rain, each with its index in its ring.
fn rings_of(rings: u32, padding: f32, first: u32, extra: u32) -> Vec<([f32; 2], u32)> {
    let counts = (0..rings).scan(first, |n, i| {
        let count = *n;
        *n += RING_GROWTH + extra + i;
        Some((i, count))
    });
    counts
        .flat_map(|(i, n)| {
            let out = padding * i as f32;
            let turn = RING_TURN * i as f32;
            around(n)
                .enumerate()
                .map(move |(j, heading)| (lengthdir(out, heading + turn), j as u32))
        })
        .collect()
}

/// Arrow `j` of its ring, falling at each of `waves`' (frame, spot) and making `ends` where it lands.
fn arrow(j: u32, waves: impl Iterator<Item = (u32, [f32; 2])>, ends: Vec<Spawn>) -> Spawn {
    Spawn {
        object: RAIN.into(),
        target: true,
        layout: waves
            .map(|(frame, offset)| Placement { frame, offset })
            .collect(),
        heading: Some(DOWN),
        ability: true,
        fall: Some(Fall {
            height: FALL.height + HEIGHT_STEP * j as f32,
            ..FALL
        }),
        on_end: ends,
        ..Spawn::default()
    }
}

fn blast() -> Spawn {
    pyro::blast(BLAST_SIZE)
}

/// Split Fall's arrows round `at`, all or none on one roll.
fn split_fall(tree: &Tree, at: [f32; 2]) -> Option<Spawn> {
    let (chance, damage) = tree.proc(SPLIT_FALL, DAMAGE)?;
    let made = (0..SPLIT).map(|k| {
        let heading = SPLIT_TURN * k as f32;
        shard(along(at, heading, SPLIT_OUT), heading, damage)
    });
    Some(roll(chance, made.collect()))
}

/// Arrow Splinter's r arrows out of `at`, all or none on one roll.
fn splinter(tree: &Tree, at: [f32; 2]) -> Option<Spawn> {
    let (chance, damage) = tree.proc(SPLINTER, DAMAGE)?;
    let (_, n) = tree.proc(SPLINTER, "projectile_count")?;
    let made = around(n as u32).map(|heading| shard(at, heading, damage));
    Some(roll(chance, made.collect()))
}

fn shard(from: [f32; 2], heading: f32, damage: f32) -> Spawn {
    Spawn {
        share: Some(damage * PERCENT),
        ..turret_arrow(from, heading)
    }
}

fn roll(chance: f32, made: Vec<Spawn>) -> Spawn {
    Spawn {
        object: ROLL.into(),
        chance: Some(chance),
        ability: true,
        life: Some(0),
        on_end: made,
        ..Spawn::default()
    }
}

#[cfg(test)]
#[path = "arrow_rain_parity_tests.rs"]
mod parity;
