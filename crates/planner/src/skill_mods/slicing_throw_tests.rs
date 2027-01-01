use super::parity::{CLASS, DUMMY, FAR, SKILL, cursor_aim, made_at, mods, play_at, top, with_mods};
use super::{
    AOE_EFFECTIVENESS, CASTS, CHAIN, COPY, REGARD, SAW, THROW, aimed, cast, return_life, switch_age,
};
use crate::skill_effects::{Dice, Proc};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const RIPPLE: &str = "Butcher_Slicing_Throw_Blood_Ripple_obj";

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The shapes of `object` drawn in `frame`.
fn drawn<'a>(timeline: &'a Timeline, object: &'a str, frame: usize) -> Vec<&'a Shape> {
    let shapes = timeline.frames.get(frame).map_or(&[][..], Vec::as_slice);
    shapes.iter().filter(|s| s.object.name == object).collect()
}

/// A cast with `ranks` on the in-zone dummy, aimed along +x, played.
fn play(ranks: &[(&str, u32)]) -> Timeline {
    play_at(&made_at(ranks, DUMMY, 0.), DUMMY)
}

/// Every spawn a proc of `spawn` makes, its own procs' spawns included.
fn made_by(spawn: &Spawn) -> Vec<&Spawn> {
    let procs = spawn.procs.iter().map(|p: &Proc| &p.spawn);
    procs
        .flat_map(|s| std::iter::once(s).chain(made_by(s)))
        .collect()
}

#[test]
fn the_base_use_is_one_throw_that_hits_the_dummy_out_and_back() {
    let cast = made_at(&[], DUMMY, 0.);
    assert_eq!(cast.len(), 1);
    assert_eq!(cast[0].object, THROW);
    let timeline = play(&[]);
    // Its first check meets the dummy at age 2; the way home passes it 70 Steps in.
    assert_eq!(timeline.hits, [2, 128]);
    assert_eq!(shares(&timeline), [1., 1.]);
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("slicing throw").spawn;
    let made = &made_at(&[], DUMMY, 0.)[0];
    let (out, ours) = (&data[0], made);
    assert_eq!((&out.object, out.life), (&ours.object, ours.life));
    let breakout = |s: &Spawn| s.orbit.and_then(|o| o.breakout).map(|b| (b.at, b.speed));
    assert_eq!(breakout(out), breakout(ours));
    let (back, our_back) = (&out.on_end[0], &ours.on_end[0]);
    assert_eq!((back.life, back.speed), (our_back.life, our_back.speed));
    assert_eq!(back.active_from, our_back.active_from);
    let accel = |s: &Spawn| s.accel.map(|a| (a.from, a.step));
    assert_eq!(accel(back), accel(our_back));
    let (turn, our_turn) = (back.turn.expect("a turn"), our_back.turn.expect("a turn"));
    assert!(near(turn, our_turn), "{turn} {our_turn}");
}

#[test]
fn the_throw_flies_ten_px_a_step_and_turns_home_from_its_56th_step() {
    let timeline = play(&[]);
    let x = |frame: usize| drawn(&timeline, THROW, frame).first().map(|s| s.pos[0]);
    // Made in the player's Step: its age-2 check sees one move, then 10 px a Step.
    assert!(near(x(2).expect("out"), 10.));
    assert!(near(x(30).expect("out"), 290.));
    // returnTimer 0.915 s is out in its 56th Step: 56 moves, the Step after keeps the old list.
    assert_eq!(switch_age(54.9), 56);
    assert!(near(x(57).expect("turned"), 560.));
    // Home from the next: a standstill, then 0.175 px more each Step.
    assert!(near(x(58).expect("home"), 560.));
    let toward_home = |frame: usize| distance(drawn(&timeline, THROW, frame)[0].pos, [0., 6.]);
    let start = toward_home(58);
    assert!(near(start - toward_home(59), 0.175));
    assert!(near(toward_home(59) - toward_home(60), 0.35));
    assert_eq!(timeline.frames.len(), 58 + 84);
}

#[test]
fn the_way_home_speeds_up_to_10_and_ends_within_1_5_times_its_deltaspeed_of_home() {
    // 560 px: 57 Steps ramp up to 9.975 px (289.3 px), then 10 a Step to within 15 px.
    assert_eq!(return_life([560., 0.]), 84);
    // Already home: the first Step finds it within 1.5 x 0.35 px.
    assert_eq!(return_life([0., 6.2]), 1);
    // The switch's 2 s destroyTimer ends a far one first.
    assert_eq!(return_life([5000., 0.]), 119);
}

