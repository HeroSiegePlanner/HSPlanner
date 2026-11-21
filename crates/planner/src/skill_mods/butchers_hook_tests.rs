use super::parity::{CLASS, DUMMY, NEAR, SKILL, cursor_aim, made_at, mods, play_at, with_mods};
use super::{CASTS, HOOK, aimed, cast, slam_age, widening};
use crate::skill_effects::{Dice, Orbit};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Mods, Tree, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const MASTER: &str = "master_of_meat_hooks";
const HELL: &str = "welcome_to_hell";
const CONCUSSIVE: &str = "concussive_blow";
const DISCHARGE: &str = "hook_discharge";

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// GameMaker's point_direction from the player to `to`.
fn bearing(to: [f32; 2]) -> f32 {
    (-to[1]).atan2(to[0]).to_degrees()
}

/// The hooks drawn in `frame`.
fn drawn(timeline: &Timeline, frame: usize) -> Vec<&Shape> {
    let shapes = timeline.frames.get(frame).map_or(&[][..], Vec::as_slice);
    shapes.iter().filter(|s| s.object.name == HOOK).collect()
}

/// A cast with `ranks` aimed along +x, played on the dummy at 160 px.
fn play(ranks: &[(&str, u32)]) -> Timeline {
    play_at(&made_at(ranks, 0.), DUMMY)
}

fn orbit(spawn: &Spawn) -> Orbit {
    spawn.orbit.expect("an orbit")
}

#[test]
fn the_base_hook_circles_out_from_below_the_player_and_hits_the_dummy_once_a_turn() {
    let cast = made_at(&[], 0.);
    assert_eq!(cast.len(), 1);
    assert_eq!(cast[0].object, HOOK);
    let circle = orbit(&cast[0]);
    assert!(near(circle.at, -90.) && near(circle.speed, 7.) && circle.from == 2);
    let timeline = play(&[]);
    // Its circle passes +x 105 px out at its 64th Step, and 86 px out on its way back in.
    assert_eq!(timeline.hits, [64, 115]);
    assert_eq!(shares(&timeline), [1., 1.]);
}

#[test]
fn a_circling_hook_forgets_whom_it_hit_after_each_turn_a_check_late() {
    let circle = orbit(&made_at(&[], 0.)[0]);
    assert!(circle.clears && circle.late && !circle.wraps);
    // 360 degrees of its own turn at 7 a Step: forgotten at its 53rd and 105th Steps, read at the
    // next checks; the pass after the second clear hits again.
    let timeline = play(&[]);
    assert!(timeline.hits[0] < 106 && timeline.hits[1] > 106);
}

#[test]
fn a_clear_as_its_angle_passes_360_would_hit_twice_on_one_pass() {
    // Its angle passes 360 degrees just as it crosses the dummy's side: forgotten mid-pass.
    let wrapped: Vec<Spawn> = made_at(&[], 0.)
        .into_iter()
        .map(|spawn| {
            let circle = Orbit {
                clears: false,
                wraps: true,
                ..orbit(&spawn)
            };
            Spawn {
                orbit: Some(circle),
                ..spawn
            }
        })
        .collect();
    assert_eq!(play_at(&wrapped, DUMMY).hits, [64, 67, 118]);
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("butcher's hook")
        .spawn;
    let made = &made_at(&[], 0.)[0];
    let (theirs, ours) = (orbit(&data[0]), orbit(made));
    assert_eq!((&data[0].object, data[0].life), (&made.object, made.life));
    assert!(near(theirs.radius, ours.radius) && near(theirs.spread, ours.spread));
    assert!(near(
        theirs.widest.expect("widest"),
        ours.widest.expect("widest")
    ));
    assert!(near(theirs.at, ours.at) && near(theirs.speed, ours.speed));
    let narrow = |o: Orbit| o.narrow.map(|n| (n.from, n.step));
    assert_eq!(narrow(theirs), narrow(ours));
    assert_eq!(theirs.from, ours.from);
    assert_eq!((theirs.clears, theirs.late), (ours.clears, ours.late));
}

