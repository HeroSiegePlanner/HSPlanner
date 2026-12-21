use super::armed;
use super::parity::{BARREL, CALIBER, HURRICANE, MORE, NOWHERE, SKILL, SLIPPING, STORM, with_mods};
use crate::hitbox;
use crate::skill_effects::Dice;
use crate::skill_mods::flash_freeze::Odds;
use crate::skill_mods::parity_tests as parity;
use crate::skill_sim::{self, Spawn};
use std::slice;

const FULL_TURN: f32 = 360.;

fn near(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-3
}

/// A use with `ranks`, Slipping Triggerfinger's roll at its odds.
fn made(ranks: &[(&str, u32)]) -> Vec<Spawn> {
    let mods = parity::mods(SKILL, ranks);
    with_mods(&mods, |tree| {
        armed(tree, &mut Odds, &mut Dice::of_cast(0), 0)
    })
}

#[test]
fn the_base_use_is_the_skills_data() {
    let data = &crate::skill_sim::skill(SKILL).expect("bullet hell").spawn;
    let cast = made(&[]);
    assert_eq!(data.len(), cast.len());
    for (data, made) in data.iter().zip(&cast) {
        assert_eq!(
            (&data.object, data.frame, data.life, data.ability),
            (&made.object, made.frame, made.life, made.ability)
        );
        let (want, got) = (data.orbit.expect("orbit"), made.orbit.expect("orbit"));
        assert!(near(want.at, got.at) && want.turns && got.turns);
        let (want_from, got_from) = (
            want.drift.expect("from").from,
            got.drift.expect("from").from,
        );
        assert!(near(want_from[0], got_from[0]) && near(want_from[1], got_from[1]));
        let (want_out, got_out) = (want.breakout.expect("out"), got.breakout.expect("out"));
        assert_eq!(want_out.at, got_out.at);
        assert!(near(want_out.speed, got_out.speed));
    }
}

/// Bullet Storm's one pack lands one hit whether a full turn clears the pellet's list or the
/// pack's: replayed alone as a hitter, its list also emptied at the use's first full turn, no
/// pellet touches the dummy twice, or once any pellet has turned full circle.
#[test]
fn a_storm_pellet_touches_only_before_the_uses_first_full_turn() {
    let (fx, hitbox) = (
        skill_sim::skill(SKILL).expect("fx"),
        hitbox::skill(SKILL).expect("box"),
    );
    let storm = (1..=6).map(|r| vec![(STORM, r)]);
    let barrel = (1..=8).map(|r| vec![(STORM, 3), (BARREL, r)]);
    let caliber = (1..=8).map(|r| vec![(STORM, 3), (CALIBER, r)]);
    let crossed = [1, 6].map(|r| vec![(STORM, r), (BARREL, 8), (CALIBER, 8)]);
    let widest = [(STORM, 6), (MORE, 11), (NOWHERE, 6), (SLIPPING, 8)];
    let sets = storm.chain(barrel).chain(caliber).chain(crossed);
    for ranks in sets.chain([widest.to_vec()]) {
        let pellets = made(&ranks);
        let turned = |pellet: &Spawn| {
            let speed = pellet.orbit.expect("orbit").speed;
            pellet.frame + (FULL_TURN / speed).ceil() as u32 + 1
        };
        let cleared = pellets.iter().map(turned).min().expect("pellets");
        for pellet in &pellets {
            let lone = Spawn {
                ability: false,
                clears_at: cleared.checked_sub(pellet.frame),
                ..pellet.clone()
            };
            let hits = skill_sim::replay_use(fx, hitbox, slice::from_ref(&lone), 1, 0).hits;
            let early = hits.len() <= 1 && hits.iter().all(|&at| at < cleared);
            assert!(early, "{ranks:?}: hits {hits:?}, first full turn {cleared}");
        }
    }
}

/// n = 7 pellets 9° apart round the aim, a salvo at frames 1, 8 and 15 (Slipping's at its 8%
/// odds), each with one hitter: the same pellet every salvo, the first of its pack to touch.
#[test]
fn each_salvo_fans_round_the_aim_with_one_hitter() {
    let cast = made(&[(MORE, 2), (NOWHERE, 1), (SLIPPING, 2)]);
    let mut hitters = Vec::new();
    for frame in [1, 8, 15] {
        let salvo: Vec<&Spawn> = cast.iter().filter(|p| p.frame == frame).collect();
        let at: Vec<f32> = salvo.iter().map(|p| p.orbit.expect("flight").at).collect();
        assert!(
            salvo.len() == 7 && near(at[0], -27.) && near(at[6], 27.),
            "{at:?}"
        );
        let hitter: Vec<usize> = (0..7).filter(|&i| !salvo[i].ability).collect();
        hitters.push(hitter);
        let share = salvo[0].share.unwrap_or(1.);
        assert!(near(share, if frame == 15 { 0.08 } else { 1. }));
    }
    assert!(hitters[0].len() == 1 && hitters.iter().all(|h| *h == hitters[0]));
}

/// Demon's Hurricane: rings woken at ceil(1 + 3.9i), each of n pellets 360/n° apart give or
/// take the jitter, none sharing a pack; Slipping's ring at its odds.
#[test]
fn the_hurricane_rings_its_pellets_round_the_player() {
    let cast = made(&[(HURRICANE, 1), (SLIPPING, 1)]);
    assert_eq!(cast.len(), 15);
    for (ring, pellets) in cast.chunks(5).enumerate() {
        let frame = [0, 4, 8][ring];
        assert!(pellets.iter().all(|p| p.frame == frame && !p.ability));
        let at: Vec<f32> = pellets
            .iter()
            .map(|p| p.orbit.expect("flight").at)
            .collect();
        assert!(
            at.windows(2).all(|w| (62. ..=82.).contains(&(w[1] - w[0]))),
            "{at:?}"
        );
        let share = pellets[0].share.unwrap_or(1.);
        assert!(near(share, if ring == 2 { 0.04 } else { 1. }));
    }
}