#[test]
fn one_swift_strike_throws_faster_and_turns_home_sooner_still_twice() {
    let cast = made_at(&[("one_swift_strike", 5)], DUMMY, 0.);
    let orbit = cast[0].orbit.expect("a flight");
    // 10 x (1 + 62.5 %) px a Step; returnTimer 54.9 x (1 - 0.65 x 62.5 %) = 32.6 frames.
    assert!(near(orbit.breakout.expect("a flight").speed, 16.25));
    assert_eq!(cast[0].life, Some(34 + 2));
    assert_eq!(play(&[("one_swift_strike", 5)]).hits.len(), 2);
}

#[test]
fn bladestorm_and_half_the_size_bonus_grow_the_blade() {
    let grown = made_at(&[("bladestorm", 5)], DUMMY, 0.);
    assert_eq!(grown[0].scale, Some([1.1 * 1.75; 2]));
    let mods = Mods {
        size_bonus: 0.4,
        ..mods(&[])
    };
    let sized = with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], &mut Odds));
    assert_eq!(sized[0].scale, Some([1.1 + 0.2; 2]));
    // Season 11's 50 % AOE effectiveness is the hit area atlas's bonus.
    let hitbox = crate::hitbox::skill(SKILL).expect("hitboxes");
    let throw = hitbox
        .objects
        .iter()
        .find(|o| o.name == THROW)
        .expect("the throw");
    assert!(near(throw.bonus as f32, AOE_EFFECTIVENESS));
}

#[test]
fn every_hit_deals_only_the_physical_part() {
    for ranks in [
        &[][..],
        &[("slicing_vortex", 1)],
        &[("bladesaw_massacre", 1)],
        &[("splitting_blade", 1)],
    ] {
        let mods = Mods {
            elemental: 0.2,
            ..mods(ranks)
        };
        let made = with_mods(&mods, |tree| cast(tree, [DUMMY, 0.], &mut Odds));
        let all = shares(&play_at(&made, DUMMY));
        assert!(
            !all.is_empty() && all.iter().all(|s| near(*s, 0.8)),
            "{ranks:?}: {all:?}"
        );
    }
}

#[test]
fn slicing_vortex_spirals_out_round_the_player_and_forgets_whom_it_hit_each_turn() {
    let cast = made_at(&[("slicing_vortex", 1)], DUMMY, 0.);
    let orbit = cast[0].orbit.expect("an orbit");
    // 10 x (1 + 35 %) degrees a Step from the aim - 90, 8 px out and 1.25 px wider a Step; Step_0
    // L0x2b sets singleHitListClear after the parent's check, so each clear lands a frame late.
    assert!(near(orbit.speed, 13.5) && orbit.clears && orbit.late && near(orbit.at, -90.));
    let timeline = play_at(&cast, DUMMY);
    // Its check sees the placement of the Step before: (0, 6) + lengthdir(8 + 1.25 x 9, 121.5).
    let pos = drawn(&timeline, THROW, 10)[0].pos;
    let (sin, cos) = 31.5f32.to_radians().sin_cos();
    assert!(
        distance(pos, [19.25 * cos, 6. - 19.25 * sin]) < 1e-3,
        "{pos:?}"
    );
    // A hit every turn while its circle passes the dummy, then home through the centre.
    assert_eq!(timeline.hits, [2, 29, 57, 85, 233]);
    let hits: Vec<usize> = (1..=top("slicing_vortex"))
        .map(|r| play(&[("slicing_vortex", r)]).hits.len())
        .collect();
    assert_eq!(hits, [5, 6, 7, 8, 8, 9]);
}

#[test]
fn one_swift_strike_shortens_the_vortexs_timer_and_bladestorm_widens_its_reach() {
    let hits = |ranks: &[(&str, u32)]| play(ranks).hits.len();
    // 3 s x (1 - 0.65 x 12.5 % x 8) = 2.22 s: it turns home before its last pass. Its clears land
    // a frame late: the one before the pass at 61 comes after that check, so only the way home
    // hits again.
    let swift = play(&[("slicing_vortex", 6), ("one_swift_strike", 8)]);
    assert_eq!(swift.hits, [2, 15, 28, 40, 52, 88]);
    assert_eq!(hits(&[("slicing_vortex", 3), ("bladestorm", 5)]), 10);
}

