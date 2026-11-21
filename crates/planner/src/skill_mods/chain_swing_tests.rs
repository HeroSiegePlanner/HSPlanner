use super::parity::{
    CLASS, DUMMY, FAR, SKILL, cursor_aim, engine, expected, made_at, mods, play_at, with_mods,
};
use super::{
    Flight, LINE, PLAYER, STORM, SWING, TAKEOFF, WELCOME, aimed, flight_time, leap_rise,
    leap_steps, storm_fade,
};
use crate::skill_centre::Path;
use crate::skill_mods::butcher::HOOK;
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{DUMMY_RADIUS, Shape, Spawn, Timeline, uses};

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Every shape of `object` drawn, with the frame it is drawn in.
fn shapes<'a>(timeline: &'a Timeline, object: &'a str) -> Vec<(usize, &'a Shape)> {
    let frames = timeline.frames.iter().enumerate();
    let all = frames.flat_map(|(frame, shapes)| shapes.iter().map(move |shape| (frame, shape)));
    all.filter(|(_, shape)| shape.object.name == object)
        .collect()
}

/// Where `object` is drawn in `frame`.
fn drawn(timeline: &Timeline, object: &str, frame: usize) -> Option<[f32; 2]> {
    let mut all = shapes(timeline, object).into_iter();
    all.find(|(f, _)| *f == frame).map(|(_, s)| s.pos)
}

/// A cast with `ranks` on the dummy at 160 px, aimed along +x, played.
fn play(ranks: &[(&str, u32)]) -> Timeline {
    play_at(&made_at(ranks, DUMMY, 0.), DUMMY)
}

/// The hits each object lands alone, the player's mover kept.
fn hits_of(ranks: &[(&str, u32)], object: &str) -> Vec<u32> {
    let made = made_at(ranks, DUMMY, 0.);
    let kept: Vec<Spawn> = made
        .into_iter()
        .filter(|s| s.object == object || s.object == PLAYER)
        .collect();
    play_at(&kept, DUMMY).hits
}

fn base_flight() -> Flight {
    Flight {
        speed: 12.,
        start: 1,
        dir: 0.,
        gravity: 0.3,
    }
}

#[test]
fn the_base_use_hits_the_dummy_with_the_hook_the_line_and_the_landings_chain() {
    let timeline = play(&[]);
    assert_eq!(timeline.hits, [10, 15, 24]);
    assert_eq!(shares(&timeline), [1.; 3]);
    assert_eq!(hits_of(&[], SWING), [10]);
    assert_eq!(hits_of(&[], LINE), [15]);
    assert_eq!(hits_of(&[], HOOK), [24]);
    assert_eq!(uses(SKILL, &Mods::default()).expect("uses").len(), 1);
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("chain swing").spawn;
    let made = made_at(&[], DUMMY, 0.);
    let objects =
        |spawns: &[Spawn]| -> Vec<String> { spawns.iter().map(|s| s.object.clone()).collect() };
    assert_eq!(objects(data), objects(&made));
    for (theirs, ours) in data.iter().zip(&made) {
        assert_eq!(
            (theirs.frame, theirs.life),
            (ours.frame, ours.life),
            "{}",
            ours.object
        );
        let orbit = |s: &Spawn| s.orbit.map(|o| (o.radius, o.spread, o.widest, o.from));
        assert_eq!(orbit(theirs), orbit(ours), "{}", ours.object);
        let path = |s: &Spawn| s.orbit.and_then(|o| o.path);
        assert_eq!(path(theirs), path(ours), "{}", ours.object);
    }
    assert_eq!(play_at(data, DUMMY).hits, play(&[]).hits);
}

