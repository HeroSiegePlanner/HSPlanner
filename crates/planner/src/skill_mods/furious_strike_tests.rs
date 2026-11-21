use super::parity::{CLASS, SKILL, STEADY, top, with_cast};
use super::{CINDER, Cast, FLAME, FLY, Rolls, UNSEEN, cap, cast, stacks};
use crate::skill_effects::Dice;
use crate::skill_mods::pyro::sure;
use crate::skill_mods::{Mods, melee, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const STRIKE: &str = "Projectile_Player_obj";
const SLASH: &str = "Visual_Effect_obj";
/// The in-zone dummy's distance from the player.
const DUMMY: f32 = 64.;
/// Share of the aimed distance a cinder covers: 31 moves at distance / 33.735 a frame.
const LANDS: f32 = 31. / 33.735;

fn mods(ranks: &[(&str, u32)]) -> Mods {
    parity::mods(SKILL, ranks)
}

/// `mods` for an attack whose hit is 20 % elemental and 60 % weapon bonus in the rest.
fn split(mods: Mods) -> Mods {
    Mods {
        elemental: 0.2,
        weapon_bonus: 0.6,
        ..mods
    }
}

/// The `n`-th cast with `mods`, Blade Uppercut's roll coming up `lucky`.
fn spawns(mods: &Mods, n: u64, lucky: bool) -> Vec<Spawn> {
    with_cast(mods, n, |spawns, tree| {
        let rolls = Rolls {
            uppercut: if lucky { 1. } else { 0. },
            ..Rolls::rolled(tree, &mut Dice::of_cast(n))
        };
        cast(spawns, tree, &rolls)
    })
}

/// A full-stacked cast whose swing makes a cinder for each of `spots`, as many as there are.
fn landing(mods: &Mods, spots: &[[u32; 2]]) -> Timeline {
    with_cast(mods, STEADY, |spawns, tree| {
        let rolls = Rolls {
            uppercut: 0.,
            spots: Vec::new(),
        };
        let cast = Cast::new(tree, [DUMMY, 0.], &rolls);
        let strike = Spawn {
            procs: spots.iter().map(|&spot| sure(cast.cinder(spot))).collect(),
            ..cast.strike()
        };
        play(&[spawns[0].clone(), strike])
    })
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

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// Degrees of `pos` seen from `from`, counter-clockwise with y down.
fn bearing(from: [f32; 2], pos: [f32; 2]) -> f32 {
    (from[1] - pos[1]).atan2(pos[0] - from[0]).to_degrees()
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

/// Spots 8 px and 30° apart over every irandom(64) and irandom(360) a cinder can roll.
fn every_spot() -> Vec<[u32; 2]> {
    let far = (0..=64).step_by(8);
    far.flat_map(|far| (0..360).step_by(30).map(move |turn| [far, turn]))
        .collect()
}

#[test]
fn the_base_attack_is_the_slash_and_one_swing_hit() {
    let cast = spawns(&Mods::default(), 0, false);
    let objects: Vec<&str> = cast.iter().map(|s| s.object.as_str()).collect();
    assert_eq!(objects, [SLASH, STRIKE]);
    let timeline = play(&cast);
    // The swing hits a frame into its life.
    assert_eq!(timeline.hits, [2]);
    assert_eq!(shares(&timeline), [1.]);
    assert_eq!(uses(SKILL, &Mods::default()).expect("uses").len(), 20);
}

#[test]
fn the_swing_is_the_shared_melee_strike_from_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL)
        .expect("furious strike")
        .spawn[1];
    let strike = melee::strike(1.);
    assert_eq!(data.object, strike.object);
    assert_eq!(
        (data.frame, data.active_from, data.life, data.scale),
        (strike.frame, strike.active_from, strike.life, strike.scale)
    );
}

#[test]
fn furious_reach_widens_only_the_swing_fifteen_hundredths_a_rank() {
    let cast = spawns(&mods(&[("furious_reach", 3)]), 0, false);
    assert_eq!(cast[1].scale, Some([1.45, 1.45]));
    assert_eq!(cast[0].scale, None);
    assert_eq!(play(&cast).hits, [2]);
}

#[test]
fn the_rabies_stacks_pile_up_one_a_cast_to_the_cap() {
    let base = mods(&[]);
    let piled: Vec<u32> = (0..6)
        .map(|n| with_cast(&base, n, |_, tree| stacks(tree)))
        .collect();
    assert_eq!(piled, [1, 2, 3, 3, 3, 3]);
    // Serious Fever and Sick to the Core add 2 + rank each to [1026].
    let both = mods(&[("serious_fever", 3), ("sick_to_the_core", 1)]);
    assert_eq!(with_cast(&both, STEADY, |_, tree| cap(tree)), 3 + 5 + 3);
    let fever = ("serious_fever", top("serious_fever"));
    let sick = ("sick_to_the_core", top("sick_to_the_core"));
    let most = mods(&[fever, sick]);
    assert_eq!(with_cast(&most, STEADY, |_, tree| stacks(tree)), 19);
}

#[test]
fn flames_of_fury_sends_a_cinder_per_stack_from_the_enemy() {
    let flames = mods(&[("flames_of_fury", 1)]);
    for (n, count) in [(0, 1), (1, 2), (5, 3)] {
        let cast = spawns(&flames, n, false);
        let procs = &cast[1].procs;
        assert_eq!(procs.len(), count, "cast {n}");
        assert!(procs.iter().all(|proc| {
            proc.spawn.object == CINDER && proc.spawn.at_enemy && proc.chance == 1.
        }));
    }
    assert!(spawns(&mods(&[]), STEADY, false)[1].procs.is_empty());
}

#[test]
fn a_cinder_lands_short_of_its_aim_and_leaves_its_flame_there() {
    // irandom(64) + 48 px along irandom(360): the nearest spot at 0° and the farthest at 180°.
    let timeline = landing(&mods(&[("flames_of_fury", 1)]), &[[0, 0], [64, 180]]);
    let born = births(&timeline, FLAME);
    assert_eq!(born.len(), 2);
    // The swing hits at frame 2; each cinder lands in its 34th Step, its flame shown a frame on.
    let frames: Vec<usize> = born.iter().map(|(frame, _)| *frame).collect();
    assert_eq!(frames, [37, 37]);
    let at = |turn: f32| {
        let off = |s: &Shape| (bearing([DUMMY, 0.], s.pos) - turn + 540.).rem_euclid(360.) - 180.;
        let flame = born.iter().find(|(_, s)| off(s).abs() < 0.5);
        flame.map(|(_, s)| distance([DUMMY, 0.], s.pos))
    };
    let (nearest, farthest) = (at(0.).expect("0°"), at(180.).expect("180°"));
    assert!((nearest - 48. * LANDS).abs() < 0.01, "{nearest}");
    assert!((farthest - 112. * LANDS).abs() < 0.01, "{farthest}");
    // It arcs from 15.75 px up, drawn in the air on the way.
    let flying = shapes(&timeline, CINDER).into_iter();
    let highest = flying.map(|(_, s)| s.height).fold(0., f32::max);
    assert!(highest > 40., "{highest}");
}

#[test]
fn a_flame_grows_to_its_cap_burns_two_seconds_then_fades() {
    let timeline = landing(&mods(&[("flames_of_fury", 1)]), &[[32, 90]]);
    let flame = shapes(&timeline, FLAME);
    let scale_at = |age: u32| {
        let shape = flame.iter().find(|(_, s)| s.age == age);
        shape.map(|(_, s)| s.scale[0])
    };
    assert!(near(scale_at(1).expect("shown"), 0.125));
    assert!(near(scale_at(11).expect("grown"), 0.85));
    // destroyTimer 2 s, then Alarm_10's fade takes 20 frames.
    let last = flame.iter().map(|(_, s)| s.age).max();
    assert_eq!(last, Some(142));
}

#[test]
fn the_flames_never_reach_the_dummy_without_a_size_bonus() {
    let spots = every_spot();
    let timeline = landing(&mods(&[("flames_of_fury", 1)]), &spots);
    assert_eq!(births(&timeline, FLAME).len(), spots.len());
    assert_eq!(timeline.hits, [2]);
}

#[test]
fn a_size_bonus_past_half_lets_the_nearest_flames_tick_on_the_dummy_a_known_gap() {
    // The flame's mask reaches 23 px from its origin; landing 44.1 px out at the nearest, it
    // touches the dummy's 12 px only once maxScale passes about 1.4. Assumed: the flame takes
    // the size bonus (projEffect 1086) through the cinder's InheritModifiers; the engine counts
    // no flame hits at any size (0.42 ticks a cinder at +100 %).
    let flames = mods(&[("flames_of_fury", 1)]);
    let near_spots: Vec<[u32; 2]> = (0..360).step_by(15).map(|turn| [0, turn]).collect();
    let small = Mods {
        size_bonus: 0.5,
        ..flames.clone()
    };
    assert_eq!(landing(&small, &near_spots).hits, [2]);
    let big = Mods {
        size_bonus: 0.7,
        ..flames
    };
    let ticks = landing(&big, &near_spots).hits.len() - 1;
    assert!(ticks > 0, "{ticks}");
}

#[test]
fn spread_the_words_lucky_hit_sends_five_flies_round_the_player_out_of_reach() {
    let cast = spawns(&mods(&[("spread_the_word", 5)]), 0, false);
    let swarm = cast[1]
        .procs
        .iter()
        .find(|proc| proc.spawn.object == UNSEEN);
    let swarm = swarm.expect("the flies");
    assert!(near(swarm.chance, 0.2));
    // A fly runs Orbit_Parent_obj's Step_0, whose wrap sets the flag after event_inherited.
    let late = |fly: &Spawn| fly.orbit.is_some_and(|o| o.wraps && o.late);
    assert!(swarm.spawn.on_end.iter().all(late));
    let lucky = parity::rolled(&cast[1], 1.);
    let timeline = play(&[cast[0].clone(), lucky]);
    assert_eq!(births(&timeline, FLY).len(), 5);
    // On their circle from their second Step: 32 px out, 72° apart, 5° a frame on.
    let placed: Vec<&Shape> = (shapes(&timeline, FLY).into_iter())
        .filter(|(_, s)| s.age == 3)
        .map(|(_, s)| s)
        .collect();
    assert!(placed.iter().all(|s| near(distance([0., 0.], s.pos), 32.)));
    let mut turns: Vec<f32> = placed.iter().map(|s| bearing([0., 0.], s.pos)).collect();
    turns.sort_by(f32::total_cmp);
    let apart: Vec<f32> = turns.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(apart.iter().all(|a| near(*a, 72.)), "{turns:?}");
    assert_eq!(timeline.hits, [2]);
    let lived = shapes(&timeline, FLY).iter().map(|(_, s)| s.age).max();
    assert_eq!(lived, Some(181));
}

#[test]
fn blade_uppercuts_lucky_cast_grows_only_the_weapon_bonus() {
    let uppercut = split(mods(&[("blade_uppercut", 5)]));
    // 1 + (1 - 0.2) × 0.6 × 250 % / (1 + 0): the weapon part's bonus with half the pool again.
    let lucky = play(&spawns(&uppercut, 0, true));
    assert!(near(shares(&lucky)[0], 2.2), "{:?}", shares(&lucky));
    assert_eq!(shares(&play(&spawns(&uppercut, 0, false))), [1.]);
    // Strike of Hate's 62.5 % in the pool waters the roll down.
    let both = split(mods(&[("blade_uppercut", 5), ("strike_of_hate", 5)]));
    let watered = shares(&play(&spawns(&both, 0, true)))[0];
    assert!(near(watered, 1. + 0.8 * 0.6 * 2.5 / 1.625), "{watered}");
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&spawns(&split(mods(&[])), STEADY, true));
    for node in [
        "wide_spread_epidemic",
        "down_with_sickness",
        "strike_of_hate",
        "fueled_anger",
        "mediocre_unit",
        "stay_still",
        "consumed_by_hatred",
        "the_absolute_unit",
    ] {
        let cast = spawns(&split(mods(&[(node, 5)])), STEADY, true);
        let timeline = play(&cast);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
        assert!(cast[1].procs.is_empty(), "{node}");
    }
    let owned = parity::owned(CLASS, SKILL);
    assert_eq!(owned, ["consumed_by_hatred", "flames_of_fury"]);
}
