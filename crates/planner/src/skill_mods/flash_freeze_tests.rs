use super::parity::{CLASS, SKILL, with_mods};
use super::{Fate, cast, swirl_salvos};
use crate::skill_effects::Dice;
use crate::skill_mods::{Mods, melee, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const ORB: &str = "Jotunn_Flash_Freeze_obj";
const SWIRL: &str = "Jotunn_Flash_Freeze_Swirling_Orb_obj";
const ICICLE: &str = "Jotunn_Orb_Of_Frost_Icicle_obj";
const STRIKE: &str = "Projectile_Player_obj";
const SLASH: &str = "Visual_Effect_obj";
/// The in-zone dummy's distance from the player.
const DUMMY: f32 = 64.;

/// Each roll comes up as `lucky` says, in the order the cast rolls them.
struct Rolled<F: FnMut(f32) -> bool>(F);

impl<F: FnMut(f32) -> bool> Fate for Rolled<F> {
    fn split(&mut self, chance: f32) -> [f32; 2] {
        if (self.0)(chance) { [1., 0.] } else { [0., 1.] }
    }
}

/// The cast of `mods` whose rolls `fate` decides.
fn cast_of(mods: &Mods, fate: &mut impl Fate) -> Vec<Spawn> {
    with_mods(mods, |spawns, tree| cast(spawns, tree, fate))
}

/// The cast with `ranks` whose rolls `fate` decides.
fn rolled(ranks: &[(&str, u32)], fate: &mut impl Fate) -> Vec<Spawn> {
    cast_of(&parity::mods(SKILL, ranks), fate)
}

/// The cast with `ranks` whose rolls all come up `lucky`.
fn spawns(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    rolled(ranks, &mut Rolled(|_| lucky))
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// Every shape of `object` drawn, with the frame it is drawn in.
fn shapes<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let frames = timeline.frames.iter().enumerate();
    let all = frames.flat_map(|(frame, shapes)| shapes.iter().map(move |shape| (frame, shape)));
    all.filter(|(_, shape)| shape.object.name == object)
        .collect()
}

/// The first drawn shape of every instance of `object`, with the frame it is drawn in.
fn births<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let all = shapes(timeline, object).into_iter();
    all.filter(|(_, shape)| shape.age == 1).collect()
}

/// Degrees of `pos` seen from `from`, counter-clockwise with y down.
fn bearing(from: [f32; 2], pos: [f32; 2]) -> f32 {
    (from[1] - pos[1]).atan2(pos[0] - from[0]).to_degrees()
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

#[test]
fn the_base_cast_is_the_swing_the_orbs_two_hits_and_its_bursts_one() {
    let timeline = play(&spawns(&[], false));
    // The swing hits a frame into its life; the orb it makes on the dummy hits at its ages 2 and
    // 5 as its 3 jumps clear its list, ends at 7 and bursts; one icicle of the pack hits.
    assert_eq!(timeline.hits, [2, 5, 8, 12]);
    assert_eq!(shares(&timeline), [1.; 4]);
    assert_eq!(births(&timeline, ORB).len(), 1);
    assert_eq!(births(&timeline, SLASH).len(), 1);
    let icicles = births(&timeline, ICICLE);
    let bearings: Vec<f32> = icicles
        .iter()
        .map(|(_, s)| bearing([DUMMY, 0.], s.pos).rem_euclid(360.).round())
        .collect();
    assert_eq!(bearings, [0., 120., 240.]);
    assert!(
        icicles
            .iter()
            .all(|(_, s)| near(distance([DUMMY, 0.], s.pos), 16.))
    );
    assert_eq!(uses(SKILL, &Mods::default()).expect("uses").len(), 8);
}

#[test]
fn the_swing_is_jotunns_melee_strike_from_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("flash freeze").spawn[1];
    let strike = melee::strike(1.);
    assert_eq!(data.object, strike.object);
    assert_eq!(
        (data.frame, data.active_from, data.life, data.scale),
        (strike.frame, strike.active_from, strike.life, strike.scale)
    );
}

#[test]
fn burst_icicles_first_move_at_the_end_of_their_second_frame() {
    let timeline = play(&spawns(&[], false));
    let icicle = births(&timeline, ICICLE)[0].0;
    let at = |frame: usize| {
        let shown = shapes(&timeline, ICICLE).into_iter();
        let first = shown.filter(|(f, _)| *f == frame).map(|(_, s)| s.pos[0]);
        first.fold(f32::MIN, f32::max)
    };
    // 16 px out for two frames, then 7.5 px a frame: the hit check at age 2 sees one move.
    assert!(near(at(icicle) - DUMMY, 16.) && near(at(icicle + 1) - DUMMY, 16.));
    assert!(near(at(icicle + 2) - DUMMY, 23.5));
    assert_eq!(timeline.hits.last(), Some(&(icicle as u32 + 2)));
}