#[test]
fn the_hook_flies_12_px_a_step_and_lands_where_its_point_falls_on_the_dummy() {
    let flight = base_flight();
    // Its Step k finds it k - 1 moves out; Step 14 finds its point 4 px off the dummy's centre.
    assert!(near(flight.at(2)[0], 12.) && near(flight.at(14)[0], 156.));
    assert_eq!(flight.landing([DUMMY, 0.], true), 14);
    let timeline = play(&[]);
    // A check sees the Step before; its Begin Step speed moves it once more after it lands.
    assert!(near(drawn(&timeline, SWING, 10).expect("out")[0], 108.));
    assert!(near(drawn(&timeline, SWING, 20).expect("landed")[0], 168.));
    // Its 2x box, 46 px behind and 52 ahead of it, reaches the dummy's edge first at 108 px.
    let swing = shapes(&timeline, SWING);
    assert!(
        swing
            .iter()
            .all(|(_, s)| s.scale == [2., 2.] || s.fade > 0.)
    );
}

#[test]
fn the_hook_arcs_up_from_10_px_and_comes_down_after_41_moves() {
    let flight = base_flight();
    assert!((flight.height(2) - 15.7).abs() < 1e-9);
    assert!(flight.height(41) > 0. && flight.height(42) <= 0.);
    // With nothing to stop it, it comes down 41 moves (492 px) out.
    assert_eq!(flight.landing([2000., 0.], true), 42);
    assert!(near(flight.at(42)[0], FAR));
    let timeline = play(&[]);
    let top = shapes(&timeline, SWING)
        .iter()
        .map(|(_, s)| s.height)
        .fold(0., f32::max);
    assert!((top - 67.).abs() < 0.5, "{top}");
}

#[test]
fn the_player_leaps_onto_the_hook_over_its_flight_time_and_the_chain_flies_from_it() {
    let timeline = play(&[]);
    let player = |frame: usize| drawn(&timeline, PLAYER, frame).expect("the player");
    // skillsLeap L0x101-L0x103: 156 px over the 29.36-Step flight, a snap onto the hook last.
    let time = flight_time(leap_rise(), TAKEOFF);
    assert!((time - 29.363).abs() < 1e-3 && leap_steps() == 29);
    let step = (156. / time) as f32;
    assert_eq!(player(14), [0., 0.]);
    assert!((player(15)[0] - step).abs() < 1e-3 && (player(43)[0] - 29. * step).abs() < 1e-3);
    assert!(near(player(44)[0], 156.));
    // The chain, made in the swing's Step, reels out 11 px a Step from where the player stood a
    // Step before until it is caught, its 10th Step.
    let chain = shapes(&timeline, HOOK);
    assert_eq!(chain.first().expect("a chain").0, 15);
    let at = |frame: usize| drawn(&timeline, HOOK, frame).expect("the chain");
    for k in 1..=10 {
        let reel = at(15 + k)[0] - player(14 + k)[0];
        assert!((reel - 11. * (k - 1) as f32).abs() < 1e-3, "{k}: {reel}");
    }
    assert_eq!(timeline.effects.pulls.len(), 1);
}

#[test]
fn chains_are_drawn_from_the_leaping_player() {
    let timeline = play(&[]);
    for (frame, shape) in shapes(&timeline, HOOK) {
        let player = drawn(&timeline, PLAYER, frame).expect("the player");
        assert_eq!(shape.anchor, player, "frame {frame}");
    }
    let swing = shapes(&timeline, SWING);
    assert!(swing.iter().any(|(_, s)| s.anchor[0] > 100.));
}

#[test]
fn unblessed_path_flies_the_hook_through_the_dummy_and_lands_out_of_reach() {
    let timeline = play(&[("unblessed_path", 1)]);
    assert_eq!(timeline.hits, [10, 15]);
    assert!(shapes(&timeline, HOOK).is_empty());
    let rest = drawn(&timeline, SWING, 60).expect("down");
    assert!(near(rest[0], FAR + 12.), "{rest:?}");
    // Prey of the Day stops it on the dummy again.
    let prey = play(&[("unblessed_path", 1), ("prey_of_the_day", 1)]);
    assert_eq!(prey.hits.len(), 3);
}

