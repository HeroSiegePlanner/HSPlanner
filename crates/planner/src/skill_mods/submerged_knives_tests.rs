use super::parity::{DUMMY, cursor_aim, mods, play_at, with_mods};
use super::{CHAIN, GROUND, HOARD, IMPALE, KNIFE, VISUAL, aimed, every};
use crate::skill_mods::flash_freeze::{Fate, Odds};
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{Spawn, Timeline};

/// Every roll comes up.
struct Lucky;

impl Fate for Lucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
}

/// No roll comes up.
struct Unlucky;

impl Fate for Unlucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [0., 1.]
    }
}

/// The cast with `mods` on the in-zone dummy aimed `aim` degrees, its rolls by `fate`.
fn made_with(mods: &Mods, aim: f32, fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(mods, |tree| aimed(tree, [DUMMY, 0.], aim, fate))
}

fn made(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    made_with(&mods(ranks), 0., fate)
}

fn play(spawns: &[Spawn]) -> Timeline {
    play_at(spawns, DUMMY)
}

/// Each instance of `object` the cast lays out: its frame and place.
fn laid(spawns: &[Spawn], object: &str) -> Vec<(u32, [f32; 2])> {
    let all = spawns.iter().filter(|spawn| spawn.object == object);
    let mut spots: Vec<(u32, [f32; 2])> = all
        .flat_map(|spawn| spawn.layout.iter().map(|p| (p.frame, p.offset)))
        .collect();
    spots.sort_by(|a, b| a.0.cmp(&b.0).then(a.1[0].total_cmp(&b.1[0])));
    spots
}

