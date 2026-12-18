use super::parity::{CLASS, SKILL, with_cast};
use super::{boost, cast, daisy_life, repeat_frames};
use crate::skill_effects::Dice;
use crate::skill_mods::flash_freeze::Fate;
use crate::skill_mods::{Mods, melee, parity_tests as parity};
use crate::skill_sim::{Shape, Spawn, Timeline, uses};

const SLASH: &str = "Visual_Effect_obj";
const STRIKE: &str = "Projectile_Player_obj";
const RIPPLE: &str = "Butcher_Slicing_Throw_Blood_Ripple_obj";
const WAVE: &str = "Butcher_Brutalizing_Slash_Slashwave_obj";
const DAISY: &str = "Butcher_Brutalizing_Slash_Daisy_obj";
/// The base ripple's share of the swing's physical part at rank 20.
const RIPPLE_SHARE: f32 = 0.68;

/// Every roll comes up.
struct Lucky;

impl Fate for Lucky {
    fn split(&mut self, _: f32) -> [f32; 2] {
        [1., 0.]
    }
}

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

/// `mods` for an all-physical hit, as the engine's build deals it.
fn physical(mods: Mods) -> Mods {
    Mods {
        elemental: 0.,
        ..mods
    }
}

/// The `n`-th cast with `mods`, its own dice deciding With 2 Hands.
fn spawns(mods: &Mods, n: u64) -> Vec<Spawn> {
    with_cast(mods, n, |spawns, tree| {
        cast(spawns, tree, &mut Dice::of_cast(tree.cast))
    })
}

/// The `n`-th cast with `mods`, With 2 Hands coming up.
fn lucky(mods: &Mods, n: u64) -> Vec<Spawn> {
    with_cast(mods, n, |spawns, tree| cast(spawns, tree, &mut Lucky))
}

fn play(spawns: &[Spawn]) -> Timeline {
    parity::play(SKILL, spawns, 1)
}