#[test]
fn warm_welcome_leaves_a_fissure_at_the_dummy_that_hits_once() {
    let timeline = play(&[("warm_welcome", 3)]);
    assert_eq!(timeline.hits, [10, 15, 16, 24]);
    let fissure = shapes(&timeline, WELCOME);
    assert!(fissure.iter().all(|(_, s)| s.pos == [DUMMY, 0.]));
    assert_eq!(fissure.len(), 24);
    assert!(
        play(&[("warm_welcome", 1), ("unblessed_path", 1)])
            .hits
            .len()
            == 2
    );
}

#[test]
fn hookstorms_five_hooks_circle_the_leaping_player_and_hit_eight_times() {
    let made = made_at(&[("hookstorm", 1)], DUMMY, 0.);
    let storm: Vec<&Spawn> = made.iter().filter(|s| s.object == STORM).collect();
    assert_eq!(storm.len(), 5);
    let starts: Vec<f32> = storm
        .iter()
        .map(|s| s.orbit.expect("a circle").at)
        .collect();
    assert_eq!(starts, [0., 72., 144., 216., 288.]);
    // Step_0 L0x25-L0x27 sets singleHitListClear after the parent's check: each clear is late.
    let late = |s: &&Spawn| s.orbit.is_some_and(|o| o.clears && o.late);
    assert!(storm.iter().all(late));
    // The hook flies 6 px a Step and lands at Step 26; the player leaps in over the flight time.
    assert_eq!(hits_of(&[("hookstorm", 1)], SWING), [18]);
    assert_eq!(
        hits_of(&[("hookstorm", 1)], STORM),
        [28, 35, 41, 86, 90, 90, 93, 94]
    );
    let timeline = play(&[("hookstorm", 1)]);
    let storm_shares: Vec<f32> = shares(&timeline).into_iter().filter(|s| *s > 1.).collect();
    assert_eq!(storm_shares.len(), 8);
    assert!(storm_shares.iter().all(|s| near(*s, 1.3)));
    // 32 px + 2 a Step for its 1 s, then 4 px a Step back in, gone within 8 px.
    let first = shapes(&timeline, STORM);
    let radius = |frame: usize| {
        let (_, s) = first.iter().find(|(f, _)| *f == frame).expect("a hook");
        distance(s.pos, [0., 6.])
    };
    assert!(near(radius(2), 34.) && near(radius(20), 70.));
    assert_eq!(storm_fade(0.), 62);
}

#[test]
fn prey_of_the_day_keeps_the_player_still_and_throws_the_chain_from_there() {
    let timeline = play(&[("prey_of_the_day", 1)]);
    assert_eq!(timeline.hits, [12, 19, 32]);
    assert!(
        shapes(&timeline, PLAYER)
            .iter()
            .all(|(_, s)| s.pos == [0., 0.])
    );
}

/// skillsLeap L0x112-L0x118 as the game runs it: the player measured 6 px under where it is,
/// turned 4 degrees round the hook at that distance, put back where the turn leaves it.
fn game_spin(from: [f32; 2], hook: [f32; 2], steps: u32) -> [f32; 2] {
    let mut at = from.map(f64::from);
    let hook = hook.map(f64::from);
    for _ in 0..steps {
        let (dx, dy) = (at[0] - hook[0], at[1] + 6. - hook[1]);
        let (dist, dir) = (dx.hypot(dy), (-dy).atan2(dx) + 4f64.to_radians());
        at = [hook[0] + dist * dir.cos(), hook[1] - dist * dir.sin()];
    }
    at.map(|v| v as f32)
}

