use super::parity::{CLASS, SKILL};
use super::{apply_rolled, cast, rolls};
use crate::skill_mods::Mods;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{Shape, Spawn, Timeline, replay_use, uses};
use std::collections::HashMap;

const BOULDER: &str = "Jotunn_Frozen_Boulder_obj";
const NOVA: &str = "Jotunn_Ice_Nova_obj";
const PIECE: &str = "Marksman_Frag_Grenade_Shrapnel_obj";
const BLAST: &str = "Explosion_Item_obj";

fn mods(ranks: &[(&str, u32)]) -> Mods {
    let ranks: HashMap<String, u32> = ranks
        .iter()
        .map(|(node, rank)| (format!("{SKILL}:{node}"), *rank))
        .collect();
    Mods::of(SKILL, &ranks)
}

/// The first cast with `ranks`, Demolishing Frostone's roll missing.
fn spawns(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    parity::rewritten(CLASS, SKILL, ranks, 0, |spawns, tree| {
        cast(spawns, tree, &rolls(tree, |_, _| false))
    })
}

fn play(spawns: &[Spawn]) -> Timeline {
    let fx = crate::skill_sim::skill(SKILL).expect("frozen boulder");
    let hitbox = crate::hitbox::skill(SKILL).expect("frozen boulder hitboxes");
    replay_use(fx, hitbox, spawns, 1, 0)
}

fn shapes<'a>(timeline: &'a Timeline, object: &'a str) -> impl Iterator<Item = &'a Shape> {
    let all = timeline.frames.iter().flatten();
    all.filter(move |shape| shape.object.name == object)
}

/// The first drawn shape of every instance of `object`, with the frame it is drawn in.
fn births<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let framed = timeline.frames.iter().enumerate();
    framed
        .flat_map(|(frame, shapes)| shapes.iter().map(move |shape| (frame, shape)))
        .filter(|(_, shape)| shape.object.name == object && shape.age == 1)
        .collect()
}

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

