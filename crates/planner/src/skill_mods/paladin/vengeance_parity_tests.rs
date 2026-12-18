//! The engine's dummy hits held to the sim's, and both to the game's sums, as Vengeance's nodes
//! play: the swing and its bolt, or Overclock's bolts, and what Alternative Current, Charge
//! Release, Thunderbolt and Electric Pillars make of every hit, nested. The lightning part is
//! split as the base build splits the hit.
use super::cast;
use crate::skill_mods::{Hit, Mods, Pools, Tree, parity_tests as parity, proc_odds};
use crate::skill_sim::Spawn;

const CLASS: &str = "paladin";
const SKILL: &str = "vengeance";
const SPIKE: &str = "uncontrolled_spike";
const OVERCLOCK: &str = "overclock";
const CURRENT: &str = "alternative_current";
const CHARGE: &str = "charge_release";
const THUNDER: &str = "thunderbolt";
const PILLARS: &str = "electric_pillars";
/// The nodes whose objects nest, in the bits `nested` takes.
const PROCS: [&str; 4] = [CURRENT, CHARGE, THUNDER, PILLARS];
/// A pillar's shots in its 3.5 s.
const SHOTS: f32 = 3.;
const AMPED: &str = "amped_amps";
const SURGE: &str = "power_surge";
/// Ranks, the sim's hits at the hit split the ranks give and the engine's at the base build's.
type Gap = (&'static [(&'static str, u32)], f32, f32);
const GAPS: &[Gap] = &[
    (&[(AMPED, 5), (CHARGE, 3)], 5.279, 5.159),
    (&[(SURGE, 5), (THUNDER, 3)], 4.651, 5.317),
];

/// The preview's modifiers for `ranks`, its hit split as the engine splits it with `split` learned.
fn mods_split(ranks: &[(&str, u32)], split: &[(&str, u32)]) -> Mods {
    let mods = parity::mods(SKILL, ranks);
    let perf = parity::performance(CLASS, SKILL, split, None);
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

/// The preview's modifiers for `ranks`, the hit split held at the base build's: the engine's rows
/// count hits at that split.
fn mods(ranks: &[(&str, u32)]) -> Mods {
    mods_split(ranks, &[])
}

/// The cast with `ranks` at `mods`, Alternative Current's roll come up as `current`.
fn made(mods: &Mods, current: bool) -> Vec<Spawn> {
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("vengeance").spawn;
    cast(base, &tree, current, 0.)
}

/// Damage-weighted hits a use lands at `mods`, Alternative Current's cast roll at its odds.
fn expected_over(ranks: &[(&str, u32)], mods: &Mods) -> f32 {
    let current: Vec<_> = ranks
        .iter()
        .copied()
        .filter(|(id, _)| *id == CURRENT)
        .collect();
    let odds = parity::cast_odds(CLASS, SKILL, &current).min(1.);
    let miss = proc_odds::expected(SKILL, &made(mods, false));
    if odds == 0. {
        return miss;
    }
    miss + odds * (proc_odds::expected(SKILL, &made(mods, true)) - miss)
}

fn expected(ranks: &[(&str, u32)]) -> f32 {
    expected_over(ranks, &mods(ranks))
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

/// The most objects one spawn of the use keeps alive at once with every roll made.
fn peak(ranks: &[(&str, u32)]) -> usize {
    let alive = |spawn: &Spawn| {
        let timeline = parity::play(SKILL, &[parity::rolled(spawn, 1.)], 1);
        timeline.frames.iter().map(Vec::len).max().unwrap_or(0)
    };
    made(&mods(ranks), true)
        .iter()
        .map(alive)
        .max()
        .unwrap_or(0)
}

/// What a hit's lightning part adds through the nodes left in `left`, in parts: each node's
/// chance × hits × damage, and what each of those hits adds in turn without that node.
fn nested(each: &[(f32, f32, f32); 4], left: u8) -> f32 {
    let one = |i: usize| {
        let (chance, hits, damage) = each[i];
        chance * hits * damage * (1. + nested(each, left & !(1 << i)))
    };
    (0..4).filter(|i| left >> i & 1 == 1).map(one).sum()
}

/// The game's hits per use with `ranks`: the main hits and their lightning part's nested objects.
fn game(ranks: &[(&str, u32)]) -> f32 {
    let rank = |node: &str| {
        let found = ranks.iter().find(|(id, _)| *id == node);
        found.map_or(0., |(_, rank)| *rank as f32)
    };
    let (current, charge, thunder, pillars) =
        (rank(CURRENT), rank(CHARGE), rank(THUNDER), rank(PILLARS));
    let each = [
        (0.03 * current, 1., 1.),
        (f32::from(u8::from(charge > 0.)), 1., 0.8 * charge),
        (0.07 * thunder, 1. + thunder, thunder),
        (0.03 * pillars, SHOTS, pillars),
    ];
    let main = if rank(OVERCLOCK) > 0. {
        4. + 3. * rank(SPIKE)
    } else {
        2.
    };
    main * (1. + mods(&[]).elemental * nested(&each, 0b1111))
}

/// Ranks of `node` the grid takes: unlearned, the first, the highest and the highest granted.
fn sampled(node: &str) -> [u32; 4] {
    let top = top(node);
    [0, 1, top - parity::GRANTED, top]
}

/// Every set of the nested nodes at their sampled ranks, the unlearned left out.
fn grid() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = vec![Vec::new()];
    for node in PROCS {
        let mut grown = Vec::new();
        for set in &sets {
            for rank in sampled(node) {
                let mut more: Vec<(&str, u32)> = set.clone();
                more.extend((rank > 0).then_some((node, rank)));
                grown.push(more);
            }
        }
        sets = grown;
    }
    sets
}

/// The sets the sim plays uncut: every pair of the nested nodes at their first and highest granted
/// ranks, each node with Overclock's most bolts, and three or four of them at rank 1.
fn held() -> Vec<Vec<(&'static str, u32)>> {
    let mut sets = Vec::new();
    for (i, &a) in PROCS.iter().enumerate() {
        for ra in [1, top(a)] {
            sets.push(vec![(OVERCLOCK, 1), (SPIKE, top(SPIKE)), (a, ra)]);
            for &b in &PROCS[i + 1..] {
                sets.extend([1, top(b)].map(|rb| vec![(a, ra), (b, rb)]));
            }
        }
    }
    for set in (0u8..16).filter(|set| set.count_ones() >= 3) {
        let chosen = PROCS.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1);
        sets.push(chosen.map(|(_, &node)| (node, 1)).collect());
    }
    sets
}

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-2
}

