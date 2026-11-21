//! The engine's dummy hits held to the game's as Brutalizing Slash's nodes play, every roll laid out
//! at its odds over a turn of Meet Daisy's counter. On a lone dummy each swing lands its hit and its
//! blood ripple; With 2 Hands' lucky cast swings again; Gutting Frenzy rolls on every swing and on
//! the blood ripple, its own ripple from a swing leaving a blood ripple too. Meet Daisy's cast grows
//! only the weapon part of the physical hits, held against the engine's own chance-weighted weapon
//! multiplier (skills/attack.rs); her sword lands only on that cast, which the averaged multiplier
//! cannot see: a known gap.
use super::{CASTS, boost, cast};
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity};
use crate::skill_sim::Spawn;

pub(super) const CLASS: &str = "butcher";
pub(super) const SKILL: &str = "brutalizing_slash";
const DAISY: &str = "meet_daisy";
/// A turn of Meet Daisy's counter: the third cast is hers.
const TURN: u64 = 3;
/// The engine's chance-weighted weapon multiplier step (skills/attack.rs).
const EXPECTED_MULTIPLIER: &str = "Expected weapon multiplier";
/// The base use: the swing and its blood ripple, 0.68 of the hit at rank 20.
const BASE: f32 = 1.68;

/// The nodes that change what a cast makes.
const SHAPING: [&str; 4] = [
    "with_2_hands",
    "pummeling_slashwave",
    "gutting_frenzy",
    DAISY,
];

/// `f` of the base spawns and the tree of `mods` at the `cast`-th cast.
pub(super) fn with_cast<T>(mods: &Mods, cast: u64, f: impl FnOnce(&[Spawn], &Tree) -> T) -> T {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast,
    };
    let base = &crate::skill_sim::skill(SKILL)
        .expect("brutalizing slash")
        .spawn;
    f(base, &tree)
}

fn learns(ranks: &[(&str, u32)], node: &str) -> bool {
    ranks.iter().any(|&(id, rank)| id == node && rank > 0)
}

/// The preview's modifiers for `ranks`, its hit split as the engine splits the hit without Meet
/// Daisy's third cast.
pub(super) fn mods(ranks: &[(&str, u32)]) -> Mods {
    let mods = parity::mods(SKILL, ranks);
    let plain: Vec<(&str, u32)> = ranks
        .iter()
        .filter(|(id, _)| *id != DAISY)
        .copied()
        .collect();
    let perf = parity::performance(CLASS, SKILL, &plain, None);
    let hit = Hit::of(
        perf.damage.as_ref(),
        perf.attack_damage.as_ref(),
        Pools::default(),
    );
    let hit = hit.expect("an attack's hit");
    Mods {
        elemental: hit.elemental,
        weapon_bonus: hit.weapon_bonus,
        ..mods
    }
}

/// The `n`-th cast with `ranks`, With 2 Hands' roll at its odds.
pub(super) fn made(ranks: &[(&str, u32)], n: u64) -> Vec<Spawn> {
    with_cast(&mods(ranks), n, |spawns, tree| {
        cast(spawns, tree, &mut Odds)
    })
}

/// Damage-weighted hits a cast lands over a turn of Meet Daisy's counter, every roll at its odds.
pub(super) fn expected(ranks: &[(&str, u32)]) -> f32 {
    let one = |n: u64| parity::expected(SKILL, &made(ranks, n));
    (0..TURN).map(one).sum::<f32>() / TURN as f32
}

/// The engine's hits per use times its Meet Daisy expectation: the chance-weighted weapon
/// multiplier over the plain one.
pub(super) fn engine(ranks: &[(&str, u32)]) -> f32 {
    let hits = parity::engine_hits(CLASS, SKILL, ranks);
    if !learns(ranks, DAISY) {
        return hits;
    }
    let perf = parity::performance(CLASS, SKILL, ranks, None);
    let attack = perf.attack_damage.expect("an attack's breakdown");
    let steps = attack.calculation().iter();
    let expected = steps
        .clone()
        .find(|step| step.label() == EXPECTED_MULTIPLIER);
    let expected = expected.expect("Meet Daisy's expectation").value().1;
    hits * (expected / attack.weapon_multiplier_max) as f32
}