/// `spawns` with every chancy proc coming up.
fn every_proc(spawns: &[Spawn]) -> Vec<Spawn> {
    spawns.iter().map(|s| parity::rolled(s, 1.)).collect()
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

#[test]
fn the_base_attack_is_the_slash_one_swing_and_its_blood_ripple() {
    let cast = spawns(&physical(Mods::default()), 0);
    let objects: Vec<&str> = cast.iter().map(|s| s.object.as_str()).collect();
    assert_eq!(objects, [SLASH, STRIKE]);
    let timeline = play(&cast);
    // The swing hits a frame into its life; the ripple it leaves on the enemy hits once.
    assert_eq!(timeline.hits.len(), 2);
    assert_eq!(timeline.hits[0], 2);
    assert!(
        near(shares(&timeline)[1], RIPPLE_SHARE),
        "{:?}",
        shares(&timeline)
    );
    assert_eq!(births(&timeline, RIPPLE).len(), 1);
    // The ripple proc makes a use chancy: 8 replays raised to whole turns of 6 casts.
    assert_eq!(uses(SKILL, &Mods::default()).expect("uses").len(), 12);
}

#[test]
fn the_swing_is_the_shared_melee_strike() {
    let cast = spawns(&mods(&[]), 0);
    let strike = melee::strike(1.);
    assert_eq!(
        (
            cast[1].frame,
            cast[1].active_from,
            cast[1].life,
            cast[1].scale
        ),
        (strike.frame, strike.active_from, strike.life, strike.scale)
    );
}

#[test]
fn the_blood_ripple_deals_its_share_of_the_swings_physical_part_once() {
    let timeline = play(&spawns(&split(mods(&[])), 0));
    assert!(
        near(shares(&timeline)[1], RIPPLE_SHARE * 0.8),
        "{:?}",
        shares(&timeline)
    );
    // The ripple keeps hitting the dummy it sits on, deadly a quarter second, but only once.
    let ripple = shapes(&timeline, RIPPLE);
    assert_eq!(ripple.iter().map(|(_, s)| s.age).max(), Some(16));
    assert_eq!(timeline.hits.len(), 2);
}

#[test]
fn with_2_hands_lucky_cast_swings_again_ten_frames_on_with_its_own_ripple() {
    let ranks = mods(&[("with_2_hands", 5)]);
    let cast = lucky(&physical(ranks), 0);
    let strikes: Vec<&Spawn> = cast.iter().filter(|s| s.object == STRIKE).collect();
    assert_eq!(strikes.len(), 2);
    assert_eq!(strikes[1].frame - strikes[0].frame, repeat_frames());
    assert_eq!(repeat_frames(), 10);
    let timeline = play(&cast);
    assert_eq!(timeline.hits.len(), 4);
    assert_eq!(timeline.hits[0] + repeat_frames(), timeline.hits[2]);
    assert_eq!(births(&timeline, RIPPLE).len(), 2);
}

#[test]
fn with_2_hands_rolls_four_percent_a_rank_once_a_cast() {
    let ranks = physical(mods(&[("with_2_hands", 5)]));
    let swung = (0..400)
        .filter(|&n| {
            spawns(&ranks, n)
                .iter()
                .filter(|s| s.object == STRIKE)
                .count()
                == 2
        })
        .count();
    assert!((60..100).contains(&swung), "{swung} of 400");
}

#[test]
fn gutting_frenzys_ripple_copies_the_hit_and_bleeds_once_more() {
    let ranks = physical(mods(&[("gutting_frenzy", 3)]));
    let cast = spawns(&ranks, 0);
    let swing = &cast[1];
    // The swing rolls 10 % a rank; its frenzy ripple deals the whole hit and still holds [836].
    let frenzy = swing
        .procs
        .iter()
        .find(|p| p.chance < 1.)
        .expect("Gutting Frenzy");
    assert!(near(frenzy.chance, 0.3));
    assert_eq!(frenzy.spawn.share, Some(1.));
    assert_eq!(frenzy.spawn.procs.len(), 1);
    assert_eq!(frenzy.spawn.procs[0].spawn.share, Some(RIPPLE_SHARE));
    assert!(frenzy.spawn.procs[0].spawn.procs.is_empty());
    // The blood ripple skips only 836, so it rolls the frenzy as well, which ends the chain.
    let blood = swing
        .procs
        .iter()
        .find(|p| p.chance == 1.)
        .expect("the blood ripple");
    let again = &blood.spawn.procs;
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].spawn.share, Some(RIPPLE_SHARE));
    assert!(again[0].spawn.procs.is_empty());
    let all = play(&every_proc(&cast));
    // Swing 1, its ripple 0.68, the frenzy 1 with its ripple 0.68, the ripple's frenzy 0.68.
    let total: f32 = shares(&all).iter().sum();
    assert!(
        near(total, 1. + 3. * RIPPLE_SHARE + 1.),
        "{:?}",
        shares(&all)
    );
}

#[test]
fn pummeling_slashwave_flies_out_along_the_aim_and_hits_once() {
    let ranks = physical(mods(&[("pummeling_slashwave", 1)]));
    let cast = spawns(&ranks, 0);
    let timeline = play(&cast);
    let wave = shapes(&timeline, WAVE);
    // Made 8 px out, still until its age-2 check, then 7 px a frame; gone with its animation.
    let at = |age: u32| wave.iter().find(|(_, s)| s.age == age).map(|(_, s)| s.pos);
    assert!(near(at(1).expect("made")[0], 8.));
    assert!(near(at(3).expect("still")[0], 8.));
    assert!(near(at(4).expect("moving")[0], 15.));
    assert_eq!(wave.iter().map(|(_, s)| s.age).max(), Some(30));
    assert_eq!(timeline.hits.len(), 3);
    let wave_hits = shares(&timeline).iter().filter(|s| near(**s, 1.)).count();
    assert_eq!(wave_hits, 2);
}