#[test]
fn boreal_reach_widens_the_swing_and_changes_no_hit() {
    let timeline = play(&spawns(&[("boreal_reach", 5)], false));
    let strike = &shapes(&timeline, STRIKE)[0].1;
    assert!(near(strike.scale[0], 1.75), "{:?}", strike.scale);
    assert_eq!(timeline.hits.len(), 4);
}

#[test]
fn gelid_sequence_jumps_the_orb_longer_one_hit_every_three_jumps() {
    // b = 3 + r jumps: hits at ages 2, 5, 8 … while a jump has cleared the list since the last.
    for (rank, orb_hits) in [(1, 2), (2, 3), (4, 3), (5, 4), (8, 5)] {
        let timeline = play(&spawns(&[("gelid_sequence", rank)], false));
        assert_eq!(timeline.hits.len(), 1 + orb_hits + 1, "rank {rank}");
        let lived = shapes(&timeline, ORB).iter().map(|(_, s)| s.age).max();
        assert_eq!(lived, Some(3 + rank + 4), "rank {rank}");
    }
}

#[test]
fn icicle_bombardment_lets_one_pack_out_at_each_jump_hitting_at_its_share() {
    let timeline = play(&spawns(&[("icicle_bombardment", 2)], false));
    // 3 jumps, 3 icicles a salvo, one hit a salvo at 45 % × 2 of the orb's.
    let bombs = shares(&timeline).iter().filter(|s| near(**s, 0.9)).count();
    assert_eq!(bombs, 3);
    assert_eq!(births(&timeline, ICICLE).len(), 3 * 3 + 3);
    let with_gelid = play(&spawns(
        &[("icicle_bombardment", 1), ("gelid_sequence", 3)],
        false,
    ));
    let bombs = shares(&with_gelid)
        .iter()
        .filter(|s| near(**s, 0.45))
        .count();
    assert_eq!(bombs, 6);
}

#[test]
fn eternal_cascade_sends_an_orb_from_the_player_that_hits_on_arrival() {
    let timeline = play(&spawns(&[("eternal_cascade", 1)], true));
    let orbs = births(&timeline, ORB);
    // The first orb, a flight from the player per cascade and the orb that lands on the dummy.
    let flying: Vec<_> = orbs.iter().filter(|(_, s)| s.pos[0] < DUMMY - 1.).collect();
    assert!(!flying.is_empty());
    assert!(flying.iter().all(|(_, s)| near(s.pos[0], 0.)));
    let flown = shapes(&timeline, ORB)
        .into_iter()
        .filter(|(f, _)| *f == flying[0].0 + 6)
        .map(|(_, s)| s.pos[0])
        .fold(f32::MAX, f32::min);
    assert!(near(flown, 60.), "{flown}");
    // It lands the dummy's hit at age 7, 60 px out, then hits again as its jumps run out.
    let first_cascade_hit = timeline.hits[4];
    assert_eq!(first_cascade_hit, flying[0].0 as u32 + 7);
    let alone = play(&spawns(&[("eternal_cascade", 1)], false));
    assert_eq!(alone.hits.len(), 4);
}

#[test]
fn eternal_cascades_orbs_roll_it_again_and_land_three_hits_each() {
    let mut rolls = 0;
    let twice = rolled(
        &[("eternal_cascade", 5)],
        &mut Rolled(|_| {
            rolls += 1;
            rolls <= 2
        }),
    );
    // Two cascades: 3 hits each (2 on the dummy, 1 from the burst) after the base 4.
    assert_eq!(play(&twice).hits.len(), 4 + 3 + 3);
}

#[test]
fn a_fractured_burst_icicle_leaves_two_forks_that_hit_anew() {
    // Only the first icicle forks: its forks hit on their own, another icicle lands the pack's.
    let mut first = true;
    let one = rolled(
        &[("fractured_ice", 5)],
        &mut Rolled(|_| std::mem::replace(&mut first, false)),
    );
    let timeline = play(&one);
    assert_eq!(timeline.hits.len(), 4 + 2);
    // Every icicle forks, and every fork forks to the third generation: no pack hit, 3 × 8 forks.
    let all = play(&spawns(&[("fractured_ice", 5)], true));
    assert_eq!(all.hits.len(), 3 + 3 * 8);
}

#[test]
fn forks_come_a_frame_a_generation_and_hit_where_they_are_made() {
    let burst = births(&play(&spawns(&[("fractured_ice", 5)], false)), ICICLE)[0].0;
    let all = play(&spawns(&[("fractured_ice", 5)], true));
    // The third generation is made two frames after the burst would be, still at its first check.
    let forks = births(&all, ICICLE);
    assert!(forks.iter().all(|(frame, _)| *frame == burst + 2));
    let checked = shapes(&all, ICICLE).into_iter().filter(|(_, s)| s.age == 3);
    let pairs = forks.iter().zip(checked);
    assert!(
        pairs
            .clone()
            .all(|((_, made), (_, seen))| made.pos == seen.pos)
    );
    assert!(
        all.hits
            .iter()
            .rev()
            .take(24)
            .all(|hit| *hit as usize == burst + 4)
    );
}