/// What the sim lands over the engine with Meet Daisy learned: her sword comes only with the
/// boosted cast, 2/9 of the boost on its physical share, where the engine spreads the boost evenly.
fn daisy_gap(ranks: &[(&str, u32)]) -> f32 {
    if !learns(ranks, DAISY) {
        return 0.;
    }
    let mods = mods(ranks);
    let grown = with_cast(&mods, TURN - 1, |_, tree| boost(tree));
    2. / 9. * grown * (1. - mods.elemental)
}

/// The highest rank of `node`, granted ranks included.
pub(super) fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

/// Every rank of `a` with every rank of `b`.
fn pairs(a: &'static str, b: &'static str) -> Vec<Vec<(&'static str, u32)>> {
    let ranks = (1..=top(a)).flat_map(|ra| (1..=top(b)).map(move |rb| (ra, rb)));
    ranks.map(|(ra, rb)| vec![(a, ra), (b, rb)]).collect()
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        near(sim, BASE) && near(base, BASE),
        "sim {sim}, engine {base}"
    );
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    let wrong: Vec<String> = (wrong.into_iter())
        .filter(|line| !line.starts_with(DAISY))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_follows_the_pairs_of_the_nodes_that_shape_the_use() {
    // Meet Daisy's pairs keep her own gap and nothing more.
    let mut together = Vec::new();
    for (i, a) in SHAPING.iter().enumerate() {
        for b in &SHAPING[i + 1..] {
            together.extend(pairs(a, b));
        }
    }
    let engine_and_gap = |ranks: &[(&str, u32)]| engine(ranks) + daisy_gap(ranks);
    let wrong = parity::set_misses(&together, expected, engine_and_gap);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn meet_daisys_sword_lands_only_with_her_boosted_cast_a_known_gap() {
    // Every third cast grows the swing's physical part by 0.5n / (1 + P) of its weapon bonus and
    // sends Daisy, whose sword deals that grown part once. The engine counts the sword as a third
    // of a hit and spreads the growth over every cast's hits.
    for rank in 1..=top(DAISY) {
        let ranks = [(DAISY, rank)];
        let gap = expected(&ranks) - engine(&ranks);
        assert!(gap > 0.05, "r{rank}: {gap}");
        assert!(near(gap, daisy_gap(&ranks)), "r{rank}: {gap}");
    }
}

#[test]
fn precision_equals_powers_share_of_the_pool_is_unseen_on_meet_daisys_cast_a_known_gap() {
    // The pool P that waters Meet Daisy's growth down holds Precision Equals Power's 6n % per 100
    // Dexterity (LoadSubSkillDamage), which the preview's modifiers cannot see: her cast's growth
    // stays too big, the more so the more Dexterity (a hair at the build without gear).
    let ranks = [("precision_equals_power", 5), (DAISY, 3)];
    let over = expected(&ranks) - engine(&ranks) - daisy_gap(&ranks);
    assert!(over > 0.003 && over < 0.02, "{over}");
}

#[test]
fn a_turn_of_casts_holds_whole_turns_of_meet_daisys_counter() {
    assert_eq!(CASTS % TURN, 0);
}

#[test]
#[ignore]
fn dump_the_sims_hits() {
    let Ok(path) = std::env::var("HS_PAIRS_OUT") else {
        return;
    };
    let nodes = parity::nodes(CLASS, SKILL).iter();
    let singles = nodes.flat_map(|node| {
        (0..=node.max_rank + parity::GRANTED).map(|r| {
            let ranks = [(node.id.as_str(), r)];
            format!(
                "{{\"single\": \"{}\", \"ra\": {r}, \"sim\": {}, \"engine\": {}}}",
                node.id,
                expected(&ranks),
                engine(&ranks)
            )
        })
    });
    let two = (1..=top("with_2_hands"))
        .flat_map(|ra| (1..=top("gutting_frenzy")).map(move |rb| (ra, rb)));
    let pairs = two.map(|(ra, rb)| {
        let ranks = [("with_2_hands", ra), ("gutting_frenzy", rb)];
        format!(
            "{{\"pair\": \"with_2_hands+gutting_frenzy\", \"ra\": {ra}, \"rb\": {rb}, \"sim\": {}, \"engine\": {}}}",
            expected(&ranks),
            engine(&ranks)
        )
    });
    let lines: Vec<String> = singles.chain(pairs).collect();
    std::fs::write(path, lines.join("\n")).expect("hits written");
}