#[test]
fn meet_daisy_comes_with_every_third_cast() {
    let ranks = physical(mods(&[("meet_daisy", 1)]));
    let daisies: Vec<bool> = (0..6)
        .map(|n| spawns(&ranks, n).iter().any(|s| s.object == DAISY))
        .collect();
    assert_eq!(daisies, [false, false, true, false, false, true]);
}

#[test]
fn daisy_spirals_out_from_48_times_her_size_and_ends_after_270_degrees() {
    let ranks = physical(mods(&[("meet_daisy", 2)]));
    let timeline = play(&spawns(&ranks, 2));
    let daisy = shapes(&timeline, DAISY);
    let centre = [0., 6.];
    let at = |age: u32| {
        let shape = daisy.iter().find(|(_, s)| s.age == age).expect("placed");
        (distance(centre, shape.1.pos), bearing(centre, shape.1.pos))
    };
    // 1.25 big at rank 2: 60 px out after her first Step, 1.5 px wider and 12° further a Step.
    let (radius, turn) = at(3);
    assert!(near(radius, 61.5), "{radius}");
    assert!(near(turn, -123.), "{turn}");
    let (radius, turn) = at(4);
    assert!(near(radius, 63.), "{radius}");
    assert!(near(turn, -111.), "{turn}");
    assert_eq!(daisy_life(), 24);
    assert_eq!(daisy.iter().map(|(_, s)| s.age).max(), Some(24));
    let sword = daisy.iter().find(|(_, s)| s.age == 3).expect("placed").1;
    assert_eq!(sword.scale, [1.25, 1.25]);
}

#[test]
fn daisys_sword_hits_the_dummy_once_on_her_cast() {
    for rank in 1..=6 {
        let ranks = physical(mods(&[("meet_daisy", rank)]));
        let plain = play(&spawns(&ranks, 0)).hits.len();
        let hers = play(&spawns(&ranks, 2)).hits.len();
        assert_eq!((plain, hers), (2, 3), "r{rank}");
    }
}

#[test]
fn meet_daisys_cast_grows_only_the_weapon_part_of_the_physical_hits() {
    let daisy = split(mods(&[("meet_daisy", 2)]));
    // 0.6 of the physical part is weapon bonus; 100 % more of it: 1 + 0.6 × 1.0.
    let grown = with_cast(&daisy, 2, |_, tree| boost(tree));
    assert!(near(grown, 0.6), "{grown}");
    assert!(near(with_cast(&daisy, 1, |_, tree| boost(tree)), 0.));
    let timeline = play(&spawns(&daisy, 2));
    let all = shares(&timeline);
    // The swing: 1 + 0.8 × 0.6; its ripple and the sword: their part of 0.8 × 1.6.
    assert!(near(all[0], 1.48), "{all:?}");
    assert!(
        all.iter().any(|s| near(*s, RIPPLE_SHARE * 0.8 * 1.6)),
        "{all:?}"
    );
    assert!(all.iter().any(|s| near(*s, 0.8 * 1.6)), "{all:?}");
    // Bonebreaker's 10 % a rank in the pool waters the growth down.
    let both = split(mods(&[("meet_daisy", 2), ("bonebreaker", 5)]));
    let watered = with_cast(&both, 2, |_, tree| boost(tree));
    assert!(near(watered, 0.6 / 1.5), "{watered}");
}

#[test]
fn nodes_without_a_shape_on_the_dummy_leave_the_cast_alone() {
    let base = play(&spawns(&split(mods(&[])), 0));
    for node in [
        "bucthering_skill",
        "bonebreaker",
        "unstoppable_rage",
        "descent_to_madness",
        "skullsplitter",
        "afterlife_burner",
        "precision_equals_power",
        "for_the_weak",
        "bleeding_the_prey",
        "painmongering",
    ] {
        let cast = spawns(&split(mods(&[(node, 5)])), 0);
        let timeline = play(&cast);
        assert_eq!(timeline.hits, base.hits, "{node}");
        assert_eq!(shares(&timeline), shares(&base), "{node}");
        assert_eq!(cast.len(), 2, "{node}");
    }
    assert!(parity::owned(CLASS, SKILL).is_empty());
}