/// The highest rank of `node`, granted ranks included.
fn top(node: &str) -> u32 {
    let mut nodes = parity::nodes(CLASS, SKILL).iter();
    nodes
        .find(|n| n.id == node)
        .map_or(0, |n| n.max_rank + parity::GRANTED)
}

#[test]
fn a_use_lands_the_swing_and_its_bolt() {
    let lightning = mods(&[]).elemental;
    let (sim, base) = (expected(&[]), engine(&[]));
    assert!(
        (sim - 2.).abs() < 1e-3 && (base - 2.).abs() < 1e-3 && lightning > 0. && lightning < 1.,
        "sim {sim}, engine {base}, lightning {lightning}"
    );
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_engine_adds_up_the_nested_objects_as_the_game_does_at_any_ranks() {
    let mut wrong = Vec::new();
    for learned in grid() {
        let clocked = [learned.clone(), vec![(OVERCLOCK, 1), (SPIKE, top(SPIKE))]].concat();
        for ranks in [learned, clocked] {
            let (game, engine) = (game(&ranks), engine(&ranks));
            if (game - engine).abs() > 0.01 + game.abs() / 10_000. {
                wrong.push(format!("{ranks:?}: game {game:.4}, engine {engine:.4}"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_sim_and_the_engine_add_up_as_the_game_does_on_every_set_the_sim_holds() {
    let sets = held();
    for set in &sets {
        let peak = peak(set);
        assert!(peak < parity::UNCUT, "{set:?}: {peak} objects at once");
    }
    let mut wrong = parity::set_misses(&sets, expected, engine);
    wrong.extend(parity::set_misses(&sets, expected, game));
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn a_node_moving_the_hits_lightning_part_is_a_known_gap() {
    for (ranks, sim, engine_hits) in GAPS {
        let (got, engine) = (
            expected_over(ranks, &mods_split(ranks, ranks)),
            engine(ranks),
        );
        assert!(
            near(got, *sim) && near(engine, *engine_hits),
            "{ranks:?}: sim {got}, engine {engine}"
        );
    }
}