fn knife(spawns: &[Spawn]) -> &Spawn {
    spawns
        .iter()
        .find(|spawn| spawn.object == KNIFE)
        .expect("a knife")
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_knife_lands_one_hit_from_the_cursor_on_its_second_frame() {
    let spawns = made(&[], &mut Unlucky);
    assert_eq!(laid(&spawns, KNIFE), vec![(0, [DUMMY, -30.])]);
    assert_eq!(play(&spawns).hits, vec![2]);
}

#[test]
fn impaling_horde_repeats_the_knife_on_its_spot_a_destroy_timer_apart() {
    let spawns = made(&[("impaling_horde", 2)], &mut Unlucky);
    let spot = [DUMMY, -30.];
    assert_eq!(
        laid(&spawns, KNIFE),
        vec![(0, spot), (15, spot), (30, spot)]
    );
    assert_eq!(play(&spawns).hits, vec![2, 17, 32]);
}

#[test]
fn skill_duration_stretches_only_the_cast_knifes_wait_for_the_next() {
    // A 13.5-frame destroyTimer stretched at age 2: out at 2 + ceil(11.5 × (1 + d)), gone a Step on.
    assert_eq!(every(0.), 15);
    assert_eq!(every(1.), 26);
    // Alarm_10's knives keep loadSettings false: the parent's Alarm_11 leaves their timer alone.
    let longer = Mods {
        duration_pct: 100.,
        ..mods(&[("impaling_horde", 2)])
    };
    let frames: Vec<u32> = laid(&made_with(&longer, 0., &mut Unlucky), KNIFE)
        .iter()
        .map(|s| s.0)
        .collect();
    assert_eq!(frames, vec![0, 26, 41]);
    let hoard = Mods {
        duration_pct: 100.,
        ..mods(&[("knifehoarder", 1), ("impaling_horde", 2)])
    };
    let frames: Vec<u32> = laid(&made_with(&hoard, 0., &mut Unlucky), KNIFE)
        .iter()
        .map(|s| s.0)
        .take(3)
        .collect();
    assert_eq!(frames, vec![1, 26, 41]);
}

#[test]
fn tidal_knives_step_half_a_width_along_the_aim_and_only_the_next_reaches_the_dummy() {
    let spawns = made(&[("tidal_knives", 1)], &mut Unlucky);
    let expected: Vec<(u32, [f32; 2])> = (0..5)
        .map(|k| (15 * k, [DUMMY + 56. * k as f32, -30.]))
        .collect();
    assert_eq!(laid(&spawns, KNIFE), expected);
    assert_eq!(play(&spawns).hits, vec![2, 17]);
}

#[test]
fn the_next_tidal_knife_misses_the_dummy_along_the_cursor_ray() {
    let spawns = made_with(
        &mods(&[("tidal_knives", 3)]),
        cursor_aim(DUMMY),
        &mut Unlucky,
    );
    assert_eq!(play(&spawns).hits, vec![2]);
}

#[test]
fn every_tidal_knife_brings_impaling_hordes_waves_to_its_spot() {
    let spawns = made(&[("tidal_knives", 1), ("impaling_horde", 1)], &mut Unlucky);
    assert_eq!(laid(&spawns, KNIFE).len(), 5 * 2);
    assert_eq!(play(&spawns).hits, vec![2, 17, 17, 32]);
}

#[test]
fn a_lucky_meat_skewer_cast_impales_the_dummy_on_every_knife_hit() {
    let spawns = made(&[("meat_skewer", 1), ("impaling_horde", 1)], &mut Lucky);
    let procs = &knife(&spawns).procs;
    assert_eq!(procs.len(), 1);
    assert_eq!(procs[0].spawn.object, IMPALE);
    assert!(near(procs[0].chance, 1.));
    // Each impale ticks 8 times between sim ages 1 and 197 (0.4 s ticks, 3-frame checks).
    let timeline = play(&spawns);
    assert_eq!(timeline.hits.len(), 2 + 2 * 8);
    let impaled: Vec<u32> = timeline.hits.iter().copied().filter(|&f| f < 15).collect();
    assert_eq!(impaled, vec![2, 4]);
}

#[test]
fn an_unlucky_meat_skewer_cast_leaves_the_knives_bare() {
    let spawns = made(&[("meat_skewer", 5)], &mut Unlucky);
    assert!(knife(&spawns).procs.is_empty());
    assert_eq!(play(&spawns).hits.len(), 1);
}

#[test]
fn sudden_chaining_throws_a_chain_from_the_player_dealing_more_of_the_hit() {
    let spawns = made(&[("sudden_chaining", 2)], &mut Odds);
    let procs = &knife(&spawns).procs;
    assert_eq!(procs.len(), 1);
    let chain = &procs[0].spawn;
    assert_eq!(chain.object, CHAIN);
    assert!(chain.at_player);
    // Laid out at its odds: 12 % of hits, each 1 + 0.8 of the knife's.
    assert!(near(chain.share.unwrap_or(1.), 0.12 * 1.8));
    let timeline = play(&spawns);
    assert_eq!(timeline.hits.len(), 2);
    assert!(near(parity::weighted(&timeline), 1. + 0.12 * 1.8));
}

#[test]
fn each_proc_holds_the_others_effect_but_not_its_own() {
    let spawns = made(&[("meat_skewer", 1), ("sudden_chaining", 1)], &mut Lucky);
    let procs = &knife(&spawns).procs;
    let names: Vec<&str> = procs.iter().map(|p| p.spawn.object.as_str()).collect();
    assert_eq!(names, vec![IMPALE, CHAIN]);
    let impale = &procs[0].spawn;
    let chain = &procs[1].spawn;
    assert_eq!(impale.procs.len(), 1);
    assert_eq!(impale.procs[0].spawn.object, CHAIN);
    assert!(impale.procs[0].spawn.procs.is_empty());
    assert_eq!(chain.procs.len(), 1);
    assert_eq!(chain.procs[0].spawn.object, IMPALE);
    assert!(chain.procs[0].spawn.procs.is_empty());
}

#[test]
fn knifehoarder_drops_a_knife_on_the_dummy_every_61_frames_without_tidal_knives() {
    let spawns = made(&[("knifehoarder", 1), ("tidal_knives", 3)], &mut Unlucky);
    assert!(spawns.iter().any(|s| s.object == HOARD && s.ability));
    assert_eq!(laid(&spawns, GROUND), vec![(0, [DUMMY, -30.])]);
    let dummy = [DUMMY, 0.];
    assert_eq!(
        laid(&spawns, KNIFE),
        vec![(1, dummy), (62, dummy), (123, dummy)]
    );
    assert_eq!(play(&spawns).hits, vec![2, 63, 124]);
    let far = with_mods(&mods(&[("knifehoarder", 1)]), |tree| {
        aimed(tree, [320., 0.], 0., &mut Unlucky)
    });
    assert!(laid(&far, KNIFE).is_empty());
}

#[test]
fn knifehoarders_drops_bring_impaling_hordes_waves() {
    let spawns = made(&[("knifehoarder", 1), ("impaling_horde", 1)], &mut Unlucky);
    let frames: Vec<u32> = laid(&spawns, KNIFE).iter().map(|s| s.0).collect();
    assert_eq!(frames, vec![1, 15, 62, 76, 123, 137]);
}

#[test]
fn encased_cutters_and_knifehoarder_widen_the_knife_and_its_rings() {
    let spawns = made(&[("encased_cutters", 2)], &mut Unlucky);
    assert_eq!(knife(&spawns).scale, Some([1.3; 2]));
    let visual = spawns.iter().find(|s| s.object == VISUAL).expect("knives");
    assert_eq!(visual.scale, Some([1.3; 2]));
    let both = made(&[("encased_cutters", 1), ("knifehoarder", 1)], &mut Unlucky);
    let scale = knife(&both).scale.expect("a wider knife");
    assert!(near(scale[0], 1.45));
}

#[test]
fn the_size_bonus_widens_the_knife_but_not_the_first_rings() {
    let bigger = Mods {
        size_bonus: 0.2,
        ..mods(&[("impaling_horde", 1)])
    };
    let spawns = made_with(&bigger, 0., &mut Unlucky);
    assert_eq!(knife(&spawns).scale, Some([1.2; 2]));
    let visuals: Vec<Option<[f32; 2]>> = (spawns.iter())
        .filter(|s| s.object == VISUAL)
        .map(|s| s.scale)
        .collect();
    assert_eq!(visuals, vec![Some([1.; 2]), Some([1.2; 2])]);
}

#[test]
fn the_visual_knives_follow_each_knife_a_frame_later_for_44_frames() {
    let spawns = made(&[("impaling_horde", 1)], &mut Unlucky);
    let frames: Vec<u32> = laid(&spawns, VISUAL).iter().map(|s| s.0).collect();
    assert_eq!(frames, vec![1, 16]);
    let visual = spawns.iter().find(|s| s.object == VISUAL).expect("knives");
    assert!(visual.ability && visual.life == Some(44));
}

#[test]
fn the_ground_indicator_spans_the_knifes_circle_at_the_cursor() {
    let spawns = made(&[("encased_cutters", 1)], &mut Unlucky);
    let ground = spawns
        .iter()
        .find(|s| s.object == GROUND)
        .expect("indicator");
    assert_eq!(laid(&spawns, GROUND), vec![(0, [DUMMY, -30.])]);
    let scale = ground.scale.expect("a scale");
    assert!(near(scale[0], 112. * 1.15 / 91.));
}

#[test]
fn nodes_without_objects_leave_the_use_alone() {
    let base = play(&made(&[], &mut Lucky)).hits;
    for node in [
        "agravating_wounds",
        "sharp_edges",
        "jugular_cut",
        "the_bigger_they_are",
        "blunt_cleaver",
        "extended_gutting",
        "nimble_handcraft",
        "bone_daggers",
    ] {
        let hits = play(&made(&[(node, 5)], &mut Lucky)).hits;
        assert_eq!(hits, base, "{node}");
    }
}