#[test]
fn the_hook_widens_its_circle_1_65_px_a_step_for_its_lifetime_then_narrows_8_px_a_step() {
    let timeline = play(&[]);
    let at = |frame: usize| drawn(&timeline, frame)[0].pos;
    // Its check at age a sees the Step before: 1 + 1.65 (a - 1) px out, 7 (a - 1) degrees on.
    assert!(near(distance(at(2), [0.; 2]), 2.65));
    assert!(near(bearing(at(2)), -83.));
    assert!(near(distance(at(65), [0.; 2]), 106.6));
    // 1.75 s: 105 Steps wider, to 174.25 px, then 8 px a Step narrower.
    assert_eq!(widening(105.), 105);
    assert!(near(distance(at(106), [0.; 2]), 174.25));
    assert!(near(distance(at(107), [0.; 2]), 166.25));
    // At 14.25 px it ends, its last check in the Step that destroys it.
    assert!(near(distance(at(126), [0.; 2]), 14.25));
    assert_eq!(timeline.frames.len(), 127);
}

#[test]
fn its_mask_stays_unturned_while_its_sprite_turns_with_its_circle() {
    let timeline = play(&[]);
    let shapes = timeline.frames.iter().flatten();
    assert!(shapes.clone().all(|s| s.angle == 0.));
    let layers = crate::skill_sprites::layers(SKILL, HOOK).expect("hook layers");
    let hook = layers
        .iter()
        .filter(|l| l.sprite == "Butcher_Meat_Hook_spr");
    assert!(hook.clone().count() == 2 && hook.clone().all(|l| l.radial && !l.turns));
    // The chain is drawn from the player to it, 144 px of length a scale step.
    assert!(layers.iter().any(|l| l.tether == Some(144.)));
}

#[test]
fn backed_by_rage_turns_it_faster_and_the_lifetime_nodes_widen_it_longer() {
    let rage = made_at(&[("backed_by_rage", 5)], 0.);
    assert!(near(orbit(&rage[0]).speed, 10.5));
    // 1.75 s x (1 + 75 % + 45 %): 231 Steps wider, then 46 narrower.
    let longer = made_at(&[("everlasting_anger", 5), ("critical_velocity", 3)], 0.);
    assert!(near(
        orbit(&longer[0]).widest.expect("widest"),
        1. + 1.65 * 231.
    ));
    assert_eq!(longer[0].life, Some(231 + 46 + 2));
    assert_eq!(widening(120.75), 121);
    // Faster or longer, it passes the dummy more times, once each.
    assert_eq!(play(&[("backed_by_rage", 8)]).hits, [35, 65, 94, 121]);
    assert_eq!(play(&[("everlasting_anger", 8)]).hits, [64, 116, 269]);
}

#[test]
fn neither_critical_velocitys_speed_nor_the_builds_skill_duration_reach_the_hook() {
    // Alarm_1 L0xe-L0xf: criticalVelocityAmount = deltaSpeed (still 0) x criticalVelocity.
    let velocity = made_at(&[("critical_velocity", 3)], 0.);
    assert!(near(orbit(&velocity[0]).speed, 7.));
    // Player_Damage_Parent_obj Alarm_11 stretches destroyTimer, never the hook's lifetime.
    let stretched = Mods {
        duration_pct: 50.,
        ..mods(&[])
    };
    let made = with_mods(&stretched, |tree| cast(tree, &mut Odds));
    assert_eq!(made[0].life, made_at(&[], 0.)[0].life);
}

#[test]
fn carcass_carrier_grows_the_hook_until_its_box_reaches_the_dummy_from_the_player() {
    let grown = made_at(&[("carcass_carrier", 2)], 0.);
    assert_eq!(grown[0].scale, Some([1.3; 2]));
    // 115 x 1.3 = 150 px right of the player: the dummy's edge at 148 px, on the first check,
    // then once on each pass.
    assert_eq!(play(&[("carcass_carrier", 2)]).hits, [2, 63, 115]);
    let sized = Mods {
        size_bonus: 0.25,
        ..mods(&[])
    };
    let made = with_mods(&sized, |tree| cast(tree, &mut Odds));
    assert_eq!(made[0].scale, Some([1.25; 2]));
}

#[test]
fn hook_discharge_adds_a_hook_from_behind_the_player_on_a_lucky_cast() {
    // At its odds: the lucky layout's two hooks at 15 % and the plain one's at 85 %.
    let cast = made_at(&[(DISCHARGE, 5)], 0.);
    let starts: Vec<f32> = cast.iter().map(|s| orbit(s).at).collect();
    assert_eq!(starts, [-90., -180., -90.]);
    let timeline = play_at(&cast, DUMMY);
    assert_eq!(timeline.hits, [23, 64, 64, 77, 115, 115]);
    assert_eq!(shares(&timeline), [0.15, 0.15, 0.85, 0.15, 0.15, 0.85]);
    // Rolled, some of the preview's casts throw two hooks and the rest one.
    let mods = mods(&[(DISCHARGE, 8)]);
    let counts: Vec<usize> = (0..CASTS)
        .map(|n| {
            let tree = Tree {
                nodes: parity::nodes(CLASS, SKILL),
                mods: &mods,
                cast: n,
            };
            cast_with(&tree, n).len()
        })
        .collect();
    assert!(counts.contains(&1) && counts.contains(&2), "{counts:?}");
}

