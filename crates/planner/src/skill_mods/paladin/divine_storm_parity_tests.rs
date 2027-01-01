//! The engine's dummy hits held to the sim's as Divine Storm's nodes play: Eye of the Storm's
//! re-armed storm, Bad Omens' ticking storm at the cursor with its chains, Charged Hurricane's
//! storms in random directions, Heaven's Interference's second storm or hurricane, Dashing Flow's
//! moving storm and the chains and currents the storms' hits let out.
use super::{Rolls, TURNS, cast};
use crate::skill_mods::Tree;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::Spawn;

type Gap = (&'static [(&'static str, u32)], f32, f32);

const CLASS: &str = "paladin";
const SKILL: &str = "divine_storm";
const COIL: &str = "overloaded_coil";
const INTERFERENCE: &str = "heavens_interference";
const FUSE: &str = "blow_the_fuse";
const DASHING: &str = "dashing_flow";
const CHAINING: &str = "chaining_storm";
const EYE: &str = "eye_of_the_storm";
const OMENS: &str = "bad_omens";
const HURRICANE: &str = "charged_hurricane";
const CALM: Rolls = Rolls {
    multi: false,
    fuse: false,
    heading: 0.,
};
/// The re-armed storm's cycle and Bad Omens' storm's life at maxScale 3.5.
const CYCLE: u32 = 34;
const OMENS_LIFE: usize = 209;
/// Heaven's Interference's second storm with Dashing Flow: born about 200 px along the aim and
/// moving east, it misses the dummy the sim aims east at, where the engine keeps the hit it lands
/// aiming west (raw sim and engine hits).
const DASH_GAPS: [Gap; 2] = [
    (&[(INTERFERENCE, 1), (DASHING, 1)], 1., 1.04),
    (&[(INTERFERENCE, 8), (DASHING, 2)], 1., 1.32),
];

fn made(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    let tree = Tree {
        nodes: parity::nodes(CLASS, SKILL),
        mods: &mods,
        cast: 0,
    };
    let base = &crate::skill_sim::skill(SKILL).expect("skill motion").spawn;
    cast(&base[0], &tree, rolls)
}

/// The frames and shares of one use's hits whose rolls come up as `rolls`.
fn hits(ranks: &[(&str, u32)], rolls: Rolls) -> Vec<(u32, f32)> {
    let timeline = parity::play(SKILL, &made(ranks, rolls), 1);
    let damage = timeline.effects.damage.iter();
    damage.map(|d| (d.frame, d.share)).collect()
}

/// The odds of `node`'s cast roll at its rank in `ranks`.
fn odds(ranks: &[(&str, u32)], node: &str) -> f32 {
    let learned = ranks.iter().find(|(id, rank)| *id == node && *rank > 0);
    learned.map_or(0., |&ranked| parity::cast_odds(CLASS, SKILL, &[ranked]))
}

/// Damage-weighted hits a use is expected to land: Heaven's Interference's and Blow the Fuse's
/// rolls at their odds, a hurricane's direction over irandom(360)'s 361.
fn expected(ranks: &[(&str, u32)]) -> f32 {
    let (multi, fuse) = (odds(ranks, INTERFERENCE), odds(ranks, FUSE));
    let turns = if ranks.iter().any(|&(id, rank)| id == HURRICANE && rank > 0) {
        TURNS
    } else {
        0
    };
    let mean = |multi: bool, fuse: bool| {
        let one = |turn: u32| {
            let heading = turn as f32;
            let landed = hits(
                ranks,
                Rolls {
                    multi,
                    fuse,
                    heading,
                },
            );
            landed.iter().map(|(_, share)| share).sum::<f32>()
        };
        (0..=turns).map(one).sum::<f32>() / (turns + 1) as f32
    };
    let mut total = 0.;
    for (multi, p_multi) in [(false, 1. - multi), (true, multi)] {
        for (fuse, p_fuse) in [(false, 1. - fuse), (true, fuse)] {
            if p_multi * p_fuse > 0. {
                total += p_multi * p_fuse * mean(multi, fuse);
            }
        }
    }
    total
}