/// The frames in which the boulder bounces: its height jumps back up.
fn bounces(timeline: &Timeline) -> Vec<usize> {
    let heights: Vec<f32> = shapes(timeline, BOULDER).map(|s| s.height).collect();
    let jumps = heights.windows(2).enumerate();
    jumps
        .filter(|(_, w)| w[1] > w[0] + 4.)
        .map(|(i, _)| i + 1)
        .collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_skill_fx_base_follows_the_case_and_create_0() {
    let fx = crate::skill_sim::skill(SKILL).expect("frozen boulder");
    let base = &fx.spawn[0];
    assert_eq!((fx.dummy, fx.fan, base.offset), (160., 12., 10.));
    assert_eq!(
        (base.speed, base.scale, base.life),
        (2.5, Some([0.8; 2]), Some(211))
    );
    let hops = base.hops.as_deref().expect("hops");
    assert_eq!((hops.count, hops.linger, hops.upright), (2, 9, true));
    assert_eq!(parity::nodes(CLASS, SKILL).len(), 15);
}

#[test]
fn only_the_nodes_whose_damage_stays_on_their_own_objects_keep_it_off_the_hit() {
    // Rolling Winterstone's 50r% is its end explosion's per gathered enemy, Overgrowing Boulder's
    // 26.5r% the boulder's own growth at each bounce, Splinter Stones' 75r% the pieces'.
    // Demolishing Frostone's 22.5r% joins the whole cast's LSSD, which the engine averages.
    assert_eq!(
        parity::owned(CLASS, SKILL),
        [
            "rolling_winterstone",
            "overgrowing_boulder",
            "splinter_stones"
        ]
    );
}

#[test]
fn the_boulders_mask_is_jotunn_frozen_boulder_right_sprs_rectangle() {
    // Alarm_0 picks the Right sprite for a throw along the aim: bbox 2..67, origin 35, 35.
    let hitbox = crate::hitbox::skill(SKILL).expect("frozen boulder hitboxes");
    let boulder = hitbox.objects.iter().find(|o| o.name == BOULDER);
    let boulder = boulder.expect("the boulder's hitbox");
    assert_eq!(
        (boulder.origin, boulder.bounds),
        ([35., 35.], Some([2., 2., 67., 67.]))
    );
}

#[test]
fn the_boulder_bounces_at_28_and_62_and_hits_the_dummy_at_45_and_after_the_second_landing() {
    let timeline = play(&spawns(&[]));
    assert_eq!(bounces(&timeline), [28, 62]);
    assert_eq!(
        (timeline.hits.as_slice(), shares(&timeline)),
        (&[45, 63][..], vec![1., 1.])
    );
    // The last landing at 96 sets alarm[10] = 9: it flies on to x 270 and is gone at 105.
    let last = shapes(&timeline, BOULDER).last().expect("a boulder");
    assert_eq!((last.age, last.pos), (105, [270., 0.]));
}

#[test]
fn boulder_lob_speeds_the_throw_15_percent_a_rank_so_the_second_landing_passes_the_dummy() {
    let lobbed = spawns(&[("boulder_lob", 2)]);
    assert!(near(lobbed[0].speed, 3.25));
    // Landings at x 101 and 211.5: the first comes before the dummy, the second past it.
    assert_eq!(play(&lobbed).hits, [35]);
}

#[test]
fn bouncing_slab_adds_a_bounce_a_rank() {
    let slab = spawns(&[("bouncing_slab", 3)]);
    assert_eq!(slab[0].hops.as_deref().map(|hops| hops.count), Some(5));
    let timeline = play(&slab);
    assert_eq!(bounces(&timeline), [28, 62, 96, 130, 164]);
    // The fifth bounce's landing (198) comes past the 3.5 s destroyTimer (211).
    assert_eq!(shapes(&timeline, BOULDER).last().map(|s| s.age), Some(207));
}

#[test]
fn expanding_stonefrost_widens_the_boulder_15_percent_a_rank_and_the_size_bonus_adds_on() {
    let wide = spawns(&[("expanding_stonefrost", 4)]);
    assert!(near(wide[0].scale.expect("a scale")[0], 0.8 * 1.6));
    let mut sized = mods(&[]);
    sized.size_bonus = 0.25;
    let base = &crate::skill_sim::skill(SKILL)
        .expect("frozen boulder")
        .spawn;
    let bonus = crate::skill_mods::apply_cast(SKILL, base, &sized, 0);
    assert!(near(bonus[0].scale.expect("a scale")[0], 1.05));
}

#[test]
fn pulsing_monolith_leaves_a_nova_at_each_bounce_and_only_the_one_on_the_dummy_hits() {
    let timeline = play(&spawns(&[("pulsing_monolith", 2)]));
    let novas = births(&timeline, NOVA);
    let at: Vec<f32> = novas.iter().map(|(_, s)| s.pos[0]).collect();
    // Bounces at x 80 and 165, none at the last landing; each nova grows to 0.75 x 0.8.
    assert_eq!(at, [80., 165.]);
    let widest = shapes(&timeline, NOVA)
        .map(|s| s.scale[0])
        .fold(0., f32::max);
    assert!(widest < 0.6 && widest > 0.55, "{widest}");
    assert_eq!(shares(&timeline), [1., 1., 0.7]);
}

#[test]
fn overgrowing_boulder_slows_the_throw_and_grows_its_damage_and_size_at_each_bounce() {
    let grown = spawns(&[("overgrowing_boulder", 2), ("pulsing_monolith", 1)]);
    assert!(near(grown[0].speed, 1.875));
    let timeline = play(&grown);
    // Each bounce multiplies the damage by 1.53 after its nova and adds 0.3 to the scale: the
    // nova of the second bounce deals 35 % of the once-grown damage.
    let scales: Vec<f32> = shapes(&timeline, BOULDER).map(|s| s.scale[0]).collect();
    assert!(near(*scales.last().expect("a boulder"), 1.4));
    let damage: Vec<f32> = shares(&timeline);
    let want = [1.53, 1.53 * 1.53, 0.35 * 1.53];
    assert!(
        damage.len() == 3 && damage.iter().zip(want).all(|(d, w)| near(*d, w)),
        "{damage:?}"
    );
}

#[test]
fn rolling_winterstone_rolls_from_its_first_landing_hitting_once_and_bursts_far_away() {
    let timeline = play(&spawns(&[
        ("rolling_winterstone", 1),
        ("pulsing_monolith", 3),
    ]));
    assert_eq!(timeline.hits, [45]);
    assert!(births(&timeline, NOVA).is_empty());
    let rolled = shapes(&timeline, BOULDER).last().expect("a boulder");
    assert_eq!((rolled.height, rolled.age), (1., 211));
    let blast = births(&timeline, BLAST);
    assert!(blast.len() == 1 && blast[0].1.pos[0] > 500.);
}

#[test]
fn splinter_stones_turns_the_boulder_back_where_its_centre_meets_the_dummy() {
    let timeline = play(&spawns(&[("splinter_stones", 3)]));
    let farthest = shapes(&timeline, BOULDER)
        .map(|s| s.pos[0])
        .fold(0., f32::max);
    assert!(near(farthest, 150.), "{farthest}");
    // Back at x 30 when it ends: its eight pieces never reach the dummy.
    assert_eq!(births(&timeline, PIECE).len(), 8);
    assert_eq!(shares(&timeline), [1., 1.]);
}

#[test]
fn splinter_stones_stops_the_slowed_boulder_on_the_dummy_and_its_pieces_hit() {
    let timeline = play(&spawns(&[
        ("splinter_stones", 1),
        ("overgrowing_boulder", 1),
    ]));
    let pieces = births(&timeline, PIECE);
    // Its last bounce (62) came before its centre met the dummy (75): Destroy_0 at 78.
    assert!(pieces.len() == 8 && pieces.iter().all(|(frame, _)| *frame == 78));
    let grown = 1.265f32 * 1.265;
    let want = [1.265, grown, 0.75 * grown, 0.75 * grown];
    let got = shares(&timeline);
    assert!(
        got.len() == 4 && got.iter().zip(want).all(|(d, w)| near(*d, w)),
        "{got:?}"
    );
}

#[test]
fn boulder_barrage_throws_3_plus_r_boulders_0_45_as_big_12_degrees_apart() {
    let barrage = spawns(&[("boulder_barrage", 2)]);
    assert_eq!(barrage[0].extra, 4);
    assert!(near(barrage[0].scale.expect("a scale")[0], 0.36));
    let timeline = play(&barrage);
    let boulders = births(&timeline, BOULDER);
    let mut angles: Vec<f32> = boulders
        .iter()
        .map(|(_, s)| (-s.pos[1]).atan2(s.pos[0]).to_degrees().round())
        .collect();
    angles.sort_by(f32::total_cmp);
    assert_eq!(angles, [-24., -12., 0., 12., 24.]);
    // Five boulders: only the centre one reaches the dummy, twice.
    assert_eq!(timeline.hits.len(), 2);
}

#[test]
fn demolishing_frostone_adds_its_damage_to_a_lucky_casts_subtree_damage() {
    let ranks = [("demolishing_frostone", 4), ("petrifying_frost", 2)];
    let lucky = parity::rewritten(CLASS, SKILL, &ranks, 0, |spawns, tree| {
        apply_rolled(spawns, tree, true)
    });
    // floor(LTD x (1 + LSSD)): 120 % with Petrifying Frost, 210 % with the 90 % bonus.
    assert!(near(lucky[0].share.expect("a share"), 210. / 120.));
    let missed = parity::rewritten(CLASS, SKILL, &ranks, 0, |spawns, tree| {
        apply_rolled(spawns, tree, false)
    });
    assert_eq!(missed[0].share, None);
    assert_eq!(uses(SKILL, &mods(&ranks)).expect("uses").len(), 8);
}

#[test]
fn the_builds_skill_duration_stretches_the_destroy_timer_from_its_alarm_11() {
    let mut longer = mods(&[]);
    longer.duration_pct = 50.;
    let base = &crate::skill_sim::skill(SKILL)
        .expect("frozen boulder")
        .spawn;
    let stretched = crate::skill_mods::apply_cast(SKILL, base, &longer, 0);
    // 2 + 208 x 1.5 + 1.
    assert_eq!(stretched[0].life, Some(315));
}