#[test]
fn centrifugal_force_spins_the_player_round_a_point_86_px_right_of_the_hook() {
    let made = made_at(&[("centrifugal_force", 1)], DUMMY, 0.);
    let player = made
        .iter()
        .find(|s| s.object == PLAYER)
        .expect("the player");
    let path: Path = player.orbit.and_then(|o| o.path).expect("a path");
    let spin = path.spin.expect("a spin");
    assert!(near(
        spin.about[0] - path.to[0],
        3. / 2f32.to_radians().tan()
    ));
    for steps in [1, 45, 90, 179, 180] {
        let game = game_spin([0.; 2], path.to, steps);
        let ours = path.at(path.wait + steps);
        assert!(distance(game, ours) < 0.05, "{steps}: {game:?} {ours:?}");
    }
}

#[test]
fn centrifugal_force_hits_with_the_line_once_a_turn_and_with_the_chain() {
    let ranks = [("centrifugal_force", 1)];
    assert_eq!(play(&ranks).hits, [35, 45, 125]);
    assert!(hits_of(&ranks, SWING).is_empty());
    assert_eq!(hits_of(&ranks, HOOK), [45]);
    // The hook flies to the cursor, 6.37 px a Step from its second, and lands 10 px short.
    let made = made_at(&ranks, DUMMY, 0.);
    let swing = made.iter().find(|s| s.object == SWING).expect("the hook");
    let orbit = swing.orbit.expect("a flight");
    assert!(near(orbit.spread, 6.368) && orbit.from == 2);
    assert!((orbit.at - cursor_aim(DUMMY)).abs() < 1e-3);
    // The line forgets the dummy each 360° of spin a frame late (Chain_obj Step_0 L0xb-L0xd).
    let lines = made.iter().filter(|s| s.object == LINE);
    let spun = lines.filter_map(|s| s.orbit.filter(|o| o.clears));
    assert_eq!(spun.map(|o| o.late).collect::<Vec<_>>(), [true]);
    // Prey of the Day skips the leap and the spin: only the chain.
    assert_eq!(
        play(&[("centrifugal_force", 1), ("prey_of_the_day", 1)])
            .hits
            .len(),
        1
    );
}

#[test]
fn every_hit_deals_only_the_physical_part() {
    for ranks in [&[][..], &[("warm_welcome", 1)], &[("centrifugal_force", 1)]] {
        let split = Mods {
            elemental: 0.2,
            ..mods(ranks)
        };
        let made = with_mods(&split, |tree| aimed(tree, [DUMMY, 0.], 0.));
        let all = shares(&play_at(&made, DUMMY));
        assert!(
            !all.is_empty() && all.iter().all(|s| near(*s, 0.8)),
            "{ranks:?}: {all:?}"
        );
    }
    let split = Mods {
        elemental: 0.2,
        ..mods(&[("hookstorm", 2)])
    };
    let made = with_mods(&split, |tree| aimed(tree, [DUMMY, 0.], 0.));
    let all = shares(&play_at(&made, DUMMY));
    assert!(all.iter().all(|s| near(*s, 0.8) || near(*s, 1.6 * 0.8)));
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&[]);
    for node in [
        "immobilizing_hit",
        "no_quarter",
        "demonic_chains",
        "introduce_fear",
        "physical_torture",
        "killing_spree",
        "scent_of_prey",
        "entry_frenzy",
    ] {
        let timeline = play(&[(node, 5)]);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    // The Huntsman only hurries it: the same three hits, sooner.
    assert_eq!(play(&[("the_huntsman", 5)]).hits, [7, 11, 20]);
    assert!(parity::owned(CLASS, SKILL).is_empty());
}

#[test]
fn the_hook_lands_on_the_dummy_wherever_it_stands_within_its_flight() {
    for at in [64., 160., 300., 480.] {
        let hits = play_at(&made_at(&[], at, 0.), at).hits.len();
        assert_eq!(hits, 3, "{at}");
    }
    // Past its 41 moves it comes down 68 px short: the box of its last move and the landing's
    // chain still reach the dummy; the line does not.
    assert_eq!(play_at(&made_at(&[], 560., 0.), 560.).hits.len(), 2);
}