#[test]
fn bladesaw_massacre_throws_a_row_of_saws_that_rest_along_the_aim_and_tick() {
    let cast = made_at(&[("bladesaw_massacre", 1)], DUMMY, 0.);
    assert_eq!(cast.len(), 5);
    assert!(cast.iter().all(|s| s.object == SAW));
    let timeline = play_at(&cast, DUMMY);
    // All five start on the player and pass over the dummy at age 2; then they rest 50 x (i + 1)
    // out, 10 px right of it (their built-in speed), each 0.825 big.
    assert_eq!(timeline.hits.iter().filter(|h| **h == 2).count(), 5);
    let rests: Vec<f32> = drawn(&timeline, SAW, 100)
        .iter()
        .map(|s| s.pos[0])
        .collect();
    assert_eq!(rests, [60., 110., 160., 210., 260.]);
    assert!(
        drawn(&timeline, SAW, 100)
            .iter()
            .all(|s| near(s.scale[0], 0.825))
    );
    // The two on the dummy tick 21 Steps after arriving, then every 21 Steps (0.33 s).
    assert_eq!(&timeline.hits[5..9], [26, 31, 47, 52]);
    // After 4 s each comes home and passes the dummy once more.
    assert_eq!(timeline.hits.len(), 32);
    let saws: Vec<usize> = (1..=top("bladesaw_massacre"))
        .map(|r| play(&[("bladesaw_massacre", r)]).hits.len())
        .collect();
    assert_eq!(saws, [32, 34, 36, 38, 40, 42]);
}

#[test]
fn bladesaw_massacre_leaves_splitting_blade_and_the_vortex_out() {
    let ranks = [
        ("bladesaw_massacre", 2),
        ("splitting_blade", 3),
        ("slicing_vortex", 3),
    ];
    assert_eq!(play(&ranks).hits, play(&[("bladesaw_massacre", 2)]).hits);
}

#[test]
fn splitting_blade_ends_the_throw_on_its_first_hit_and_fans_copies_that_come_home() {
    let cast = made_at(&[("splitting_blade", 1)], DUMMY, 0.);
    assert!(cast[0].ends_on_contact && cast[0].on_end.is_empty());
    let copies: Vec<&Spawn> = cast[0].procs.iter().map(|p| &p.spawn).collect();
    assert_eq!(copies.len(), 3);
    let turns: Vec<f32> = copies
        .iter()
        .map(|s| s.orbit.expect("a flight").at)
        .collect();
    assert_eq!(turns, [-24., 0., 24.]);
    assert!(copies.iter().all(|s| s.scale == Some([1.; 2])));
    let timeline = play_at(&cast, DUMMY);
    // The throw's hit, each copy's at birth 8 px off the dummy, and each on its way home.
    assert_eq!(timeline.hits, [2, 4, 4, 4, 124, 124, 125]);
    // Made in the throw's Step, a copy's first sim Step is its game age 1 and its check at age 2
    // sees one move.
    assert!(drawn(&timeline, THROW, 3).is_empty());
    let born = drawn(&timeline, COPY, 3);
    assert_eq!(born.len(), 3);
    assert!(born.iter().all(|s| near(distance(s.pos, [DUMMY, 0.]), 8.)));
    let flown = drawn(&timeline, COPY, 4);
    assert!(
        flown
            .iter()
            .all(|s| near(distance(s.pos, [DUMMY, 0.]), 15.5))
    );
    let hits: Vec<usize> = (1..=top("splitting_blade"))
        .map(|r| play(&[("splitting_blade", r)]).hits.len())
        .collect();
    assert_eq!(hits, [7, 9, 11, 13, 15, 17]);
}

#[test]
fn a_vortex_holding_826_splits_on_its_first_hit_as_the_throw_does() {
    let both = [("slicing_vortex", 3), ("splitting_blade", 2)];
    assert_eq!(play(&both).hits, play(&[("splitting_blade", 2)]).hits);
}

#[test]
fn splitting_chains_chain_hits_a_lone_dummy_three_times_on_each_lucky_hit() {
    let timeline = play(&[("splitting_chain", 5)]);
    // At its odds (20 %): each throw hit's chain lands at its ages 1, 4 and 7, a Step behind.
    assert_eq!(timeline.hits, [2, 4, 7, 10, 128, 130, 133, 136]);
    let weights = shares(&timeline);
    assert!(
        near(weights[1], 0.2) && near(weights[3], 0.2),
        "{weights:?}"
    );
}

#[test]
fn daisys_regards_pentagram_hits_once_on_every_hit_dealing_more() {
    let timeline = play(&[("daisys_regards", 3)]);
    assert_eq!(timeline.hits, [2, 4, 128, 130]);
    assert_eq!(shares(&timeline), [1., 1.9, 1., 1.9]);
}

#[test]
fn what_a_proc_makes_holds_every_effect_but_its_own() {
    let ranks = [
        ("splitting_chain", 5),
        ("daisys_regards", 3),
        ("bloody_combustion", 5),
    ];
    let cast = made_at(&ranks, DUMMY, 0.);
    for spawn in made_by(&cast[0]) {
        let own = spawn.procs.iter().any(|p| p.spawn.object == spawn.object);
        assert!(!own, "{} makes its own", spawn.object);
    }
    // A chain carries the pentagram and the ripple; what they make carries the rest.
    let chain = cast[0].procs.iter().find(|p| p.spawn.object == CHAIN);
    let chain = &chain.expect("a chain").spawn;
    let objects: Vec<&str> = chain
        .procs
        .iter()
        .map(|p| p.spawn.object.as_str())
        .collect();
    assert_eq!(objects, [RIPPLE, REGARD]);
}

