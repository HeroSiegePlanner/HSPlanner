use super::parity::{CLASS, with_cast};
use super::{Drop, Fate, SKILL, apply_rolled};
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Spawn, Timeline};

const FLAKE: &str = "Jotunn_Blizzard_obj";
const BLAST: &str = "Explosion_Item_obj";
const NOVA: &str = "Jotunn_Ice_Nova_obj";
const BOULDER: &str = "Jotunn_Blizzard_Snowmageddon_obj";

/// Rolls that all come up `lucky`, every rolled flake landing `spot` px from its controller.
#[derive(Clone, Copy)]
struct Fixed {
    lucky: bool,
    spot: [f32; 2],
}

impl Fate for Fixed {
    fn lucky(&mut self, _: f32) -> bool {
        self.lucky
    }

    fn spot(&mut self, _: u32) -> [f32; 2] {
        self.spot
    }
}

const UNLUCKY: Fixed = Fixed {
    lucky: false,
    spot: [0., 0.],
};

/// A cast with `ranks` whose rolls `fate` decides.
fn rolled(ranks: &[(&str, u32)], fate: Fixed) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        apply_rolled(spawns, tree, &mut { fate })
    })
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

/// The first controller's drops with `ranks`.
fn drops(ranks: &[(&str, u32)]) -> Vec<Drop> {
    with_cast(ranks, |cast| cast.drops(cast.starts(1)[0]))
}

/// Frames between a controller's drops with `ranks`.
fn gaps(ranks: &[(&str, u32)]) -> Vec<u32> {
    let drops = drops(ranks);
    drops.windows(2).map(|w| w[1].frame - w[0].frame).collect()
}