/// Whether a pixel of the dummy's disk falls in the axis-aligned box round `shape`'s turned box,
/// as GameMaker collides a box mask (sepMasks 0) of a turned instance.
fn aabb_meets(shape: &Shape, dummy: [f32; 2]) -> bool {
    let object = shape.object;
    let ([x0, y0, x1, y1], [ox, oy]) = (object.bounds.expect("a box"), object.origin);
    let (sin, cos) = shape.angle.to_radians().sin_cos();
    let corners = [[x0, y0], [x1 + 1., y0], [x0, y1 + 1.], [x1 + 1., y1 + 1.]];
    let turned = corners.map(|[x, y]| {
        let (dx, dy) = ((x - ox) * shape.scale[0], (y - oy) * shape.scale[1]);
        [dx * cos + dy * sin, dy * cos - dx * sin]
    });
    let span = |axis: usize| {
        let values = turned.iter().map(|c| c[axis]);
        let low = values.clone().fold(f32::MAX, f32::min);
        (low, values.fold(f32::MIN, f32::max))
    };
    let ((left, right), (top, bottom)) = (span(0), span(1));
    let r = DUMMY_RADIUS;
    (-r..=r).any(|j| {
        (-r..=r).any(|i| {
            let x = dummy[0] + i as f32 - shape.pos[0];
            let y = dummy[1] + j as f32 - shape.pos[1];
            i * i + j * j <= r * r && (left..right).contains(&x) && (top..bottom).contains(&y)
        })
    })
}

#[test]
fn at_the_cursor_aim_the_hook_flies_over_the_dummy_a_known_gap() {
    // The ray to the cursor passes 29.5 px over the dummy: the hook comes down 492 px out and
    // its turned 2x box (14 px each side) misses. GameMaker tests the axis-aligned box round it
    // (sepMasks 0), 22.8 px deep at 10.6 degrees, which touches the dummy; the line misses too.
    let aim = cursor_aim(DUMMY);
    let timeline = play_at(&made_at(&[], DUMMY, aim), DUMMY);
    assert!(timeline.hits.is_empty());
    let swing = shapes(&timeline, SWING);
    let touches = swing.iter().filter(|(_, s)| s.active);
    assert!(touches.clone().any(|(_, s)| aabb_meets(s, timeline.dummy)));
    // Centrifugal Force's landed hook likewise.
    let spun = play(&[("centrifugal_force", 1)]);
    let landed = shapes(&spun, SWING).into_iter().filter(|(_, s)| s.active);
    assert!(landed.clone().any(|(_, s)| aabb_meets(s, spun.dummy)));
}

#[test]
fn a_faster_half_speed_hook_takes_unblessed_paths_leap_away_from_the_dummy_a_known_gap() {
    // With Unblessed Path the half-speed hook comes down 41 moves out and the player leaps on to
    // it: The Huntsman's faster hook lands farther, so the closing circles miss the dummy once more
    // at r2 and twice from r3 (320 px), where the landing's chain misses it too unless Introduce
    // Fear widens hookRange. The engine's pair rows keep 6 storm hits and the chain.
    let storm = |h: u32| [("the_huntsman", h), ("unblessed_path", 1), ("hookstorm", 1)];
    let share = 1.3;
    for (h, hits, storms) in [(0, 3., 6.), (1, 3., 6.), (2, 3., 5.), (5, 2., 4.)] {
        let sim = expected(&storm(h));
        assert!(near(sim, hits + storms * share), "r{h}: sim {sim}");
        assert!(near(engine(&storm(h)), 3. + 6. * share), "r{h}");
    }
    let [hunt, path, hook] = storm(5);
    let fear = [("introduce_fear", 5), hunt, path, hook];
    assert!(near(expected(&fear), 3. + 4. * share));
}

#[test]
fn the_preview_replays_one_cast() {
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:hookstorm"), 1)]);
    assert_eq!(
        uses(SKILL, &Mods::of(SKILL, &ranks)).expect("uses").len(),
        1
    );
}
