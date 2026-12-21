use super::parity::{SKILL, bare, chained, expected, pinnacle_hits, winter_hits, with_mods};
use super::{
    ALL, CONTROLLER, Carries, FLAKE, FLAKE_RADIUS, GROUND, ORB, PINNACLE, PLAYER, SHARD, SPIKE,
    TELEPORT, cast,
};
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::{Mods, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const NOVA: &str = "Jotunn_Ice_Nova_obj";
const SPIKY: &str = "spiky_approach";
const ENGULFING: &str = "engulfing_nova";
const HAILSTORM: &str = "hailstorm_orb";
const WINTER: &str = "winter_aparition";
const VOIDPULL: &str = "permafrost_voidpull";
const PINNACLES: &str = "crystallized_pinnacles";
const SHREDDING: &str = "shredding_chillstep";
/// The cursor: the dummy's x, 30 px above it.
const CURSOR: [f32; 2] = [160., -30.];

/// Spiky Approach's roll comes up as `.0` says.
struct Rolled(bool);

impl Fate for Rolled {
    fn split(&mut self, _: f32) -> [f32; 2] {
        if self.0 { [1., 0.] } else { [0., 1.] }
    }
}

/// The cast with `ranks` whose roll comes up `lucky`.
fn spawns(ranks: &[(&str, u32)], lucky: bool) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| cast(tree, &mut Rolled(lucky)))
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

/// The cast's own hits, nothing they roll.
fn play_bare(spawns: &[Spawn]) -> Timeline {
    play(&spawns.iter().map(bare).collect::<Vec<_>>())
}

fn shares(timeline: &Timeline) -> Vec<f32> {
    timeline.effects.damage.iter().map(|d| d.share).collect()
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

fn of<'a>(made: &'a [Spawn], object: &str) -> Vec<&'a Spawn> {
    made.iter().filter(|s| s.object == object).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// What the rolls of `spawn` make, by object.
fn rolled(spawn: &Spawn) -> Vec<&str> {
    spawn
        .procs
        .iter()
        .map(|p| p.spawn.object.as_str())
        .collect()
}

#[test]
fn the_base_blink_lands_on_the_cursor_and_its_nova_hits_the_dummy_once() {
    let timeline = play(&spawns(&[], false));
    let novas = shapes(&timeline, NOVA);
    let (frame, nova) = novas[0];
    // skillsBlink runs the frame after the cast: the nova 6 px under the player.
    assert_eq!(frame, 1);
    assert!(near(nova.pos[0], 160.) && near(nova.pos[1], -24.));
    assert_eq!(timeline.hits, [3]);
    assert!(near(expected(&[]), 1.));
}

#[test]
fn the_player_vanishes_in_a_teleport_effect_and_stands_at_the_cursor_until_the_nova_is_gone() {
    let timeline = play(&spawns(&[], false));
    let teleport = shapes(&timeline, TELEPORT);
    let (first, last) = (teleport[0].0, teleport[teleport.len() - 1].0);
    // Teleport_In_spr's 7 frames at 15 fps where the player stood.
    assert_eq!((first, last), (1, 28));
    assert!(teleport.iter().all(|(_, s)| s.pos == [0., 0.] && !s.active));
    let player = shapes(&timeline, PLAYER);
    assert!(player.iter().all(|(_, s)| s.pos == CURSOR && !s.active));
    let nova = shapes(&timeline, NOVA);
    assert_eq!(player[0].0, 1);
    assert_eq!(player[player.len() - 1].0, nova[nova.len() - 1].0);
    let ground = shapes(&timeline, GROUND);
    assert!(
        ground
            .iter()
            .all(|(_, s)| near(s.scale[0], 0.5) && s.pos == [160., -24.])
    );
    assert_eq!(ground.len(), 30);
}

#[test]
fn the_nova_grows_toward_71_which_engulfing_nova_and_permafrost_voidpull_raise() {
    let max = |ranks: &[(&str, u32)], bonus: f32| {
        let mods = Mods {
            size_bonus: bonus,
            ..parity::mods(SKILL, ranks)
        };
        let made = with_mods(&mods, |tree| cast(tree, &mut Rolled(false)));
        let nova = made.iter().find(|s| s.object == NOVA).expect("the nova");
        nova.grow.and_then(|g| g.max).expect("a max scale")
    };
    assert!(near(max(&[], 0.), 1.));
    // [71] = 1 + 15r% + 25r%, the build's size bonus on top.
    assert!(near(max(&[(ENGULFING, 2), (VOIDPULL, 3)], 0.), 2.05));
    assert!(near(max(&[(ENGULFING, 1)], 0.3), 1.45));
    // At any size the nova 24 px from the dummy hits it once.
    let timeline = play(&spawns(&[(ENGULFING, 8), (VOIDPULL, 6)], false));
    assert_eq!(timeline.hits, [3]);
}