#[test]
fn every_fork_within_three_generations_touches_the_dummy_as_it_is_made() {
    let all = play(&spawns(&[("fractured_ice", 5)], true));
    let forks = births(&all, ICICLE);
    assert_eq!(forks.len(), 3 * 8);
    // Each fork lies within the dummy's 12 px of its mask: rule out the 4th generation only.
    assert!(
        forks
            .iter()
            .all(|(_, s)| distance(s.pos, [DUMMY, 0.]) < 12. + 15.3 + 1.)
    );
}

#[test]
fn recurving_stalactites_turn_the_icicles_back_without_a_hit() {
    let timeline = play(&spawns(&[("recurving_stalactites", 3)], false));
    assert_eq!(timeline.hits.len(), 4);
    // Three icicles out, three coming back toward the dummy 2 px a frame faster.
    let made = births(&timeline, ICICLE);
    assert_eq!(made.len(), 6);
    let back = made.iter().skip(3);
    assert!(back.clone().all(|(f, _)| *f == made[0].0 + 30));
    assert!(
        back.clone()
            .all(|(_, s)| near(distance(s.pos, [DUMMY, 0.]), 16. + 7.5 * 28. - 9.5))
    );
}

#[test]
fn coldflash_volley_fans_its_icicles_from_the_player_and_makes_no_orb() {
    let timeline = play(&spawns(&[("coldflash_volley", 1)], false));
    assert!(births(&timeline, ORB).is_empty());
    let icicles = births(&timeline, ICICLE);
    let bearings: Vec<f32> = icicles
        .iter()
        .map(|(_, s)| bearing([0., 0.], s.pos).round())
        .collect();
    assert_eq!(bearings, [-15., -5., 5., 15.]);
    assert!(
        icicles
            .iter()
            .all(|(_, s)| near(distance([0., 0.], s.pos), 8.))
    );
    // At 64 px those within about 18° of the aim hit: all of 4, 3 of 5.
    assert_eq!(timeline.hits.len(), 1 + 4);
    let five = play(&spawns(&[("coldflash_volley", 2)], false));
    assert_eq!(five.hits.len(), 1 + 3);
}

#[test]
fn swirling_wintershard_circles_the_player_from_45_degrees_past_the_aim() {
    let made = spawns(&[("swirling_wintershard", 1)], false);
    // Each full turn sets singleHitListClear after the parent's check (Step_0 L0xc-L0xe): late.
    let mut procs = made.iter().flat_map(|s| &s.procs);
    let swirl = procs
        .find(|p| p.spawn.object == SWIRL)
        .and_then(|p| p.spawn.orbit);
    assert!(swirl.is_some_and(|o| o.clears && o.late));
    let timeline = play(&made);
    assert!(births(&timeline, ORB).is_empty());
    let orb = shapes(&timeline, SWIRL);
    // Its hit check sees the placement a Step behind: -45° at its first Step, 12° on each.
    for (frame, shape) in orb.iter().take(4) {
        let age = (*frame - orb[0].0) as f32;
        assert!(near(distance([0., 0.], shape.pos), 70.));
        let turn = (bearing([0., 0.], shape.pos) - (-45. + 12. * age)).rem_euclid(360.);
        assert!(turn < 1e-2 || turn > 360. - 1e-2, "{frame}: {turn}");
    }
    let grown = orb
        .iter()
        .find(|(_, s)| near(s.scale[0], 0.5))
        .map(|(_, s)| s.age);
    assert_eq!(grown, Some(51));
}

#[test]
fn swirling_wintershard_lets_salvos_out_from_its_first_step_until_it_fades() {
    // projTimerValue 0.4 s × (1 − 22.5 % × r), counted down a frame a Step.
    assert_eq!(swirl_salvos(20, 107), [0, 20, 40, 60, 80, 100]);
    let timeline = play(&spawns(&[("swirling_wintershard", 3)], false));
    let salvos = births(&timeline, ICICLE).len() / 3;
    assert_eq!(salvos, 107_usize.div_ceil(9));
}

#[test]
fn the_orb_and_its_icicles_deal_the_cold_part_of_the_attacks_hit() {
    let mods = Mods {
        elemental: 0.25,
        ..parity::mods(SKILL, &[("icicle_bombardment", 1)])
    };
    let timeline = play(&cast_of(&mods, &mut Dice::of_cast(0)));
    let got = shares(&timeline);
    assert_eq!(got[0], 1.);
    assert!(
        got[1..]
            .iter()
            .all(|s| near(*s, 0.25) || near(*s, 0.25 * 0.45))
    );
}

#[test]
fn nodes_without_a_shape_leave_the_cast_alone() {
    let base = play(&spawns(&[], false));
    for node in [
        "hail_force",
        "precise_tundra",
        "nordic_frenzy",
        "freezing_rage",
        "froststep",
        "excess_cold",
    ] {
        let timeline = play(&spawns(&[(node, 5)], false));
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    assert!(!parity::owned(CLASS, SKILL).is_empty());
}