#[test]
fn objects_made_while_the_throw_holds_826_split_on_their_first_hit() {
    let ranks = [("splitting_chain", 5), ("splitting_blade", 3)];
    let cast = made_at(&ranks, DUMMY, 0.);
    let chain = cast[0].procs.iter().find(|p| p.spawn.object == CHAIN);
    let chain = &chain.expect("a chain").spawn;
    // One hit and its 5 copies instead of 3 hits: alarm[10] = 1 ends it.
    assert_eq!(chain.life, Some(2));
    assert_eq!(chain.procs.iter().filter(|p| p.once).count(), 5);
    // A pentagram from the first hit makes 5 copies of its own, each at its 1.9 share.
    let regards = made_at(&[("daisys_regards", 3), ("splitting_blade", 3)], DUMMY, 0.);
    let first = regards[0].procs.iter().find(|p| p.spawn.object == REGARD);
    let first = &first.expect("a pentagram").spawn;
    assert_eq!(first.procs.len(), 5);
    assert!(first.procs.iter().all(|p| p.spawn.share == Some(1.9)));
    let weighted = parity::weighted(&play_at(&regards, DUMMY));
    // 1 + 1.9 (the pentagram) + 5 x 2 x 1.9 (its copies) + 10 (the throw's copies) + 10 x 1.9.
    assert!(near(weighted, 50.9), "{weighted}");
}

#[test]
fn bloody_combustion_needs_the_dummy_burning() {
    let alone = made_at(&[("bloody_combustion", 5)], DUMMY, 0.);
    assert!(alone[0].procs.is_empty());
    // Daisy's Regards' pentagrams keep it burning: a ripple at 15 % on every hit.
    let regards = made_at(
        &[("bloody_combustion", 5), ("daisys_regards", 1)],
        DUMMY,
        0.,
    );
    let ripple = regards[0].procs.iter().find(|p| p.spawn.object == RIPPLE);
    assert_eq!(ripple.and_then(|p| p.spawn.share), Some(0.15));
    // Burn the Corpses burns it on a cast whose roll (8r %) comes up: at the odds, 24 % of 15 %.
    let burnt = made_at(
        &[("bloody_combustion", 5), ("burn_the_corpses", 3)],
        DUMMY,
        0.,
    );
    let ripple = burnt[0].procs.iter().find(|p| p.spawn.object == RIPPLE);
    let share = ripple.and_then(|p| p.spawn.share).expect("a ripple");
    assert!(near(share, 0.24 * 0.15), "{share}");
    // Rolled, some of the preview's 8 replays burn it and the rest do not.
    let mods = mods(&[("bloody_combustion", 5), ("burn_the_corpses", 3)]);
    let burning: Vec<bool> = (0..8)
        .map(|n| {
            let tree = crate::skill_mods::Tree {
                nodes: parity::nodes(CLASS, SKILL),
                mods: &mods,
                cast: n,
            };
            let made = cast(&tree, [DUMMY, 0.], &mut Dice::of_cast(n));
            !made[0].procs.is_empty()
        })
        .collect();
    assert!(
        burning.contains(&true) && burning.contains(&false),
        "{burning:?}"
    );
}

#[test]
fn the_preview_replays_eight_casts_once_a_proc_rolls_and_one_without() {
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:splitting_chain"), 1)]);
    let mods = Mods::of(SKILL, &ranks);
    assert_eq!(uses(SKILL, &mods).expect("uses").len(), 8);
    assert_eq!(
        uses(SKILL, &Mods::default()).expect("uses").len() as u64,
        CASTS
    );
}

#[test]
fn the_cursor_aim_and_the_far_dummy_keep_the_two_hits() {
    // The game aims at the cursor 30 px above the dummy: 25 degrees up at 64 px, 10.6 at 160.
    for at in [DUMMY, FAR] {
        let made = with_mods(&mods(&[]), |tree| {
            aimed(tree, [at, 0.], cursor_aim(at), &mut Odds)
        });
        assert_eq!(play_at(&made, at).hits.len(), 2, "{at}");
    }
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&[]);
    for node in [
        "cut_in_half",
        "precision_blade",
        "cuts_and_wounds",
        "burn_the_corpses",
        "daisys_insight",
        "executioners_apprentice",
        "bloody_combustion",
    ] {
        let timeline = play(&[(node, 3)]);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    assert_eq!(
        parity::owned(CLASS, SKILL),
        ["bloody_combustion", "daisys_regards"]
    );
}