#[test]
fn spiky_approach_rings_the_cursor_with_five_icicles_on_a_lucky_cast_and_all_five_hit() {
    let lucky = spawns(&[(SPIKY, 2)], true);
    let icicles = of(&lucky, SPIKE);
    assert_eq!(icicles.len(), 5);
    assert!(icicles.iter().all(|s| s.share == Some(0.5)));
    let timeline = play_bare(&lucky);
    // 72 deg apart from 24 px, 1 px wider and 5 deg on a frame: every one crosses the dummy.
    assert_eq!(timeline.hits, [3, 3, 4, 7, 21, 36]);
    assert_eq!(shares(&timeline), [1., 0.5, 0.5, 0.5, 0.5, 0.5]);
    assert!(of(&spawns(&[(SPIKY, 2)], false), SPIKE).is_empty());
    // irandom(99) < 4r once a cast: 8% of casts at r2.
    assert!(near(expected(&[(SPIKY, 2)]), 1. + 0.08 * 2.5));
}

#[test]
fn a_spiky_icicle_sits_on_the_player_until_its_first_step_then_circles_from_25_px() {
    let timeline = play_bare(&spawns(&[(SPIKY, 1)], true));
    let icicles = shapes(&timeline, SPIKE);
    // A shape's age counts the step that drew it: the hit check at age a draws at a + 1.
    let at = |age: u32| {
        let all = icicles.iter().filter(move |(_, s)| s.age == age + 1);
        all.map(|(_, s)| distance(CURSOR, s.pos))
            .collect::<Vec<f32>>()
    };
    assert!(at(1).iter().all(|d| near(*d, 0.)));
    assert!(at(2).iter().all(|d| near(*d, 25.)));
    assert!(at(3).iter().all(|d| near(*d, 26.)));
}

#[test]
fn a_spiky_icicle_whose_centre_meets_the_dummy_vanishes_and_ends_three_frames_later() {
    let timeline = play_bare(&spawns(&[(SPIKY, 1)], true));
    let icicles = shapes(&timeline, SPIKE);
    let gone: Vec<&(usize, &Shape)> = icicles.iter().filter(|(_, s)| s.scale[0] == 0.).collect();
    // The icicle 216 deg round passes over the dummy's centre 11 frames in, after its hit.
    assert!(!gone.is_empty());
    let last_seen = gone
        .iter()
        .map(|(f, _)| *f)
        .max()
        .expect("a stopped icicle");
    let first_gone = gone
        .iter()
        .map(|(f, _)| *f)
        .min()
        .expect("a stopped icicle");
    assert!(last_seen - first_gone < 3, "{first_gone}..{last_seen}");
    assert_eq!(births(&timeline, SPIKE).len(), 5);
}

#[test]
fn hailstorm_orb_sets_a_still_half_size_orb_at_the_cursor_for_2_s_and_15r_percent_more() {
    let made = spawns(&[(HAILSTORM, 2)], false);
    let orb = of(&made, ORB)[0];
    assert_eq!(orb.layout[0].offset, CURSOR);
    assert!(orb.grow.is_some_and(|g| g.max == Some(0.5) && g.per_max));
    // destroyTimer 120 x 1.3 = 156 frames, Alarm_10 a frame after it runs out.
    assert_eq!(orb.life, Some(157 - 2));
    let timeline = play_bare(&made);
    let drawn = shapes(&timeline, ORB);
    assert!(drawn.iter().all(|(_, s)| s.pos == CURSOR));
}

#[test]
fn the_orb_lets_a_salvo_of_five_out_every_19_frames_until_it_fades() {
    let made = spawns(&[(HAILSTORM, 1)], false);
    let shards = of(&made, SHARD);
    let salvos: Vec<u32> = shards
        .iter()
        .filter(|s| s.scale == Some([0.5; 2]))
        .map(|s| s.layout[0].frame)
        .collect();
    let mut frames = salvos.clone();
    frames.dedup();
    assert_eq!(frames, [2, 21, 40, 59, 78, 97, 116, 135]);
    assert_eq!(salvos.len(), 8 * 5);
    // The orb 1 hit, the ring round the player 2, every salvo 2.
    let timeline = play_bare(&made);
    assert_eq!(timeline.hits.len(), 1 + 1 + 2 + 8 * 2);
    assert!(near(expected(&[(HAILSTORM, 1)]), 20.));
}