/// Frames at which objects named `object` first show.
fn births(timeline: &Timeline, object: &str) -> Vec<usize> {
    let mut seen = 0;
    let mut born = Vec::new();
    for (frame, shapes) in timeline.frames.iter().enumerate() {
        let now = shapes.iter().filter(|s| s.object.name == object).count();
        born.extend(std::iter::repeat_n(frame, now.saturating_sub(seen)));
        seen = now;
    }
    born
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn a_cast_drops_twenty_five_flakes_six_frames_apart() {
    let frames: Vec<u32> = drops(&[]).iter().map(|d| d.frame).collect();
    assert_eq!(frames, (0..25).map(|i| 6 * i).collect::<Vec<_>>());
    let timeline = play(&crate::skill_sim::skill(SKILL).expect("blizzard").spawn);
    assert_eq!(births(&timeline, FLAKE).len(), 25);
}

#[test]
fn a_flake_lands_in_an_explosion_after_falling_forty_two_frames() {
    let spawns = rolled(&[("eternal_winter", 1)], UNLUCKY);
    let timeline = play(&spawns[..1]);
    assert_eq!(births(&timeline, FLAKE), [0]);
    // yy 400 - 0.45 × 42 × 43 / 2 < 0 at its 42nd step; the explosion shows from the next frame.
    assert_eq!(births(&timeline, BLAST), [43]);
}

#[test]
fn a_plain_cast_keeps_the_base_layout() {
    let base = &crate::skill_sim::skill(SKILL).expect("blizzard").spawn;
    let made = parity::rewritten(
        CLASS,
        SKILL,
        &[("intensified_snowfall", 5)],
        0,
        super::apply,
    );
    let offsets =
        |spawns: &[Spawn]| -> Vec<[f32; 2]> { spawns[0].layout.iter().map(|p| p.offset).collect() };
    assert_eq!(offsets(&made), offsets(base));
}

#[test]
fn the_first_flakes_land_where_the_base_use_drops_them_stretched_to_the_radius() {
    let base = &crate::skill_sim::skill(SKILL).expect("blizzard").spawn[0];
    let made = rolled(&[("frost_domain", 5)], UNLUCKY);
    let stretch = 128. * (1. + 0.875) / 128.;
    let cursor = [160., -30.];
    for (flake, placed) in made.iter().zip(&base.layout) {
        let [x, y] = flake.layout[0].offset;
        assert!(near(x - cursor[0], placed.offset[0] * stretch));
        assert!(near(y - cursor[1], placed.offset[1] * stretch));
    }
}

#[test]
fn eternal_winter_snowstorm_and_frigid_eruption_add_to_one_flake_count() {
    let amount = |ranks: &[(&str, u32)]| with_cast(ranks, |cast| cast.amount);
    assert_eq!(amount(&[]), 25);
    assert_eq!(amount(&[("eternal_winter", 5)]), 50);
    // floor(25 × (1 + 35%)) and floor(25 × (1 + 100% + 105%)).
    assert_eq!(amount(&[("snowstorm_maelstrom", 1)]), 33);
    assert_eq!(
        amount(&[("eternal_winter", 5), ("snowstorm_maelstrom", 3)]),
        76
    );
    assert_eq!(amount(&[("frigid_eruption", 1)]), 43);
}

#[test]
fn frost_domain_and_snowstorm_widen_the_radius_together() {
    let radius = |ranks: &[(&str, u32)]| with_cast(ranks, |cast| cast.radius);
    assert!((radius(&[]) - 128.).abs() < 1e-9);
    let both = radius(&[("frost_domain", 5), ("snowstorm_maelstrom", 3)]);
    assert!((both - 128. * (1. + 0.875 + 1.05)).abs() < 1e-9);
}

#[test]
fn snowstorm_and_frigid_eruption_drop_flakes_faster() {
    // skillTimer = 60 × skillFrequency, a frame off a step: ceil(T) + 1 frames apart.
    assert!(gaps(&[]).iter().all(|&g| g == 6));
    assert!(gaps(&[("snowstorm_maelstrom", 1)]).iter().all(|&g| g == 5));
    assert!(gaps(&[("frigid_eruption", 1)]).iter().all(|&g| g == 4));
    let both = [("snowstorm_maelstrom", 1), ("frigid_eruption", 1)];
    assert!(gaps(&both).iter().all(|&g| g == 3));
}

#[test]
fn frigid_eruption_sends_the_controller_from_the_player_along_the_aim() {
    let drops = drops(&[("frigid_eruption", 2)]);
    for (i, drop) in drops.iter().enumerate() {
        assert!(near(drop.at[0], 20. * i as f32) && near(drop.at[1], 0.));
    }
}

#[test]
fn tracking_snowinds_walks_the_controller_onto_the_enemy_and_stands_within_eight_px() {
    let drops = drops(&[("tracking_snowinds", 1)]);
    assert_eq!(drops[0].at, [160., -30.]);
    // 2 × (1 + 15%) px a frame straight down, 6 frames between drops.
    assert!(near(drops[1].at[1], -30. + 6. * 2.3));
    let last = drops.last().expect("drops").at;
    assert!(near(last[0], 160.) && last[1] > -8. && last[1] <= -8. + 2.3);
    let stood = drops.iter().filter(|d| d.at == last).count();
    assert!(stood > 20, "{stood}");
}

#[test]
fn winter_echoes_makes_a_second_controller_a_radius_further_along_the_aim() {
    let starts = |ranks: &[(&str, u32)]| with_cast(ranks, |cast| cast.starts(2));
    assert_eq!(starts(&[]), [[160., -30.], [288., -30.]]);
    assert_eq!(starts(&[("frigid_eruption", 1)]), [[0., 0.], [128., 0.]]);
    let lucky = rolled(
        &[("winter_echoes", 1)],
        Fixed {
            lucky: true,
            ..UNLUCKY
        },
    );
    let unlucky = rolled(&[("winter_echoes", 1)], UNLUCKY);
    assert_eq!((lucky.len(), unlucky.len()), (50, 25));
    assert_eq!(lucky[25].layout[0].offset, [288., -30.]);
}

#[test]
fn snowmageddon_grows_the_flakes_every_half_second_and_drops_a_boulder_with_the_last() {
    let drops = drops(&[("snowmageddon", 1)]);
    // Steps 29, 59, 89…: skillSize + 25%, skillFrequency × (1 - 4%).
    let size_at = |frame: u32| drops.iter().find(|d| d.frame >= frame).map(|d| d.size);
    assert_eq!(size_at(0), Some(1.));
    assert_eq!(size_at(30), Some(1.25));
    assert_eq!(size_at(60), Some(1.5));
    let made = rolled(&[("snowmageddon", 1)], UNLUCKY);
    let boulders: Vec<&Spawn> = made.iter().filter(|s| s.object == BOULDER).collect();
    assert_eq!(boulders.len(), 1);
    let last = drops.last().expect("drops");
    assert_eq!(boulders[0].layout[0].frame, last.frame);
    assert_eq!(boulders[0].layout[0].offset, last.at);
    let blast = &boulders[0].on_end[0];
    assert!(near(blast.scale.expect("scale")[0], 128. / 70.));
}

#[test]
fn crackling_ice_raises_a_lucky_flakes_hits() {
    let ranks = [("crackling_ice", 5), ("frost_flurries", 1)];
    let lucky = rolled(
        &ranks,
        Fixed {
            lucky: true,
            ..UNLUCKY
        },
    );
    let unlucky = rolled(&ranks, UNLUCKY);
    for object in &lucky[0].on_end {
        assert_eq!(object.share, Some(3.));
    }
    assert!(unlucky[0].on_end.iter().all(|o| o.share.is_none()));
}

#[test]
fn frost_flurries_lands_a_nova_with_each_explosion() {
    let made = rolled(&[("frost_flurries", 1)], UNLUCKY);
    let ends: Vec<&str> = made[0].on_end.iter().map(|s| s.object.as_str()).collect();
    assert_eq!(ends, [BLAST, NOVA]);
    let grow = made[0].on_end[1].grow.expect("a growing nova");
    assert_eq!(grow.max, Some(0.66));
    let timeline = play(&made[..1]);
    assert_eq!(births(&timeline, NOVA), [43]);
}

#[test]
fn the_size_bonus_grows_a_flake_and_the_explosion_it_lands_in() {
    let mut mods = parity::mods(SKILL, &[]);
    mods.size_bonus = 0.25;
    let base = &crate::skill_sim::skill(SKILL).expect("blizzard").spawn;
    let made = crate::skill_mods::apply(SKILL, base, &mods);
    assert_eq!(made[0].scale, Some([1.25; 2]));
    // Flake Step_0 L0x1e-L0x1f: the explosion copies the flake's image_xscale.
    assert_eq!(made[0].on_end[0].scale, Some([1.25; 2]));
}

#[test]
fn frostbite_rolls_per_flake_and_snowstorm_makes_it_sure() {
    let corrosive = rolled(
        &[("corrosive_ice", 5)],
        Fixed {
            lucky: true,
            ..UNLUCKY
        },
    );
    let frost = corrosive[0].on_end[0].frostbite.expect("a frostbite");
    assert!(near(frost.share, 1.5));
    assert!(
        rolled(&[("corrosive_ice", 5)], UNLUCKY)[0]
            .frostbite
            .is_none()
    );
    // L0x21c: frostBiteChance = 100 with Snowstorm Maelstrom.
    let storm = with_cast(&[("snowstorm_maelstrom", 1)], |cast| cast.frostbite());
    assert_eq!(storm, Some((1., 0.5)));
}