fn cast_with(tree: &Tree, n: u64) -> Vec<Spawn> {
    cast(tree, &mut Dice::of_cast(n))
}

#[test]
fn master_of_meat_hooks_throws_smaller_hooks_spread_evenly_from_the_aim() {
    let cast = made_at(&[(MASTER, 3)], 0.);
    let starts: Vec<f32> = cast.iter().map(|s| orbit(s).at).collect();
    assert_eq!(starts, [0., 90., 180., 270.]);
    assert!(cast.iter().all(|s| s.scale == Some([0.4; 2])));
    // A 0.4 box reaches the dummy only with its circle 102 px out on +x: most pass it once.
    let hits: Vec<usize> = (1..=6).map(|r| play(&[(MASTER, r)]).hits.len()).collect();
    assert_eq!(hits, [2, 3, 4, 6, 6, 7]);
    assert_eq!(play(&[(MASTER, 6)]).hits.last(), Some(&111));
}

#[test]
fn hook_discharges_hook_joins_master_of_meat_hooks_spread() {
    let cast = made_at(&[(MASTER, 2), (DISCHARGE, 5)], 0.);
    let lucky: Vec<f32> = cast.iter().take(4).map(|s| orbit(s).at).collect();
    assert_eq!(lucky, [0., 90., 180., 270.]);
    let plain: Vec<f32> = cast.iter().skip(4).map(|s| orbit(s).at).collect();
    assert_eq!(plain, [0., 120., 240.]);
    let weighted = parity::weighted(&play_at(&cast, DUMMY));
    assert!(near(weighted, 0.85 * 3. + 0.15 * 4.), "{weighted}");
}

#[test]
fn welcome_to_hell_throws_one_hook_out_along_the_aim_and_back() {
    let timeline = play(&[(HELL, 1)]);
    let x = |frame: usize| drawn(&timeline, frame)[0].pos[0];
    // deltaSpeed 9 from its second Step, out until returningTimer 0.365 s runs out at its 22nd.
    assert!(near(x(2), 0.) && near(x(3), 9.) && near(x(23), 189.));
    // Then 13 px a Step home, gone in the Step that finds it within 48 px.
    assert!(near(x(24), 176.) && near(x(34), 46.));
    assert_eq!(timeline.frames.len(), 35);
    assert_eq!(timeline.hits, [6]);
    // Its mask turns with the aim (Alarm_1 L0x15).
    let turned = with_mods(&mods(&[(HELL, 1)]), |tree| aimed(tree, 30., &mut Odds));
    let shape = &play_at(&turned, DUMMY).frames[10][0];
    assert!(near(shape.angle, 30.));
}

#[test]
fn welcome_to_hell_keeps_one_hook_whatever_adds_hooks() {
    let cast = made_at(&[(HELL, 1), (MASTER, 3), (DISCHARGE, 5)], 0.);
    assert_eq!(cast.len(), 1);
    // Master of Meat Hooks' 0.4 still applies (L0x2e5 comes before L0x2e9).
    assert_eq!(cast[0].scale, Some([0.4; 2]));
    assert_eq!(play_at(&cast, DUMMY).hits.len(), 1);
}

#[test]
fn concussive_blow_stops_the_circling_after_540_degrees_and_flies_the_hook_on() {
    assert_eq!(slam_age(7., 127), Some(78));
    assert_eq!(slam_age(10.5, 127), Some(52));
    let timeline = play(&[(CONCUSSIVE, 1)]);
    // Its last placement, 128 px out at 89 degrees; then down the way it was made, -90.
    let last = drawn(&timeline, 78)[0].pos;
    assert!(near(distance(last, [0.; 2]), 128.05));
    let flown = drawn(&timeline, 79)[0].pos;
    assert!(near(flown[0], last[0]) && flown[1] > last[1] + 31.);
    // It hit the dummy on its first pass; the second pass never comes.
    assert_eq!(timeline.hits, [64]);
    assert_eq!(timeline.frames.len(), 78 + 1 + 32);
}