fn engine(ranks: &[(&str, u32)]) -> f32 {
    parity::engine_hits(CLASS, SKILL, ranks)
}

#[test]
fn the_eye_re_arms_the_storm_and_bad_omens_ticks_until_its_late_dissolve() {
    let eye: Vec<u32> = hits(&[(EYE, 1)], CALM).iter().map(|h| h.0).collect();
    assert_eq!(eye.len(), 9, "{eye:?}");
    assert!(eye.windows(2).all(|w| w[1] - w[0] == CYCLE), "{eye:?}");
    let omens = parity::play(SKILL, &made(&[(OMENS, 1)], CALM), 1);
    assert_eq!(omens.frames.len(), OMENS_LIFE);
    let shares: Vec<f32> = omens.effects.damage.iter().map(|d| d.share).collect();
    let chains = shares.iter().filter(|&&share| share == 0.5).count();
    assert!(shares.len() == 26 && chains == 13, "{shares:?}");
}

#[test]
fn the_fuses_current_and_the_chains_follow_every_storm_hit() {
    let all = [(FUSE, 2), (CHAINING, 1), (EYE, 1)];
    let rolled = Rolls { fuse: true, ..CALM };
    let shares: Vec<f32> = hits(&all, rolled).iter().map(|h| h.1).collect();
    let count = |share: f32| shares.iter().filter(|&&s| (s - share).abs() < 1e-6).count();
    assert_eq!((count(1.), count(0.5), count(0.7)), (9, 9, 9), "{shares:?}");
    let multi = Rolls {
        multi: true,
        ..CALM
    };
    assert_eq!(hits(&[(INTERFERENCE, 1)], multi).len(), 2);
    assert_eq!(made(&[(HURRICANE, 1), (INTERFERENCE, 1)], multi).len(), 2);
}

#[test]
fn the_engines_subskill_hits_follow_the_sim() {
    assert_eq!(parity::owned(CLASS, SKILL), [FUSE, CHAINING, OMENS]);
    let wrong = parity::misses_past(CLASS, SKILL, expected, engine, 0.01, parity::GRANTED);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn overloaded_coil_lands_the_engines_hurricane_and_bad_omens_hits_at_every_rank() {
    let with = |ranks: &'static [(&'static str, u32)]| {
        (0..=8).map(move |coil| [ranks, &[(COIL, coil)]].concat())
    };
    let sets: Vec<Vec<(&str, u32)>> = with(&[(HURRICANE, 1)])
        .chain(with(&[(HURRICANE, 3), (DASHING, 1)]))
        .chain(with(&[(OMENS, 2)]))
        .chain(with(&[(OMENS, 1), (DASHING, 2)]))
        .collect();
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_landing_nodes_together_land_the_engines_totals() {
    let sets = [
        vec![(INTERFERENCE, 5), (HURRICANE, 1)],
        vec![(INTERFERENCE, 8), (HURRICANE, 2), (COIL, 5), (FUSE, 5)],
        vec![
            (INTERFERENCE, 5),
            (HURRICANE, 1),
            (DASHING, 1),
            (CHAINING, 3),
        ],
        vec![(INTERFERENCE, 5), (EYE, 1), (FUSE, 5), (CHAINING, 2)],
        vec![(INTERFERENCE, 3), (OMENS, 2), (FUSE, 4), (CHAINING, 3)],
        vec![(OMENS, 3), (COIL, 5), (CHAINING, 6)],
        vec![(FUSE, 8), (CHAINING, 6), (DASHING, 2)],
    ];
    let wrong = parity::set_misses(&sets, expected, engine);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn heavens_interference_with_dashing_flow_holds_its_pinned_gap() {
    for (ranks, sim, engine_hits) in DASH_GAPS {
        let (got, want) = (expected(ranks), engine(ranks));
        assert!(
            (got - sim).abs() < 1e-3 && (want - engine_hits).abs() < 1e-3,
            "{ranks:?}: sim {got:.4}, engine {want:.4}"
        );
    }
}