#[test]
fn skillsblink_rings_the_player_with_five_full_size_icicles_turning_7_5_degrees() {
    let made = spawns(&[(HAILSTORM, 1)], false);
    let ring: Vec<&Spawn> = of(&made, SHARD)
        .into_iter()
        .filter(|s| s.scale == Some([1.; 2]))
        .collect();
    assert_eq!(ring.len(), 5);
    assert!(ring.iter().all(|s| s.layout[0].frame == 1));
    assert!(ring.iter().all(|s| {
        s.orbit
            .is_some_and(|o| o.speed == 7.5 && o.drift.map(|d| d.from) == Some(CURSOR))
    }));
}

#[test]
fn every_object_of_the_cast_rolls_both_procs_and_a_procs_objects_only_the_other() {
    let ranks = [(SPIKY, 1), (HAILSTORM, 1), (WINTER, 1), (PINNACLES, 1)];
    let made = spawns(&ranks, true);
    let hitting = made.iter().filter(|s| !s.ability);
    for spawn in hitting {
        assert_eq!(rolled(spawn), [CONTROLLER, PINNACLE], "{}", spawn.object);
    }
    let nova = made.iter().find(|s| s.object == NOVA).expect("the nova");
    let blizzard = &nova.procs[0].spawn;
    let blast = &blizzard.on_end[0].on_end[0];
    // InheritModifiers leaves out 802: the explosions roll only Crystallized Pinnacles,
    // whose nova then rolls nothing.
    assert_eq!(rolled(blast), [PINNACLE]);
    assert!(blast.procs[0].spawn.procs.is_empty());
    let pinnacle = &nova.procs[1].spawn;
    assert_eq!(rolled(pinnacle), [CONTROLLER]);
    assert!(pinnacle.procs[0].spawn.on_end[0].on_end[0].procs.is_empty());
}

#[test]
fn winter_aparition_drops_3r_flakes_6_frames_apart_within_96_px_of_the_enemy() {
    let made = spawns(&[(WINTER, 2)], false);
    let nova = made.iter().find(|s| s.object == NOVA).expect("the nova");
    let proc = &nova.procs[0];
    assert!(near(proc.chance, 0.12));
    let blizzard = &proc.spawn;
    assert!(blizzard.at_enemy && blizzard.ability && blizzard.life == Some(0));
    let flakes = &blizzard.on_end;
    assert_eq!(flakes.len(), 6);
    let waits: Vec<u32> = flakes.iter().map(|f| f.frame).collect();
    assert_eq!(waits, [0, 6, 12, 18, 24, 30]);
    assert!(
        flakes
            .iter()
            .all(|f| f.object == FLAKE && f.offset <= FLAKE_RADIUS as f32)
    );
    // irandom(96) at irandom(360): an explosion reaches the dummy on 45.1 % of the spots.
    let per_hit = with_mods(&parity::mods(SKILL, &[(WINTER, 2)]), |tree| {
        winter_hits(tree)
    });
    assert!((per_hit / (0.12 * 6.) - 0.4512).abs() < 1e-3, "{per_hit}");
}

#[test]
fn crystallized_pinnacles_lands_a_half_size_frostbiting_nova_on_the_enemy() {
    let made = spawns(&[(PINNACLES, 3)], false);
    let nova = made.iter().find(|s| s.object == NOVA).expect("the nova");
    let pinnacle = &nova.procs[0].spawn;
    assert!(near(nova.procs[0].chance, 0.18));
    assert!(pinnacle.at_enemy);
    assert!(pinnacle.grow.is_some_and(|g| g.max == Some(0.5)));
    assert!(pinnacle.frostbite.is_some_and(|f| near(f.share, 1.5)));
    let per_hit = with_mods(&parity::mods(SKILL, &[(PINNACLES, 3)]), |tree| {
        pinnacle_hits(tree)
    });
    assert!(near(per_hit, 0.18));
    // Forced, the nova's hit makes one that frostbites the dummy for 150 % of the hit.
    let forced: Vec<Spawn> = made.iter().map(|s| parity::rolled(s, 1.)).collect();
    let timeline = play(&forced);
    let frost: Vec<f32> = (timeline.effects.damage.iter())
        .filter(|d| d.frost)
        .map(|d| d.share)
        .collect();
    assert_eq!(timeline.hits.len(), 2);
    assert_eq!(frost, [1.5]);
}

