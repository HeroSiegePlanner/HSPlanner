//! The engine's dummy hits held to the sim's as Holy Nova's nodes play: Heaven's Chosen's second
//! nova, Mark of Judgement's blast every other hit and Faith's Winds' circling novas, widened by
//! Strength Prayer.
use super::cast;
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

const CLASS: &str = "paladin";
const SKILL: &str = "holy_nova";
const CHOSEN: &str = "heavens_chosen";
const MARK: &str = "mark_of_judgement";
const WINDS: &str = "faiths_winds";
const PRAYER: &str = "strength_prayer";
const MARKS: [u32; 2] = [0, 1];
/// The nova's 40 frames, after which Heaven's Chosen re-arms it.
const LIFE: u32 = 40;

fn made(ranks: &[(&str, u32)], from: u32) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(base, &tree, from)
}

/// Damage-weighted hits a use is expected to land, Mark of Judgement's mark found either way.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let play = |&from: &u32| parity::expected(SKILL, &made(ranks, from));
    MARKS.iter().map(play).sum::<f32>() / MARKS.len() as f32
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The frames and shares of one use's hits.
fn hits(ranks: &[(&str, u32)], from: u32) -> Vec<(u32, f32)> {
    let timeline = parity::play(SKILL, &made(ranks, from), 1);
    let damage = timeline.effects.damage.iter();
    damage.map(|d| (d.frame, d.share)).collect()
}

#[test]
fn the_mark_blasts_every_other_hit_and_heavens_chosen_re_arms_the_nova() {
    let mark = [(MARK, 2)];
    assert_eq!(hits(&mark, 0).len(), 1);
    let blasted = hits(&mark, 1);
    assert_eq!(blasted.len(), 2);
    assert!((blasted[1].1 - 1.3).abs() < 1e-4, "{blasted:?}");
    let chosen = parity::rolled(&made(&[(CHOSEN, 1)], 0)[0], 1.);
    let timeline = parity::play(SKILL, &[chosen], 1);
    let frames: Vec<u32> = timeline.effects.damage.iter().map(|d| d.frame).collect();
    assert!(
        frames.len() == 2 && frames[0] < LIFE && frames[1] > LIFE,
        "{frames:?}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [MARK]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn faiths_winds_lands_the_engines_hits_at_every_strength_prayer_rank() {
    let sets: Vec<Vec<(&str, u32)>> = (1..=6)
        .flat_map(|winds| (0..=8).map(move |prayer| vec![(WINDS, winds), (PRAYER, prayer)]))
        .collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_landing_nodes_together_land_the_engines_totals() {
    let sets = [
        vec![(CHOSEN, 5), (MARK, 3)],
        vec![(CHOSEN, 8), (MARK, 6)],
        vec![(CHOSEN, 5), (MARK, 3), (WINDS, 3), (PRAYER, 5)],
        vec![(CHOSEN, 1), (MARK, 1), (WINDS, 1), (PRAYER, 1)],
        vec![(MARK, 6), (WINDS, 6), (PRAYER, 2)],
    ];
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "{wrong:#?}");
}