#[test]
fn concussive_blow_leaves_master_of_meat_hooks_few_hits_but_the_aims_hook_flies_through() {
    let timeline = play(&[(CONCUSSIVE, 1), (MASTER, 2)]);
    // Of 3 hooks only the third's circle passes +x far enough within 540 degrees; the first
    // flies back along the aim from the far side and crosses the dummy.
    assert_eq!(timeline.hits, [69, 86]);
    let flying = drawn(&timeline, 86)
        .into_iter()
        .find(|s| s.pos[1].abs() < 3.)
        .expect("the aim's hook");
    assert!(flying.pos[0] > 100.);
    let hits: Vec<usize> = (1..=6)
        .map(|r| play(&[(CONCUSSIVE, 1), (MASTER, r)]).hits.len())
        .collect();
    assert_eq!(hits, [2, 2, 3, 3, 3, 3]);
}

#[test]
fn at_64_px_every_hooks_box_reaches_the_dummy_from_the_player() {
    let hits = |ranks: &[(&str, u32)]| play_at(&made_at(ranks, 0.), NEAR).hits.len();
    assert_eq!(play_at(&made_at(&[], 0.), NEAR).hits, [2, 64, 115]);
    assert_eq!(hits(&[(MASTER, 3)]), 7);
    assert_eq!(hits(&[(MASTER, 3), (CONCUSSIVE, 1)]), 6);
    assert_eq!(hits(&[(HELL, 1)]), 1);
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
    let r = crate::skill_sim::DUMMY_RADIUS;
    (-r..=r).any(|j| {
        (-r..=r).any(|i| {
            let x = dummy[0] + i as f32 - shape.pos[0];
            let y = dummy[1] + j as f32 - shape.pos[1];
            i * i + j * j <= r * r && (left..right).contains(&x) && (top..bottom).contains(&y)
        })
    })
}

#[test]
fn the_cursor_aim_keeps_the_circling_hooks_on_the_dummy() {
    // The game aims at the cursor 30 px above the dummy: 10.6 degrees up at 160 px. The circling
    // hooks' boxes stay unturned, whatever the aim.
    let aim = cursor_aim(DUMMY);
    let hits = |ranks: &[(&str, u32)]| play_at(&made_at(ranks, aim), DUMMY).hits.len();
    assert_eq!(hits(&[]), 2);
    assert_eq!(hits(&[(MASTER, 3)]), 5);
}

#[test]
fn welcome_to_hell_at_the_cursor_aim_misses_with_its_turned_box_a_known_gap() {
    // Its line passes 29 px above the dummy's centre: the box turned 10.6 degrees reaches 15 px
    // below it, short of the 12 px disk. GameMaker tests the axis-aligned box round the turned
    // one (sepMasks 0), which lands the hit; the engine's count follows the +x aim (1 hit).
    let made = made_at(&[(HELL, 1)], cursor_aim(DUMMY));
    let timeline = play_at(&made, DUMMY);
    assert!(timeline.hits.is_empty());
    let shapes = timeline.frames.iter().flatten().filter(|s| s.active);
    let first = shapes.clone().position(|s| aabb_meets(s, timeline.dummy));
    assert!(first.is_some());
}

#[test]
fn every_hit_deals_only_the_physical_part() {
    for ranks in [
        &[][..],
        &[(MASTER, 2)],
        &[(HELL, 1)],
        &[(CONCUSSIVE, 1), (MASTER, 2)],
    ] {
        let split = Mods {
            elemental: 0.2,
            ..mods(ranks)
        };
        let made = with_mods(&split, |tree| cast(tree, &mut Odds));
        let all = shares(&play_at(&made, DUMMY));
        assert!(
            !all.is_empty() && all.iter().all(|s| near(*s, 0.8)),
            "{ranks:?}: {all:?}"
        );
    }
}

#[test]
fn the_preview_replays_eight_casts() {
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:{DISCHARGE}"), 1)]);
    let mods = Mods::of(SKILL, &ranks);
    assert_eq!(uses(SKILL, &mods).expect("uses").len() as u64, CASTS);
    assert_eq!(
        uses(SKILL, &Mods::default()).expect("uses").len() as u64,
        CASTS
    );
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&[]);
    for node in [
        "fresh_meat",
        "pierce_the_torso",
        "spin_of_death",
        "hellsent",
        "immaculate_butcher",
        "bring_the_carnage",
    ] {
        let timeline = play(&[(node, 3)]);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
    }
    assert!(parity::owned(CLASS, SKILL).is_empty());
}