#[test]
fn what_a_spiky_icicle_rolls_deals_the_icicles_share() {
    let made = spawns(&[(SPIKY, 2), (WINTER, 1), (PINNACLES, 1)], true);
    let icicle = of(&made, SPIKE)[0];
    // The controller and the nova take the hit's damage: floor(damage x 25r%).
    let blast = &icicle.procs[0].spawn.on_end[0].on_end[0];
    let pinnacle = &icicle.procs[1].spawn;
    assert_eq!(icicle.share, Some(0.5));
    assert_eq!(blast.share, Some(0.5));
    assert_eq!(pinnacle.share, Some(0.5));
    assert_eq!(pinnacle.procs[0].spawn.on_end[0].on_end[0].share, Some(0.5));
}

#[test]
fn forced_rolls_chain_as_inherit_modifiers_lets_them() {
    let forced = |made: &[Spawn]| {
        let made: Vec<Spawn> = made.iter().map(|s| parity::rolled(s, 1.)).collect();
        play(&made).hits.len()
    };
    let both = spawns(&[(WINTER, 2), (PINNACLES, 1)], false);
    // The nova's own blizzard, the first the cast rolls spots for, lands a of its flakes.
    let a = forced(&spawns(&[(WINTER, 2)], false)) - 1;
    // Without it: the nova, its Pinnacles nova and that nova's blizzard's b.
    let without: Vec<Spawn> = (both.iter())
        .map(|s| Spawn {
            procs: if s.object == NOVA {
                s.procs[1..].to_vec()
            } else {
                s.procs.clone()
            },
            ..s.clone()
        })
        .collect();
    let b = forced(&without) - 2;
    assert!(a > 0 && b > 0, "{a} {b}");
    // Each explosion of the nova's blizzard makes a Pinnacles nova that rolls nothing more,
    // and the Pinnacles nova's blizzard rolls nothing: 1 + a + a + 1 + b.
    assert_eq!(forced(&both), 2 + 2 * a + b);
}

#[test]
fn permafrost_voidpull_pulls_the_dummy_toward_every_object_that_hits_it() {
    let made = spawns(&[(VOIDPULL, 1), (SPIKY, 1), (HAILSTORM, 1)], true);
    assert!(made.iter().filter(|s| !s.ability).all(|s| s.pull.is_some()));
    let timeline = play_bare(&made);
    assert!(!timeline.effects.pulls.is_empty());
    assert!(spawns(&[], false).iter().all(|s| s.pull.is_none()));
}

#[test]
fn shredding_chillstep_shows_a_stack_a_cast_up_to_2r() {
    let percent = |cast_index: u64| {
        let mods = parity::mods(SKILL, &[(SHREDDING, 1)]);
        let tree = crate::skill_mods::Tree {
            nodes: parity::nodes("jotunn", SKILL),
            mods: &mods,
            cast: cast_index,
        };
        let made = cast(&tree, &mut Rolled(false));
        let player = made
            .iter()
            .find(|s| s.object == PLAYER)
            .expect("the player");
        player.buff.map(|b| (b.frames, b.percent))
    };
    // BuffAdd 150 for 5 s; 2r% a stack, 2r stacks at most.
    assert_eq!(percent(0), Some((300, 2.)));
    assert_eq!(percent(1), Some((300, 4.)));
    assert_eq!(percent(5), Some((300, 4.)));
}

#[test]
fn the_rolls_add_up_as_each_procs_objects_roll_the_other() {
    let ranks = [(WINTER, 3), (PINNACLES, 3)];
    let mods = parity::mods(SKILL, &ranks);
    let (w, c, chain) = with_mods(&mods, |tree| {
        (winter_hits(tree), pinnacle_hits(tree), chained(tree, ALL))
    });
    assert!(near(chain, w + c + 2. * w * c));
    let only = with_mods(&mods, |tree| {
        chained(
            tree,
            Carries {
                winter: false,
                pinnacles: true,
            },
        )
    });
    assert!(near(only, c));
}

#[test]
fn the_preview_replays_eight_casts_for_the_rolls_odds() {
    let ranks = std::collections::HashMap::from([(format!("{SKILL}:{SPIKY}"), 5)]);
    let replayed = uses(SKILL, &Mods::of(SKILL, &ranks)).expect("portal of ice");
    assert_eq!(replayed.len(), 8);
}
